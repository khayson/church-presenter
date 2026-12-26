// Slides that are laid out by hand: text, shapes and pictures at any place. Drawing.svelte draws them, Designer.svelte edits them.
import { FONTS, wide } from './themes.ts'
import type { Item, Slide, Song, Theme } from './types.ts'

// Everything is measured in % of the slide's width, up and down too, so a square stays square. A slide is 100 wide.
export const HEIGHT = 56.25
export type Box = { x: number; y: number; w: number; h: number }
type Common = Box & { turn: number; opacity: number } // turn in degrees
export type TextPart = Common & {
  type: 'text'; text: string; font: string; size: number; weight: number; color: string
  align: 'left' | 'center' | 'right'; place: 'top' | 'center' | 'bottom'; shadow: boolean
  caps?: boolean; italic?: boolean; underline?: boolean; gap?: number; lines?: number // gap between letters, in letter sizes; lines = line height, 1.2 unless set
  role?: Role // in a text style: the place of these words, which are filled in for every slide
}
export type Role = 'words' | 'also' | 'caption' | 'note'
// hidden: what the church took off on purpose. Without it, a reference that has no place is still shown.
export type Layout = Design & { hidden?: Role[] }
export type ShapePart = Common & { type: 'shape'; round: boolean; color: string; corner: number; fade?: 'left' | 'right' | 'top' | 'bottom' } // round = circle or oval; fade = gone by that side
export type PicturePart = Common & { type: 'picture'; path: string; fill: boolean; corner: number } // fill = cut off what sticks out
export type GraphicPart = Common & { type: 'graphic'; name: string; colors: string[] }
export type Part = TextPart | ShapePart | PicturePart | GraphicPart
// parts are drawn in order, the last one on top. dim is how much of the background colour covers the picture.
export type Design = { background: string; picture: string | null; dim: number; parts: Part[] }

const common = { turn: 0, opacity: 1 }
export const newText = (box: Box, text: string, more: Partial<TextPart> = {}): TextPart => ({
  type: 'text', ...common, ...box, text, font: FONTS[0], size: 4, weight: 500, color: '#ffffff', align: 'left', place: 'top', shadow: false, ...more,
})
export const newShape = (box: Box, more: Partial<ShapePart> = {}): ShapePart =>
  ({ type: 'shape', ...common, ...box, round: false, color: '#e9b44c', corner: 0, ...more })
export const newPicture = (box: Box, path: string): PicturePart => ({ type: 'picture', ...common, ...box, path, fill: true, corner: 0 })
// A drawing that comes with the app, by its name in graphics.ts.
export const newGraphic = (box: Box, name: string, colors: string[], more: Partial<GraphicPart> = {}): GraphicPart =>
  ({ type: 'graphic', ...common, ...box, name, colors, ...more })

// A design is kept in the same kind of library as a song, with this in place of the lyrics.
export const pack = (slides: Design[]) => JSON.stringify({ slides })
export function unpack(body: string): Design[] {
  try {
    const { slides } = JSON.parse(body)
    return Array.isArray(slides) && slides.every((s) => Array.isArray(s?.parts)) ? slides : []
  } catch {
    return []
  }
}

// text is for the stage screen and the operator's lists; the projector draws the design.
export const designSlide = (design: Design): Slide =>
  ({ text: design.parts.flatMap((p) => (p.type === 'text' ? [p.text.trim()] : [])).filter(Boolean).join('\n'), caption: '', design })
export const designItem = (song: Song): Item =>
  ({ kind: 'design', title: song.title.trim() || 'Slides', slides: unpack(song.lyrics).map((d, i) => ({ ...designSlide(d), label: `Slide ${i + 1}` })), song: song.id })

// The words of a slide laid out by hand, to lay them out another way. A small last text is its reference.
export function wordsOf(d: Design): Slide {
  const texts = d.parts.filter((p) => p.type === 'text').filter((p) => p.text.trim())
  const last = texts.length > 1 && texts.at(-1)!.size < 0.7 * Math.max(...texts.map((p) => p.size)) ? texts.pop()! : null
  return { text: texts.map((p) => p.text.trim()).join('\n'), caption: last?.text.trim() ?? '' }
}

// Black or white, whichever can be read on this colour ("#rrggbb").
export function readable(background: string): string {
  const [r, g, b] = [1, 3, 5].map((i) => parseInt(background.slice(i, i + 2), 16))
  return r * 0.3 + g * 0.59 + b * 0.11 > 140 ? '#101418' : '#ffffff'
}

