// Verse mirrors the Rust `Verse` in src-tauri/src/bible.rs, Song mirrors songs.rs; Slide and Output mirror src-tauri/src/lib.rs.
export type Verse = { bible?: string; book: number; book_name: string; chapter: number; verse: number; text: string }
export type Song = { id: number; title: string; lyrics: string }
// caption is shown on the screen under the text; label is for the operator and stage only ("Chorus"); media is a file path.
export type Slide = { text: string; caption: string; label?: string; media?: string }
// How slides look on the projector; the fields are explained on the Rust `Theme`. size = largest text size, in % of the screen's width.
export type Theme = {
  id: number; name: string; font: string; weight: number; size: number; color: string
  background: string; picture: string | null; dim: number; align: 'left' | 'center'; place: 'top' | 'center' | 'bottom'
}
export type Output = {
  slide: Slide | null; next: Slide | null; black: boolean; logo: string | null; alert: string | null
  theme: Theme | null; paused: boolean; restarts: number
}

// One entry in the schedule: a passage, a song, an announcement, a picture or a video. Its slides are shown one at a time.
// `verses` is kept for scripture so a live passage can run on past its last verse; `song` so the library can find it again.
export type Item = { kind: 'scripture' | 'song' | 'text' | 'media'; title: string; slides: Slide[]; verses?: Verse[]; song?: number }

export const ref = (v: Verse) => `${v.book_name} ${v.chapter}:${v.verse}`
export const verseSlide = (v: Verse): Slide => ({ text: v.text, caption: ref(v) })

export function scriptureItem(verses: Verse[]): Item {
  const first = verses[0], last = verses[verses.length - 1]
  const title = verses.length === 1 ? ref(first)
    : first.book === last.book ? `${ref(first)}–${last.chapter === first.chapter ? '' : last.chapter + ':'}${last.verse}`
    : `${ref(first)} – ${ref(last)}`
  return { kind: 'scripture', title, slides: verses.map(verseSlide), verses }
}

const blocks = (body: string) => body.split(/\n\s*\n/).map((t) => t.trim()).filter(Boolean)

// An announcement or any typed text: a blank line starts a new slide.
export function textItem(title: string, body: string): Item {
  return { kind: 'text', title: title.trim() || 'Announcement', slides: blocks(body).map((text) => ({ text, caption: '' })) }
}

// A first line like "Chorus", "Verse 2", "[Bridge]" or "Pre-chorus:" names the section instead of being sung.
const SECTION = /^\[?\s*((?:pre-?\s?)?chorus|verse|bridge|refrain|tag|intro|outro|ending|interlude|vamp)\s*\d*\s*\]?:?$/i

// A song: a blank line starts a new slide; a section name on its own first line becomes the slide's label.
export function songItem(song: Song): Item {
  const slides = blocks(song.lyrics).map((block): Slide => {
    const [first, ...rest] = block.split('\n')
    const named = SECTION.test(first.trim()) && rest.length > 0
    const label = named ? first.trim().replace(/^\[|\]$|:$/g, '').trim() : undefined
    return { text: named ? rest.join('\n').trim() : block, caption: '', label }
  })
  return { kind: 'song', title: song.title.trim() || 'Untitled song', slides, song: song.id }
}

const VIDEO = /\.(mp4|webm|mov|m4v|mkv|ogv)$/i
export const isVideo = (path: string) => VIDEO.test(path)
export const fileName = (path: string) => path.split(/[\\/]/).pop() ?? path

// A picture or video: one full-screen slide with no text.
export const mediaItem = (path: string): Item =>
  ({ kind: 'media', title: fileName(path), slides: [{ text: '', caption: '', media: path }] })

// Largest text size, in % of a 16:9 screen's width and at most `max`, at which this text fits on the screen.
// The text area is 92% wide and 42% (of the width) high, which leaves room for the caption and an alert;
// a letter is about 0.56 as wide as the text size and a line 1.3 times as high.
export function fit(text: string, max = 6): number {
  const lines = text.split('\n')
  for (let size = max; size > 1; size -= 0.1) {
    // Two letters less per line than fit exactly, because lines break between words.
    const perLine = 92 / (size * 0.56) - 2
    const rows = lines.reduce((sum, line) => sum + Math.max(1, Math.ceil(line.length / perLine)), 0)
    if (rows * size * 1.3 <= 42) return size
  }
  return 1
}

// A schedule file is the list of items as JSON. Anything else is refused, so a wrong file can't break the desk mid-service.
export const scheduleText = (items: Item[]) => JSON.stringify({ churchPresenterSchedule: 1, items }, null, 1)

export function parseSchedule(text: string): Item[] {
  let items: unknown
  try {
    const file = JSON.parse(text)
    if (file.churchPresenterSchedule === 1) items = file.items
  } catch { /* not JSON: refused below */ }
  const ok = Array.isArray(items) && items.every((i) =>
    ['scripture', 'song', 'text', 'media'].includes(i?.kind) && typeof i.title === 'string' && Array.isArray(i.slides) && i.slides.length > 0 &&
    i.slides.every((s: Slide) => typeof s?.text === 'string' && typeof s.caption === 'string'))
  if (!ok) throw new Error('This file is not a Church Presenter schedule.')
  return items as Item[]
}

// Where each output window goes: 'off', 'window', or a screen's name.
export type ScreenInfo = { name: string; width: number; height: number; operator: boolean }
export type Placement = { live: string; stage: string }

// Keeps the saved choice while that screen is still connected. Otherwise the projector gets the first spare screen and the
// stage the second. The operator's own screen is never used: a full-screen output would cover the desk.
export function placement(saved: Partial<Placement>, screens: ScreenInfo[]): Placement {
  const spare = screens.filter((s) => !s.operator).map((s) => s.name)
  const usable = (to?: string) => (to === 'off' || to === 'window' || spare.includes(to!) ? to : undefined)
  const live = usable(saved.live) ?? spare.find((s) => s !== usable(saved.stage)) ?? 'off'
  return { live, stage: usable(saved.stage) ?? spare.find((s) => s !== live) ?? 'off' }
}
