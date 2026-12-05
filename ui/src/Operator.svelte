<script lang="ts">
  import { invoke } from '@tauri-apps/api/core'
  import { ask, open } from '@tauri-apps/plugin-dialog'
  import Icon, { type IconName } from './Icon.svelte'
  import MediaTab from './MediaTab.svelte'
  import Screen from './Screen.svelte'
  import ScriptureTab from './ScriptureTab.svelte'
  import SongsTab from './SongsTab.svelte'
  import Splitter from './Splitter.svelte'
  import TextTab from './TextTab.svelte'
  import { load, save } from './store'
  import { verseSlide, type Item, type Output, type Verse } from './types'

  // Flow: Library → Preview → Live. The schedule holds the service order and feeds Preview too.
  let schedule: Item[] = $state.raw(load('schedule', []))
  let preview: Item | null = $state.raw(null)
  let previewAt = $state(0)
  let live: Item | null = $state.raw(null)
  let liveAt = $state(0)
  let tab: Item['kind'] = $state('scripture')
  let dragFrom = -1

  // Projector controls, on top of whatever slide is live.
  let black = $state(false)
  let logoOn = $state(false)
  let logo: string | null = $state(load('logo', null))
  let alert: string | null = $state(null)
  let alertText = $state('')
  let outputsOn = $state(false)

  // Section sizes in % (see Splitter.svelte); the defaults are also what a double-click resets to.
  const DEFAULT = { left: 20, top: 58, split: 50 }
  let layout = $state(load('layout', DEFAULT))

  $effect(() => save('schedule', schedule))
  $effect(() => save('layout', layout))
  $effect(() => save('logo', logo))

  // Whatever changes (slide, black, logo, alert), the outputs get the whole picture at once.
  $effect(() => {
    const output: Output = {
      slide: live?.slides[liveAt] ?? null, next: live?.slides[liveAt + 1] ?? null,
      black, logo: logoOn ? logo : null, alert,
    }
    invoke('set_output', { output })
  })

  invoke<boolean>('outputs', { show: null }).then((on) => (outputsOn = on))

  const kindIcon: Record<Item['kind'], IconName> = { scripture: 'scripture', song: 'song', text: 'text', media: 'media' }
  const tabs: [Item['kind'], string][] = [['scripture', 'Scripture'], ['song', 'Songs'], ['text', 'Text and announcements'], ['media', 'Media']]

  function show(item: Item, at: number) {
    preview = item
    previewAt = at
  }

  function goLive(item = preview, at = previewAt) {
    if (!item?.slides.length) return // never blank the projector just because nothing is in Preview
    live = item
    liveAt = at
  }

  // Esc: takes the slide off and lifts black and logo. The alert stays until it is hidden on purpose.
  function clear() {
    live = null
    black = false
    logoOn = false
  }

  async function toggleLogo() {
    if (!logo) {
      const chosen = await open({ title: 'Choose the church logo', filters: [{ name: 'Pictures', extensions: ['png', 'jpg', 'jpeg', 'webp', 'bmp', 'gif'] }] })
      if (!chosen) return
      logo = chosen
    }
    logoOn = !logoOn
  }

  function showAlert(e: SubmitEvent) {
    e.preventDefault()
    alert = alertText.trim() || null
    ;(e.currentTarget as HTMLElement).hidePopover()
  }

  async function toggleOutputs() {
    outputsOn = await invoke<boolean>('outputs', { show: !outputsOn })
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
    }
  }

  function addToSchedule() {
    if (preview && !schedule.includes(preview)) schedule = [...schedule, preview]
  }

  async function clearSchedule() {
    if (await ask('Remove every item from the schedule? The songs and media stay in the library.', { title: 'Clear schedule', kind: 'warning' }))
      schedule = []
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

  const label = (s: Item['slides'][number], i: number) => s.label || s.caption || `Slide ${i + 1}`

  // Ctrl+Enter = Go live, Esc = clear, ↑↓ / Page Up, Page Down = previous/next live slide.
  // Inside a text box, arrows and Ctrl+Enter keep their normal job; Esc still clears.
  function onkeydown(e: KeyboardEvent) {
    const typing = (e.target as HTMLElement).tagName === 'TEXTAREA'
    if (e.key === 'Enter' && e.ctrlKey && !typing) goLive()
    else if (e.key === 'Escape' && !(e.target as HTMLElement).closest?.('[popover]')) clear() // Esc in the alert box only closes it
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
          <span class="label"><span class="n">{i + 1}</span>{label(s, i)}</span>
          {#if s.media}<Screen slide={s} />{:else}<span class="body">{s.text}</span>{/if}
        </button></li>
      {/each}
    </ol>
  {:else}
    <p class="blank">{hint}</p>
  {/if}
{/snippet}

<main class="operator" style:--left="{layout.left}%" style:--top="{layout.top}%" style:--split="{layout.split}%">
  <header class="toolbar">
    <span class="brand">Church Presenter</span>
    <span class="status" class:on={live || black || logoOn} role="status">
      {#if black}<span class="dot"></span>Projector is black
      {:else if logoOn}<span class="dot"></span>Logo is showing
      {:else if live}<span class="dot"></span>Live: {live.title}
      {:else}Screen clear{/if}
      {#if alert}<span class="chip">Alert showing</span>{/if}
    </span>
    <div class="outputs" role="group" aria-label="Projector controls">
      <button popovertarget="alert-pop" aria-pressed={!!alert}><Icon name="alert" />Alert</button>
      <button onclick={toggleLogo} aria-pressed={logoOn} title={logo ? 'Show the logo instead of the slide' : 'Choose a logo picture'}><Icon name="logo" />Logo</button>
      <button onclick={() => (black = !black)} aria-pressed={black} title="Turn the projector black without losing your place"><Icon name="black" />Black</button>
      <button disabled={!live && !black && !logoOn} onclick={clear} title="Take everything off the screen"><Icon name="clear" />Clear<kbd>Esc</kbd></button>
      <button class="power" onclick={toggleOutputs} aria-pressed={outputsOn} title="Show or hide the projector and stage windows">
        <Icon name="monitor" />Outputs {outputsOn ? 'on' : 'off'}
      </button>
    </div>
    <form id="alert-pop" class="popover" popover onsubmit={showAlert}>
      <label for="alert-text">Alert message</label>
      <input id="alert-text" bind:value={alertText} placeholder="e.g. Parent of child 42, please come to the nursery" />
      <div class="buttons">
        <button type="button" disabled={!alert} onclick={(e) => { alert = null; (e.currentTarget.closest('[popover]') as HTMLElement).hidePopover() }}>Hide alert</button>
        <button type="submit" class="primary" disabled={!alertText.trim()}>Show alert</button>
      </div>
    </form>
  </header>

  <div class="body">
    <section class="schedule panel" aria-labelledby="sched-h">
      <header class="head">
        <h2 id="sched-h">Schedule</h2><span class="muted num">{schedule.length || ''}</span>
        <button class="icon-btn end" disabled={!schedule.length} onclick={clearSchedule} aria-label="Clear schedule" title="Clear schedule">
          <Icon name="trash" size={16} />
        </button>
      </header>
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
          <li class="blank">Nothing scheduled yet. Preview something from the library, then press Schedule.</li>
        {/each}
      </ol>
    </section>

    <Splitter bind:value={layout.left} min={12} max={40} reset={DEFAULT.left} label="Resize the schedule" />

    <div class="main">
      <div class="monitors">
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
                <button disabled={!preview || schedule.includes(preview)} onclick={addToSchedule} aria-label="Add to schedule"><Icon name="plus" /><span class="txt">Schedule</span></button>
                <button class="go" disabled={!preview} onclick={() => goLive()}><Icon name="play" />Go live<kbd>Ctrl+Enter</kbd></button>
              </div>
            </div>
          </footer>
        </section>

        <Splitter bind:value={layout.split} min={25} max={75} reset={DEFAULT.split} label="Resize Preview and Live" />

        <section class="panel monitor onair" class:tally={live || black || logoOn} aria-labelledby="live-h">
          <header class="head">
            <h2 id="live-h" class="tag">Live</h2>
            <span class="item-title">{live?.title ?? ''}</span>
          </header>
          {@render cards(live, liveAt, (i) => (liveAt = i), (i) => (liveAt = i), 'Nothing on the screen. Go live from Preview when you are ready.')}
          <footer class="deck">
            <Screen slide={live?.slides[liveAt] ?? null} {black} logo={logoOn ? logo : null} {alert} video="muted" />
            <div class="controls">
              <span class="muted num">{live ? `Slide ${liveAt + 1} of ${live.slides.length}` : ''}</span>
              <div class="buttons">
                <button disabled={!live} onclick={() => step(-1)} aria-label="Previous slide"><Icon name="prev" /><span class="txt">Previous</span><kbd>↑</kbd></button>
                <button disabled={!live} onclick={() => step(1)} aria-label="Next slide"><span class="txt">Next</span><Icon name="next" /><kbd>↓</kbd></button>
              </div>
            </div>
          </footer>
        </section>
      </div>

      <Splitter bind:value={layout.top} min={30} max={80} reset={DEFAULT.top} rows label="Resize the library" />

      <section class="library panel" aria-label="Library">
        <div class="tabs" role="tablist">
          {#each tabs as [kind, name]}
            <button role="tab" aria-selected={tab === kind} onclick={() => (tab = kind)}><Icon name={kindIcon[kind]} />{name}</button>
          {/each}
        </div>
        <!-- Hidden instead of removed so each tab keeps its search and typed text. -->
        <div class="pane" hidden={tab !== 'scripture'}><ScriptureTab onshow={show} onlive={goLive} /></div>
        <div class="pane" hidden={tab !== 'song'}><SongsTab onshow={show} onlive={goLive} /></div>
        <div class="pane" hidden={tab !== 'text'}><TextTab onshow={show} /></div>
        <div class="pane" hidden={tab !== 'media'}><MediaTab onshow={show} onlive={goLive} onlogo={(p) => { logo = p; logoOn = false }} /></div>
      </section>
    </div>
  </div>
</main>