// Lays out a slide of words the way its theme shows it: in the slide design the theme was made from, or plainly. size is fit() from types.ts.
export function designFrom(s: Slide, theme: Theme | null, size: Fit): Design {
  if (theme?.layout) return fill(theme.layout, s, size)
  const look = { font: theme?.font ?? FONTS[0], color: theme?.color ?? '#ffffff', align: theme?.align ?? 'center' }
  const { x, y, w, h } = theme?.room ?? { x: 4, y: 4, w: 92, h: 48.25 }
  const room = s.caption ? h - 7.25 : h
  const wider = wide(look.font)
  const most = theme?.room ? Math.min(...[s.text, s.also ?? ''].map((t) => size(t, theme.size, (w * 0.97) / wider, s.also ? room / 2 - 1 : room)))
    : size(s.also ? `${s.text}\n\n${s.also}` : s.text, theme?.size, 92 / wider, s.caption ? 40 : 45)
  const words = { ...look, size: Math.round(most * 10) / 10, weight: theme?.weight ?? 500 }
  if (theme?.brush) return brushed(s, theme, words, size)
  const parts: Part[] = s.also // two languages meet in the middle
    ? [newText({ x, y, w, h: room / 2 - 1 }, s.text, { ...words, place: 'bottom', role: 'words' }),
       newText({ x, y: y + 1 + room / 2, w, h: room / 2 - 1 }, s.also, { ...words, place: 'top', opacity: 0.85, role: 'also' })]
    : [newText({ x, y, w, h: room }, s.text, { ...words, place: theme?.place ?? 'center', role: 'words' })]
  if (s.caption) parts.push(newText({ x, y: y + h - 5.75, w, h: 6 }, s.caption, { ...look, size: 3.2, opacity: 0.8, role: 'caption' }))
  return { background: theme?.background ?? '#000000', picture: theme?.picture ?? null, dim: theme?.dim ?? 0.5, parts: [...(theme?.parts ?? []), ...parts] }
}

// The Celer look: where a verse and the words of a song go, and how large the reference is, so that a long one stays on one line.
export const ROOM = { verse: { x: 5.5, y: 12, w: 89, h: 37 }, song: { x: 4, y: 4, w: 92, h: 40 } }
export const labelSize = (text: string) => Math.max(1.2, Math.min(2.3, ROOM.verse.w / text.length))

type Fit = (text: string, max?: number, w?: number, h?: number) => number

// The Celer look with every piece in a place of its own; Screen.svelte lets it flow with the words instead.
function brushed(s: Slide, theme: Theme, words: Partial<TextPart>, size: Fit): Design {
  const label = { font: 'Archivo Variable', weight: 800, color: theme.color, caps: true, gap: 0.2 } as const
  const stroke = (box: Box, opacity: number) => newGraphic(box, 'Brush stroke', [theme.color], { opacity })
  const { h, ...at } = s.caption ? ROOM.verse : ROOM.song, box = { ...at, h: s.also ? h / 2 - 0.5 : h }
  const text = { ...words, size: theme.size, align: s.caption ? 'left' as const : theme.align, place: s.caption ? 'top' as const : 'center' as const }
  const parts: Part[] = [newText(box, s.text, { ...text, role: 'words' })]
  if (s.also) parts.push(newText({ ...box, y: box.y + box.h + 1 }, s.also, { ...text, opacity: 0.85, role: 'also' }))
  if (s.caption) parts.push(newText({ x: 5.5, y: 4.5, w: 89, h: 3 }, s.caption, { ...label, size: labelSize(s.caption), role: 'caption' }), stroke({ x: 5.5, y: 8.4, w: 17.7, h: 1.3 }, 1))
  else parts.push(stroke({ x: 40.2, y: 46.5, w: 19.5, h: 1.4 }, 0.35))
  if (s.note) parts.push(newText({ x: s.caption ? 5.5 : 4, y: s.caption ? 50.5 : 52, w: s.caption ? 89 : 92, h: 1.8 }, s.note, { ...label, size: 1.3, opacity: 0.55, align: s.caption ? 'left' : 'center', role: 'note' }))
  const d: Design = { background: theme.background, picture: theme.picture, dim: theme.dim, parts }
  return { ...d, parts: fitted(d.parts, size) }
}

// Words as large as was asked for, or smaller when there is not enough room in their box. Both languages get the same size.
export function fitted(parts: Part[], size: Fit): Part[] {
  const room = (p: TextPart) => size(p.text, p.size, (p.w * 0.97) / (wide(p.font) * (p.caps ? 1.25 : 1) * (1 + (p.gap ?? 0) / 0.56)), (p.h * 1.3) / (p.lines ?? 1.2))
  const long = parts.filter((p): p is TextPart => p.type === 'text' && (p.role === 'words' || p.role === 'also') && !!p.text)
  const [words, also] = [long.find((p) => p.role === 'words'), long.find((p) => p.role === 'also')]
  // One that was made smaller than the other on purpose stays so.
  const by = Math.min(1, ...long.map((p) => room(p) / p.size))
  return parts.map((p) => (p === words || p === also ? { ...(p as TextPart), size: Math.round((p as TextPart).size * by * 100) / 100 } : p))
}

