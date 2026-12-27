import type { Box, Layout, Design, Part } from './design.ts'

// Verse mirrors the Rust `Verse` in src-tauri/src/bible.rs, Song mirrors songs.rs; Slide and Output mirror src-tauri/src/lib.rs.
export type Verse = { bible?: string; book: number; book_name: string; chapter: number; verse: number; text: string; also?: Also | null }
export type Also = { bible: string; book_name: string; text: string } // the same verse in a second language
// theme: its own look, or null for the theme chosen for its kind. Announcements are kept the same way as songs.
export type Song = { id: number; title: string; lyrics: string; theme: number | null }
// also is the same words in a second language; caption is shown on the screen under the text; note is the Bible or the song it is from, for themes with a brush stroke; label is for the operator and stage only ("Chorus"); media is a file path;
// design is a slide laid out by hand, whose words are in text too; look is the name of the theme only this slide has.
export type Slide = { text: string; caption: string; also?: string; label?: string; note?: string; media?: string; design?: Design; look?: string }
// How slides look on the projector; the fields are explained on the Rust `Theme`. size = largest text size, in % of the screen's width.
export type Theme = {
  id: number; name: string; font: string; weight: number; size: number; color: string
  background: string; picture: string | null; dim: number; align: 'left' | 'center' | 'right'; place: 'top' | 'center' | 'bottom'
  brush?: boolean // the Celer look: the reference above the verse, a brush stroke, and the note at the bottom
  layout?: Layout // made in the text style editor: a whole slide with places for the words; the fields above are then not used
  parts?: Part[]; room?: Box // made from a slide design: its shapes and pictures, and the space they leave for the words
}
export type Output = {
  slide: Slide | null; next: Slide | null; black: boolean; logo: string | null; alert: string | null
  theme: Theme | null; paused: boolean; restarts: number
}

// One entry in the schedule: a passage, a song, an announcement, a picture, a video or slides laid out by hand. Its slides are shown one at a time.
// `together`: several verses on one slide. `verses` is kept for scripture so a live passage can run on past its last verse; `song` is the number of a song or text in its library.
// 'part' is a part of the service with nothing to show (service.ts); it is never saved.
export type Item = { kind: 'scripture' | 'song' | 'text' | 'media' | 'design' | 'part'; title: string; slides: Slide[]; verses?: Verse[]; together?: Verse[]; song?: number; theme?: number }
export type Written = 'song' | 'text' // the kinds that are typed in the editor

export const ref = (v: Verse) => `${v.book_name} ${v.chapter}:${v.verse}`
// Filled when the app starts, because a verse only has the Bible's id.
export const bibleNames: Record<string, string> = {}
const noteOf = (v: Verse) => {
  const names = [v.bible, v.also?.bible].flatMap((id) => bibleNames[id ?? ''] ?? [])
  return names.length ? { note: names.join(', ') } : {}
}
export const verseSlide = (v: Verse): Slide => ({
  ...(v.also ? { text: v.text, also: v.also.text, caption: `${ref(v)} (${ref({ ...v, ...v.also })})` } : { text: v.text, caption: ref(v) }), ...noteOf(v),
})

// Any verses by their shortest name: "Romans 8:28", "Romans 8:28–30, 35", "John 3:16; Romans 8:28".
export function versesTitle(verses: Verse[]): string {
  const next = (a: Verse, b: Verse) => a.book === b.book && ((a.chapter === b.chapter && b.verse === a.verse + 1) || (b.chapter === a.chapter + 1 && b.verse === 1))
  const runs = verses.reduce<Verse[][]>((all, v) => (all.length && next(all.at(-1)!.at(-1)!, v) ? [...all.slice(0, -1), [...all.at(-1)!, v]] : [...all, [v]]), [])
  return runs.map((run, i) => {
    const from = run[0], to = run.at(-1)!, before = runs[i - 1]?.at(-1)
    const near = before && before.book === from.book && before.chapter === from.chapter
    return (near ? `, ${from.verse}` : (i ? '; ' : '') + ref(from)) + (run.length > 1 ? `–${to.chapter === from.chapter ? '' : to.chapter + ':'}${to.verse}` : '')
  }).join('')
}

// Verses that were chosen one by one: together on one slide, each with its number or reference, or each on its own.
export function selectionItem(verses: Verse[], together: boolean): Item {
  if (verses.length === 1) return scriptureItem(verses)
  const title = versesTitle(verses)
  if (!together) return { ...scriptureItem(verses), title }
  const near = verses.every((v) => v.book === verses[0].book && v.chapter === verses[0].chapter)
  const text = verses.map((v) => `${near ? v.verse : ref(v)} ${v.text}`).join('\n')
  const also = verses.every((v) => v.also) ? { also: verses.map((v) => `${near ? v.verse : ref({ ...v, ...v.also })} ${v.also!.text}`).join('\n') } : {}
  return { kind: 'scripture', title, slides: [{ text, ...also, caption: title, ...noteOf(verses[0]) }], together: verses }
}

