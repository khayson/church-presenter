<script lang="ts">
  import { invoke } from '@tauri-apps/api/core'
  import { ask, message } from '@tauri-apps/plugin-dialog'
  import { onDestroy, tick, untrack } from 'svelte'
  import Screen from './Screen.svelte'
  import { blocks, fit, nameSlide, splitSlides, writtenItem, type Item, type Song, type Theme, type Written } from './types'

  // Where songs and texts are written. It takes the schedule's place, so everything that runs the service stays in reach,
  // and it saves by itself, so the operator can leave it at any moment.
  // onsaved gets the item as it is now, the title it had, and the song this editor was opened with; themeOf says which theme it will use.
  let { kind: openedKind, song: openedSong, themes, themeOf, onshow, onsaved, ondeleted, onclose }: {
    kind: Written; song: Song; themes: Theme[]; themeOf: (item: Item) => Theme | null
    onshow: (item: Item, at: number) => void; onsaved: (item: Item, was: string, opened: Song) => void; ondeleted: () => void; onclose: () => void
  } = $props()

  // The parent makes a new editor for every song it opens. These are kept from the start, because the last save
  // happens while the parent is already on the next one, and would otherwise go to the wrong library.
  const kind = untrack(() => openedKind)
  const opened = untrack(() => openedSong)
  const before: Song = { ...opened, lyrics: opened.lyrics.replace(/\r\n/g, '\n') }
  let song: Song = $state({ ...before })
  let status = $state('')
  let error = $state('')
  let cursor = $state(0)
  let box: HTMLTextAreaElement
  let heading: HTMLInputElement

  const item = $derived(writtenItem(kind, song))
  const theme = $derived(themeOf(item))
  // The slide the cursor is in, or the last one before it.
  const at = $derived(Math.max(0, blocks(song.lyrics).findLastIndex((b) => b.start <= cursor)))

  // One without a title is kept under its first line.
  const firstLine = $derived(item.slides[0]?.text.split('\n')[0].slice(0, 60) ?? '')
  const title = $derived(song.title.trim() || firstLine)

  let timer = 0
  let unsaved = false
  let was = opened.title.trim() // the title it is kept under now
  let deleted = false
  let queue = Promise.resolve() // one after the other, so a new song is never added twice

  function change() {
    unsaved = true
    status = title ? 'Saving…' : 'Not saved: it is empty'
    clearTimeout(timer)
    timer = setTimeout(keep, 500)
  }

  function keep() {
    clearTimeout(timer)
    if (!unsaved || !title) return
    unsaved = false
    const now = { ...$state.snapshot(song), title }
    queue = queue.then(async () => {
      if (deleted) return
      try {
        now.id = song.id = await invoke<number>('save_song', { kind, song: { ...now, id: song.id } })
        if (!unsaved) status = 'Saved'
        error = ''
        onsaved(writtenItem(kind, now), was, opened)
        was = now.title
      } catch (e) {
        unsaved = true // the next change, or closing, tries again
        error = `Not saved: ${e}`
        status = ''
        if (gone) message(`"${title}" was not saved: ${e}`, { title: 'Church Presenter', kind: 'error' }) // no editor left to say it in
      }
    })
  }
  let gone = false
  onDestroy(() => { gone = true; keep() })

  // Like typing, so Ctrl+Z takes it back.
  function put(from: number, to: number, text: string) {
    box.focus()
    box.setSelectionRange(from, to)
    document.execCommand(text ? 'insertText' : 'delete', false, text)
  }
  const letter = (l: string) => put(box.selectionStart, box.selectionEnd, l)
  function section(which: string) {
    const { at, insert } = nameSlide(song.lyrics, box.selectionStart, which)
    put(at, at, insert)
  }
  function split(most: number) {
    if (most) put(0, song.lyrics.length, splitSlides(kind, song.lyrics, most))
  }

  function goTo(slide: number) {
    const { start, end } = blocks(song.lyrics)[slide]
    box.focus()
    box.setSelectionRange(end, end)
    box.setSelectionRange(start, start) // from the end first, so the whole slide scrolls into view
    cursor = start
  }

  async function preview() {
    keep()
    await queue // a new song first gets its number, so Preview follows what is typed next
    onshow({ ...item, title }, at)
  }

  async function undo() {
    song = { ...before, id: song.id }
    await tick() // title is worked out from the words that are put back
    change()
  }

  async function remove() {
    if (song.id || unsaved) {
      if (!(await ask(`Delete "${title}"? This cannot be undone.`, { title: `Delete ${kind}`, kind: 'warning' }))) return
    }
    deleted = true
    clearTimeout(timer)
    unsaved = false
    try {
      await queue
      if (song.id) await invoke('delete_song', { kind, id: song.id })
      ondeleted()
    } catch (e) {
      deleted = false
      error = String(e)
    }
  }

  const changed = $derived(song.title !== before.title || song.lyrics !== before.lyrics || song.theme !== before.theme)
  const follow = (here: boolean) => (node: HTMLElement) => { if (here) node.scrollIntoView({ block: 'nearest' }) }
  $effect(() => { (before.id ? box : heading).focus() })