// Words asked to be larger than their box allows: the box gets higher first, up to what is above and below it.
export function makeRoom(p: TextPart, others: Part[], size: Fit): Box {
  const box = { x: p.x, y: p.y, w: p.w, h: p.h }
  const beside = others.filter((o) => o.x < p.x + p.w && o.x + o.w > p.x)
  const top = Math.max(2, ...beside.filter((o) => o.y + o.h <= p.y + 1).map((o) => o.y + o.h + 1.5))
  const bottom = Math.min(HEIGHT - 2, ...beside.filter((o) => o.y >= p.y + p.h - 1).map((o) => o.y - 1.5))
  const small = () => (fitted([{ ...p, ...box }], size)[0] as TextPart).size < p.size
  for (let i = 0; i < 200 && small(); i++) {
    const down = box.y + box.h < bottom, up = box.y > top
    if (!down && !up) break
    // From where the words start: down when they are at the top, up when at the bottom, both ways from the middle.
    if (up && (!down || p.place === 'bottom' || (p.place === 'center' && i % 2))) { const by = Math.min(0.5, box.y - top); box.y -= by; box.h += by }
    else box.h += Math.min(0.5, bottom - box.y - box.h)
  }
  return box
}

// Puts the words of a slide in the places a text style has for them.
export function fill(layout: Layout, s: Slide, size: Fit): Design {
  const has = (role: Role) => layout.parts.some((p) => p.type === 'text' && p.role === role)
  const texts: Record<Role, string> = { words: s.also && !has('also') && !layout.hidden?.includes('also') ? `${s.text}\n\n${s.also}` : s.text, also: s.also ?? '', caption: s.caption, note: s.note ?? '' }
  const parts = layout.parts.flatMap((p): Part[] => (p.type !== 'text' || !p.role ? [p] : texts[p.role] ? [{ ...p, text: texts[p.role] }] : []))
  const main = layout.parts.find((p) => p.type === 'text' && p.role === 'words') as TextPart | undefined
  if (main && s.caption && !has('caption') && !layout.hidden?.includes('caption'))
    parts.push(newText({ x: main.x, y: HEIGHT - 7, w: main.w, h: 5 }, s.caption, { font: main.font, color: main.color, align: main.align, size: 3, opacity: 0.8 }))
  return { background: layout.background, picture: layout.picture, dim: layout.dim, parts: fitted(parts, size) }
}

// What the text style editor starts with: the slide as it looks now, with the size its words may have when there is room.
export function layoutOf(s: Slide, theme: Theme | null, size: Fit): Layout {
  const d = designFrom(s, theme, size)
  const most = (p: TextPart) => (theme?.layout?.parts.find((q) => q.type === 'text' && q.role === p.role) as TextPart | undefined)?.size
    ?? (theme?.size ?? 6)
  return structuredClone({ ...d, hidden: theme?.layout?.hidden, parts: d.parts.map((p) => (p.type === 'text' && (p.role === 'words' || p.role === 'also') ? { ...p, size: most(p) } : p)) })
}

// A theme made from a slide design, so verses, songs and texts can be shown in it. Its own words are left out; the other words
// get the column of its largest text, as high as the shapes above and below it allow.
export function lookOf(name: string, d: Design): Omit<Theme, 'id'> {
  const texts = d.parts.filter((p) => p.type === 'text').sort((a, b) => b.w * b.h - a.w * a.h)
  const parts = d.parts.filter((p) => p.type !== 'text')
  const main = texts[0] ?? newText({ x: 6, y: 5, w: 88, h: 46 }, '', { color: readable(d.background), align: 'center' })
  let top = 5, bottom = HEIGHT - 5
  for (const p of parts) {
    if (p.x + p.w <= main.x || p.x >= main.x + main.w || (p.type === 'shape' && p.fade)) continue
    if (p.y + p.h <= main.y + 1) top = Math.max(top, p.y + p.h + 2)
    else if (p.y >= main.y + main.h - 1) bottom = Math.min(bottom, p.y - 2)
  }
  return {
    name, font: main.font, weight: Math.min(main.weight, 700), size: 6, color: main.color, background: d.background, picture: d.picture,
    dim: d.picture ? Math.max(d.dim, 0.45) : d.dim, // more words than the design had, so more of the photo is covered
    align: main.align, place: d.picture && main.y + main.h / 2 > HEIGHT * 0.6 ? 'bottom' : 'center', parts, room: { x: main.x, y: top, w: main.w, h: bottom - top },
  }
}

