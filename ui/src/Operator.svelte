<script lang="ts">
  import { invoke } from '@tauri-apps/api/core'
  import { listen } from '@tauri-apps/api/event'
  import { ask, message, open, save as chooseSave } from '@tauri-apps/plugin-dialog'
  import { tick, untrack, type ComponentProps } from 'svelte'
  import { designItem, layoutOf, pack, type Layout, type TextPart } from './design'
  import Designer from './Designer.svelte'
  import Designs from './Designs.svelte'
  import Editor from './Editor.svelte'
  import Find from './Find.svelte'
  import Icon, { type IconName } from './Icon.svelte'
  import Listen from './Listen.svelte'
  import MediaTab from './MediaTab.svelte'
  import Screen from './Screen.svelte'
  import ScriptureTab from './ScriptureTab.svelte'
  import { asParts, emptyOf, flat, needsBible, newPart, nextUp, ORDERS, parseSchedule, PART_NAMES, partOf, put, readyFor, same, scheduleText, stopOf, type Part, type Place } from './service'
  import { TEMPLATES } from './templates'
  import ServiceLine from './ServiceLine.svelte'
  import SermonsTab from './SermonsTab.svelte'
  import SlidesTab from './SlidesTab.svelte'
  import Splitter from './Splitter.svelte'
  import ThemesTab from './ThemesTab.svelte'
  import WindowButtons from './WindowButtons.svelte'
  import Wordmark from './Wordmark.svelte'
  import WordsTab from './WordsTab.svelte'
  import { slidesFrom } from './notes'
  import { load, save } from './store'
  import { larger, CELER, DEFAULT_FOR, STARTERS, themeWith, withPhotoThemes, type ThemeFor } from './themes'
  import {
    fileName, isVideo, placement, screensChanged, setLook, themeFor as slideTheme, verseSlide, writtenItem,
    bibleNames, fit, type Item, type Output, type Placement, type ScreenInfo, type Slide, type Song, type Theme, type Verse, type Written,
  } from './types'

  // Three screens. Prepare: puts the service together; nothing there reaches the projector or becomes Next.
  // Service and Bible: whatever is chosen becomes Next, and Space shows it. They are one and the same page, arranged differently.
  let view = $state<'prepare' | 'service' | 'bible'>('service')
  const desk = $derived(view === 'prepare')
  // What Prepare shows beside the order of service, or instead of it while something is written or laid out.
  type Work = 'home' | 'services' | 'library' | 'item' | 'editor' | 'designer' | 'style'
  let work = $state<Work>('home')
  const busy = $derived(work === 'editor' || work === 'designer' || work === 'style')
  let under: Work = 'home' // where Done goes back to, and to which screen
  let from: typeof view = 'prepare'
  // The service: parts in order, each with what is shown in it. schedule is all of it in a row, with an empty item for an empty part.
  let parts = $state.raw<Part[]>(load<Part[] | null>('service', null) ?? asParts(load('schedule', [])))
  const schedule = $derived(flat(parts))
  let into = $state<number | null>(null) // the part that is open in Prepare, by its number; what is added goes there
  let seen = $state<number | null>(null) // the part that is open in Service
  let partNow = $state<number | null>(null) // the part the service is at
  let preview: Item | null = $state.raw(null)
  let previewAt = $state(0)
  let live = $state.raw<Item | null>(null)
  let liveAt = $state(0)
  let shown: Item[] = $state.raw([]) // what was live earlier in this service, newest first
  let waiting = $state.raw<(Place & { hand: boolean }) | null>(null) // chosen as Next; hand: by the operator, not because it was heard
  let stop = $state.raw<Place | null>(null) // how far the order of service is, also while something else is up
  let resume = $state.raw<Place | null>(null) // what was up before Clear
  let open_ = $state.raw<Item | null>(null) // the item whose slides are under Live
  let side = $state<'find' | 'bible'>('find')
  let bibleTab: ScriptureTab | undefined = $state()
  let after = $state.raw<Verse | null>(null) // the verse of the Bible after a passage that is not in the service
  type Tab = Item['kind'] | 'sermons'
  let tab: Tab = $state('scripture')
  let phrasesSaved = $state(0)

  // The song or text in the editor.
  let editing: { kind: Written; song: Song } | null = $state.raw(null)
  let editingId = $state(0) // a new song gets its number when it is first saved
  let wordsSaved = $state(0)
  // The slides in the slide editor.
  let drawn: Song | null = $state.raw(null)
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
  untrack(() => { if (!load('largerWords', false)) { themes = larger(themes); save('largerWords', true) } })
  // Once: the Celer look is added, and takes the place of the plain first theme wherever that was still in use.
  untrack(() => {
    if (load('celer', false)) return
    const id = themeWith(themes, CELER)
    for (const kind of Object.keys(themeFor) as (keyof ThemeFor)[]) if (themeFor[kind] === STARTERS[0].id) themeFor[kind] = id
    save('celer', true)
  })
  const themeOf = (item: Item | null) => !item || item.kind === 'media' || item.kind === 'design' || item.kind === 'part' ? null
    : themes.find((t) => t.id === item.theme) ?? themes.find((t) => t.id === themeFor[item.kind as keyof ThemeFor]) ?? themes[0]
  // Live keeps the look it went live with, so editing a theme mid-service changes nothing on the projector.
  let liveItemTheme: Theme | null = $state.raw(null)
  let liveThemes: Theme[] = $state.raw([]) // of the slides that have a design of their own
  const liveLook = (slide: Slide | undefined) => slideTheme(slide, liveThemes, liveItemTheme)
  const liveTheme = $derived(liveLook((live as Item | null)?.slides[liveAt]))

  // Which screen each output is on. Only choices the operator made are saved; the rest follow the connected screens.
  let screens: ScreenInfo[] = $state.raw([])
  // "In a window" lasts until Celer is closed: remembered, it would keep the slides off the projector next time.
  let chosen: Partial<Placement> = Object.fromEntries(Object.entries(load<Partial<Placement>>('placement', {})).filter(([, to]) => to !== 'window'))
  let placed: Placement = $state({ live: 'off', stage: 'off' })
  let schedulePath: string | null = $state(load('schedulePath', null))
  let serviceName: string = $state(load('serviceName', nameOfFile(load<string | null>('schedulePath', null) ?? '')))
  // Services prepared before: each is on the left or in here, never lost by starting another.
  type Kept = { id: number; name: string; parts: Part[] } // id: when it was put away
  let kept = $state.raw<Kept[]>(load('services', []))
  let began: Part[] | null = null // what the service started as; put away only when something was done with it
  let undo = $state<number | null>(null) // the service that a reset has put away

  // Section sizes in % (see Splitter.svelte); the defaults are also what a double-click resets to.
  const DEFAULT = { order: 28, library: 60, spoken: 21, now: 72, nowBible: 52 }
  let layout = $state({ ...DEFAULT, ...load('desk', DEFAULT) }) // sizes saved before a section existed don't have it
  let designer: HTMLDialogElement
  let designs: Designs
  let editor: Editor | undefined = $state()

  $effect(() => save('service', parts))
  $effect(() => save('desk', layout))
  $effect(() => save('logo', logo))
  $effect(() => save('schedulePath', schedulePath))
  $effect(() => save('serviceName', serviceName))
  $effect(() => { save('themes', themes); save('photoThemes', true) }) // added once, so a deleted one stays away
  $effect(() => save('themeFor', themeFor))

  // Whatever changes (slide, black, logo, alert), the outputs get the whole picture at once.
  $effect(() => {
    const output: Output = {
      slide: live?.slides[liveAt] ?? null, next: next?.slide ?? null,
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
  invoke<{ id: string; name: string }[]>('bibles').then((all) => { for (const b of all) bibleNames[b.id] = b.name })

  // Every two seconds, so a projector plugged in during the service works by itself, and one that is unplugged never leaves
  // the slides over the desk. An output that stays where it is, is left alone.
  let told = false
  let lastLook: ScreenInfo[] = [] // the last look
  async function watchScreens() {
    try {
      await invoke('separate_screens')
      told = false
    } catch (e) {
      if (!told) problem(e)
      told = true
    }
    let steady = false
    try {
      const now = await invoke<ScreenInfo[]>('screens')
      // While Windows rearranges the screens it gives half-finished answers, so two looks must agree.
      steady = !screensChanged(lastLook, now)
      lastLook = now
      const before = screens
      if (steady && JSON.stringify(now) !== JSON.stringify(before)) screens = now
      if (steady && screensChanged(before, now)) {
        const at = placement(chosen, now)
        for (const output of ['live', 'stage'] as const) {
          const screen = (all: ScreenInfo[]) => all.filter((s) => s.name === at[output])
          if (at[output] !== placed[output] || screensChanged(screen(before), screen(now))) await place(output, at[output])
        }
      }
    } catch { /* Windows is still changing the screens: the next look finds them */ }
    setTimeout(watchScreens, steady ? 2000 : 500)
  }
  watchScreens()
  // The operator closed an output window with its own close button.
  listen<keyof Placement>('output-closed', (e) => (placed[e.payload] = 'off'))

  function choosePlace(output: keyof Placement, to: string) {
    chosen = { ...chosen, [output]: to }
    save('placement', chosen)
    place(output, to)
  }

  function show(item: Item, at: number) {
    preview = item
    previewAt = at
    if (!desk) choose(item, at)
  }

  function choose(item: Item, at: number, hand = true) {
    waiting = { item, at, hand }
    if (item.kind !== 'scripture' || schedule.includes(item)) open_ = item
  }

  // An item that was edited or dressed takes the place of the old one everywhere but on the projector.
  function swap(old: (i: Item) => boolean, now: Item) {
    const at = (n: number) => Math.min(n, now.slides.length - 1)
    parts = parts.map((p) => (p.items.some(old) ? { ...p, items: p.items.map((i) => (old(i) ? now : i)) } : p))
    if (preview && old(preview)) { preview = now; previewAt = at(previewAt) }
    if (waiting && old(waiting.item)) waiting = { ...waiting, item: now, at: at(waiting.at) }
    if (stop && old(stop.item)) stop = { item: now, at: at(stop.at) }
    if (open_ && old(open_)) open_ = now
  }

  // What Space sends, with its slide and look.
  const stopAt = $derived(stopOf(schedule, stop?.item))
  const here = $derived<Place | null>(live ? { item: live, at: liveAt } : resume)
  const upNext = $derived(nextUp(waiting, here, stop, schedule))
  const next = $derived.by(() => {
    if (upNext) {
      const { item, at } = upNext, slide = item.slides[at]
      return { item, at, slide, theme: item === live ? liveLook(slide) : slideTheme(slide, themes, themeOf(item)), title: (item.verses && item.slides.length > 1 && slide.caption) || item.title }
    }
    if (!after || !live) return null
    const slide = verseSlide(after)
    return { item: live, at: live.slides.length, slide, theme: liveLook(slide), title: slide.caption }
  })
  $effect(() => {
    const verses = !upNext && live?.verses
    after = null
    if (!verses || !verses.length || liveAt < live!.slides.length - 1) return
    const mine = live
    invoke<Verse | null>('adjacent', { verse: verses[verses.length - 1], forward: true }).then((v) => { if (live === mine) after = v }, () => {})
  })
  function sendNext() {
    if (upNext && upNext.item !== live) return goLive(upNext.item, upNext.at)
    if (upNext) { liveAt = upNext.at; waiting = null; return atStop() }
    if (after) step(1)
  }
  // Remembers where the service is.
  function atStop() {
    const at = stopOf(schedule, live)
    if (at < 0) return
    stop = { item: schedule[at], at: liveAt }
    partNow = parts[partOf(parts, schedule[at])].id
  }
  // A verse is called by its own reference, also when the passage has gone on past it.
  const liveTitle = $derived((live?.verses && live.slides[liveAt]?.caption) || live?.title || '')
  async function addHere() {
    side = 'find'
    await tick()
    document.querySelector<HTMLInputElement>('.aside input.big')?.focus()
  }
  const hide = (e: Event) => (e.currentTarget as HTMLElement).closest<HTMLElement>('[popover]')!.hidePopover()
  const partAt = $derived(parts.findIndex((p) => p.id === partNow))
  const partNext = $derived.by(() => { const at = upNext?.at === 0 ? partOf(parts, upNext.item) : -1; return at >= 0 && schedule.indexOf(upNext!.item) === schedule.indexOf(parts[at].items[0] ?? emptyOf(parts[at])) ? at : -1 })
  const partSeen = $derived(parts.find((p) => p.id === seen) ?? parts[partAt] ?? parts[0] ?? null)
  const partOpen = $derived(parts.find((p) => p.id === into) ?? null)
  // Ready-made slides that go with a part. Anew for every part, because the same item can't be in two.
  const readyItems = (name: string): Item[] => readyFor(name).flatMap((n) => TEMPLATES.filter((t) => t.name === n)).map((t) => designItem({ id: 0, title: t.name, lyrics: pack([t.make()]), theme: null }))
  const readyOpen = $derived(partOpen ? readyItems(partOpen.name) : [])
  const readySeen = $derived(partSeen ? readyItems(partSeen.name) : [])
  const film = $derived(open_ ?? live ?? schedule[0] ?? null)
  const versesAt = (item: Item | null | undefined, at: number) => item?.together ?? (item?.verses?.[at] ? [item.verses[at]] : [])
  const versesUp = $derived(versesAt(live, liveAt))
  const versesNext = $derived(upNext ? versesAt(upNext.item, upNext.at) : after ? [after] : [])
  const passages = $derived([...(live?.kind === 'scripture' ? [live as Item] : []), ...shown.filter((i) => i.kind === 'scripture')].slice(0, 12))

  // The buttons under Live work on what is chosen, or else on what is live. The result waits in Next.
  function target() {
    const at = waiting ?? (live ? { item: schedule[stopOf(schedule, live)] ?? live, at: liveAt } : next)
    if (!at) return false
    preview = at.item
    previewAt = Math.min(at.at, at.item.slides.length - 1)
    return true
  }
  const arm = () => { if ((desk ? from : view) !== 'prepare' && preview) choose(preview, previewAt) }

  // The preacher named a verse and the operator decides: it waits in Next, and its chapter opens.
  // Never over something the operator chose, and only while the Bible is open, so no song is ever interrupted.
  function heardSure(item: Item) {
    if ((side !== 'bible' && view !== 'bible') || desk || waiting?.hand || same(item, live)) return
    choose(item, 0, false)
    bibleTab?.openAt(item.verses![0])
  }

  // Changes what is in Preview, and the same item in the schedule. What is live stays as it is until Go live.
  function change(to: Partial<Item>) {
    const was = preview!
    const now = { ...was, ...to }
    swap((i) => i === was, now)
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
      origin = item
    } catch (e) {
      problem(e)
    }
  }

  // Asks for a slide design for some words, and hands on the number of its theme.
  const dress = (words: () => [Slide, Theme | null][], at: number | null, use: (theme: number | null, slide: number | null) => unknown) =>
    designs.open(words, at, (look, slide) => use(look && themeWith(themes, look), slide))
  // The text style editor, for the look of what is in Preview or of a theme. It stays open out of sight like the slide editor.
  let styling: ComponentProps<typeof Designer>['style'] = $state.raw(undefined)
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
        ...(item.slides.length > 1 ? [{ name: `Slide ${at + 1} only`, use: (l: Layout) => { back(); return dressPreview(layoutTheme(`${name}, slide ${at + 1}`, base, l), at).then(arm) } }] : []),
        { name: item.slides.length > 1 ? `All of ${item.title}` : item.title, use: (l) => { back(); return dressPreview(layoutTheme(`${name}, own style`, base, l), null).then(arm) } },
        { name: { scripture: 'Every verse', song: 'Every song', text: 'Every text' }[kind], use: async (l) => {
          back()
          const id = layoutTheme({ scripture: 'Verses, own style', song: 'Songs, own style', text: 'Texts, own style' }[kind], base, l)
          themeFor[kind] = id
          await dressPreview(null, null) // so this one follows too
          arm()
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
    enter('style')
  }
  let styled: Song = $state.raw({ id: 0, title: '', lyrics: '', theme: null })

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

  function goLive(item: Item, at: number) {
    if (!item.slides.length) return
    if (live !== item) remember()
    shown = shown.filter((s) => !same(s, item))
    waiting = null
    const planned = stopOf(schedule, item)
    // Another part of the service: the side shows what that part needs.
    const part = parts[partOf(parts, item)]
    if (part) seen = part.id
    if (part && part.id !== partNow) side = needsBible(item, part.name) ? 'bible' : 'find'
    if (planned >= 0 || !open_ || item.kind !== 'scripture') open_ = item
    live = item
    liveAt = at
    atStop()
    liveItemTheme = $state.snapshot(themeOf(item))
    liveThemes = $state.snapshot(themes.filter((t) => item.slides.some((s) => s.look === t.name)))
    paused = false
  }

  // Opens an editor in Prepare; leave goes back to where it was opened from, also when that was in the middle of the service.
  let origin: Item | null = null // the item that is edited, when it was opened from one
  function enter(what: Work) {
    origin = null
    if (!busy) under = work
    if (!busy || view !== 'prepare') from = view
    if (what !== 'style') styling = undefined
    if (what !== 'editor') editing = null
    if (what !== 'designer') drawn = null
    work = what
    view = 'prepare'
  }
  function leave() {
    work = under
    view = from
    from = 'prepare'
    editing = drawn = null
    editingId = drawnId = 0
    styling = undefined
  }

  function edit(kind: Written, song: Song) {
    enter('editor')
    if (editing?.kind === kind && song.id && song.id === editingId) return // already open, perhaps with newer words
    editing = { kind, song }
    editingId = song.id
  }

  function design(song: Song) {
    enter('designer')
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
    // One that was not in the library yet has no number to know it by.
    swap((i) => i === origin || (i.kind === item.kind && i.song === item.song && i.title === was), item)
    if (origin) origin = item
  }

  // Ctrl+B: from anywhere, also in the middle of a song, to the Bible search.
  async function findVerse() {
    view = 'bible'
    await tick()
    document.querySelector<HTMLInputElement>('#bible .searchbar input')?.select()
  }

  // Automatic projection. A verse of the passage that is up only moves to its slide, so reading along follows by itself.
  function heardLive(item: Item, quoted: boolean) {
    if (playing) return // never interrupts a video
    if (quoted && live && live.kind !== 'scripture') return // songs quote the Bible too
    const [verse, ...more] = item.verses ?? []
    const at = more.length ? -1 : (live?.verses?.findIndex((v) => v.bible === verse.bible && v.book === verse.book && v.chapter === verse.chapter && v.verse === verse.verse) ?? -1)
    const chosen = waiting?.hand ? waiting : null // stays Next
    if (at >= 0) liveAt = at
    else goLive(item, 0)
    waiting = chosen
    if (side === 'bible') bibleTab?.openAt(verse)
  }

  function remember() {
    const was = live
    if (was) shown = [was, ...shown.filter((s) => !same(s, was))].slice(0, 20)
  }

  // Esc: takes the slide off and lifts black and logo. The alert stays until it is hidden on purpose.
  function clear() {
    remember()
    if (live) resume = { item: live, at: liveAt }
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
    ;(e.currentTarget as HTMLElement).closest<HTMLElement>('[popover]')!.hidePopover()
  }

  // Next/previous slide. A Bible passage carries on past its ends into the neighbouring verses.
  async function step(by: 1 | -1) {
    if (!live) return
    const at = liveAt + by
    if (at >= 0 && at < live.slides.length) {
      liveAt = at
      atStop()
    } else if (live.verses) {
      const edge = by > 0 ? live.verses[live.verses.length - 1] : live.verses[0]
      const v = await invoke<Verse | null>('adjacent', { verse: edge, forward: by > 0 })
      if (!v) return
      const verses = by > 0 ? [...live.verses, v] : [v, ...live.verses]
      live = { ...live, verses, slides: by > 0 ? [...live.slides, verseSlide(v)] : [verseSlide(v), ...live.slides] } // corrected ones stay corrected
      liveAt = by > 0 ? at : 0
    }
  }

  // Prepare: says what happened, because the list may be longer than the window.
  let added = $state('')
  let addedTimer = 0
  function add(item: Item, to = into) {
    if (schedule.includes(item)) return
    let part = parts.find((p) => p.id === to)
    if (!part) {
      part = newPart(parts, item.title)
      parts = [...parts, part]
      if (desk) into = part.id
    }
    // Something for the part that is on now, where nothing was: it is next.
    const wanted = !desk && !part.items.length && part.id === partNow
    parts = put(parts, item, part.id)
    if (wanted) choose(item, 0)
    say(`Added to ${part.name}`)
  }
  function say(what: string) {
    added = what
    clearTimeout(addedTimer)
    addedTimer = setTimeout(() => (added = ''), 2500)
  }
  function addPart(name: string) {
    if (!name.trim()) return
    const part = newPart(parts, name.trim())
    parts = [...parts, part]
    into = part.id
    if (!busy) work = 'home'
    requestAnimationFrame(() => document.querySelector('.parts > li:last-child')?.scrollIntoView({ block: 'nearest' }))
  }
  function renamePart(part: Part, name: string) {
    if (!name.trim() || name === part.name) return
    const now = { ...part, name: name.trim() }
    parts = parts.map((p) => (p === part ? now : p))
    // An empty part that is on now is known by its name.
    if (live && !part.items.length && live.kind === 'part' && live.title === part.name) { live = emptyOf(now); atStop() }
  }
  async function removePart(part: Part) {
    if (part.items.length && !(await ask(`Take out "${part.name}" and the ${part.items.length === 1 ? 'thing' : `${part.items.length} things`} in it?`, { title: 'Take out a part', kind: 'warning' }))) return
    const at = parts.indexOf(part)
    parts = parts.filter((p) => p !== part)
    into = (parts[at] ?? parts.at(-1))?.id ?? null
    work = 'home'
  }
  const takeOut = (item: Item) => {
    parts = parts.map((p) => (p.items.includes(item) ? { ...p, items: p.items.filter((i) => i !== item) } : p))
    if (preview === item && work === 'item') work = 'home'
  }
  function openPart(id: number) {
    into = id
    work = 'home'
  }
  function openItem(item: Item, part: Part) {
    into = part.id
    show(item, 0)
    work = 'item'
  }
  // Dragging a part, or one thing in it, to another place. By the mouse itself: Windows keeps the browser's own dragging from the app.
  let held = $state.raw<{ part: number } | { item: Item } | null>(null)
  let ghost = $state.raw({ x: 0, y: 0, name: '' })
  // Where it would land: before the part with this place, or in a part before the thing with this place.
  let mark = $state.raw<{ before: number } | { into: number; at: number } | null>(null)
  function landing(what: NonNullable<typeof held>, x: number, y: number): typeof mark {
    const under = document.elementFromPoint(x, y) as HTMLElement | null
    const row = under?.closest<HTMLElement>('[data-part]')
    if (!row) return null
    const past = (el: HTMLElement) => { const r = el.getBoundingClientRect(); return el.closest('.line') ? x > r.left + r.width / 2 : y > r.top + r.height / 2 }
    const part = +row.dataset.part!
    if ('part' in what) return { before: part + (past(row) ? 1 : 0) }
    const item = under!.closest<HTMLElement>('[data-item]')
    return { into: parts[part].id, at: item ? +item.dataset.item! + (past(item) ? 1 : 0) : parts[part].items.length }
  }
  function grab(e: PointerEvent, what: NonNullable<typeof held>, name: string) {
    if (e.button) return
    const { clientX, clientY } = e
    const moved = (m: PointerEvent) => {
      if (!held && Math.hypot(m.clientX - clientX, m.clientY - clientY) < 6) return // a shaky click is not a drag
      held = what
      ghost = { x: m.clientX, y: m.clientY, name }
      mark = landing(what, m.clientX, m.clientY)
      // Near an end of a long list it scrolls on.
      const list = document.querySelector('.parts:hover')
      if (list) { const r = list.getBoundingClientRect(); list.scrollTop += m.clientY < r.top + 36 ? -10 : m.clientY > r.bottom - 36 ? 10 : 0 }
    }
    const stop = () => {
      held = mark = null
      window.removeEventListener('pointermove', moved)
      window.removeEventListener('pointerup', let_go)
      window.removeEventListener('pointercancel', stop)
      window.removeEventListener('keydown', escape, true)
    }
    const let_go = () => {
      const to = mark
      if (held) {
        // The click that ends a drag opens nothing.
        const swallow = (c: Event) => { c.stopPropagation(); c.preventDefault() }
        window.addEventListener('click', swallow, { capture: true, once: true })
        setTimeout(() => window.removeEventListener('click', swallow, true))
        if (to && 'before' in to && 'part' in what) move(what.part, to.before > what.part ? to.before - 1 : to.before)
        if (to && 'into' in to && 'item' in what) parts = put(parts, what.item, to.into, to.at)
      }
      stop()
    }
    const escape = (k: KeyboardEvent) => { if (k.key === 'Escape' && held) { k.preventDefault(); k.stopPropagation(); stop() } }
    window.addEventListener('pointermove', moved)
    window.addEventListener('pointerup', let_go)
    window.addEventListener('pointercancel', stop)
    window.addEventListener('keydown', escape, true)
  }
  const beforePart = $derived(mark && 'before' in mark ? mark.before : -1)
  const kindIcon: Record<Item['kind'], IconName> = { scripture: 'scripture', song: 'song', text: 'text', design: 'slides', media: 'media', part: 'slides' }
  // Takes the chosen thing from an editor into Next, and goes to the service.
  function makeNext(item: Item, at: number) {
    leave()
    if (view === 'prepare') view = 'service'
    choose(item, at)
  }
  const kindName: Record<Item['kind'], string> = { scripture: 'Bible', song: 'Song', text: 'Text', design: 'Slides', media: 'Picture or video', part: '' }
  const LIBRARY: { tab: Tab; icon: IconName; name: string; about: string }[] = [
    { tab: 'scripture', icon: 'scripture', name: 'Bible passage', about: 'Verses to read together' },
    { tab: 'song', icon: 'song', name: 'Song', about: 'From your songs, or a new one' },
    { tab: 'text', icon: 'text', name: 'Announcement or sermon', about: 'Type it, paste it, or open a Word file' },
    { tab: 'design', icon: 'slides', name: 'Slides', about: 'Ready-made ones, or your own' },
    { tab: 'media', icon: 'media', name: 'Picture or video', about: 'From this computer' },
  ]
  function openLibrary(t: Tab) {
    tab = t
    preview = null
    work = 'library'
  }

  const scheduleFiles = [{ name: 'Celer service', extensions: ['schedule'] }]
  function nameOfFile(path: string) { return fileName(path).replace(/\.schedule$/, '') }

  // Every way to another service goes through here. fresh: it can be made again with one click, so it need not be kept as it is.
  function startWith(service: Part[], name: string, fresh: boolean, others = kept) {
    const old = parts.length && parts !== began ? { id: Date.now(), name: serviceName.trim() || 'Service', parts } : null
    if (old || others !== kept) {
      const now = old ? [old, ...others] : others
      try { save('services', now) } catch { return problem('There is no more room to keep services. Delete old ones under Another service first.') }
      kept = now
    }
    undo = null
    added = ''
    parts = service
    began = fresh ? service : null
    serviceName = name
    schedulePath = null
    into = parts[0]?.id ?? null
    seen = partNow = null
    stop = resume = null
    waiting = null
    open_ = null
    work = 'home'
  }

  function openKept(k: Kept) {
    startWith(k.parts, k.name, false, kept.filter((o) => o !== k))
  }
  async function deleteKept(k: Kept) {
    if (!(await ask(`Delete "${k.name}" for good? Your songs, texts and slides stay.`, { title: 'Delete a service', kind: 'warning' }))) return
    kept = kept.filter((o) => o !== k)
    save('services', kept)
    if (undo === k.id) undo = null
  }
  function reset(to: Part[]) {
    const before = kept
    startWith(to, to.length ? serviceName : '', true)
    if (kept !== before) undo = kept[0].id
  }

  async function openSchedule() {
    try {
      const path = await open({ title: 'Open a service', filters: scheduleFiles })
      if (!path) return
      const items = parseSchedule(await invoke<string>('read_schedule', { path }))
      startWith(items, nameOfFile(path), false)
      schedulePath = path
    } catch (e) {
      problem(e)
    }
  }

  async function saveSchedule(as = false) {
    try {
      const path = (!as && schedulePath) || (await chooseSave({ title: 'Save the service', defaultPath: schedulePath ?? `${serviceName.replace(/[\\/:*?"<>|]/g, '').trim() || 'Sunday'}.schedule`, filters: scheduleFiles }))
      if (!path) return
      await invoke('write_text', { path, contents: scheduleText(parts) })
      schedulePath = path
      savedNote = true
      setTimeout(() => (savedNote = false), 2000)
    } catch (e) {
      problem(e)
    }
  }
  let savedNote = $state(false)
  const undoable = $derived(kept.find((k) => k.id === undo))
  let partName = $state('')
  let guide = $state(!load('guided', false)) // how the service works, until it is put away
  let opening = $state(true) // the wordmark is drawn over the desk; it takes no clicks, so nobody has to wait

  function move(from: number, to: number) {
    if (from < 0 || to < 0 || to >= parts.length || from === to) return
    const s = [...parts]
    s.splice(to, 0, s.splice(from, 1)[0])
    parts = s
  }

  // Keyboard alternative to dragging: Alt+↑/↓ moves the focused part, or a thing within its part.
  function itemKey(e: KeyboardEvent, part: Part, at: number) {
    if (!e.altKey || (e.key !== 'ArrowUp' && e.key !== 'ArrowDown')) return
    e.preventDefault()
    e.stopPropagation()
    parts = put(parts, part.items[at], part.id, e.key === 'ArrowUp' ? Math.max(0, at - 1) : at + 2)
  }

  function rowKey(e: KeyboardEvent, i: number) {
    if (!e.altKey || (e.key !== 'ArrowUp' && e.key !== 'ArrowDown')) return
    e.preventDefault()
    e.stopPropagation() // keeps the window handler from also stepping the live slide
    const to = i + (e.key === 'ArrowUp' ? -1 : 1)
    move(i, to)
    // The row is re-created at its new place, so put focus back on it.
    requestAnimationFrame(() => document.querySelectorAll<HTMLElement>('.part-row .pick')[to]?.focus())
  }

  // Keeps the active slide scrolled into view as Live steps through a long passage.
  const follow = (active: boolean) => (node: HTMLElement) => {
    if (active) node.scrollIntoView({ block: 'nearest' })
  }

  const showing = $derived(placed.live !== 'off' && !black && (logoOn || (!!live && live.kind !== 'part')))
  const playing = $derived(isVideo((live as Item | null)?.slides[liveAt]?.media ?? ''))

  // One key each, for the hand that stays on the keyboard. True when the key was used.
  function shortcut(key: string, at: HTMLElement): boolean {
    // Space still presses a button that was reached with Tab (one that was clicked is not focus-visible), except the slides and rows themselves.
    const presses = at.closest?.('button') && at.matches(':focus-visible') && !at.closest('.rows, .tiles, .sched, .film, .line, .found-list, .said')
    // Nothing is shown from Prepare, where Next can't be seen.
    if (key === ' ' && !desk && !presses) sendNext()
    else if (key === 'arrowright' && !desk) sendNext()
    else if (key === 'arrowleft' && live && !desk) step(-1)
    else if (key === 'b') black = !black
    else if (key === 'c') clear()
    else if (key === 'l') toggleLogo()
    else if (key === '/') document.querySelector<HTMLInputElement>(desk ? '.library .pane:not([hidden]) .searchbar input' : '.aside .pane:not([hidden]) .searchbar input')?.focus()
    else return false
    return true
  }

  // Ctrl+Enter = show Next, Esc = clear, ↑↓ / Page Up, Page Down = previous/next live slide.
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
    if (e.key === 'Enter' && e.ctrlKey && !typing && !desk) sendNext()
    else if (e.key === 'Escape' && !document.querySelector(':popover-open')) clear() // Esc only closes an open box, such as the alert
    else if (e.altKey) return
    else if (!typing && live && !desk && (e.key === 'ArrowDown' || e.key === 'PageDown')) sendNext()
    else if (!typing && live && !desk && (e.key === 'ArrowUp' || e.key === 'PageUp')) step(-1)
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

{#snippet changes(item: Item)}
  <div class="buttons">
    {#if item.kind !== 'scripture' && item.kind !== 'media'}<button onclick={editPreview}><Icon name="edit" size={16} />Words</button>{/if}
    {#if item.kind !== 'design' && item.kind !== 'media'}
      <button onclick={stylePreview} title="Size, place, font and colour of the text"><Icon name="text" size={16} />Text style</button>
      <button onclick={() => dress(previewLooks, null, dressPreview)} title="Another picture and layout"><Icon name="themes" size={16} />Design</button>
    {/if}
  </div>
{/snippet}
{#snippet looked(item: Item)}
  <h2>{item.title}</h2>
  <Screen slide={item.slides[previewAt]} theme={slideTheme(item.slides[previewAt], themes, themeOf(item))} />
  {#if item.slides.length > 1}
    <div class="pager">
      <button disabled={previewAt === 0} onclick={() => previewAt--} aria-label="Slide before"><Icon name="prev" /></button>
      <span class="num muted">{previewAt + 1} of {item.slides.length}</span>
      <button disabled={previewAt === item.slides.length - 1} onclick={() => previewAt++} aria-label="Slide after"><Icon name="next" /></button>
    </div>
  {/if}
  {@render changes(item)}
{/snippet}

{#if opening}<div class="splash" aria-hidden="true" onanimationend={(e) => { if (e.target === e.currentTarget) opening = false }}><Wordmark draw /></div>{/if}

<main class="operator" class:dragging={held} style:--order="{layout.order}%" style:--library="{layout.library}%"
      style:--spoken="{layout.spoken}%" style:--now="{side === 'bible' ? layout.nowBible : layout.now}%">
  <!-- Also the title bar: held anywhere between the buttons it moves the window, and a double click maximises it. -->
  <header class="topbar" data-tauri-drag-region>
    <Wordmark small />
    <nav class="views" aria-label="Screens">
      <button aria-current={desk ? 'page' : undefined} onclick={() => { view = from = 'prepare'; into ??= partNow ?? parts[0]?.id ?? null }} title="Before the service: choose what will be shown">Prepare</button>
      <button aria-current={view === 'service' ? 'page' : undefined} onclick={() => (view = 'service')} title="During the service: show it, one after the other">Service</button>
      <button aria-current={view === 'bible' ? 'page' : undefined} onclick={findVerse} title="Any verse, quickly (Ctrl+B)">Bible</button>
    </nav>
    <!-- The tally light: red whenever the congregation can see something. It opens the choice of screens. -->
    <button class="lamp" class:onair={showing} popovertarget="more" title="Which screen the projector is, and more">
      {#if placed.live === 'off'}Projector is off{:else if black}Black{:else if logoOn}Logo{:else if live}On air{desk ? `: ${liveTitle}` : ''}{:else}Projector is on{/if}
    </button>
    <div class="outputs" role="group" aria-label="Projector controls">
      <button onclick={() => (black = !black)} aria-label="Black" aria-pressed={black} title="Turn the projector black without losing your place">Black<kbd>B</kbd></button>
      <button disabled={!live && !black && !logoOn} aria-label="Clear" onclick={clear} title="Take everything off the screen (Esc)">Clear<kbd>C</kbd></button>
      <button popovertarget="more" class:marked={logoOn || !!alert}>More</button>
    </div>
    <div id="more" class="popover" popover>
      <div class="buttons start">
        <button aria-pressed={logoOn} onclick={toggleLogo}><Icon name="logo" />{logoOn ? 'Hide the logo' : logo ? 'Show the logo' : 'Choose a logo'}<kbd>L</kbd></button>
        <button onclick={() => designer.showModal()}><Icon name="themes" />Themes</button>
      </div>
      <form onsubmit={showAlert}>
        <label>Message along the bottom of the screen
          <input bind:value={alertText} placeholder="Parent of child 42, please come to the nursery" />
        </label>
        <div class="buttons">
          <button type="button" disabled={!alert} onclick={(e) => { alert = null; (e.currentTarget.closest('[popover]') as HTMLElement).hidePopover() }}>Hide message</button>
          <button type="submit" class="primary" disabled={!alertText.trim()}>Show message</button>
        </div>
      </form>
      {@render placePicker('live', 'Projector')}
      {@render placePicker('stage', 'Stage screen, for the preacher and singers')}
      {#if screens.length < 2}<p class="muted">No second screen is connected. Plug in the projector and it appears here.</p>{/if}
    </div>
    <WindowButtons showing={showing ? (logoOn ? 'the logo' : liveTitle) : ''} />
  </header>

  <!-- Hidden instead of removed, so listening goes on while something is prepared. -->
  <div class="service" class:bible={side === 'bible' && view !== 'bible'} class:book={view === 'bible'} hidden={desk}>
    {#if parts.length}
      <ServiceLine {parts} now={partAt} next={partNext} showing={!!live && same(live, stop?.item)}
                   onpick={(i) => { seen = parts[i].id; show(parts[i].items[0] ?? emptyOf(parts[i]), 0); side = needsBible(parts[i].items[0] ?? emptyOf(parts[i]), parts[i].name) ? 'bible' : 'find' }}
                   onlive={(i) => goLive(parts[i].items[0] ?? emptyOf(parts[i]), 0)} onadd={() => { view = 'prepare'; from = 'prepare' }} ongrab={(e, i) => grab(e, { part: i }, parts[i].name)} before={beforePart} />
    {:else}
      <div class="line none"><p class="muted">The service is empty. What you add in Prepare runs along here.</p><button onclick={() => { view = from = 'prepare' }}>Prepare the service</button></div>
    {/if}
    <div class="floor">
      <Listen isLive={(i) => i.slides.length > 1 ? same(i, live) : i.title === liveTitle} isNext={(i) => same(i, upNext?.item)} onshow={show} onlive={goLive} onheard={heardLive} onsure={heardSure} onsaved={() => phrasesSaved++} />
      <Splitter bind:value={layout.spoken} min={14} max={36} reset={DEFAULT.spoken} label="Resize Listening" />
      <div class="right">
        <section class="now" aria-label="Live and next">
          <div class="pair">
            <figure class="up">
              <figcaption><span class="tag" class:onair={!!live}>On the screen</span><strong>{liveTitle || 'Nothing yet'}</strong>
                {#if live && live.slides.length > 1}<span class="muted count">{liveAt + 1} of {live.slides.length}</span>{/if}</figcaption>
              {#if !desk}<Screen slide={live?.slides[liveAt] ?? null} theme={liveTheme} {black} logo={logoOn ? logo : null} {alert} {paused} {restarts} video="muted" />{/if}
              {#if live?.kind === 'part'}<p class="nothing">Nothing to show in this part. The church sees a black screen.</p>{/if}
              {#if live && placed.live === 'off'}
                <div class="off"><span>The projector is off, so nobody sees this.</span><button popovertarget="more">Turn it on</button></div>
              {/if}
              {#if guide && !live && !black && !logoOn}
                <div class="guide-box"><p><strong>Click anything</strong> and it waits in Next.</p><p><strong>Press Space</strong> and the church sees it.</p><p>Red is on the screen. Amber is next.</p>
                  <button onclick={() => { guide = false; save('guided', true) }}>I understand</button></div>
              {/if}
            </figure>
            <figure class="soon">
              <figcaption><span class="tag">Next</span><strong>{next?.title ?? 'Nothing'}</strong>
                {#if waiting}<button onclick={() => (waiting = null)} aria-label="Take {waiting.item.title} out of Next" title="Not this one"><Icon name="x" size={16} /></button>{/if}</figcaption>
              <Screen small slide={next?.slide ?? null} theme={next?.theme} />
              {#if next?.item.kind === 'part'}<p class="nothing">Nothing added yet</p>{/if}
            </figure>
          </div>
          {#if playing}
            <div class="buttons">
              <button onclick={() => (paused = !paused)}><Icon name={paused ? 'play' : 'pause'} />{paused ? 'Play' : 'Pause'}</button>
              <button onclick={() => restarts++}><Icon name="restart" />Restart</button>
            </div>
          {/if}
          {#if partSeen}
            <!-- What is in this part, and the place to put something in while the service runs. -->
            <div class="inside" role="group" aria-label="In {partSeen.name}">
              <strong>{partSeen.name}</strong>
              {#each partSeen.items as item (item)}
                <button class:here={same(item, film)} onclick={() => show(item, 0)} title="Click: it waits in Next"><Icon name={kindIcon[item.kind]} size={17} />{item.title}</button>
              {/each}
              <button class="plus" onclick={addHere} title="Find something to show in {partSeen.name}"><Icon name="plus" size={17} />Add{partSeen.items.length ? '' : ' something'}</button>
              {#if added}<span class="muted" role="status">{added}</span>{/if}
            </div>
          {/if}
          {#if film && film.kind !== 'part'}
            <ol class="film" aria-label="Slides of {film.title}">
              {#each film.slides as s, i}
                {@const on = same(film, live) && i === liveAt}
                {@const soon = !on && !!upNext && same(upNext.item, film) && upNext.at === i}
                <li><button class:on class:soon aria-current={on} title="Click to make it next, double-click to put it up" onclick={() => show(film, i)} ondblclick={() => goLive(film, i)} {@attach follow(on)}>
                  {#if side !== 'bible'}<Screen small slide={s} theme={slideTheme(s, themes, themeOf(film))} />{/if}
                  <span class="words">{side === 'bible' ? s.text.split('\n')[0] || fileName(s.media ?? '') : s.label || s.caption || i + 1}</span>
                </button></li>
              {/each}
            </ol>
          {/if}
          <div class="send">
            <button disabled={!live || (liveAt === 0 && !live.verses)} onclick={() => step(-1)} title="The slide before (← or ↑)"><Icon name="prev" />Back</button>
            <button class="primary go" disabled={!next} onclick={sendNext} title="Space, → or ↓">Show next<kbd>Space</kbd></button>
            {#if ['song', 'text', 'design', 'scripture'].includes((waiting?.item ?? live)?.kind ?? '')}<button popovertarget="change" title="Change the words or the look"><Icon name="edit" />Change</button>{/if}
          </div>
          <!-- What is changed is the item in Next, or else the one on the screen. -->
          {#if waiting ?? live}
            {@const item = (waiting?.item ?? live)!}
            <div id="change" class="popover menu" popover>
              <p class="muted">Change {item.title}</p>
              {#if item.kind !== 'scripture'}<button onclick={(e) => { hide(e); if (target()) editPreview() }}><Icon name="edit" /><span><strong>The words</strong>Correct or add words</span></button>{/if}
              {#if item.kind !== 'design'}
                <button onclick={(e) => { hide(e); if (target()) stylePreview() }}><Icon name="text" /><span><strong>How the text looks</strong>Size, place, font and colour</span></button>
                <button onclick={(e) => { hide(e); if (target()) dress(previewLooks, null, async (t, s) => { await dressPreview(t, s); arm() }) }}><Icon name="themes" /><span><strong>The design</strong>Another picture and layout</span></button>
              {/if}
            </div>
          {/if}
        </section>
        <!-- Each side remembers its own width. -->
        {#if side === 'bible'}<Splitter bind:value={layout.nowBible} min={36} max={70} reset={DEFAULT.nowBible} label="Resize the Bible" />
        {:else}<Splitter bind:value={layout.now} min={50} max={82} reset={DEFAULT.now} label="Resize the search" />{/if}
        <aside class="aside" aria-label="Find">
          <div class="which" role="group" aria-label="Find in">
            <button aria-pressed={side === 'bible'} onclick={() => (side = 'bible')} title="Ctrl+B">Bible</button>
            <button aria-pressed={side === 'find'} onclick={() => (side = 'find')}>Find anything</button>
          </div>
          <!-- Mounted anew when coming back from Prepare, so both use the Bible that was chosen last. -->
          {#if !desk}
            <div class="pane" id="bible" hidden={side !== 'bible' && view !== 'bible'}><ScriptureTab bind:this={bibleTab} wide={view === 'bible'} onsend={sendNext} onadd={(item) => add(item, partSeen?.id ?? null)} addTo={partSeen?.name ?? ''} onshow={show} onlive={goLive} up={versesUp} soon={versesNext} used={passages} /></div>
            <div class="pane" hidden={side !== 'find' || view === 'bible'}><Find ready={readySeen} addTo={partSeen?.name ?? 'the service'} lately={shown.filter((i) => i.kind !== 'part')} saved={wordsSaved} look={(item, slide) => slideTheme(slide, themes, themeOf(item))} onshow={show} onlive={goLive}
              onadd={(item) => add(item, partSeen?.id ?? null)} /></div>
          {/if}
        </aside>
      </div>
    </div>
  </div>

  <!-- Prepare: on the left what the church will see, in order; on the right one thing at a time. -->
  <div class="prepare" class:busy hidden={!desk}>
    <section class="order" aria-label="Order of service" hidden={busy}>
      <input class="name" bind:value={serviceName} placeholder="This service" aria-label="Name of this service" title="Click to name this service" />
      <div class="switch">
        <button aria-pressed={work === 'services'} onclick={() => (work = work === 'services' ? 'home' : 'services')}>Another service</button>
        <button disabled={!parts.length} popovertarget="reset">Reset</button>
      </div>
      <p class="muted" role="status">{added || (undoable ? 'The one before is kept.' : parts.length ? 'Drag a part to move it' : 'Nothing in it yet')}{#if undoable && !added}<button class="undo" onclick={() => openKept(undoable!)}>Undo</button>{/if}</p>
      <div id="reset" class="popover menu" popover>
        <button disabled={!parts.some((p) => p.items.length)} onclick={(e) => { hide(e); reset(parts.map((p) => ({ ...p, items: [] }))) }}><span><strong>Empty every part</strong>Keeps the order, takes out what is in it</span></button>
        <button onclick={(e) => { hide(e); reset([]) }}><span><strong>Start from nothing</strong>Takes out the parts as well</span></button>
      </div>
      <ol class="parts">
        {#each parts as part, i (part.id)}
          <li data-part={i} class:open={part.id === into} class:onair={live && part.id === partNow} class:held={held && 'part' in held && held.part === i}
              class:land={beforePart === i} class:land-after={beforePart === parts.length && i === parts.length - 1} class:into={mark && 'into' in mark && mark.into === part.id}>
            <div class="part-row">
              <button class="pick" aria-current={part.id === into && work === 'home' ? 'true' : undefined} onclick={() => openPart(part.id)} onkeydown={(e) => rowKey(e, i)}
                      onpointerdown={(e) => grab(e, { part: i }, part.name)} title="Click to see or fill it. Drag, or Alt+↑/↓, to move it">
                <Icon name="move" size={18} /><span class="num n">{i + 1}</span><strong>{part.name}</strong>
              </button>
              <button class="remove" onclick={() => openPart(part.id)} aria-label="Add to {part.name}" title="Add to {part.name}"><Icon name="plus" size={18} /></button>
            </div>
            {#if part.items.length}
              <ul>
                {#each part.items as item, k (item)}
                  {@const lands = mark && 'into' in mark && mark.into === part.id ? mark.at : -1}
                  <li data-item={k} class:held={held && 'item' in held && held.item === item} class:land={lands === k} class:land-after={lands === part.items.length && k === part.items.length - 1}>
                    <button class="pick" aria-current={work === 'item' && item === preview ? 'true' : undefined} onclick={() => openItem(item, part)} onkeydown={(e) => itemKey(e, part, k)} onpointerdown={(e) => grab(e, { item }, item.title)}><Icon name={kindIcon[item.kind]} size={17} /><span class="grow">{item.title}</span></button>
                    <button class="remove" onclick={() => takeOut(item)} aria-label="Take {item.title} out" title="Take it out"><Icon name="x" size={16} /></button>
                  </li>
                {/each}
              </ul>
            {/if}
          </li>
        {/each}
      </ol>
      <div class="end">
        <form onsubmit={(e) => { e.preventDefault(); addPart(partName); partName = '' }}>
          <input bind:value={partName} list="part-names" placeholder="Add a part, such as Choir" aria-label="Name of a new part" />
          <button type="submit" disabled={!partName.trim()} aria-label="Add the part"><Icon name="plus" /></button>
          <datalist id="part-names">{#each PART_NAMES.filter((n) => !parts.some((p) => p.name === n)) as n}<option value={n}></option>{/each}</datalist>
        </form>
        <button class="primary" disabled={!parts.length} onclick={() => (view = 'service')}>{live ? 'Back to the service' : 'Go to the service'}<Icon name="next" /></button>
      </div>
    </section>
    {#if !busy}<Splitter bind:value={layout.order} min={20} max={45} reset={DEFAULT.order} label="Resize the order of service" />{/if}

    <div class="work">
      {#if work === 'services' || (work === 'home' && !parts.length)}
        <section class="home" aria-label="Services">
          {#if kept.length}
            <h1>Services you prepared</h1>
            <ul class="kept">
              {#each kept as k (k.id)}
                {@const things = k.parts.reduce((n, p) => n + p.items.length, 0)}
                <li>
                  <button class="pick" onclick={() => openKept(k)} title="Open it. The service on the left takes its place here."><strong>{k.name}</strong>
                    <span class="muted">{k.parts.length} {k.parts.length === 1 ? 'part' : 'parts'}, {things} {things === 1 ? 'thing' : 'things'} to show</span>
                    <span class="muted">Put away {new Date(k.id).toLocaleDateString(undefined, { weekday: 'short', day: 'numeric', month: 'short' })}</span></button>
                  <button onclick={() => deleteKept(k)} aria-label="Delete {k.name}" title="Delete it"><Icon name="delete" /></button>
                </li>
              {/each}
            </ul>
          {/if}
          <h1>{kept.length || parts.length ? 'Start a new one' : 'How does your service go?'}</h1>
          <p class="muted">{parts.length ? 'The service on the left is kept, and you can come back to it here.' : 'Start from one of these. You can change every part afterwards.'}</p>
          <div class="orders">
            {#each ORDERS as order}
              <button onclick={() => startWith(order.parts.reduce<Part[]>((all, name) => [...all, newPart(all, name)], []), order.name, true)}>
                <strong>{order.name}</strong>
                <span class="steps-in">{#each order.parts as name}<span>{name}</span>{/each}</span>
              </button>
            {/each}
          </div>
          {#if !parts.length}<p class="muted">Or type the first part at the bottom left.</p>{/if}
          <div class="files"><button onclick={openSchedule}>Open a file</button>
            {#if parts.length}<button onclick={() => saveSchedule(true)}>Save this service as a file</button>{/if}
            <span class="muted" role="status">{savedNote ? 'Saved' : 'A file takes a service to another computer.'}</span></div>
        </section>
      {:else if work === 'home' && partOpen}
        <section class="part-view" aria-label={partOpen.name}>
          <header class="work-head">
            {#key partOpen.id}<input class="name" value={partOpen.name} onchange={(e) => renamePart(partOpen!, e.currentTarget.value)} aria-label="Name of this part" />{/key}
            <button disabled={parts[0] === partOpen} onclick={() => move(parts.indexOf(partOpen!), parts.indexOf(partOpen!) - 1)} aria-label="Earlier" title="Earlier in the service"><Icon name="up" /></button>
            <button disabled={parts.at(-1) === partOpen} onclick={() => move(parts.indexOf(partOpen!), parts.indexOf(partOpen!) + 1)} aria-label="Later" title="Later in the service"><Icon name="down" /></button>
            <button onclick={() => removePart(partOpen!)}><Icon name="delete" />Take out</button>
          </header>
          <div class="scroll">
            {#if partOpen.items.length}
              <ol class="tiles">
                {#each partOpen.items as item (item)}
                  <li class="design-tile"><button class="mini" onclick={() => openItem(item, partOpen!)}>
                    <Screen small slide={item.slides[0]} theme={slideTheme(item.slides[0], themes, themeOf(item))} />
                    <span class="strip"><Icon name={kindIcon[item.kind]} size={17} /><span class="grow">{item.title}</span>{#if item.slides.length > 1}<span class="muted">{item.slides.length}</span>{/if}</span></button>
                    <button class="open" onclick={() => takeOut(item)} aria-label="Take {item.title} out" title="Take it out"><Icon name="x" size={16} /></button></li>
                {/each}
              </ol>
            {:else}
              <p class="lead">What should the church see during {partOpen.name}? You can leave it empty, or add something while the service runs.</p>
            {/if}
            {#if readyOpen.some((r) => !partOpen!.items.some((i) => same(i, r)))}
              <h3>Ready for this, one click</h3>
              <ul class="tiles">
                {#each readyOpen.filter((r) => !partOpen!.items.some((i) => same(i, r))) as item (item.title)}
                  <li><button class="mini" onclick={() => add(item)} title="Add to {partOpen.name}"><Screen small slide={item.slides[0]} /><span class="strip"><Icon name="plus" size={17} /><span class="grow">{item.title}</span></span></button></li>
                {/each}
              </ul>
            {/if}
            <h3>{partOpen.items.length || readyOpen.length ? 'Or add' : 'Add'}</h3>
            <div class="doors">
              {#each LIBRARY as { tab: t, icon, name, about }}
                <button onclick={() => openLibrary(t)}><Icon name={icon} size={26} /><span><strong>{name}</strong><span class="muted">{about}</span></span></button>
              {/each}
              <button onclick={() => openLibrary('sermons')}><Icon name="mic" size={26} /><span><strong>Sermons you listened to</strong><span class="muted">Read them, or make slides from them</span></span></button>
            </div>
          </div>
        </section>
      {:else if work === 'home'}
        <section class="home"><p class="lead">Choose a part on the left.</p></section>
      {/if}

      <div class="library-box" hidden={work !== 'library'}>
        <header class="work-head"><button onclick={() => (work = 'home')}><Icon name="prev" />{partOpen?.name ?? 'Back'}</button><h1>{LIBRARY.find((l) => l.tab === tab)?.name ?? 'Sermons you listened to'}</h1></header>
        <div class="bench" class:alone={tab === 'sermons'}>
          <section class="library" aria-label="Library">
            <!-- Hidden instead of removed so each keeps its search and typed text; the Bible is made anew, to use the one chosen last. -->
            {#if desk}<div class="pane" id="scripture-tab" hidden={tab !== 'scripture'}><ScriptureTab onshow={show} onlive={(item) => add(item)} /></div>{/if}
            <div class="pane" hidden={tab !== 'song'}><WordsTab kind="song" saved={wordsSaved} editing={0} onshow={show} onlive={(item) => add(item)} onedit={(s) => edit('song', s)} /></div>
            <div class="pane" hidden={tab !== 'text'}><WordsTab kind="text" saved={wordsSaved} editing={0} onshow={show} onlive={(item) => add(item)} onedit={(s) => edit('text', s)} /></div>
            <div class="pane" hidden={tab !== 'design'}><SlidesTab saved={wordsSaved} editing={0} onshow={show} onlive={(item) => add(item)} onedit={design} /></div>
            <div class="pane" hidden={tab !== 'media'}><MediaTab onshow={show} onlive={(item) => add(item)} onlogo={(p) => { logo = p; logoOn = false }} /></div>
            <div class="pane" hidden={tab !== 'sermons'}><SermonsTab active={tab === 'sermons'} saved={phrasesSaved} onslides={(title, words) => { tab = 'text'; edit('text', { id: 0, title, lyrics: slidesFrom(words), theme: null }) }} /></div>
          </section>
          {#if tab !== 'sermons'}
            <Splitter bind:value={layout.library} min={35} max={75} reset={DEFAULT.library} label="Resize the library" />
            <section class="chosen" aria-label="Chosen">
              {#if preview}
                {@render looked(preview)}
                <button class="primary go" disabled={schedule.includes(preview)} onclick={() => add(preview!)}>{#if schedule.includes(preview)}In the service{:else}<Icon name="plus" />Add to {partOpen?.name ?? 'the service'}{/if}</button>
              {:else}
                <p class="empty">Click one on the left to see it here. Then add it to {partOpen?.name ?? 'the service'}.</p>
              {/if}
            </section>
          {/if}
        </div>
      </div>

      {#if work === 'item' && preview}
        <section class="item-box" aria-label={preview.title}>
          <header class="work-head">{#if partOpen}<button onclick={() => (work = 'home')}><Icon name="prev" />{partOpen.name}</button>{/if}<h1>{preview.title}</h1><span class="muted grow">{kindName[preview.kind]}</span>{@render changes(preview)}</header>
          <ol class="tiles" aria-label="Slides">
            {#each preview.slides as s, i}
              <li><button class="mini" class:here={i === previewAt && preview.slides.length > 1} aria-current={i === previewAt} onclick={() => (previewAt = i)}>
                <Screen small slide={s} theme={slideTheme(s, themes, themeOf(preview))} /><span class="strip">{s.label || s.caption || i + 1}</span></button></li>
            {/each}
          </ol>
        </section>
      {/if}

      {#if editing}
        <div class="editor-box">
          {#key editing}
            <Editor bind:this={editor} {...editing} {themes} {themeOf} onshow={makeNext} scheduled={!!editingId && schedule.some((i) => i.kind === editing?.kind && i.song === editingId)}
                    onsaved={written} oncopy={(s) => edit(editing!.kind, s)} ondesign={design} ondress={dress} onschedule={(item) => add(item)} onclose={leave}
                    ondeleted={() => { wordsSaved++; leave() }} />
          {/key}
        </div>
      {/if}
      {#if drawn}
        <div class="designer-box">
          {#key drawn}
            <Designer song={drawn} scheduled={!!drawnId && schedule.some((i) => i.kind === 'design' && i.song === drawnId)} onsaved={written} onshow={makeNext}
                      oncopy={design} ondress={(...chosen) => designs.open(...chosen)} onschedule={(item) => add(item)} onclose={leave} ondeleted={() => { wordsSaved++; leave() }} />
          {/key}
        </div>
      {/if}
      {#if styling}
        <div class="designer-box">
          {#key styling}
            <Designer style={styling} song={styled} scheduled={false} onshow={() => {}} onsaved={() => {}} oncopy={() => {}} ondress={() => {}} onschedule={() => {}} ondeleted={() => {}} onclose={leave} />
          {/key}
        </div>
      {/if}
    </div>
  </div>

  {#if held}<div class="ghost" style:left="{ghost.x}px" style:top="{ghost.y}px">{ghost.name}</div>{/if}
  <Designs bind:this={designs} />

  <!-- The whole window, so the slide being designed is large. What is live keeps its own copy of its theme. -->
  <dialog class="designer" bind:this={designer} aria-labelledby="themes-h">
    <header class="topbar"><h2 id="themes-h">Themes</h2><span class="muted">Changes are kept as you make them. What is live now does not change.</span>
      <button class="primary" onclick={() => designer.close()}>Done</button></header>
    <ThemesTab bind:themes bind:themeFor onstyle={styleTheme} />
  </dialog>
</main>
