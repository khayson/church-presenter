// Verse mirrors the Rust `Verse` in src-tauri/src/bible.rs, Song mirrors songs.rs; Slide and Output mirror src-tauri/src/lib.rs.
export type Verse = { book: number; book_name: string; chapter: number; verse: number; text: string }
export type Song = { id: number; title: string; lyrics: string }
// caption is shown on the screen under the text; label is for the operator and stage only ("Chorus"); media is a file path.
export type Slide = { text: string; caption: string; label?: string; media?: string }
export type Output = { slide: Slide | null; next: Slide | null; black: boolean; logo: string | null; alert: string | null }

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

// Font size, in % of a 16:9 screen's width, that keeps text of this length on screen.
// Text area ≈ 90% wide × 42% high; lines × 1.3 line height must fit, which gives size ≤ ~76/√length. 70 leaves a margin.
export const fit = (text: string) => Math.min(6, 70 / Math.sqrt(Math.max(text.length, 1)))
