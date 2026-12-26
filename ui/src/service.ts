import type { Item, Slide } from './types.ts'

// What the Service screen works by: red is what the church sees, amber (Next) is what Space sends.
export type Place = { item: Item; at: number }

export const same = (a: Item | null | undefined, b: Item | null | undefined) => !!a && !!b && a.kind === b.kind && a.title === b.title
export const stopOf = (service: Item[], item: Item | null | undefined) => {
  const at = item ? service.indexOf(item) : -1
  return at >= 0 ? at : service.findIndex((i) => same(i, item)) // the one on the screen may be an older copy
}

// The service is a sequence of parts, such as "Opening prayer" and "Sermon", each with any number of things to show, or none.
export type Part = { id: number; name: string; items: Item[] }

// A part with nothing in it still has its place: when it is reached, the screen is empty.
const empties = new WeakMap<Part, Item>()
export function emptyOf(part: Part): Item {
  let item = empties.get(part)
  if (!item) empties.set(part, (item = { kind: 'part', title: part.name, slides: [{ text: '', caption: '' }] }))
  return item
}
export const flat = (parts: Part[]) => parts.flatMap((p) => (p.items.length ? p.items : [emptyOf(p)]))
export function partOf(parts: Part[], item: Item | null | undefined): number {
  const own = (p: Part) => (p.items.length ? p.items : [emptyOf(p)])
  const at = item ? parts.findIndex((p) => own(p).includes(item)) : -1
  return at >= 0 ? at : parts.findIndex((p) => own(p).some((i) => same(i, item)))
}
export const newPart = (parts: Part[], name: string, items: Item[] = []): Part => ({ id: Math.max(0, ...parts.map((p) => p.id)) + 1, name, items })
// A service from before there were parts: every item is one.
export const asParts = (items: Item[]) => items.reduce<Part[]>((parts, item) => [...parts, newPart(parts, item.title, [item])], [])
// Puts an item into a part, before the one at `at` or at the end, and takes it from where it was.
export function put(parts: Part[], item: Item, into: number, at = Infinity): Part[] {
  const target = parts.find((p) => p.id === into)
  if (!target) return parts
  const was = target.items.indexOf(item)
  const to = was >= 0 && was < at ? at - 1 : at // its own place closes up behind it
  return parts.map((p) => {
    if (p !== target && !p.items.includes(item)) return p
    const items = p.items.filter((i) => i !== item)
    return { ...p, items: p === target ? items.toSpliced(to, 0, item) : items }
  })
}

// Ways a service often goes, to start from.
export const ORDERS: { name: string; parts: string[] }[] = [
  { name: 'Sunday service', parts: ['Welcome', 'Opening prayer', 'Praise and worship', 'Bible reading', 'Sermon', 'Offering', 'Announcements', 'Closing prayer'] },
  { name: 'Prayer meeting', parts: ['Opening prayer', 'Worship', 'Bible reading', 'Prayer', 'Closing prayer'] },
  { name: 'Bible study', parts: ['Opening prayer', 'Songs', 'Bible study', 'Questions', 'Announcements', 'Closing prayer'] },
  { name: 'Wedding', parts: ['Welcome', 'Opening prayer', 'Hymn', 'Bible reading', 'Sermon', 'Vows and rings', 'Prayer', 'Thank you'] },
]
export const PART_NAMES = ['Opening prayer', 'Praise and worship', 'Bible reading', 'Sermon', 'Offering', 'Holy Communion', 'Testimonies', 'Announcements', 'Choir', 'Baptism', 'Thanksgiving', 'Closing prayer', 'Benediction']

// Ready-made slides (by their name in templates.ts) that go with a part, so one click fills it.
const READY: [RegExp, string[]][] = [
  [/welcome|akwaaba|arrival/i, ['Welcome', 'Welcome, kente', 'Phones off']], [/pray|mpae/i, ['Prayer', 'All night prayer']],
  [/praise|worship|song|hymn|choir|music/i, ['Praise and worship', 'Music night']], [/sermon|preach|message|the word/i, ['Sermon', 'Guest speaker']],
  [/reading|scripture/i, ['Bible verse']], [/bible study/i, ['Bible study']], [/offer|tithe|giving/i, ['Offering']], [/communion|supper/i, ['Holy Communion']],
  [/testimon/i, ['Testimonies']], [/announce|notice/i, ['Announcements']], [/closing|benediction|thank|dismiss/i, ['Thank you']], [/harvest|thanksgiving/i, ['Harvest']],
  [/wedding|vow|ring/i, ['Wedding']], [/baptis/i, ['Baptism']], [/dedicat|naming/i, ['Baby dedication']], [/birthday/i, ['Birthday']], [/christmas|carol/i, ['Christmas', 'Carols night']],
  [/funeral|memor/i, ['In loving memory']], [/youth/i, ['Youth']], [/revival/i, ['Revival']],
]
export const readyFor = (name: string) => [...new Set(READY.flatMap(([words, slides]) => (words.test(name) ? slides : [])))]

// A service file is the parts as JSON. Anything else is refused, so a wrong file can't break the desk mid-service.
export const scheduleText = (parts: Part[]) => JSON.stringify({ churchPresenterSchedule: 2, parts }, null, 1)
export function parseSchedule(text: string): Part[] {
  const good = (items: unknown): items is Item[] => Array.isArray(items) && items.every((i) =>
    ['scripture', 'song', 'text', 'media', 'design'].includes(i?.kind) && typeof i.title === 'string' && Array.isArray(i.slides) && i.slides.length > 0 &&
    i.slides.every((s: Slide) => typeof s?.text === 'string' && typeof s.caption === 'string'))
  let file
  try { file = JSON.parse(text) } catch { /* not JSON: refused below */ }
  if (file?.churchPresenterSchedule === 1 && good(file.items)) return asParts(file.items) // saved before there were parts
  if (file?.churchPresenterSchedule === 2 && Array.isArray(file.parts) && file.parts.every((p: Part) => typeof p?.name === 'string' && good(p.items)))
    return file.parts.map((p: Part, i: number) => ({ id: i + 1, name: p.name, items: p.items }))
  throw new Error('This file is not a Celer schedule.')
}

// What comes next. waiting: what the operator chose; here: what is live, or was before Clear; stop: how far the order of service is.
// null at the end of a passage that is not in the order of service: there the next verse of the Bible comes.
export function nextUp(waiting: Place | null, here: Place | null, stop: Place | null, service: Item[]): Place | null {
  if (waiting) return waiting
  if (here && here.at + 1 < here.item.slides.length) return { item: here.item, at: here.at + 1 }
  const planned = !here || !stop || same(here.item, stop.item)
  if (!planned && here.item.verses) return null
  if (!planned) return nextUp(null, stop, stop, service) // a song or video put in between: on with where the service was
  const at = stopOf(service, stop?.item ?? here?.item)
  if (at < 0 && here?.item.verses) return null
  if (at < 0 && stop) return null // where the service was has been taken out: better nothing than the beginning again
  const item = service[at + 1]
  return item?.slides.length ? { item, at: 0 } : null
}

// The Bible opens by itself for these.
export const needsBible = (item: Item, part = '') => /sermon|preach|message|bible|reading|the word/i.test(part) || item.kind === 'scripture' || ((item.kind === 'text' || item.kind === 'design') && /sermon/i.test(item.title))
