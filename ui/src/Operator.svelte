<script lang="ts">
  import { invoke } from '@tauri-apps/api/core'
  import { listen } from '@tauri-apps/api/event'
  import { ask, message, open, save as chooseSave } from '@tauri-apps/plugin-dialog'
  import { tick, untrack, type ComponentProps } from 'svelte'
  import { layoutOf, pack, type Layout, type TextPart } from './design'
  import Designer from './Designer.svelte'
  import Designs from './Designs.svelte'
  import Editor from './Editor.svelte'
  import Icon from './Icon.svelte'
  import Listen from './Listen.svelte'
  import MediaTab from './MediaTab.svelte'
  import Screen from './Screen.svelte'
  import ScriptureTab from './ScriptureTab.svelte'
  import SermonsTab from './SermonsTab.svelte'
  import SlidesTab from './SlidesTab.svelte'
  import Splitter from './Splitter.svelte'
  import ThemesTab from './ThemesTab.svelte'
  import Wordmark from './Wordmark.svelte'
  import WordsTab from './WordsTab.svelte'
  import { slidesFrom } from './notes'
  import { load, save } from './store'
  import { CELER, DEFAULT_FOR, STARTERS, themeWith, withPhotoThemes, type ThemeFor } from './themes'
  import {
    fileName, isVideo, parseSchedule, placement, scheduleText, setLook, themeFor as slideTheme, verseSlide, writtenItem,
    bibleNames, fit, type Item, type Output, type Placement, type ScreenInfo, type Slide, type Song, type Theme, type Verse, type Written,
  } from './types'

  // Flow: Library → Preview → Live. The schedule holds the service order and feeds Preview too.
  let schedule: Item[] = $state.raw(load('schedule', []))
  let preview: Item | null = $state.raw(null)
  let previewAt = $state(0)
  let live: Item | null = $state.raw(null)
  let liveAt = $state(0)
  let shown: Item[] = $state.raw([]) // what was live earlier in this service, newest first
  type Tab = Item['kind'] | 'sermons'
  let tab: Tab = $state('scripture')
  let phrasesSaved = $state(0)
  let dragFrom = -1

  // The song or text in the editor. It stays open, out of sight, while writing is false.
  let editing: { kind: Written; song: Song } | null = $state.raw(null)
  let writing = $state(false)
  let editingId = $state(0) // a new song gets its number when it is first saved
  let wordsSaved = $state(0)
  // The slides in the slide editor, which stays open out of sight in the same way.
  let drawn: Song | null = $state.raw(null)
  let designing = $state(false)
  let drawnId = $state(0)

  // Projector controls, on top of whatever slide is live.
  let black = $state(false)
  let logoOn = $state(false)
  let logo: string | null = $state(load('logo', null))
  let alert: string | null = $state(null)
  let alertText = $state('')
  let paused = $state(false)
  let restarts = $state(0)

  let themes: Theme[] = $state(load('photoThemes', false) ? load('themes', STARTERS) : withPhotoThemes(load('themes', STARTERS)))
  let themeFor: ThemeFor = $state(load('themeFor', DEFAULT_FOR))
  // Once: the Celer look is added, and takes the place of the plain first theme wherever that was still in use.
  untrack(() => {
    if (load('celer', false)) return
    const id = themeWith(themes, CELER)
    for (const kind of Object.keys(themeFor) as (keyof ThemeFor)[]) if (themeFor[kind] === STARTERS[0].id) themeFor[kind] = id
    save('celer', true)
  })
  const themeOf = (item: Item | null) => !item || item.kind === 'media' || item.kind === 'design' ? null
    : themes.find((t) => t.id === item.theme) ?? themes.find((t) => t.id === themeFor[item.kind as keyof ThemeFor]) ?? themes[0]
  // Live keeps the look it went live with, so editing a theme mid-service changes nothing on the projector.
  let liveItemTheme: Theme | null = $state.raw(null)
  let liveThemes: Theme[] = $state.raw([]) // of the slides that have a design of their own
  const liveLook = (slide: Slide | undefined) => slideTheme(slide, liveThemes, liveItemTheme)
  const liveTheme = $derived(liveLook((live as Item | null)?.slides[liveAt]))

  // Which screen each output is on. Only choices the operator made are saved; the rest follow the connected screens.
  let screens: ScreenInfo[] = $state.raw([])
  let chosen: Partial<Placement> = load('placement', {})
  let placed: Placement = $state({ live: 'off', stage: 'off' })
  let schedulePath: string | null = $state(load('schedulePath', null))

  // Section sizes in % (see Splitter.svelte); the defaults are also what a double-click resets to.
  const DEFAULT = { main: 77, live: 46, listen: 50, library: 64, output: 52, editor: 60, editorOutput: 30 }
  let layout = $state({ ...DEFAULT, ...load('desk', DEFAULT) }) // sizes saved before a section existed don't have it
  let liveView: 'list' | 'slides' = $state(load('liveView', 'list'))
  let listenOpen: boolean = $state(load('listenOpen', true))
  let designer: HTMLDialogElement
  let designs: Designs
  let editor: Editor | undefined = $state()

  $effect(() => save('schedule', schedule))
  $effect(() => save('desk', layout))
  $effect(() => save('liveView', liveView))
  $effect(() => save('listenOpen', listenOpen))
  $effect(() => save('logo', logo))
  $effect(() => save('schedulePath', schedulePath))
  $effect(() => { save('themes', themes); save('photoThemes', true) }) // added once, so a deleted one stays away
  $effect(() => save('themeFor', themeFor))

  // Whatever changes (slide, black, logo, alert), the outputs get the whole picture at once.
  $effect(() => {
    const output: Output = {
      slide: live?.slides[liveAt] ?? null, next: live?.slides[liveAt + 1] ?? null,
      black, logo: logoOn ? logo : null, alert, theme: liveTheme, paused, restarts,
    }
    invoke('set_output', { output })
  })

  const problem = (e: unknown) => message(e instanceof Error ? e.message : String(e), { title: 'Celer', kind: 'error' })

  async function place(output: keyof Placement, to: string) {
    try {
      await invoke('place_output', { output, to })
      placed[output] = to
    } catch (e) {
      placed[output] = 'off'
      problem(e)
    }
  }
  invoke<{ id: string; title: string }[]>('bibles').then((all) => { for (const b of all) bibleNames[b.id] = b.id === 'kjv' ? 'King James Version' : b.title })
  const findScreens = async () => (screens = await invoke<ScreenInfo[]>('screens'))

  findScreens().then(async () => {
    const at = placement(chosen, screens)
    await place('live', at.live)
    await place('stage', at.stage)
  })
  // The operator closed an output window with its own close button.
  listen<keyof Placement>('output-closed', (e) => (placed[e.payload] = 'off'))

  function choosePlace(output: keyof Placement, to: string) {
    chosen = { ...chosen, [output]: to }
    save('placement', chosen)
    place(output, to)
  }

  const tabs: [Tab, string][] = [['scripture', 'Scripture'], ['song', 'Songs'], ['text', 'Text'], ['design', 'Slides'], ['media', 'Media'], ['sermons', 'Sermons']]

  function show(item: Item, at: number) {
    preview = item
    previewAt = at
  }

  // Changes what is in Preview, and the same item in the schedule. What is live stays as it is until Go live.
  function change(to: Partial<Item>) {
    const was = preview!
    const now = { ...was, ...to }
    schedule = schedule.map((i) => (i === was ? now : i))
    preview = now
  }

  // What an item was made from. When that is not in the library (any more), its slides become a new one.
  async function source(item: Item): Promise<Song> {
    const all = item.song ? await invoke<Song[]>('list_songs', { kind: item.kind, query: item.title }) : []
    return all.find((s) => s.id === item.song && s.title.trim() === item.title) ?? {
      id: 0, title: item.title, theme: item.theme ?? null,
      lyrics: item.kind === 'design' ? pack(item.slides.flatMap((s) => (s.design ? [s.design] : [])))
        : item.slides.map((s) => [s.look && `[design: ${s.look}]`, s.label, s.text, s.caption && `— ${s.caption}`].filter(Boolean).join('\n')).join('\n\n'),
    }
  }

  async function editPreview() {
    const item = preview!
    try {
      const song = await source(item)
      if (item.kind === 'design') design(song)
      else edit(item.kind as Written, song)
    } catch (e) {
      problem(e)
    }
  }

  // Asks for a slide design for some words, and hands on the number of its theme.
  const dress = (words: () => [Slide, Theme | null][], at: number | null, use: (theme: number | null, slide: number | null) => unknown) =>
    designs.open(words, at, (look, slide) => use(look && themeWith(themes, look), slide))
  // The text style editor, for the look of what is in Preview or of a theme. It stays open out of sight like the slide editor.
  let styling: ComponentProps<typeof Designer>['style'] = $state.raw(undefined)
  let stylingShown = $state(false)
  // The number of the theme with this layout: the one that was opened when it was made for the same thing, or else a new one.
  function layoutTheme(name: string, base: Theme, layout: Layout): number {
    const words = layout.parts.find((p) => p.type === 'text' && p.role === 'words') as TextPart
    const { id: _, parts: _p, room: _r, brush: _b, ...rest } = $state.snapshot(base) as Theme
    const look = { ...rest, name, layout, font: words.font, weight: words.weight, size: words.size, color: words.color, background: layout.background, picture: layout.picture, dim: layout.dim }
    const there = base.layout && base.name === name && themes.find((t) => t.id === base.id)
    if (!there) return themeWith(themes, look)
    Object.assign(there, look)
    return there.id
  }
  function stylePreview() {
    const item = preview!, at = previewAt, slide = item.slides[at], base = slideTheme(slide, themes, themeOf(item))!
    const kind = item.kind as keyof ThemeFor
    const back = () => { if (!preview || !same(preview, item)) show(item, at) } // something else was chosen meanwhile
    const name = item.title.replaceAll(/[\[\]]/g, '')
    openStyle({
      title: item.title, slide: { ...slide }, base,
      uses: [
        ...(item.slides.length > 1 ? [{ name: `Slide ${at + 1} only`, use: (l: Layout) => { back(); return dressPreview(layoutTheme(`${name}, slide ${at + 1}`, base, l), at) } }] : []),
        { name: item.slides.length > 1 ? `All of ${item.title}` : item.title, use: (l) => { back(); return dressPreview(layoutTheme(`${name}, own style`, base, l), null) } },
        { name: { scripture: 'Every verse', song: 'Every song', text: 'Every text' }[kind], use: async (l) => {
          back()
          const id = layoutTheme({ scripture: 'Verses, own style', song: 'Songs, own style', text: 'Texts, own style' }[kind], base, l)
          themeFor[kind] = id
          await dressPreview(null, null) // so this one follows too
        } },
      ],
    })
  }
  function styleTheme(theme: Theme, slide: Slide) {
    designer.close()
    openStyle({ title: theme.name, slide, base: theme, uses: [{ name: `The theme ${theme.name}`, use: (l) => layoutTheme(theme.name, { ...theme, layout: l }, l) }] })
  }
  function openStyle({ base, slide, ...rest }: { title: string; slide: Slide; base: Theme; uses: NonNullable<typeof styling>['uses'] }) {
    styled = { id: 0, title: '', lyrics: pack([layoutOf(slide, $state.snapshot(base) as Theme, fit)]), theme: null }
    styling = { ...rest, slide }
    stylingShown = true
    designing = false
  }
  let styled: Song = $state.raw({ id: 0, title: '', lyrics: '', theme: null })
  const closeStyle = () => { stylingShown = false; styling = undefined }

  const previewLooks = () => (preview?.slides ?? []).map((s): [Slide, Theme | null] => [s, slideTheme(s, themes, themeOf(preview))])

  // A song or text keeps its design in the library; a passage only in this service.
  async function dressPreview(theme: number | null, slide: number | null) {
    const item = preview!
    if (item.song && editing?.kind === item.kind && editingId === item.song) return editor?.useTheme(theme, slide)
    const look = slide === null ? null : (themes.find((t) => t.id === theme)?.name ?? null)
    try {
      const song = item.song ? await source(item) : null
      if (!song?.id) return change({
        ...(slide === null && { theme: theme ?? undefined }),
        slides: item.slides.map((s, i) => (slide === null || i === slide ? { ...s, look: look ?? undefined } : s)),
      })
      song.lyrics = setLook(song.lyrics, slide, look)
      if (slide === null) song.theme = theme
      await invoke('save_song', { kind: item.kind, song })
      written(writtenItem(item.kind as Written, song), item.title, song)
    } catch (e) {
      problem(e)
    }
  }

  function goLive(item = preview, at = previewAt) {
    if (!item?.slides.length) return // never blank the projector just because nothing is in Preview
    if (live !== item) remember()
    shown = shown.filter((s) => !same(s, item))
    live = item
    liveAt = at
    liveItemTheme = $state.snapshot(themeOf(item))
    liveThemes = $state.snapshot(themes.filter((t) => item.slides.some((s) => s.look === t.name)))
    paused = false
  }

  function edit(kind: Written, song: Song) {
    writing = true
    if (editing?.kind === kind && song.id && song.id === editingId) return // already open, perhaps with newer words
    editing = { kind, song }
    editingId = song.id
  }

  function design(song: Song) {
    designing = true
    stylingShown = false
    if (drawn && song.id && song.id === drawnId) return
    drawn = song
    drawnId = song.id
  }

  // Preview and the schedule follow what was written. What is live never changes by itself.
  function written(item: Item, was: string, opened: Song) {
    wordsSaved++
    if (editing?.song === opened) editingId = item.song! // not when another one was opened meanwhile
    if (drawn === opened) drawnId = item.song!
    if (!item.slides.length) return
    // The title too, because a new song can get the number of one that was deleted.
    const isOld = (i: Item | null) => i?.kind === item.kind && i.song === item.song && i.title === was
    schedule = schedule.map((i) => (isOld(i) ? item : i))
    if (!isOld(preview)) return
    preview = item
    previewAt = Math.min(previewAt, item.slides.length - 1)
  }

  // Ctrl+B: from anywhere, also in the middle of a song, to the Bible search.
  async function findVerse() {
    tab = 'scripture'
    designing = stylingShown = false
    await tick()
    document.querySelector<HTMLInputElement>('#scripture-tab input')?.select()
  }

  // Automatic projection. A verse of the passage that is up only moves to its slide, so reading along follows by itself.
  function heardLive(item: Item, quoted: boolean) {
    if (playing) return // never interrupts a video
    if (quoted && live && live.kind !== 'scripture') return // songs quote the Bible too
    const [verse, ...more] = item.verses ?? []
    const at = more.length ? -1 : (live?.verses?.findIndex((v) => v.bible === verse.bible && v.book === verse.book && v.chapter === verse.chapter && v.verse === verse.verse) ?? -1)
    if (at >= 0) liveAt = at
    else goLive(item, 0)
  }

  const same = (a: Item, b: Item) => a.kind === b.kind && a.title === b.title
  function remember() {
    const was = live
    if (was) shown = [was, ...shown.filter((s) => !same(s, was))].slice(0, 20)
  }

  // Esc: takes the slide off and lifts black and logo. The alert stays until it is hidden on purpose.
  function clear() {
    remember()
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
      live = { ...live, verses, slides: by > 0 ? [...live.slides, verseSlide(v)] : [verseSlide(v), ...live.slides] } // corrected ones stay corrected
      liveAt = by > 0 ? at : 0
    }
  }

  function addToSchedule() {
    if (preview && !schedule.includes(preview)) schedule = [...schedule, preview]
  }

  const scheduleFiles = [{ name: 'Celer schedule', extensions: ['schedule'] }]
  // The schedule is remembered without saving, but opening or starting another one replaces it.
  const mayReplace = async () => !schedule.length ||
    ask('This replaces the schedule on screen. Changes you have not saved to a file are lost.', { title: 'Replace schedule', kind: 'warning' })

  async function newSchedule() {
    if (!(await mayReplace())) return
    schedule = []
    schedulePath = null
  }

  async function openSchedule() {
    try {
      const path = await open({ title: 'Open schedule', filters: scheduleFiles })
      if (!path) return
      const items = parseSchedule(await invoke<string>('read_schedule', { path }))
      if (!(await mayReplace())) return
      schedule = items
      schedulePath = path
    } catch (e) {
      problem(e)
    }
  }

  async function saveSchedule(as = false) {
    try {
      const path = (!as && schedulePath) || (await chooseSave({ title: 'Save schedule', defaultPath: schedulePath ?? 'Sunday.schedule', filters: scheduleFiles }))
      if (!path) return
      await invoke('write_text', { path, contents: scheduleText(schedule) })
      schedulePath = path
      savedNote = true
      setTimeout(() => (savedNote = false), 2000)
    } catch (e) {
      problem(e)
    }
  }
  let savedNote = $state(false)
  let opening = $state(true) // the wordmark is drawn over the desk; it takes no clicks, so nobody has to wait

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

  const showing = $derived(placed.live !== 'off' && !black && (logoOn || !!live))
  const playing = $derived(isVideo((live as Item | null)?.slides[liveAt]?.media ?? ''))

  // One key each, for the hand that stays on the keyboard. True when the key was used.
  function shortcut(key: string, at: HTMLElement): boolean {
    // Space still presses a button that was reached with Tab, except the slides and rows themselves.
    const presses = at.closest?.('button') && !at.closest('.rows, .tiles, .sched, .output')
    if (key === ' ' && live && !presses) step(1)
    else if (key === 'arrowright' && live) step(1)
    else if (key === 'arrowleft' && live) step(-1)
    else if (key === 'b') black = !black
    else if (key === 'c') clear()
    else if (key === 'l') toggleLogo()
    else if (key === '/') document.querySelector<HTMLInputElement>('.library .pane:not([hidden]) .searchbar input')?.focus()
    else return false
    return true
  }

  // Ctrl+Enter = Go live, Esc = clear, ↑↓ / Page Up, Page Down = previous/next live slide.
  // Inside a control that uses them itself, arrows and Ctrl+Enter keep their normal job; Esc still clears.
  function onkeydown(e: KeyboardEvent) {
    if (designer.open) return // Esc closes the theme designer; nothing typed there may reach the projector
    if (e.ctrlKey && !e.altKey && !e.shiftKey && e.key.toLowerCase() === 'b') { e.preventDefault(); return findVerse() }
    if ((e.target as HTMLElement).closest?.('.editor, .designs, .correct')) return // nor anything pressed while writing a song or designing, Esc included
    const at = e.target as HTMLElement
    const writing = at.matches?.('textarea, select, input:not([type=checkbox])')
    if (writing && e.key === 'Escape' && !document.querySelector(':popover-open')) { at.blur(); return e.preventDefault() } // leaves the search; the next Esc clears
    if (!writing && !e.ctrlKey && !e.altKey && !e.metaKey && !e.repeat && !document.querySelector(':popover-open') && shortcut(e.key.toLowerCase(), at)) return e.preventDefault()
    const typing = (e.target as HTMLElement).matches?.('textarea, select, input[type=range], input[type=color]')
    if (e.key === 'Enter' && e.ctrlKey && !typing) goLive()
    else if (e.key === 'Escape' && !document.querySelector(':popover-open')) clear() // Esc only closes an open box, such as the alert
    else if (e.altKey) return
    else if (!typing && live && (e.key === 'ArrowDown' || e.key === 'PageDown')) step(1)
    else if (!typing && live && (e.key === 'ArrowUp' || e.key === 'PageUp')) step(-1)
    else return
    e.preventDefault()
  }
