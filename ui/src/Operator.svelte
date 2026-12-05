<script lang="ts">
  import { invoke } from '@tauri-apps/api/core'
  import Screen from './Screen.svelte'
  import ScriptureTab from './ScriptureTab.svelte'
  import TextTab from './TextTab.svelte'
  import { verseSlide, type Item, type Live, type Verse } from './types'

  // Flow: Library → Preview → Live. The schedule holds the service order and feeds Preview too.
  let schedule: Item[] = $state.raw([])
  let preview: Item | null = $state.raw(null)
  let previewAt = $state(0)
  let live: Item | null = $state.raw(null)
  let liveAt = $state(0)
  let tab: 'scripture' | 'text' = $state('scripture')
  let dragFrom = -1

  const icons = { scripture: '✝', text: '✎' }

  function show(item: Item, at: number) {
    preview = item
    previewAt = at
  }

  // Sends the live slide (and the one after it, for Stage) to the output windows.
  function send() {
    const out: Live | null = live && { slide: live.slides[liveAt], next: live.slides[liveAt + 1] ?? null }
    invoke('go_live', { live: out })
  }

  function goLive(item = preview, at = previewAt) {
    if (!item?.slides.length) return // never blank the projector just because nothing is in Preview
    live = item
    liveAt = at
    send()
  }

  function clear() {
    live = null
    send()
  }

  // Next/previous slide. A Bible passage carries on past its ends into the neighbouring verses.
  async function step(by: 1 | -1) {
    if (!live) return
    const at = liveAt + by
    if (at >= 0 && at < live.slides.length) {
      liveAt = at
    } else if (live.verses) {
      const edge = by > 0 ? live.verses[live.verses.length - 1] : live.verses[0]
      const v = await invoke<Verse | null>('adjacent', { verse: edge, forward: by > 0 })
      if (!v) return
      const verses = by > 0 ? [...live.verses, v] : [v, ...live.verses]
      live = { ...live, verses, slides: verses.map(verseSlide) }
      liveAt = by > 0 ? at : 0
    } else return
    send()
  }

  function addToSchedule() {
    if (preview && !schedule.includes(preview)) schedule = [...schedule, preview]
  }

  function move(from: number, to: number) {
    const s = [...schedule]
    s.splice(to, 0, s.splice(from, 1)[0])
    schedule = s
  }

  // Keeps the active slide scrolled into view as Live steps through a long passage.
  const follow = (active: boolean) => (node: HTMLElement) => {
    if (active) node.scrollIntoView({ block: 'nearest' })
  }

  // Ctrl+Enter = Go Live · Esc = clear · ↑↓ / PageUp PageDown = previous/next live slide.
  // Inside a text box, arrows and Ctrl+Enter keep their normal job; Esc still clears.
  function onkeydown(e: KeyboardEvent) {
    const typing = (e.target as HTMLElement).tagName === 'TEXTAREA'
    if (e.key === 'Enter' && e.ctrlKey && !typing) goLive()
    else if (e.key === 'Escape') clear()
    else if (!typing && live && (e.key === 'ArrowDown' || e.key === 'PageDown')) step(1)
    else if (!typing && live && (e.key === 'ArrowUp' || e.key === 'PageUp')) step(-1)
    else return
    e.preventDefault()
  }
</script>

<svelte:window {onkeydown} />

{#snippet slides(item: Item | null, at: number, pick: (i: number) => void, golive: (i: number) => void)}
  <ol class="slides">
    {#each item?.slides ?? [] as s, i}
      <li><button class:active={i === at} {@attach follow(i === at)} onclick={() => pick(i)} ondblclick={() => golive(i)}>
        <span class="num">{i + 1}</span><span class="snip">{s.text}</span>{#if s.caption}<span class="cap">{s.caption}</span>{/if}
      </button></li>
    {/each}
  </ol>
{/snippet}

<main class="operator">
  <header class="toolbar">
    <span class="brand">✝ Church Presenter</span>
    <span class="status" class:on={live}>{live ? `● LIVE · ${live.title}` : '○ Projector blank'}</span>
    <button class="clear" disabled={!live} onclick={clear} title="Blank the projector (Esc)">■ Clear screen</button>
  </header>

  <section class="schedule panel" aria-label="Schedule">
    <h2>Schedule</h2>
    <ol class="list">
      {#each schedule as item, i (item)}
        <li class="sched" draggable="true" ondragstart={() => (dragFrom = i)} ondragover={(e) => e.preventDefault()}
            ondrop={() => move(dragFrom, i)}>
          <button class:active={item === preview} class:onair={item === live}
                  onclick={() => show(item, 0)} ondblclick={() => goLive(item, 0)}>
            <span class="kind">{icons[item.kind]}</span><span class="title">{item.title}</span>
          </button>
          <button class="x" onclick={() => (schedule = schedule.filter((s) => s !== item))} aria-label="Remove {item.title}">×</button>
        </li>
      {:else}
        <li class="empty">Pick something in the library, then press <b>+ Schedule</b> to build the service order. Drag to reorder.</li>
      {/each}
    </ol>
  </section>

  <section class="panel monitor" aria-label="Preview">
    <h2>Preview <span class="item-title">{preview?.title ?? ''}</span></h2>
    {@render slides(preview, previewAt, (i) => (previewAt = i), (i) => goLive(preview, i))}
    <Screen slide={preview?.slides[previewAt] ?? null} hint="Pick something to preview" />
    <div class="actions">
      <button disabled={!preview || schedule.includes(preview)} onclick={addToSchedule}>+ Schedule</button>
      <button class="go" disabled={!preview} onclick={() => goLive()} title="Go Live (Ctrl+Enter)">Go Live ▶</button>
    </div>
  </section>

  <section class="panel monitor" class:on={live} aria-label="Live">
    <h2 class="livehead">Live <span class="item-title">{live?.title ?? ''}</span></h2>
    {@render slides(live, liveAt, (i) => { liveAt = i; send() }, (i) => { liveAt = i; send() })}
    <Screen slide={live?.slides[liveAt] ?? null} hint="Nothing on the projector" />
    <div class="actions">
      <button disabled={!live} onclick={() => step(-1)} title="Previous slide (↑)">◀ Prev</button>
      <button disabled={!live} onclick={() => step(1)} title="Next slide (↓)">Next ▶</button>
    </div>
  </section>

  <section class="library panel" aria-label="Library">
    <div class="tabs" role="tablist">
      <button role="tab" aria-selected={tab === 'scripture'} onclick={() => (tab = 'scripture')}>✝ Scripture</button>
      <button role="tab" aria-selected={false} disabled title="Coming in phase 4">♪ Songs</button>
      <button role="tab" aria-selected={tab === 'text'} onclick={() => (tab = 'text')}>✎ Text & Announcements</button>
      <button role="tab" aria-selected={false} disabled title="Coming in phase 4">▣ Media</button>
    </div>
    <!-- Hidden instead of removed so each tab keeps its search and typed text. -->
    <div class="pane" hidden={tab !== 'scripture'}><ScriptureTab onshow={show} onlive={goLive} /></div>
    <div class="pane" hidden={tab !== 'text'}><TextTab onshow={show} /></div>
  </section>

  <footer class="keys">
    <span><kbd>Enter</kbd> search</span><span><kbd>Ctrl</kbd>+<kbd>Enter</kbd> go live</span>
    <span><kbd>↑</kbd><kbd>↓</kbd> previous / next slide</span><span><kbd>Esc</kbd> clear screen</span>
    <span>Double-click anything to send it live</span>
  </footer>
</main>
