// Turns what the operator is given before a service (a WhatsApp message, sermon notes, a Word file) into slides.
import { blocks, captionOf } from './types.ts'

const LINES = 6, LETTERS = 220 // more than this on one slide is hard to read from the back
const BULLET = /^[-•●▪◦‣*–]\s+/
const NUMBER = /^\(?\d{1,2}[.)]\s+/

// Every point, paragraph or announcement gets a slide, and long ones are cut at the end of a sentence.
export function slidesFrom(notes: string): string {
  let clean = notes.replace(/\r\n?/g, '\n').replace(/[\u00a0\t]/g, ' ').replace(/[\u200b-\u200f\u2060\ufeff]/g, '')
    .replace(/^\[[^\]\n]*\d:\d\d[^\]\n]*\] [^:\n]{1,40}: /gm, '') // "[10:15, 25/12/2026] Ama: " in copied WhatsApp messages
  // WhatsApp's *bold*, _italic_ and ~struck~, twice because they can be inside each other.
  for (let i = 0; i < 2; i++) clean = clean.replace(/(^|[\s(])([*_~])(?=\S)([^\n]*?\S)\2(?=$|[\s).,:;!?*_~])/gm, '$1$3')

  return blocks(clean).flatMap(({ text }) => {
    if (captionOf(text)) return [text]
    const lines = text.split('\n').map((l) => l.trim()).filter(Boolean)
    const numbered = lines.some((l) => NUMBER.test(l))
    const list = !numbered && BULLET.test(lines[0]) // bullets under a heading or a numbered point stay with it
    const loose = lines.length > LINES || lines.some((l) => l.length > 80) // paragraphs without empty lines between them
    const slides: string[][] = []
    for (const line of lines) {
      const starts = !slides.length || NUMBER.test(line) || (BULLET.test(line) ? list : loose)
      if (starts) slides.push([])
      slides.at(-1)!.push(line.replace(BULLET, list ? '' : '• '))
    }
    return slides.flatMap(cut)
  }).join('\n\n')
}

function cut(lines: string[]): string[] {
  const slides: string[][] = [[]]
  for (const line of lines.flatMap(sentences)) {
    const now = slides.at(-1)!
    const full = now.length === LINES || now.join(' ').length + line.length >= LETTERS
    if (now.length && full) slides.push([line])
    else now.push(line)
  }
  return slides.map((s) => s.join('\n'))
}

