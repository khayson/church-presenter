<script lang="ts">
  import { convertFileSrc, invoke } from '@tauri-apps/api/core'
  import { open } from '@tauri-apps/plugin-dialog'
  import { flushSync, onDestroy, untrack } from 'svelte'
  import { arrow, designFrom, handles, designItem, designSlide, HEIGHT, LAYOUTS, lineUp, newPicture, newShape, newText, pack, readable, resize, snap, turnTo, unpack, type Box, type Design, type Part } from './design'
  import Drawing, { placeOf, styleOf } from './Drawing.svelte'
  import Icon from './Icon.svelte'
  import { Keeper } from './keeper.svelte'
  import { copyTitle, sunday } from './notes'
  import Screen from './Screen.svelte'
  import { load } from './store'
  import { FONTS, fontName } from './themes'
  import { fit, scriptureItem, type Item, type Song, type Verse } from './types'

  // Lays slides out by hand. It takes the place of the library and the live display; the output and the schedule stay in reach.
  let { song: openedSong, scheduled, onshow, onsaved, oncopy, onschedule, ondeleted, onclose }: {
    song: Song; scheduled: boolean; onshow: (item: Item, at: number) => void; onsaved: (item: Item, was: string, opened: Song) => void
    oncopy: (song: Song) => void; onschedule: (item: Item) => void; ondeleted: () => void; onclose: () => void
  } = $props()

  const opened = untrack(() => openedSong)
  let title = $state(opened.title)
  const kept = unpack(opened.lyrics)
  let slides: Design[] = $state(kept.length ? kept : [LAYOUTS[1][1]()])
  let at = $state(0)
  let picked = $state(-1) // the part with the frame around it
  let typing = $state(false) // its words are being typed
  let lines: { x?: number; y?: number }[] = $state.raw([]) // shown while a part is in line with something
  const slide = $derived(slides[at])
  const part = $derived(slide.parts[picked] as Part | undefined)
  let canvas: HTMLElement
  let width = $state(0) // of the slide, in pixels
  let cursor = $state('') // while something is dragged
  let layouts: HTMLElement
  let versePop: HTMLElement
  let reference = $state('')
  let verseError = $state('')
  let dragFrom = -1

  const named = () => title.trim() || `Slides, ${sunday()}`
  const now = (): Song => ({ id: keeper.id, title: named(), lyrics: pack($state.snapshot(slides)), theme: null })
  const keeper = new Keeper('design', opened, now, (kept, was) => onsaved(designItem(kept), was, opened))
  onDestroy(() => keeper.close())

  // Undo. Changes of the same thing shortly after each other, such as pulling a slider, are one step.
  let current = untrack(() => pack($state.snapshot(slides)))
  let past: string[] = $state.raw([])
  let future: string[] = $state.raw([])
  let last = { what: '', time: 0 }

  // Called after every change; what names the thing that may still be changing.
  function changed(what = '') {
    flushSync() // so the words can be measured
    grow()
    const next = pack($state.snapshot(slides))
    if (next === current) return
    if (!what || what !== last.what || Date.now() - last.time > 1000) past = [...past, current].slice(-100)
    last = { what, time: Date.now() }
    future = []
    current = next
    keeper.change()
  }

  function travel(back: boolean) {
    const to = (back ? past : future).at(-1)
    if (!to) return
    if (back) { past = past.slice(0, -1); future = [...future, current] }
    else { future = future.slice(0, -1); past = [...past, current] }
    current = to
    last.what = ''
    slides = unpack(to)
    at = Math.min(at, slides.length - 1)
    pick(-1)
    keeper.change()
  }

  // A text box becomes higher when its words need it, so nothing is typed out of sight.
  function grow() {
    if (part?.type !== 'text') return
    const words = canvas.querySelector<HTMLElement>(`[data-i="${picked}"] span`)
    const more = words ? (words.offsetHeight / canvas.clientWidth) * 100 - part.h : 0
    if (more <= 0.05) return
    part.h += more
    const up = part.place === 'bottom' ? more : part.place === 'center' ? more / 2 : 0
    part.y = Math.max(Math.min(part.y, 0), part.y - up) // but not off the top
  }

  function pick(i: number) {
    picked = i
    typing = false
    lines = []
  }

  function add(...parts: Part[]) {
    slide.parts.push(...$state.snapshot(parts) as Part[])
    pick(slide.parts.length - 1)
    changed()
    canvas.focus()
  }
  const ink = $derived(readable(slide.background))
  const addText = () => { add(newText({ x: 20, y: 22, w: 60, h: 8 }, 'Type here', { size: 5, weight: 700, color: ink, align: 'center', place: 'center' })); typing = true }

  const pictures = [{ name: 'Pictures', extensions: ['png', 'jpg', 'jpeg', 'webp', 'bmp', 'gif'] }]
  async function addPicture() {
    const path = await open({ title: 'Choose a picture', filters: pictures })
    if (!path) return
    const picture = new Image()
    picture.src = convertFileSrc(path)
    await picture.decode().catch(() => {}) // one that can't be read gets a square frame
    const shape = picture.naturalHeight / picture.naturalWidth || 1
    const w = Math.min(50, (HEIGHT - 10) / shape), h = w * shape
    add(newPicture({ x: 50 - w / 2, y: (HEIGHT - h) / 2, w, h }, path))
  }
  async function backdrop() {
    const path = await open({ title: 'Choose a background picture', filters: pictures })
    if (!path) return
    slide.picture = path
    changed()
  }

  async function addVerse(e: SubmitEvent) {
    e.preventDefault()
    try {
      const found = await invoke<{ passage: boolean; verses: Verse[] }>('search', { bible: load('bible', 'kjv'), second: load('secondBible', '') || null, query: reference })
      if (!found.passage || !found.verses.length) { verseError = 'No such verse. Write it like John 3:16.'; return }
      const { title: caption, slides: verses } = scriptureItem(found.verses)
      const join = (texts: (string | undefined)[]) => texts.filter(Boolean).join(' ')
      const passage = { text: join(verses.map((v) => v.text)), also: join(verses.map((v) => v.also)) || undefined, caption: verses.length > 1 ? caption : verses[0].caption }
      const parts = designFrom(passage, null, fit).parts
      for (const p of parts) if (p.type === 'text') p.color = ink
      add(...parts)
      reference = verseError = ''
      versePop.hidePopover()
    } catch (e) {
      verseError = String(e)
    }
  }

  // Slides
  function goTo(i: number) {
    at = i
    pick(-1)
  }
  function insert(design: Design) {
    slides.splice(at + 1, 0, design)
    goTo(at + 1)
    changed()
  }
  function removeSlide() {
    slides.splice(at, 1)
    goTo(Math.min(at, slides.length - 1))
    changed()
  }
  function moveSlide(from: number, to: number) {
    if (from < 0 || to < 0 || to >= slides.length || from === to) return
    slides.splice(to, 0, slides.splice(from, 1)[0])
    goTo(to)
    changed()
  }

  // Parts
  let copied: Part | null = null
  function paste(p: Part | null, by = 2) {
    if (p) add({ ...$state.snapshot(p), x: p.x + by, y: p.y + by } as Part)
  }
  function removePart() {
    if (!part) return
    slide.parts.splice(picked, 1)
    pick(-1)
    changed()
    canvas.focus() // or the next arrow key would go to the projector
  }
  function layer(by: 1 | -1) {
    const to = picked + by
    if (!part || to < 0 || to >= slide.parts.length) return
    slide.parts.splice(to, 0, slide.parts.splice(picked, 1)[0])
    picked = to
    changed()
  }

  // Mouse, pen and touch: drag a part to move it, a handle to resize it.
  type Drag = { x: number; y: number; from: Box & { turn: number }; handle?: string; under: number[]; moved: boolean }
  let drag: Drag | null = null
  const round = (b: Box): Box => ({ x: +b.x.toFixed(2), y: +b.y.toFixed(2), w: +b.w.toFixed(2), h: +b.h.toFixed(2) })

  function down(e: PointerEvent) {
    const target = e.target as HTMLElement
    if (e.button || target.closest('[contenteditable]')) return
    e.preventDefault()
    canvas.focus()
    const under = document.elementsFromPoint(e.clientX, e.clientY).flatMap((el) => (el as HTMLElement).dataset?.i ?? []).map(Number)
    const handle = target.dataset.handle
    if (!handle && !under.includes(picked)) pick(under[0] ?? -1)
    typing = false
    if (!part) return
    drag = { x: e.clientX, y: e.clientY, from: { x: part.x, y: part.y, w: part.w, h: part.h, turn: part.turn }, handle, under, moved: false }
    canvas.setPointerCapture(e.pointerId)
    cursor = handle ? arrow(handle, part.turn) : 'move'
  }
  function move(e: PointerEvent) {
    if (!drag || !part) return
    const scale = 100 / canvas.clientWidth
    const dx = (e.clientX - drag.x) * scale, dy = (e.clientY - drag.y) * scale
    if (!drag.moved && Math.hypot(e.clientX - drag.x, e.clientY - drag.y) < 4) return // a shaky click is not a move
    drag.moved = true
    if (drag.handle === 'turn') {
      const slideAt = canvas.getBoundingClientRect()
      part.turn = turnTo(part, (e.clientX - slideAt.left) * scale, (e.clientY - slideAt.top) * scale, e.shiftKey)
      return
    }
    if (drag.handle) {
      Object.assign(part, round(resize(drag.from, drag.handle, dx, dy, e.shiftKey !== (part.type === 'picture'))))
      return
    }
    const box = { ...drag.from, x: drag.from.x + dx, y: drag.from.y + dy }
    // Alt: no pulling into line.
    const to = e.altKey || part.turn ? { ...box, lines: [] } : snap(box, slide.parts.filter((_, i) => i !== picked))
    lines = to.lines
    part.x = +to.x.toFixed(2)
    part.y = +to.y.toFixed(2)
  }
  function up() {
    if (!drag) return
    const { moved, under, handle } = drag
    drag = null
    cursor = ''
    lines = []
    if (moved) changed()
    // A click on something that was already chosen takes the one under it, so nothing is out of reach.
    else if (!handle && wasPicked === picked && under.length > 1) pick(under[(under.indexOf(picked) + 1) % under.length])
    wasPicked = picked
  }
  let wasPicked = -1

  function ondblclick(e: MouseEvent) {
    const i = document.elementsFromPoint(e.clientX, e.clientY).flatMap((el) => (el as HTMLElement).dataset?.i ?? []).map(Number).find((i) => slide.parts[i].type === 'text')
    if (i === undefined) return
    pick(i)
    typing = true
  }

  function canvasKey(e: KeyboardEvent) {
    if (e.target !== canvas) return
    const by = e.shiftKey ? 2.5 : 0.5
    const key = e.ctrlKey ? 'ctrl+' + e.key.toLowerCase() : e.key
    const on = slide.parts.length
    if (key === 'Tab') {
      const next = e.shiftKey ? (picked < 0 ? on : picked) - 1 : picked + 1
      if (next < 0 || next >= on) return pick(-1) // on to the next control
      pick(next)
    } else if (key === 'ctrl+v') paste(copied)
    else if (key === 'Escape') pick(-1)
    else if (!part) return
    else if (key === 'Delete' || key === 'Backspace') removePart()
    else if (key === 'ctrl+d') paste(part)
    else if (key === 'ctrl+c') copied = $state.snapshot(part) as Part
    else if (key === 'ctrl+x') { copied = $state.snapshot(part) as Part; removePart() }
    else if (key === 'Enter' && part.type === 'text') typing = true
    else if (key.startsWith('Arrow')) {
      if (key === 'ArrowLeft') part.x -= by
      if (key === 'ArrowRight') part.x += by
      if (key === 'ArrowUp') part.y -= by
      if (key === 'ArrowDown') part.y += by
      changed('nudge')
    } else return
    e.preventDefault()
  }

  function boxKey(e: KeyboardEvent) {
    if (!e.ctrlKey || (e.target as HTMLElement).closest('input:not([type]), [contenteditable]')) return
    const key = e.key.toLowerCase()
    if (key === 'z') travel(!e.shiftKey)
    else if (key === 'y') travel(false)
    else return
    e.preventDefault()
  }

  const startTyping = (node: HTMLElement) => {
    node.focus()
    getSelection()?.selectAllChildren(node)
  }
  function letter(e: PointerEvent, l: string) {
    e.preventDefault() // the words keep the cursor
    if (typing) { document.execCommand('insertText', false, l); return }
    if (part?.type === 'text') { part.text += l; changed('letter') }
  }

  // The panel's fields change the part directly; this makes each of them an undo step and saves it.
  const field = (e: Event) => changed(picked + (e.target as HTMLElement).closest('label')!.textContent!.replace(/[-\d]+°/, '').trim())

  const item = () => designItem(now())
  const scheduleIt = async () => { await saveFirst(); onschedule(item()) }
  const preview = async () => { await saveFirst(); onshow(item(), at) }
  const copy = async () => { await saveFirst(); oncopy({ ...now(), id: 0, title: copyTitle(named()) }) }
  // Slides nobody has changed yet are not in the library, but Preview and the schedule need their number.
  function saveFirst() {
    if (!keeper.id) keeper.change()
    return keeper.keep()
  }
  async function remove() { if (await keeper.remove(named())) ondeleted() }

  if (!opened.id && kept.length) keeper.change() // a copy, or slides made from a text, are kept at once
  const nameOf = (p: Part) => (p.type === 'text' ? p.text.trim().split('\n')[0] || 'Empty text' : p.type === 'picture' ? 'Picture' : p.round ? 'Circle' : 'Rectangle')