export function scriptureItem(verses: Verse[]): Item {
  const first = verses[0], last = verses[verses.length - 1]
  const title = verses.length === 1 ? ref(first)
    : first.book === last.book ? `${ref(first)}–${last.chapter === first.chapter ? '' : last.chapter + ':'}${last.verse}`
    : `${ref(first)} – ${ref(last)}`
  return { kind: 'scripture', title, slides: verses.map(verseSlide), verses }
}

// The slides in typed words and where each one is: a blank line starts a new slide.
export function blocks(body: string) {
  const found: { text: string; start: number; end: number }[] = []
  let from = 0
  for (const part of body.split(/(\n\s*\n)/)) {
    const text = part.trim()
    const start = from + part.length - part.trimStart().length
    if (text) found.push({ text, start, end: start + text.length })
    from += part.length
  }
  return found
}

// A first line "[design: Harvest]" gives one slide a look of its own. In the words, so it stays with them when slides are moved, cut or copied.
const LOOK = /^\[design: (.+)\][^\S\n]*(?:\n|$)/i
export function lookIn(block: string): { look?: string; text: string } {
  const found = block.match(LOOK)
  return found ? { look: found[1], text: block.slice(found[0].length).trim() } : { text: block }
}

// The words with another look for one slide, or, when at is null, with no slide that has its own.
export function setLook(words: string, at: number | null, look: string | null): string {
  // From the last slide to the first, so the places of the others stay right.
  return blocks(words).reduceRight((all, b, i) => {
    if (at !== null && i !== at) return all
    return all.slice(0, b.start) + (look ? `[design: ${look}]\n` : '') + lookIn(b.text).text + all.slice(b.end)
  }, words)
}
export const themeFor = (slide: Slide | undefined, themes: Theme[], other: Theme | null) => themes.find((t) => t.name === slide?.look) ?? other

const ownTheme = (song: Song) => (song.theme === null ? {} : { theme: song.theme })

// A last line that starts with a long dash says where the words are from. It is shown small under them.
export function captionOf(slide: string): { text: string; caption: string } | null {
  const [, text, caption] = slide.match(/^([\s\S]*\S)\s*\n\s*—\s*(\S.*)$/) ?? []
  return caption ? { text, caption } : null
}

// An announcement, sermon points or any other typed text.
export function textItem(text: Song): Item {
  const slides = blocks(text.lyrics).map((b): Slide => {
    const { look, text } = lookIn(b.text)
    return { ...(captionOf(text) ?? { text, caption: '' }), ...(look && { look }) }
  })
  return { kind: 'text', title: text.title.trim() || 'Announcement', slides, song: text.id, ...ownTheme(text) }
}

// A first line like "Chorus", "Verse 2", "[Bridge]" or "Pre-chorus:" names the section instead of being sung.
const SECTION = /^\[?\s*((?:pre-?\s?)?chorus|verse|bridge|refrain|tag|intro|outro|ending|interlude|vamp)\s*\d*\s*\]?:?$/i

const isNamed = (block: string) => {
  const [first, ...rest] = block.split('\n')
  return SECTION.test(first.trim()) && rest.length > 0
}

// A song: a section name on its own first line becomes the slide's label.
export function songItem(song: Song): Item {
  const slides = blocks(song.lyrics).map((b): Slide => {
    const { look, text: block } = lookIn(b.text)
    const [first, ...rest] = block.split('\n')
    const named = isNamed(block)
    const label = named ? first.trim().replace(/^\[|\]$|:$/g, '').trim() : undefined
    return { text: named ? rest.join('\n').trim() : block, caption: '', label, ...(look && { look }), ...(song.title.trim() && { note: song.title.trim() }) }
  })
  return { kind: 'song', title: song.title.trim() || 'Untitled song', slides, song: song.id, ...ownTheme(song) }
}

export const writtenItem = (kind: Written, song: Song) => (kind === 'song' ? songItem(song) : textItem(song))

// The Verse, Chorus and Bridge buttons: names the slide the cursor is in, or starts the next slide when it already has a name.
export function nameSlide(lyrics: string, cursor: number, section: string): { at: number; insert: string } {
  // A slide's name goes under the line with its design.
  const all = blocks(lyrics).map((b) => ({ ...b, own: lookIn(b.text) })).map((b) => ({ start: b.own.look ? b.end - b.own.text.length : b.start, end: b.end, text: b.own.text, from: b.start }))
  const name = section === 'Verse' ? `Verse ${all.filter((b) => /^\[?\s*verse/i.test(b.text) && isNamed(b.text)).length + 1}` : section
  const here = all.find((b) => b.from <= cursor && cursor <= b.end)
  if (here && !isNamed(here.text) && !SECTION.test(here.text)) return { at: here.start, insert: name + '\n' }
  const at = here?.end ?? cursor
  const before = lyrics.slice(0, at)
  const gap = !before.trim() || /\n\s*\n$/.test(before) ? '' : before.endsWith('\n') ? '\n' : '\n\n'
  return { at, insert: gap + name + '\n' }
}

