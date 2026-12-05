// Verse mirrors the Rust `Verse` in src-tauri/src/bible.rs; Slide and Live mirror src-tauri/src/lib.rs.
export type Verse = { book: number; book_name: string; chapter: number; verse: number; text: string }
export type Slide = { text: string; caption: string }
export type Live = { slide: Slide; next: Slide | null }

// One entry in the schedule: a passage, an announcement, later a song, image or video. Its slides are shown one at a time.
// `verses` is kept for scripture so a live passage can run on past its last verse.
export type Item = { kind: 'scripture' | 'text'; title: string; slides: Slide[]; verses?: Verse[] }

export const ref = (v: Verse) => `${v.book_name} ${v.chapter}:${v.verse}`
export const verseSlide = (v: Verse): Slide => ({ text: v.text, caption: ref(v) })

export function scriptureItem(verses: Verse[]): Item {
  const first = verses[0], last = verses[verses.length - 1]
  const title = verses.length === 1 ? ref(first)
    : first.book === last.book ? `${ref(first)}–${last.chapter === first.chapter ? '' : last.chapter + ':'}${last.verse}`
    : `${ref(first)} – ${ref(last)}`
  return { kind: 'scripture', title, slides: verses.map(verseSlide), verses }
}

// An announcement or any typed text: a blank line starts a new slide.
export function textItem(title: string, body: string): Item {
  const slides = body.split(/\n\s*\n/).map((t) => t.trim()).filter(Boolean).map((text) => ({ text, caption: '' }))
  return { kind: 'text', title: title.trim() || 'Announcement', slides }
}

// Font size, in % of a 16:9 screen's width, that keeps text of this length on screen.
// Text area ≈ 90% wide × 42% high; lines × 1.3 line height must fit, which gives size ≤ ~76/√length. 70 leaves a margin.
export const fit = (text: string) => Math.min(6, 70 / Math.sqrt(Math.max(text.length, 1)))
