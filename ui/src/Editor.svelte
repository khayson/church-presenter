<script lang="ts">
  import { invoke } from '@tauri-apps/api/core'
  import { onDestroy, tick, untrack } from 'svelte'
  import { designFrom, pack } from './design'
  import Icon from './Icon.svelte'
  import { Keeper } from './keeper.svelte'
  import { copyTitle, readFile, slidesFrom, withVerses, type Found } from './notes'
  import Screen from './Screen.svelte'
  import { load } from './store'
  import { blocks, fit, ref, nameSlide, setLook, splitSlides, themeFor, writtenItem, type Item, type Slide, type Song, type Theme, type Verse, type Written } from './types'

  // Where songs and texts are written. It takes the schedule's place, so everything that runs the service stays in reach,
  // and it saves by itself, so the operator can leave it at any moment.
  // onsaved gets the item as it is now, the title it had, and the song this editor was opened with; themeOf says which theme it will use; scheduled, whether it is in the schedule.
  let { kind: openedKind, song: openedSong, themes, themeOf, scheduled, onshow, onsaved, oncopy, ondesign, ondress, onschedule, ondeleted, onclose }: {
    kind: Written; song: Song; themes: Theme[]; themeOf: (item: Item) => Theme | null; scheduled: boolean
    oncopy: (song: Song) => void; ondesign: (song: Song) => void; ondress: (words: () => [Slide, Theme | null][], at: number | null, use: (theme: number | null, slide: number | null) => unknown) => void; onschedule: (item: Item) => void
    onshow: (item: Item, at: number) => void; onsaved: (item: Item, was: string, opened: Song) => void; ondeleted: () => void; onclose: () => void
  } = $props()

  // The parent makes a new editor for every song it opens. These are kept from the start, because the last save
  // happens while the parent is already on the next one, and would otherwise go to the wrong library.
  const kind = untrack(() => openedKind)
  const opened = untrack(() => openedSong)
  const before: Song = { ...opened, lyrics: opened.lyrics.replace(/\r\n/g, '\n') }
  let song: Song = $state({ ...before })
  let error = $state('')
  let told = $state('') // what was just done with a paste or a file
  let cursor = $state(0)
  let box: HTMLTextAreaElement
  let heading: HTMLInputElement
  let picker: HTMLInputElement

  const item = $derived(writtenItem(kind, song))
  const theme = $derived(themeOf(item))
  // The slide the cursor is in, or the last one before it.
  const at = $derived(Math.max(0, blocks(song.lyrics).findLastIndex((b) => b.start <= cursor)))

  // One without a title is kept under its first line.
  const firstLine = $derived(item.slides[0]?.text.split('\n')[0].slice(0, 60) ?? '')
  const title = $derived(song.title.trim() || firstLine)

  const now = () => (title ? { ...$state.snapshot(song), title } : null)
  const keeper = new Keeper(kind, opened, now, (kept, was) => onsaved(writtenItem(kind, kept), was, opened))
  onDestroy(() => keeper.close())

  // Also called from Preview, when the one shown there is open here.
  // What the chooser of slide designs shows.
  const looks = (): [Slide, Theme | null][] => item.slides.length ? item.slides.map((s) => [s, themeFor(s, themes, theme)]) : [[{ text: title || 'Your words', caption: '' }, theme]]

  // slide: only for that one, or null for all of them, also those that had a design of their own.
  export function useTheme(id: number | null, slide: number | null) {
    if (slide === null) song.theme = id
    const words = setLook(song.lyrics, slide, slide === null ? null : (themes.find((t) => t.id === id)?.name ?? null))
    if (words !== song.lyrics) {
      if (box.offsetParent) put(0, song.lyrics.length, words) // can be undone with Ctrl+Z; not while the editor is out of sight
      else song.lyrics = words
    }
    change()
    return keeper.keep() // so Preview shows it at once
  }

  function change() {
    told = ''
    keeper.change()
  }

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

  // The verses of the first spelling that is a real reference, in the Bible chosen under Scripture.
  async function look(tries: string[]): Promise<Found> {
    for (const query of tries) {
      const found = await invoke<{ passage: boolean; verses: Verse[]; guessed: boolean }>('search', { bible: load('bible', 'kjv'), query })
      if (found.passage && !found.guessed) // a spelling mistake must not become a verse
        return found.verses.map((v) => ({ title: ref(v), text: v.text }))
    }
    return []
  }

  // Puts in what was pasted or opened, then makes it into slides. That is a second step, so one Ctrl+Z gives back the plain words.
  async function bring(notes: string, from: number, to: number) {
    const plain = notes.replace(/\r\n?/g, '\n')
    put(from, to, plain)
    if (kind === 'song') return
    try {
      const { words, added } = await withVerses(slidesFrom(plain), look)
      if (song.lyrics.slice(from, from + plain.length) !== plain) return // typed in meanwhile
      const before = song.lyrics.slice(0, from), after = song.lyrics.slice(from + plain.length)
      const gap = (there: string, next: RegExp) => (there.trim() && !next.test(there) ? '\n\n' : '')
      put(from, from + plain.length, gap(before, /\n\s*\n$/) + words + gap(after, /^\s*\n\s*\n/))
      told = `${blocks(words).length} slides${added ? `, ${added} verse${added === 1 ? '' : 's'} put in` : ''}. Ctrl+Z gives the plain words back.`
    } catch (e) {
      error = String(e)
    }
  }

  // A word or a line is pasted as usual; only a message or notes are made into slides.
  function onpaste(e: ClipboardEvent) {
    const notes = e.clipboardData?.getData('text/plain') ?? ''
    if (kind === 'song' || (!notes.trim().includes('\n') && notes.length <= 220)) return
    e.preventDefault()
    bring(notes, box.selectionStart, box.selectionEnd)
  }

  async function openFile(e: Event & { currentTarget: HTMLInputElement }) {
    const input = e.currentTarget
    const file = input.files?.[0]
    if (!file) return
    try {
      const notes = await readFile(file.name, new Uint8Array(await file.arrayBuffer()))
      error = ''
      if (!notes.trim()) throw new Error('There are no words in this file. They may be in a picture.')
      await bring((song.lyrics.trim() ? '\n\n' : '') + notes, song.lyrics.trimEnd().length, song.lyrics.length)
    } catch (e) {
      error = e instanceof Error ? e.message : String(e)
    }
    input.value = '' // so the same file can be opened again
  }

  async function addVerses() {
    try {
      const was = song.lyrics
      const { words, added } = await withVerses(was, look)
      if (added && song.lyrics === was) put(0, was.length, words)
      told = added ? `${added} verse${added === 1 ? '' : 's'} put in.` : 'No new verses found. Write them like John 3:16.'
    } catch (e) {
      error = String(e)
    }
  }

  const numbered = () => ({ ...item, title, song: keeper.id })
  const scheduleIt = async () => { await keeper.keep(); onschedule(numbered()) }
  const copy = async () => { await keeper.keep(); oncopy({ ...$state.snapshot(song), id: 0, title: copyTitle(title) }) }
  // The same words as slides that can be decorated. This text stays as it is.
  const design = () => ondesign({ id: 0, title, lyrics: pack(item.slides.map((s) => designFrom(s, themeFor(s, themes, theme), fit))), theme: null })

  async function preview() {
    await keeper.keep() // a new song first gets its number, so Preview follows what is typed next
    onshow(numbered(), at)
  }

  async function undo() {
    song = { ...before }
    await tick() // title is worked out from the words that are put back
    change()
  }

  async function remove() { if (await keeper.remove(title)) ondeleted() }

  const changed = $derived(song.title !== before.title || song.lyrics !== before.lyrics || song.theme !== before.theme)
  const follow = (here: boolean) => (node: HTMLElement) => { if (here) node.scrollIntoView({ block: 'nearest' }) }
  $effect(() => untrack(() => {
    ;(before.title ? box : heading).focus()
    if (!before.id && before.lyrics) change() // a copy is kept at once
  }))