// Cuts slides that have more than `most` lines; every part keeps the design and the name of its section.
export function splitSlides(kind: Written, words: string, most: number): string {
  return blocks(words).flatMap((b) => {
    const { look, text } = lookIn(b.text)
    if (kind === 'text' && captionOf(text)) return [b.text] // a verse stays whole, with its reference
    const lines = text.split('\n')
    const name = kind === 'song' && isNamed(text) ? [lines.shift()!] : []
    const parts: string[] = []
    for (let i = 0; i < lines.length; i += most) parts.push([...(look ? [`[design: ${look}]`] : []), ...name, ...lines.slice(i, i + most)].join('\n'))
    return parts
  }).join('\n\n')
}

const VIDEO = /\.(mp4|webm|mov|m4v|mkv|ogv)$/i
export const isVideo = (path: string) => VIDEO.test(path)
export const fileName = (path: string) => path.split(/[\\/]/).pop() ?? path

// A picture or video: one full-screen slide with no text.
export const mediaItem = (path: string): Item =>
  ({ kind: 'media', title: fileName(path), slides: [{ text: '', caption: '', media: path }] })

// How wide each letter is, in text sizes. Measured on 500 English and Twi verses: right to about 5% for Noto Sans, and wide()
// in themes.ts says how much wider another font is.
const letters = (text: string) => [...text].reduce((n, c) =>
  n + (/[ijlI.,;:!'’|()ft r-]/.test(c) ? 0.31 : /[mwMW—@%]/.test(c) ? 0.88 : /[A-ZƐƆ0-9?]/.test(c) ? 0.65 : 0.56), 0)

// Largest text size, in % of a 16:9 screen's width and at most `max`, at which this text fits in w by h (also in % of the width).
// The usual room leaves the margins and an alert free. A line is 1.3 times as high as the text size. The words are put on lines
// the way the browser does it.
export function fit(text: string, max = 6, w = 92, h = 45): number {
  const lines = text.split('\n').map((line) => line.split(' ').map(letters)), space = letters(' ')
  const rows = (size: number) => lines.reduce((sum, words) => {
    let n = 1, x = 0
    for (const word of words) {
      if (word * size > w) return Infinity // a word is never cut
      if (x && (x + space + word) * size > w) { n++; x = word } else x += (x ? space : 0) + word
    }
    return sum + n
  }, 0)
  const largest = (good: (size: number) => boolean) => {
    for (let size = max; size > 1; size -= 0.1) if (good(size)) return size
    return 1
  }
  const size = largest((s) => rows(s) * s * 1.3 <= h)
  if (lines.length === 1) return size
  // The lines of a song stay whole, unless the words would be much larger with some of them broken.
  const whole = largest((s) => rows(s) === lines.length && lines.length * s * 1.3 <= h)
  return size > whole * 1.35 ? size : whole
}

// Where each output window goes: 'off', 'window', or a screen's name.
export type ScreenInfo = { name: string; x: number; y: number; width: number; height: number; operator: boolean }
export type Placement = { live: string; stage: string }

// Keeps the saved choice while that screen is still connected. Otherwise the projector gets the first spare screen and the
// stage the second. The operator's own screen is never used: a full-screen output would cover the desk.
// "In a window" is for trying things without a projector: as soon as there is one, the slides go there.
export function placement(saved: Partial<Placement>, screens: ScreenInfo[]): Placement {
  const spare = screens.filter((s) => !s.operator).map((s) => s.name)
  const usable = (to?: string) => (to === 'off' || to === 'window' || spare.includes(to!) ? to : undefined)
  const free = spare.find((s) => s !== usable(saved.stage))
  const live = (saved.live === 'window' && free) || (usable(saved.live) ?? free ?? 'off')
  return { live, stage: usable(saved.stage) ?? spare.find((s) => s !== live) ?? 'off' }
}

// True when a screen came, went, or got another place or size. Moving the operator window to another screen doesn't count.
export function screensChanged(before: ScreenInfo[], now: ScreenInfo[]): boolean {
  const key = (all: ScreenInfo[]) => all.map((s) => `${s.name} ${s.x} ${s.y} ${s.width} ${s.height}`).join()
  return key(before) !== key(now)
}