// A long paragraph in parts of whole sentences.
function sentences(line: string): string[] {
  if (line.length <= LETTERS) return [line]
  const parts: string[] = []
  for (const s of line.split(/(?<=[.!?]["”’)]?)\s+/)) {
    if (parts.length && parts.at(-1)!.length + s.length < LETTERS) parts[parts.length - 1] += ' ' + s
    else parts.push(s)
  }
  return parts
}

// "Romans 8:28-30", "1 Cor 13 v 4", "John chapter 3 verse 16 to 18". A time ("Friday 6:30 pm") is not one.
const REFERENCE = new RegExp(String.raw`((?:[1-3]\s?)?\p{L}[\p{L}’']*\.?(?: \p{L}+\.?){0,3}) (?:chapter |ch\.? ?)?(\d{1,3})` +
  String.raw`(?:\s?[:.]\s?|,? (?:and )?(?:verses?|vv?\.?|vs\.?) ?)(\d{1,3}(?:\s?(?:-|–|to)\s?\d{1,3}(?::\d{1,3})?)?(?:, ?\d{1,3}(?:[-–]\d{1,3})?(?![\d:]))*)` +
  String.raw`(?!\s?(?:am|pm|a\.m|p\.m|gmt)\b)(?!\d)`, 'giu')

// "First John chapter" -> "1 John"
const bookIn = (before: string) => before.replace(/ (?:chapter|ch\.?)$/i, '')
  .replace(/\b(First|Second|Third|1st|2nd|3rd) (?=\p{Lu})/gu, (_, n: string) => `${1 + ['f1', 's2', 't3'].findIndex((l) => l.includes(n[0].toLowerCase()))} `)

// The references written in a slide. The words in front of one may belong to the sentence ("read Romans 8:28"),
// so each has several spellings to look up, longest first. alone = there is nothing else on the slide.
export function referencesIn(slide: string): { alone: boolean; found: string[][] } {
  const found = [...slide.matchAll(REFERENCE)].map(([, before, chapter, verses]) => {
    const words = bookIn(before).split(' ')
    const numbers = `${chapter}:${verses.replace(/\s*(?:–|-|to)\s*/gi, '-').replace(/\s/g, '')}`
    return words.map((_, i) => words.slice(i)).filter((w) => /\p{L}/u.test(w[0]) || w.length > 1)
      .filter((w) => /^[1-3\p{Lu}]/u.test(w[0])).map((w) => `${w.join(' ')} ${numbers}`)
  }).filter((tries) => tries.length)
  const rest = slide.replace(REFERENCE, (whole, before: string) => bookIn(before).replace(/(?:Songs? of |[1-3]\s?)?\p{Lu}[\p{L}’']*\.?$/u, ''))
  const alone = found.length > 0 &&
    /^[\s:;,.()&•-]*(?:(?:our |the )?(?:(?:bible|scripture|main|anchor|memory|opening|closing) )*(?:opening|closing|texts?|readings?|references?|verses?|read|scriptures?)\b)?[\s:;,.()&•-]*(?:and)?[\s:;,.()&•-]*$/i.test(rest)
  return { alone, found }
}

export type Found = { title: string; text: string }[]

// Puts the verses in: a slide that is only a reference becomes the verses, and one that mentions a passage gets them after it.
// look finds the verses of the first spelling that is a real reference.
export async function withVerses(words: string, look: (tries: string[]) => Promise<Found>): Promise<{ words: string; added: number }> {
  const slides = blocks(words).map((b) => b.text)
  const there = new Set(slides.map((s) => captionOf(s)?.caption))
  const out: string[] = []
  let added = 0
  for (const slide of slides) {
    const { alone, found } = captionOf(slide) ? { alone: false, found: [] } : referencesIn(slide)
    const passages: Found[] = []
    for (const tries of found) passages.push(await look(tries))
    const verses = passages.flat().filter((v) => alone || !there.has(v.title))
    if (!alone || passages.some((p) => !p.length)) out.push(slide) // a reference that wasn't found stays, so it can be corrected
    for (const v of verses) {
      there.add(v.title)
      out.push(`${v.text}\n— ${v.title}`)
      added++
    }
  }
  return { words: out.join('\n\n'), added }
}

// The words in a .docx, .pptx or .txt file. A PowerPoint slide stays one slide.
export async function readFile(name: string, bytes: Uint8Array<ArrayBuffer>): Promise<string> {
  if (/\.txt$/i.test(name)) return new TextDecoder().decode(bytes).replace(/^\ufeff/, '')
  if (/\.docx$/i.test(name)) {
    const xml = (await unzip(bytes, /^word\/document\.xml$/)).get('word/document.xml')
    if (!xml) throw new Error('This is not a Word document.')
    return paragraphs(xml, 'w').join('\n')
  }
  if (/\.pptx$/i.test(name)) {
    const files = await unzip(bytes, /^ppt\/slides\/slide\d+\.xml$/)
    // shortcut: in the order the slides were made; read ppt/presentation.xml when rearranged files come out wrong.
    const order = [...files.keys()].sort((a, b) => +a.match(/\d+/)![0] - +b.match(/\d+/)![0])
    return order.map((f) => paragraphs(files.get(f)!, 'a').filter(Boolean).join('\n')).filter(Boolean).join('\n\n')
  }
  throw new Error('Only Word (.docx), PowerPoint (.pptx) and text files can be opened. From anything else, copy the words and paste them.')
}

// w = Word, a = PowerPoint: the same shape under another prefix.
function paragraphs(xml: string, p: 'w' | 'a'): string[] {
  return [...xml.matchAll(new RegExp(`<${p}:p(?: [^>]*)?(?:/>|>([\\s\\S]*?)</${p}:p>)`, 'g'))].map(([, inside = '']) => {
    const text = [...inside.matchAll(new RegExp(`<${p}:t(?: [^>]*)?>([^<]*)</${p}:t>|<${p}:(br|cr|tab)(?: [^>]*)?/>`, 'g'))]
      .map(([, t, other]) => t ?? (other === 'tab' ? ' ' : '\n')).join('')
      .replace(/&#x([\da-f]+);/gi, (_, n) => String.fromCodePoint(parseInt(n, 16))).replace(/&#(\d+);/g, (_, n) => String.fromCodePoint(+n))
      .replace(/&lt;/g, '<').replace(/&gt;/g, '>').replace(/&quot;/g, '"').replace(/&apos;/g, "'").replace(/&amp;/g, '&').trim()
    return text && inside.includes('<w:numPr>') ? `• ${text}` : text
  })
}

// Office files are zip files, and the browser can already unpack those; only the list of files has to be read by hand.
async function unzip(bytes: Uint8Array<ArrayBuffer>, wanted: RegExp): Promise<Map<string, string>> {
  const view = new DataView(bytes.buffer, bytes.byteOffset, bytes.byteLength)
  let end = bytes.length - 22
  while (end >= 0 && view.getUint32(end, true) !== 0x06054b50) end--
  if (end < 0) throw new Error('This file is damaged, or it is not the kind its name says.')
  const files = new Map<string, string>()
  let at = view.getUint32(end + 16, true)
  for (let n = view.getUint16(end + 10, true); n > 0; n--) {
    const packed = view.getUint16(at + 10, true), size = view.getUint32(at + 20, true), start = view.getUint32(at + 42, true)
    const nameLength = view.getUint16(at + 28, true)
    const name = new TextDecoder().decode(bytes.subarray(at + 46, at + 46 + nameLength))
    if (wanted.test(name)) {
      const from = start + 30 + view.getUint16(start + 26, true) + view.getUint16(start + 28, true)
      const data = new Blob([bytes.subarray(from, from + size)])
      files.set(name, await new Response(packed ? data.stream().pipeThrough(new DecompressionStream('deflate-raw')) : data).text())
    }
    at += 46 + nameLength + view.getUint16(at + 30, true) + view.getUint16(at + 32, true)
  }
  return files
}

// "27 December": today when it is Sunday, otherwise the next one.
export function sunday(today = new Date()): string {
  const day = new Date(today)
  day.setDate(day.getDate() + (7 - day.getDay()) % 7)
  return `${day.getDate()} ${day.toLocaleDateString('en-GB', { month: 'long' })}`
}

// Last week's announcements are the start of this week's.
export function copyTitle(title: string, today = new Date()): string {
  const dated = title.replace(/, \d{1,2} \p{L}+$/u, '') + ', ' + sunday(today)
  return dated !== title && / \d{1,2} \p{L}+$/u.test(title) ? dated : `${title}, copy`
}