</script>

<!-- svelte-ignore a11y_no_noninteractive_element_interactions (only Ctrl+Z and Ctrl+Y) -->
<section class="designs panel" aria-label="Slide editor" onkeydown={boxKey}>
  <header class="head">
    <input bind:value={title} oninput={() => keeper.change()} placeholder={named()} aria-label="Title" />
    <span class="muted grow" role="status">{keeper.status}</span>
    <button disabled={!past.length} onclick={() => travel(true)} title="Ctrl+Z">Undo</button>
    <button disabled={!future.length} onclick={() => travel(false)} title="Ctrl+Y">Redo</button>
    <button class="primary" onclick={onclose}>Done</button>
  </header>
  {#if keeper.error}<p class="error" role="alert">{keeper.error}</p>{/if}

  <div class="bench-top">
    <button popovertarget="layouts"><Icon name="plus" />New slide</button>
    <div class="buttons" role="group" aria-label="Put on the slide">
      <button onclick={addText}><Icon name="text" />Text</button>
      <button onclick={() => add(newShape({ x: 35, y: 18, w: 30, h: 20 }))}><Icon name="black" />Rectangle</button>
      <button onclick={() => add(newShape({ x: 40, y: 18, w: 20, h: 20 }, { round: true }))}><Icon name="circle" />Circle</button>
      <button onclick={() => add(newShape({ x: 25, y: HEIGHT / 2, w: 50, h: 0.5 }, { color: ink }))}><Icon name="line" />Line</button>
      <button onclick={addPicture}><Icon name="media" />Picture</button>
      <button popovertarget="design-verse"><Icon name="scripture" />Verse</button>
    </div>
  </div>
  <div id="layouts" class="popover layouts" popover bind:this={layouts}>
    {#each LAYOUTS as [name, make]}
      <button class="mini" onclick={() => { insert(make()); layouts.hidePopover() }}>
        <Screen slide={designSlide(make())} /><span class="strip">{name}</span>
      </button>
    {/each}
  </div>
  <form id="design-verse" class="popover" popover bind:this={versePop} onsubmit={addVerse}>
    <label>Verse
      <!-- svelte-ignore a11y_autofocus -->
      <input bind:value={reference} placeholder="John 3:16 or Yohane 3:16" autofocus />
    </label>
    {#if verseError}<p class="error" role="alert">{verseError}</p>{/if}
    <div class="buttons"><button type="submit" class="primary" disabled={!reference.trim()}>Add verse</button></div>
  </form>

  <div class="workbench">
    <div class="deck-list">
      <ol class="tiles" aria-label="Slides">
        {#each slides as s, i (s)}
          <li draggable="true" ondragstart={() => (dragFrom = i)} ondragover={(e) => e.preventDefault()} ondrop={() => moveSlide(dragFrom, i)}>
            <button class="mini" class:here={i === at} aria-current={i === at} aria-label="Slide {i + 1}" onclick={() => goTo(i)}><Screen slide={designSlide(s)} /><span class="strip num">{i + 1}</span></button>
          </li>
        {/each}
      </ol>
      <div class="buttons">
        <button disabled={at === 0} onclick={() => moveSlide(at, at - 1)}>Up</button>
        <button disabled={at === slides.length - 1} onclick={() => moveSlide(at, at + 1)}>Down</button>
        <button onclick={() => insert($state.snapshot(slide) as Design)}>Copy</button>
        <button disabled={slides.length === 1} onclick={removeSlide}>Delete</button>
      </div>
    </div>

    <div class="easel">
      <!-- svelte-ignore a11y_no_noninteractive_tabindex, a11y_no_noninteractive_element_interactions -->
      <div class="screen canvas" role="application" aria-label="Slide {at + 1}. Tab goes through its parts, arrows move them, Enter changes words." tabindex="0" bind:this={canvas} bind:clientWidth={width} style:cursor
           style:background-color={slide.background} onpointerdown={down} onpointermove={move} onpointerup={up} onpointercancel={up} {ondblclick} onkeydown={canvasKey}>
        <Drawing design={slide} hide={typing ? picked : -1} />
        {#if part}
          {#if typing && part.type === 'text'}
            <!-- Same place and look as what is drawn, which is hidden meanwhile. -->
            <div class="part words-part" style={styleOf(part)}><span contenteditable="plaintext-only" role="textbox" tabindex="0" aria-label="Words" bind:innerText={part.text}
              oninput={() => changed('typing' + picked)} onblur={() => (typing = false)} onkeydown={(e) => { if (e.key === 'Escape') { e.stopPropagation(); canvas.focus() } }} {@attach startTyping}></span></div>
          {/if}
          <div class="frame" class:typing style={placeOf(part)}>
            {#each handles((part.w * width) / 100, (part.h * width) / 100) as h}<i data-handle={h} style:cursor={arrow(h, part.turn)}></i>{/each}
            <i data-handle="turn" title="Drag to turn. Shift: 15 degrees at a time"></i>
          </div>
        {/if}
        {#each lines as l}
          <div class="guide" style={l.x === undefined ? `top:${(l.y! / HEIGHT) * 100}%;left:0;right:0;height:1px` : `left:${l.x}%;top:0;bottom:0;width:1px`}></div>
        {/each}
      </div>
    </div>

    <form class="fields" onsubmit={(e) => e.preventDefault()} oninput={field} onchange={field}>
      {#if part}
        {#if part.type === 'text'}
          <h3>Text</h3>
          <div class="field">Twi letters
            <div class="languages" role="group" aria-label="Twi letters">{#each ['ɛ', 'ɔ', 'Ɛ', 'Ɔ'] as l}<button type="button" onpointerdown={(e) => letter(e, l)}>{l}</button>{/each}</div>
          </div>
          <label>Size <input type="range" min="1.5" max="24" step="0.1" bind:value={part.size} /></label>
          <label>Thickness <input type="range" min="300" max="900" step="100" bind:value={part.weight} /></label>
          <label>Font <select bind:value={part.font}>{#each FONTS as f}<option value={f}>{fontName(f)}</option>{/each}</select></label>
          <label>Colour <input type="color" bind:value={part.color} /></label>
          <label>Lines start <select bind:value={part.align}><option value="left">On the left</option><option value="center">Centred</option><option value="right">On the right</option></select></label>
          <label>In its box <select bind:value={part.place}><option value="top">At the top</option><option value="center">In the middle</option><option value="bottom">At the bottom</option></select></label>
          <label class="check"><input type="checkbox" bind:checked={part.shadow} />Shadow, to read it on a picture</label>
        {:else if part.type === 'shape'}
          <h3>{part.round ? 'Circle' : 'Rectangle'}</h3>
          <label>Colour <input type="color" bind:value={part.color} /></label>
          {#if !part.round}<label>Round corners <input type="range" min="0" max="10" step="0.1" bind:value={part.corner} /></label>{/if}
        {:else}
          <h3>Picture</h3>
          <label class="check"><input type="checkbox" bind:checked={part.fill} />Fill the frame</label>
          <label>Round corners <input type="range" min="0" max="10" step="0.1" bind:value={part.corner} /></label>
        {/if}
        <label>See-through <input type="range" min="0" max="0.95" step="0.05" value={1 - part.opacity} oninput={(e) => (part.opacity = 1 - +e.currentTarget.value)} /></label>
        <label>Turn, {part.turn}° <input type="range" min="-180" max="180" step="1" bind:value={part.turn} /></label>
        <div class="field stack">Line up with the slide
          <div class="buttons">
            {#each [['left', 'Left'], ['middle', 'Middle'], ['right', 'Right'], ['top', 'Top'], ['centre', 'Centre'], ['bottom', 'Bottom']] as const as [to, name]}
              <button type="button" onclick={() => { lineUp(part!, to); changed() }}>{name}</button>
            {/each}
          </div>
        </div>
        <div class="buttons">
          <button type="button" disabled={picked === slide.parts.length - 1} onclick={() => layer(1)}>Forward</button>
          <button type="button" disabled={picked === 0} onclick={() => layer(-1)}>Backward</button>
          <button type="button" onclick={() => paste(part!)} title="Ctrl+D">Copy</button>
          <button type="button" onclick={removePart} title="Delete">Delete</button>
        </div>
      {:else}
        <h3>Background</h3>
        <label>Colour <input type="color" bind:value={slide.background} /></label>
        <div class="field">Picture
          <span class="buttons">
            <button type="button" onclick={backdrop}>{slide.picture ? 'Change' : 'Choose'}</button>
            {#if slide.picture}<button type="button" onclick={() => { slide.picture = null; changed() }}>Remove</button>{/if}
          </span>
        </div>
        {#if slide.picture}<label>Cover the picture <input type="range" min="0" max="1" step="0.05" bind:value={slide.dim} /></label>{/if}
        {#if slide.parts.length}
          <h3>On this slide</h3>
          <!-- The top one first, as it lies on the slide. -->
          <ul class="rows">
            {#each slide.parts.toReversed() as p, i}
              <li><button type="button" onclick={() => { pick(slide.parts.length - 1 - i); canvas.focus() }}><span class="grow">{nameOf(p)}</span></button></li>
            {/each}
          </ul>
        {/if}
        <p class="muted">Click something on the slide to change it. Double-click words to type.</p>
      {/if}
    </form>
  </div>

  <footer class="row">
    <div class="buttons"><button onclick={remove}>Delete slides</button><button onclick={copy}>Make a copy</button></div>
    <div class="buttons">
      <button disabled={scheduled} onclick={scheduleIt}>{scheduled ? 'In the schedule' : 'Add to schedule'}</button>
      <button onclick={preview}>Show in Preview</button>
    </div>
  </footer>
</section>