</script>

<section class="editor panel" aria-labelledby="edit-h">
  <header class="head"><h2 id="edit-h">{before.id ? 'Edit' : 'New'} {kind}</h2>
    <span class="muted grow" role="status">{keeper.status}</span>
    {#if changed && before.id}<button onclick={undo} title="Put back what it was when you opened it">Undo all</button>{/if}
    <button class="primary" onclick={onclose}>Done</button></header>

  <div class="edit-bar">
    <input class="grow" bind:this={heading} bind:value={song.title} oninput={change} placeholder={firstLine || (kind === 'song' ? 'Song title' : 'Title, e.g. Announcements')} aria-label="Title" />
    <select aria-label="Theme" bind:value={song.theme} onchange={change}>
      <option value={null}>Same theme as other {kind}s</option>
      {#each themes as t (t.id)}<option value={t.id}>{t.name}</option>{/each}
    </select>
    <button onclick={() => ondress(looks, null, useTheme)} title="Shows these words in one of the ready-made slides, or in one of yours">Slide design</button>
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
    {#if kind === 'text'}<button disabled={!song.lyrics.trim()} onclick={addVerses} title="Puts in the words of every verse you mention, such as John 3:16">Add verses</button>{/if}
    <button onclick={() => picker.click()} title="Word, PowerPoint or a text file">Open file</button>
    <input type="file" accept=".docx,.pptx,.txt" hidden bind:this={picker} onchange={openFile} />
  </div>
  {#if told}<p class="muted" role="status">{told}</p>{/if}
  {#if keeper.error || error}<p class="error" role="alert">{keeper.error || error}</p>{/if}

  <div class="sheet">
    <textarea bind:this={box} bind:value={song.lyrics} {onpaste} oninput={() => { cursor = box.selectionStart; change() }}
      onkeyup={() => (cursor = box.selectionStart)} onclick={() => (cursor = box.selectionStart)} aria-label={kind === 'song' ? 'Lyrics' : 'Text'}
      placeholder={kind === 'song' ? 'Type or paste the words.\n\nLeave an empty line to start a new slide.' : 'Paste the message or the sermon notes here, open a Word file, or type.\n\nEvery point becomes a slide, and John 3:16 becomes the verse.'}></textarea>
    <ol class="tiles" aria-label="Slides">
      {#each item.slides as s, i}
        <li class="design-tile"><button class="mini" class:here={i === at} aria-current={i === at} {@attach follow(i === at)} onclick={() => goTo(i)}>
          <Screen slide={s} theme={themeFor(s, themes, theme)} />
          <span class="strip"><span class="grow">{s.label ?? i + 1}</span>
            {#if fit(s.text, themeFor(s, themes, theme)?.size) < 3}<span title="So much text on one slide is hard to read from the back">Small letters</span>{/if}</span>
        </button>
        <button class="open" onclick={() => ondress(looks, i, useTheme)} aria-label="Design for slide {i + 1}" title="Give only this slide another design"><Icon name="themes" size={16} />Design</button></li>
      {:else}
        <li class="empty">The slides appear here as you type.</li>
      {/each}
    </ol>
  </div>

  <footer class="row">
    <div class="buttons">
      <button onclick={remove}>Delete</button>
      <button disabled={!item.slides.length} onclick={copy}>Make a copy</button>
      <button disabled={!item.slides.length} onclick={design} title="Opens these words in the slide editor, to add pictures, shapes and colours">Lay out by hand</button>
    </div>
    <div class="buttons">
      <button disabled={!item.slides.length || scheduled} onclick={scheduleIt}>{scheduled ? 'In the service' : 'Add to the service'}</button>
      <button disabled={!item.slides.length} onclick={preview}>Make it next</button>
    </div>
  </footer>
</section>