</script>

<svelte:window {onkeydown} />

{#snippet placePicker(output: keyof Placement, name: string)}
  <label>{name}
    <select value={placed[output]} onchange={(e) => choosePlace(output, e.currentTarget.value)}>
      <option value="off">Off</option>
      <option value="window">In a window</option>
      {#each screens as s, i}
        <option value={s.name} disabled={s.operator}>Screen {i + 1}, {s.width} × {s.height}{s.operator ? ' (this one)' : ''}</option>
      {/each}
    </select>
  </label>
{/snippet}

{#if opening}<div class="splash" aria-hidden="true" onanimationend={(e) => { if (e.target === e.currentTarget) opening = false }}><Wordmark draw /></div>{/if}

<main class="operator" class:writing style:--main="{writing ? layout.editor : layout.main}%" style:--live="{layout.live}%" style:--listen="{layout.listen}%" style:--library="{layout.library}%" style:--output="{writing ? layout.editorOutput : layout.output}%">
  <header class="topbar">
    <Wordmark small />
    <div class="tabs" role="tablist" aria-label="Library">
      {#each tabs as [kind, name]}
        <button role="tab" aria-selected={(designing ? 'design' : tab) === kind} onclick={() => { tab = kind; designing = stylingShown = false }}>{name}</button>
      {/each}
    </div>
    <!-- The tally light: red whenever the congregation can see something. -->
    <p class="lamp" class:onair={showing} role="status">
      {#if placed.live === 'off'}Projector off{:else if black}Black{:else if logoOn}Logo{:else if live}Live{:else}Nothing live{/if}
    </p>
    <div class="outputs" role="group" aria-label="Projector controls">
      <button onclick={() => (black = !black)} aria-label="Black" aria-pressed={black} title="Turn the projector black without losing your place"><Icon name="black" /><span class="txt">Black</span><kbd>B</kbd></button>
      <button disabled={!live && !black && !logoOn} aria-label="Clear" onclick={clear} title="Take everything off the screen (Esc)"><Icon name="clear" /><span class="txt">Clear</span><kbd>C</kbd></button>
    </div>
    <div class="tools" role="group" aria-label="Tools">
      <button class="shows" aria-label="Listen" aria-pressed={listenOpen} onclick={() => (listenOpen = !listenOpen)} title="Show or hide the transcript and the verses heard"><Icon name="mic" /><span class="txt">Listen</span></button>
      <button aria-label="Logo" onclick={toggleLogo} aria-pressed={logoOn} title={logo ? 'Show the logo instead of the slide' : 'Choose a logo picture'}><Icon name="logo" /><span class="txt">Logo</span></button>
      <button aria-label="Alert" popovertarget="alert-pop" aria-pressed={!!alert}><Icon name="alert" /><span class="txt">Alert</span></button>
      <button aria-label="Screens" popovertarget="screens-pop" onclick={findScreens}><Icon name="monitor" /><span class="txt">Screens</span></button>
      <button onclick={() => designer.showModal()}><Icon name="themes" /><span class="txt">Themes</span></button>
    </div>
    <form id="alert-pop" class="popover" popover onsubmit={showAlert}>
      <label>Message along the bottom of the screen
        <input bind:value={alertText} placeholder="Parent of child 42, please come to the nursery" />
      </label>
      <div class="buttons">
        <button type="button" disabled={!alert} onclick={(e) => { alert = null; (e.currentTarget.closest('[popover]') as HTMLElement).hidePopover() }}>Hide alert</button>
        <button type="submit" class="primary" disabled={!alertText.trim()}>Show alert</button>
      </div>
    </form>
    <div id="screens-pop" class="popover" popover>
      {@render placePicker('live', 'Projector')}
      {@render placePicker('stage', 'Stage screen, for the preacher and singers')}
      {#if screens.length < 2}<p class="muted">No second screen is connected. Plug in the projector, then open this again.</p>{/if}
    </div>
  </header>

  <div class="body">
    {#if drawn}
      <div class="designer-box" hidden={!designing}>
        {#key drawn}
          <Designer song={drawn} scheduled={!!drawnId && schedule.some((i) => i.kind === 'design' && i.song === drawnId)} onsaved={written}
                    onshow={(item, at) => { show(item, at); designing = false }} oncopy={design} ondress={(...chosen) => designs.open(...chosen)} onschedule={(i) => (schedule = [...schedule, i])}
                    onclose={() => { designing = false; tab = 'design' }} ondeleted={() => { designing = false; drawn = null; drawnId = 0; wordsSaved++ }} />
        {/key}
      </div>
    {/if}
    {#if styling}
      <div class="designer-box" hidden={!stylingShown}>
        {#key styling}
          <Designer style={styling} song={styled} scheduled={false} onshow={show} onsaved={() => {}} oncopy={() => {}} ondress={() => {}} onschedule={() => {}} ondeleted={() => {}} onclose={closeStyle} />
        {/key}
      </div>
    {/if}
    <div class="main" hidden={designing || stylingShown}>
      <div class="now-row" class:alone={!listenOpen}>
      <!-- Hidden instead of removed, so closing it doesn't stop listening or lose the transcript. -->
      <div class="pane-box" hidden={!listenOpen}><Listen onshow={show} onlive={goLive} onheard={heardLive} onsaved={() => phrasesSaved++} /></div>
      {#if listenOpen}<Splitter bind:value={layout.listen} min={25} max={70} reset={DEFAULT.listen} label="Resize the transcript and verses heard" />{/if}
      <section class="panel" aria-labelledby="live-h">
        <header class="head"><h2 id="live-h">Live display</h2><span class="item-title">{live?.title ?? ''}</span>
          <div class="views" role="group" aria-label="Show what is live as">
            <button aria-label="List" title="List" aria-pressed={liveView === 'list'} onclick={() => (liveView = 'list')}><Icon name="list" /></button>
            <button aria-label="Slides" title="Slides" aria-pressed={liveView === 'slides'} onclick={() => (liveView = 'slides')}><Icon name="grid" /></button>
          </div>
        </header>
        <div class="scroll">
          {#if live && liveView === 'slides'}
            <ol class="tiles" aria-label="Slides of what is live" data-live>
              {#each live.slides as s, i}
                <li><button class="mini" class:active={i === liveAt} aria-current={i === liveAt} {@attach follow(i === liveAt)} onclick={() => (liveAt = i)}>
                  <Screen small slide={s} theme={liveLook(s)} />
                  <span class="strip"><span class="grow">{s.label || s.caption || fileName(s.media ?? '')}</span></span>
                </button></li>
              {/each}
            </ol>
          {:else if live}
            <ol class="rows" aria-label="Slides of what is live" data-live>
              {#each live.slides as s, i}
                <li><button class="onnow" class:active={i === liveAt} aria-current={i === liveAt} {@attach follow(i === liveAt)} onclick={() => (liveAt = i)}>
                  {#if s.label || s.caption}<strong>{s.label || s.caption}</strong>{/if}
                  <span>{s.text || fileName(s.media ?? '')}</span>
                </button></li>
              {/each}
            </ol>
          {:else}
            <p class="empty">Nothing is live. Choose something below, check it in Preview, then press Go live.</p>
          {/if}
          {#if shown.length}
            <h3>Shown earlier</h3>
            <ul class="rows earlier" aria-label="Shown earlier">
              {#each shown as item (item)}
                <li><button onclick={() => show(item, 0)} ondblclick={() => goLive(item, 0)} title="Click to preview, double-click to go live">
                  <strong>{item.title}</strong><span>{item.slides[0].text}</span>
                </button></li>
              {/each}
            </ul>
          {/if}
        </div>
      </section>
      </div>

      <Splitter bind:value={layout.live} min={20} max={75} reset={DEFAULT.live} rows label="Resize the live display" />

      <div class="bench">
        <section class="library panel" aria-label="Library">
          <!-- Hidden instead of removed so each tab keeps its search and typed text. -->
          <div class="pane" id="scripture-tab" hidden={tab !== 'scripture'}><ScriptureTab onshow={show} onlive={goLive} liveVerse={live?.verses?.[liveAt] ?? null} /></div>
          <div class="pane" hidden={tab !== 'song'}><WordsTab kind="song" saved={wordsSaved} editing={editing?.kind === 'song' ? editingId : 0} onshow={show} onlive={goLive} onedit={(s) => edit('song', s)} /></div>
          <div class="pane" hidden={tab !== 'text'}><WordsTab kind="text" saved={wordsSaved} editing={editing?.kind === 'text' ? editingId : 0} onshow={show} onlive={goLive} onedit={(s) => edit('text', s)} /></div>
          <div class="pane" hidden={tab !== 'design'}><SlidesTab saved={wordsSaved} editing={drawnId} onshow={show} onlive={goLive} onedit={design} /></div>
          <div class="pane" hidden={tab !== 'media'}><MediaTab onshow={show} onlive={goLive} onlogo={(p) => { logo = p; logoOn = false }} /></div>
          <div class="pane" hidden={tab !== 'sermons'}><SermonsTab active={tab === 'sermons'} saved={phrasesSaved} onslides={(title, words) => { tab = 'text'; edit('text', { id: 0, title, lyrics: slidesFrom(words), theme: null }) }} /></div>
        </section>

        <Splitter bind:value={layout.library} min={35} max={80} reset={DEFAULT.library} label="Resize the library" />

        <section class="panel preview" aria-labelledby="prev-h">
          <header class="head"><h2 id="prev-h">Preview</h2><span class="item-title grow">{preview?.title ?? ''}</span>
            {#if preview && preview.kind !== 'media'}
              {#if preview.kind !== 'scripture'}<button onclick={editPreview} title="Change the words"><Icon name="edit" size={16} />Edit</button>{/if}
              {#if preview.kind !== 'design'}<button onclick={stylePreview} title="Move, resize and restyle the words freely; the words themselves stay as they are"><Icon name="text" size={16} />Text style</button>{/if}
              {#if preview.kind !== 'design'}<button onclick={() => dress(previewLooks, null, dressPreview)} title="Show these words in one of the ready-made slides, or in one of yours"><Icon name="themes" size={16} />Design</button>{/if}
            {/if}</header>
          {#if preview}
            <div class="scroll stagebox">
              <Screen slide={preview.slides[previewAt]} theme={slideTheme(preview.slides[previewAt], themes, themeOf(preview))} />
              {#if preview.slides.length > 1}
                <div class="pager">
                  <button disabled={previewAt === 0} onclick={() => previewAt--} aria-label="Previous slide in Preview"><Icon name="prev" /></button>
                  <span class="num muted">{previewAt + 1} of {preview.slides.length}</span>
                  <button disabled={previewAt === preview.slides.length - 1} onclick={() => previewAt++} aria-label="Next slide in Preview"><Icon name="next" /></button>
                </div>
              {/if}
            </div>
          {:else}
            <p class="empty">What you choose appears here first. The congregation can't see it.</p>
          {/if}
          <footer class="deck">
            <button disabled={!preview || schedule.includes(preview)} onclick={addToSchedule} title="Add to schedule"><Icon name="plus" />Schedule</button>
            <button class="go" disabled={!preview} onclick={() => goLive()} title="Ctrl+Enter">Go live</button>
          </footer>
        </section>
      </div>
    </div>

    <!-- The right side has its own sizes while the editor is open, because writing needs more room than the schedule. -->
    {#if writing}<Splitter bind:value={layout.editor} min={40} max={75} reset={DEFAULT.editor} label="Resize the editor" />
    {:else}<Splitter bind:value={layout.main} min={60} max={86} reset={DEFAULT.main} label="Resize the right side" />{/if}

    <div class="side">
      <section class="panel output" class:onair={showing} aria-labelledby="out-h">
        <header class="head"><h2 id="out-h">Output</h2><span class="muted">{showing ? 'On air' : 'Off air'}</span></header>
        <div class="scroll">
          <!-- What the congregation really sees, with black, logo and alert. -->
          <Screen slide={live?.slides[liveAt] ?? null} theme={liveTheme} {black} logo={logoOn ? logo : null} {alert} {paused} {restarts} video="muted" />
          <div class="buttons">
            <button disabled={!live} onclick={() => step(-1)} aria-label="Previous slide" title="Previous slide (↑)"><Icon name="prev" /></button>
            <button class="primary" disabled={!live} onclick={() => step(1)} title="Next slide (Space, → or ↓)">Next slide<kbd>Space</kbd></button>
            {#if playing}
              <button onclick={() => (paused = !paused)}><Icon name={paused ? 'play' : 'pause'} />{paused ? 'Play' : 'Pause'}</button>
              <button onclick={() => restarts++}><Icon name="restart" />Restart</button>
            {/if}
          </div>
          {#if live?.slides[liveAt + 1]}
            <div class="upnext"><span>Next</span><Screen slide={live.slides[liveAt + 1]} theme={liveLook(live.slides[liveAt + 1])} /></div>
          {/if}
        </div>
      </section>

      {#if writing}<Splitter bind:value={layout.editorOutput} min={20} max={60} reset={DEFAULT.editorOutput} rows label="Resize the output" />
      {:else}<Splitter bind:value={layout.output} min={25} max={80} reset={DEFAULT.output} rows label="Resize the schedule" />{/if}

      {#if editing}
        <div class="editor-box" hidden={!writing}>
          {#key editing}
            <Editor bind:this={editor} {...editing} {themes} {themeOf} onshow={show} scheduled={!!editingId && schedule.some((i) => i.kind === editing?.kind && i.song === editingId)}
                    onsaved={written} oncopy={(s) => edit(editing!.kind, s)} ondesign={design} ondress={dress} onschedule={(i) => (schedule = [...schedule, i])} onclose={() => (writing = false)}
                    ondeleted={() => { writing = false; editing = null; editingId = 0; wordsSaved++ }} />
          {/key}
        </div>
      {/if}
      <section class="schedule panel" aria-labelledby="sched-h" hidden={writing}>
        <header class="head">
          <h2 id="sched-h">{schedulePath ? fileName(schedulePath).replace(/\.schedule$/, '') : 'Schedule'}</h2>
          <span class="muted" role="status">{savedNote ? 'Saved' : ''}</span>
        </header>
        <div class="files">
          <button onclick={newSchedule}>New</button>
          <button onclick={openSchedule}>Open</button>
          <button disabled={!schedule.length} onclick={() => saveSchedule()}>Save</button>
          <button disabled={!schedule.length} onclick={() => saveSchedule(true)}>Save as</button>
          {#if editing}<button onclick={() => (writing = true)}><Icon name="edit" size={16} />Back to the editor</button>{/if}
          {#if drawn && !designing}<button onclick={() => { designing = true; stylingShown = false }}><Icon name="edit" size={16} />Back to the slides</button>{/if}
          {#if styling && !stylingShown}<button onclick={() => { stylingShown = true; designing = false }}><Icon name="text" size={16} />Back to the text style</button>{/if}
        </div>
        <ol class="list">
          {#each schedule as item, i (item)}
            <li class="sched" class:active={item === preview} class:onair={item === live} draggable="true"
                ondragstart={() => (dragFrom = i)} ondragover={(e) => e.preventDefault()} ondrop={() => move(dragFrom, i)}>
              <button class="pick" onclick={() => show(item, 0)} ondblclick={() => goLive(item, 0)} onkeydown={(e) => rowKey(e, i)}
                      title="Click to preview, double-click to go live, Alt+↑/↓ to move">
                <span class="num n">{i + 1}</span>
                <span class="title"><strong>{item.title}</strong><span class="muted">{item.slides[0].text}</span></span>
              </button>
              <button class="remove" onclick={() => goLive(item, 0)} aria-label="Go live with {item.title}" title="Go live">
                <Icon name="play" size={16} />
              </button>
              <button class="remove" onclick={() => (schedule = schedule.filter((s) => s !== item))} aria-label="Remove {item.title}">
                <Icon name="x" size={16} />
              </button>
            </li>
          {:else}
            <li class="empty">Choose a song or a verse, then press Schedule to add it to the service.</li>
          {/each}
        </ol>
      </section>
    </div>
  </div>

  <Designs bind:this={designs} />

  <!-- The whole window, so the slide being designed is large. What is live keeps its own copy of its theme. -->
  <dialog class="designer" bind:this={designer} aria-labelledby="themes-h">
    <header class="topbar"><h2 id="themes-h">Themes</h2><span class="muted">Changes are kept as you make them. What is live now does not change.</span>
      <button class="primary" onclick={() => designer.close()}>Done</button></header>
    <ThemesTab bind:themes bind:themeFor onstyle={styleTheme} />
  </dialog>
</main>
