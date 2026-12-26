<script lang="ts">
  import { invoke } from '@tauri-apps/api/core'
  import { ask, save as chooseSave } from '@tauri-apps/plugin-dialog'
  import { asText, clock, day, nameOf, paragraphs, safeName, type Line, type Sermon } from './sermon'

  // saved goes up with every phrase that is stored, so an open transcript grows during the sermon.
  let { active, saved, onslides }: { active: boolean; saved: number; onslides: (title: string, words: string) => void } = $props()

  let query = $state('')
  let sermons: Sermon[] = $state.raw([])
  let sermon: Sermon | null = $state(null)
  let lines: Line[] = $state.raw([])
  let error = $state('')
  let correcting = $state(false)
  let page: HTMLElement | undefined = $state()

  $effect(() => {
    saved
    if (active) refresh()
  })

  async function refresh() {
    try {
      sermons = await invoke<Sermon[]>('list_sermons', { query })
      if (sermon) await read(sermon.id)
    } catch (e) {
      error = String(e)
    }
  }

  async function read(id: number) {
    const found = await invoke<Line[]>('sermon_lines', { id })
    if (page?.contains(document.activeElement) && document.activeElement?.matches('textarea')) return // not while a paragraph is being typed in
    if (sermon?.id === id) lines = found // otherwise another one was opened in the meantime
  }

  async function open(s: Sermon) {
    sermon = { ...s }
    lines = []
    error = ''
    correcting = false
    await read(s.id).catch((e) => (error = String(e)))
  }

  async function rename() {
    if (!sermon) return
    try {
      await invoke('rename_sermon', { id: sermon.id, title: sermon.title })
      await refresh()
    } catch (e) {
      error = String(e)
    }
  }

  // One paragraph with corrected words; empty takes it out.
  async function correct(p: Line, text: string) {
    if (!sermon || text.trim() === p.text) return
    const to = Math.max(...lines.filter((l) => l.at >= p.at && l.at - p.at < 60).map((l) => l.at)) // see paragraphs()
    try {
      await invoke('correct_sermon', { id: sermon.id, from: p.at, to, text })
      lines = await invoke<Line[]>('sermon_lines', { id: sermon.id })
    } catch (e) {
      error = `Not saved: ${e}`
    }
  }

  // The words that are selected, or the whole transcript.
  function makeSlides() {
    const selection = getSelection()
    const some = page && selection && page.contains(selection.anchorNode) ? selection.toString().trim() : ''
    onslides(nameOf(sermon!), some || paragraphs(lines).map((p) => p.text).join('\n\n'))
  }

  async function saveText() {
    if (!sermon) return
    try {
      const path = await chooseSave({ title: 'Save transcript', defaultPath: `${safeName(nameOf(sermon))}.txt`, filters: [{ name: 'Text', extensions: ['txt'] }] })
      if (path) await invoke('write_text', { path, contents: asText(sermon, lines) })
    } catch (e) {
      error = String(e)
    }
  }

  async function remove() {
    if (!sermon || !(await ask(`Delete the transcript "${nameOf(sermon)}"? This cannot be undone.`, { title: 'Delete transcript', kind: 'warning' }))) return
    try {
      await invoke('delete_sermon', { id: sermon.id })
      sermon = null
      lines = []
      await refresh()
    } catch (e) {
      error = String(e)
    }
  }
</script>

<div class="songs">
  <div class="songlist">
    <div class="searchbar"><input bind:value={query} oninput={refresh} placeholder="Search titles, words and verses" aria-label="Search transcripts" /></div>
    <ul class="rows fill" aria-label="Transcripts">
      {#each sermons as s (s.id)}
        <li><button class:picked={s.id === sermon?.id} onclick={() => open(s)}>
          <span>{nameOf(s)}</span><span class="muted when">{s.title ? new Date(s.started * 1000).toLocaleDateString('en-GB', { day: 'numeric', month: 'short', year: 'numeric' }) : clock(s.started)}</span>
        </button></li>
      {:else}
        <li class="empty">{query ? 'No transcripts match.' : 'Everything heard while listening is kept here. Press Start under Transcript when the sermon begins.'}</li>
      {/each}
    </ul>
  </div>

  <div class="textform">
    {#if sermon}
      <input bind:value={sermon.title} onchange={rename} placeholder="Name this sermon" aria-label="Sermon title" />
      <!-- The keyboard needs a way to scroll it. -->
      <!-- svelte-ignore a11y_no_noninteractive_tabindex -->
      <div class="scroll reading" role="region" aria-label="Transcript" tabindex="0" bind:this={page}>
        <p class="muted">{day(sermon.started)}</p>
        {#each paragraphs(lines) as p}
          {#if correcting}<label class="correct"><span class="muted num">{clock(p.at)}</span><textarea value={p.text} onchange={(e) => correct(p, e.currentTarget.value)}></textarea></label>
          {:else}<p><span class="muted num">{clock(p.at)}</span> {p.text}{#if p.verses.length}<strong>{p.verses.join(', ')}</strong>{/if}</p>{/if}
        {/each}
      </div>
    {:else}
      <p class="empty">{sermons.length ? 'Choose a transcript to read it.' : ''}</p>
    {/if}
    {#if error}<p class="error" role="alert">{error}</p>{/if}
    {#if sermon}
      <div class="buttons end">
        <button onclick={remove}>Delete</button>
        <button onclick={saveText}>Save as text</button>
        <button aria-pressed={correcting} onclick={() => (correcting = !correcting)}>{correcting ? 'Done editing' : 'Edit words'}</button>
        <!-- Pressing it must not undo the selection. -->
        <button class="primary" disabled={!lines.length} onmousedown={(e) => e.preventDefault()} onclick={makeSlides} title="From the words you select, or from everything">Make slides</button>
      </div>
    {/if}
  </div>
</div>