</script>

<section class="editor panel" aria-labelledby="edit-h">
  <header class="head"><h2 id="edit-h">{before.id ? 'Edit' : 'New'} {kind}</h2>
    <span class="muted grow" role="status">{status}</span>
    {#if changed && before.id}<button onclick={undo} title="Put back what it was when you opened it">Undo all</button>{/if}
    <button class="primary" onclick={onclose}>Done</button></header>

  <div class="edit-bar">
    <input class="grow" bind:this={heading} bind:value={song.title} oninput={change} placeholder={firstLine || (kind === 'song' ? 'Song title' : 'Title, e.g. Announcements')} aria-label="Title" />
    <select aria-label="Theme" bind:value={song.theme} onchange={change}>
      <option value={null}>Same theme as other {kind}s</option>
      {#each themes as t (t.id)}<option value={t.id}>{t.name}</option>{/each}
    </select>
  </div>
  <div class="edit-bar">
    {#if kind === 'song'}
      {#each ['Verse', 'Chorus', 'Bridge'] as s}<button onclick={() => section(s)} title="Name this slide, or start the next one">{s}</button>{/each}
    {/if}
    <!-- For keyboards without the Twi letters. -->
    <div class="languages" role="group" aria-label="Twi letters">
      {#each ['ɛ', 'ɔ', 'Ɛ', 'Ɔ'] as l}<button onclick={() => letter(l)}>{l}</button>{/each}
    </div>
    <select aria-label="Split long slides" disabled={!song.lyrics.trim()} onchange={(e) => { split(+e.currentTarget.value); e.currentTarget.value = '' }}>
      <option value="">Split slides</option>
      {#each [2, 3, 4, 6] as n}<option value={n}>Every {n} lines</option>{/each}
    </select>
  </div>
  {#if error}<p class="error" role="alert">{error}</p>{/if}

  <div class="sheet">
    <textarea bind:this={box} bind:value={song.lyrics} oninput={() => { cursor = box.selectionStart; change() }}
      onkeyup={() => (cursor = box.selectionStart)} onclick={() => (cursor = box.selectionStart)} aria-label={kind === 'song' ? 'Lyrics' : 'Text'}
      placeholder={kind === 'song' ? 'Type or paste the words.\n\nLeave an empty line to start a new slide.' : 'Type the text to show.\n\nLeave an empty line to start a new slide.'}></textarea>
    <ol class="tiles" aria-label="Slides">
      {#each item.slides as s, i}
        <li><button class="mini" class:here={i === at} aria-current={i === at} {@attach follow(i === at)} onclick={() => goTo(i)}>
          <Screen slide={s} {theme} />
          <span class="strip"><span class="grow">{s.label ?? i + 1}</span>
            {#if fit(s.text, theme?.size) < 3}<span title="So much text on one slide is hard to read from the back">Small letters</span>{/if}</span>
        </button></li>
      {:else}
        <li class="empty">The slides appear here as you type.</li>
      {/each}
    </ol>
  </div>

  <footer class="row">
    <button onclick={remove}>Delete</button>
    <button disabled={!item.slides.length} onclick={preview}>Show in Preview</button>
  </footer>
</section>