const NEAR = 0.8 // how close an edge has to be before it is pulled into line

// Pulls a box that is being moved into line with the slide (edges, margins, middle) and with the other boxes.
// Returns the place, and the lines to show.
export function snap(box: Box, others: Box[]): { x: number; y: number; lines: { x?: number; y?: number }[] } {
  const line = (start: number, size: number, to: number[]) => {
    let best: { by: number; at: number } | null = null
    for (const at of to) for (const own of [start, start + size / 2, start + size]) {
      if (Math.abs(at - own) < (best ? Math.abs(best.by) : NEAR)) best = { by: at - own, at }
    }
    return best
  }
  const x = line(box.x, box.w, [0, 5, 50, 95, 100, ...others.flatMap((o) => [o.x, o.x + o.w / 2, o.x + o.w])])
  const y = line(box.y, box.h, [0, 5, HEIGHT / 2, HEIGHT - 5, HEIGHT, ...others.flatMap((o) => [o.y, o.y + o.h / 2, o.y + o.h])])
  return { x: box.x + (x?.by ?? 0), y: box.y + (y?.by ?? 0), lines: [...(x ? [{ x: x.at }] : []), ...(y ? [{ y: y.at }] : [])] }
}

// Drags a side or corner ("e", "nw"...) by dx, dy; the opposite one stays where it is, also on a turned box.
// even keeps the proportions, at corners only.
export function resize(box: Box & { turn: number }, handle: string, dx: number, dy: number, even: boolean): Box {
  const a = (box.turn * Math.PI) / 180, cos = Math.cos(a), sin = Math.sin(a)
  const right = dx * cos + dy * sin, down = dy * cos - dx * sin // along the box's own sides
  const sideways = handle.includes('e') ? 1 : handle.includes('w') ? -1 : 0
  const upright = handle.includes('s') ? 1 : handle.includes('n') ? -1 : 0
  let w = Math.max(0.4, box.w + sideways * right), h = Math.max(0.4, box.h + upright * down)
  if (even && sideways && upright) {
    const by = Math.max(w / box.w, h / box.h)
    w = box.w * by
    h = box.h * by
  }
  // The middle moves by half of what was added, along the box's own sides.
  const mx = (sideways * (w - box.w)) / 2, my = (upright * (h - box.h)) / 2
  const cx = box.x + box.w / 2 + mx * cos - my * sin, cy = box.y + box.h / 2 + mx * sin + my * cos
  return { x: cx - w / 2, y: cy - h / 2, w, h }
}

// The turn that points a box's top at x, y. Straight and slanted by 45 are easy to hit; steps goes by 15 degrees at a time.
export function turnTo(box: Box, x: number, y: number, steps: boolean): number {
  const angle = (Math.atan2(y - box.y - box.h / 2, x - box.x - box.w / 2) * 180) / Math.PI + 90
  const step = steps ? 15 : 45, near = Math.round(angle / step) * step
  const turn = steps || Math.abs(angle - near) < 3 ? near : Math.round(angle)
  return turn > 180 ? turn - 360 : turn
}

// The mouse arrow for a handle: it points the way the handle goes, also on a turned box.
export function arrow(handle: string, turn: number): string {
  if (handle === 'turn') return 'grabbing'
  const way = ['n', 'ne', 'e', 'se', 's', 'sw', 'w', 'nw'].indexOf(handle) + Math.round(turn / 45)
  return ['ns', 'nesw', 'ew', 'nwse'][((way % 4) + 4) % 4] + '-resize'
}

// The handles that fit on a box of this many pixels. On a thin or small one they would lie on top of each other.
export function handles(w: number, h: number): string[] {
  if (w < 24 || h < 24) return ['e', 's', ...(w < 24 ? [] : ['w']), ...(h < 24 ? [] : ['n'])]
  return ['nw', 'ne', 'se', 'sw', ...(w < 48 ? [] : ['n', 's']), ...(h < 48 ? [] : ['e', 'w'])]
}

// Lines a part up with the slide.
export function lineUp(box: Box, to: 'left' | 'middle' | 'right' | 'top' | 'centre' | 'bottom') {
  if (to === 'left') box.x = 5
  if (to === 'middle') box.x = 50 - box.w / 2
  if (to === 'right') box.x = 95 - box.w
  if (to === 'top') box.y = 5
  if (to === 'centre') box.y = (HEIGHT - box.h) / 2
  if (to === 'bottom') box.y = HEIGHT - 5 - box.h
}
