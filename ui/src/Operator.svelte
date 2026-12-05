<script lang="ts">
  import { invoke } from '@tauri-apps/api/core'
  import Icon, { type IconName } from './Icon.svelte'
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

  const kindIcon: Record<Item['kind'], IconName> = { scripture: 'scripture', text: 'text' }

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
    if (from < 0 || to < 0 || to >= schedule.length || from === to) return
    const s = [...schedule]
    s.splice(to, 0, s.splice(from, 1)[0])
    schedule = s
  }

  // Keyboard alternative to dragging: Alt+↑/↓ moves the focused schedule row.
  function rowKey(e: KeyboardEvent, i: number) {
    if (!e.altKey || (e.key !== 'ArrowUp' && e.key !== 'ArrowDown')) return
    e.preventDefault()
    e.stopPropagation() // keeps the window handler from also stepping the live slide
    const to = i + (e.key === 'ArrowUp' ? -1 : 1)
    move(i, to)
    // The row is re-created at its new place, so put focus back on it.
    requestAnimationFrame(() => document.querySelectorAll<HTMLElement>('.sched .pick')[to]?.focus())
  }

  // Keeps the active slide scrolled into view as Live steps through a long passage.
  const follow = (active: boolean) => (node: HTMLElement) => {
    if (active) node.scrollIntoView({ block: 'nearest' })
  }

  const label = (caption: string, i: number) => caption || `Slide ${i + 1}`

  // Ctrl+Enter = Go live, Esc = clear, ↑↓ / Page Up, Page Down = previous/next live slide.
  // Inside a text box, arrows and Ctrl+Enter keep their normal job; Esc still clears.
  function onkeydown(e: KeyboardEvent) {
    const typing = (e.target as HTMLElement).tagName === 'TEXTAREA'
    if (e.key === 'Enter' && e.ctrlKey && !typing) goLive()
    else if (e.key === 'Escape') clear()
    else if (e.altKey) return
    else if (!typing && live && (e.key === 'ArrowDown' || e.key === 'PageDown')) step(1)
    else if (!typing && live && (e.key === 'ArrowUp' || e.key === 'PageUp')) step(-1)
    else return
    e.preventDefault()
  }
</script>

<svelte:window {onkeydown} />

<!-- Every slide of the item as a readable card, so the operator can read ahead. -->
{#snippet cards(item: Item | null, at: number, pick: (i: number) => void, golive: (i: number) => void, hint: string)}
  {#if item}
    <ol class="cards">
      {#each item.slides as s, i}
        <li><button class="card" class:active={i === at} aria-current={i === at} {@attach follow(i === at)}
                    onclick={() => pick(i)} ondblclick={() => golive(i)}>
          <span class="label"><span class="n">{i + 1}</span>{label(s.caption, i)}</span>
          <span class="body">{s.text}</span>
        </button></li>
      {/each}
    </ol>
  {:else}
    <p class="blank">{hint}</p>
  {/if}
{/snippet}

<main class="operator">
  <header class="toolbar">
    <span class="brand">Church Presenter</span>
    <span class="status" class:on={live} role="status">
      {#if live}<span class="dot"></span>Live: {live.title}{:else}Screen clear{/if}
    </span>
    <button class="clear" disabled={!live} onclick={clear}>
      <Icon name="clear" />Clear screen<kbd>Esc</kbd>
    </button>
  </header>

  <section class="schedule panel" aria-labelledby="sched-h">
    <header class="head"><h2 id="sched-h">Schedule</h2><span class="muted num">{schedule.length || ''}</span></header>
    <ol class="list">
      {#each schedule as item, i (item)}
        <li class="sched" class:active={item === preview} class:onair={item === live} draggable="true"
            ondragstart={() => (dragFrom = i)} ondragover={(e) => e.preventDefault()} ondrop={() => move(dragFrom, i)}>
          <button class="pick" onclick={() => show(item, 0)} ondblclick={() => goLive(item, 0)} onkeydown={(e) => rowKey(e, i)}
                  title="Click to preview, double-click to go live, Alt+↑/↓ to move">
            <span class="num n">{i + 1}</span>
            <Icon name={kindIcon[item.kind]} />
            <span class="title">{item.title}</span>
            <span class="muted num">{item.slides.length}</span>
          </button>
          <button class="icon-btn" onclick={() => (schedule = schedule.filter((s) => s !== item))} aria-label="Remove {item.title}">
            <Icon name="x" size={16} />
          </button>
        </li>
      {:else}
        <li class="blank">Nothing scheduled yet. Preview something from the library, then press Add to schedule.</li>
      {/each}
    </ol>
  </section>

  <section class="panel monitor preview" class:tally={preview} aria-labelledby="prev-h">
    <header class="head">
      <h2 id="prev-h" class="tag">Preview</h2>
      <span class="item-title">{preview?.title ?? ''}</span>
    </header>
    {@render cards(preview, previewAt, (i) => (previewAt = i), (i) => goLive(preview, i), 'Pick something in the library or schedule to preview it here.')}
    <footer class="deck">
      <Screen slide={preview?.slides[previewAt] ?? null} />
      <div class="controls">
        <span class="muted num">{preview ? `Slide ${previewAt + 1} of ${preview.slides.length}` : ''}</span>
        <div class="buttons">
          <button disabled={!preview || schedule.includes(preview)} onclick={addToSchedule} aria-label="Add to schedule"><Icon name="plus" />Schedule</button>
          <button class="go" disabled={!preview} onclick={() => goLive()}><Icon name="play" />Go live<kbd>Ctrl+Enter</kbd></button>
        </div>
      </div>
    </footer>
  </section>

  <section class="panel monitor onair" class:tally={live} aria-labelledby="live-h">
    <header class="head">
      <h2 id="live-h" class="tag">Live</h2>
      <span class="item-title">{live?.title ?? ''}</span>
    </header>
    {@render cards(live, liveAt, (i) => { liveAt = i; send() }, (i) => { liveAt = i; send() }, 'Nothing on the screen. Go live from Preview when you are ready.')}
    <footer class="deck">
      <Screen slide={live?.slides[liveAt] ?? null} />
      <div class="controls">
        <span class="muted num">{live ? `Slide ${liveAt + 1} of ${live.slides.length}` : ''}</span>
        <div class="buttons">
          <button disabled={!live} onclick={() => step(-1)}><Icon name="prev" />Previous<kbd>↑</kbd></button>
          <button disabled={!live} onclick={() => step(1)}>Next<Icon name="next" /><kbd>↓</kbd></button>
        </div>
      </div>
    </footer>
  </section>

  <section class="library panel" aria-label="Library">
    <div class="tabs" role="tablist">
      <button role="tab" aria-selected={tab === 'scripture'} onclick={() => (tab = 'scripture')}><Icon name="scripture" />Scripture</button>
      <button role="tab" aria-selected={false} disabled title="Coming in phase 4"><Icon name="song" />Songs</button>
      <button role="tab" aria-selected={tab === 'text'} onclick={() => (tab = 'text')}><Icon name="text" />Text and announcements</button>
      <button role="tab" aria-selected={false} disabled title="Coming in phase 4"><Icon name="media" />Media</button>
    </div>
    <!-- Hidden instead of removed so each tab keeps its search and typed text. -->
    <div class="pane" hidden={tab !== 'scripture'}><ScriptureTab onshow={show} onlive={goLive} /></div>
    <div class="pane" hidden={tab !== 'text'}><TextTab onshow={show} /></div>
  </section>
</main>
