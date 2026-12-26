// Slides that are laid out by hand: text, shapes and pictures at any place. Drawing.svelte draws them, Designer.svelte edits them.
import { FONTS } from './themes.ts'
import type { Item, Slide, Song, Theme } from './types.ts'

// Everything is measured in % of the slide's width, up and down too, so a square stays square. A slide is 100 wide.
export const HEIGHT = 56.25
export type Box = { x: number; y: number; w: number; h: number }
type Common = Box & { turn: number; opacity: number } // turn in degrees
export type TextPart = Common & {
  type: 'text'; text: string; font: string; size: number; weight: number; color: string
  align: 'left' | 'center' | 'right'; place: 'top' | 'center' | 'bottom'; shadow: boolean
}
export type ShapePart = Common & { type: 'shape'; round: boolean; color: string; corner: number } // round = circle or oval
export type PicturePart = Common & { type: 'picture'; path: string; fill: boolean; corner: number } // fill = cut off what sticks out
export type Part = TextPart | ShapePart | PicturePart
// parts are drawn in order, the last one on top. dim is how much of the background colour covers the picture.
export type Design = { background: string; picture: string | null; dim: number; parts: Part[] }

const common = { turn: 0, opacity: 1 }
export const newText = (box: Box, text: string, more: Partial<TextPart> = {}): TextPart => ({
  type: 'text', ...common, ...box, text, font: FONTS[0], size: 4, weight: 500, color: '#ffffff', align: 'left', place: 'top', shadow: false, ...more,
})
export const newShape = (box: Box, more: Partial<ShapePart> = {}): ShapePart =>
  ({ type: 'shape', ...common, ...box, round: false, color: '#e9b44c', corner: 0, ...more })
export const newPicture = (box: Box, path: string): PicturePart => ({ type: 'picture', ...common, ...box, path, fill: true, corner: 0 })
const slide = (background: string, ...parts: Part[]): Design => ({ background, picture: null, dim: 0.5, parts })

// Starting points for a new slide, for the things a church announces. Each call makes new ones, because they are edited in place.
export const LAYOUTS: [name: string, make: () => Design][] = [
  ['Blank', () => slide('#101418')],
  ['Title', () => slide('#14213a',
    newText({ x: 8, y: 17, w: 84, h: 16 }, 'Title', { size: 9, weight: 800, align: 'center', place: 'bottom' }),
    newText({ x: 8, y: 35, w: 84, h: 8 }, 'Second line', { size: 4, color: '#d5dbe8', align: 'center' }))],
  ['Points', () => slide('#f4f2ec',
    newText({ x: 7, y: 6, w: 86, h: 9 }, 'Heading', { size: 6, weight: 800, color: '#17201c', place: 'center' }),
    newShape({ x: 7, y: 16.5, w: 12, h: 0.7 }, { color: '#1f6f54' }),
    newText({ x: 7, y: 20, w: 86, h: 30 }, '• First point\n• Second point\n• Third point', { size: 4.2, color: '#17201c' }))],
  ['Event', () => slide('#1f6f54',
    newShape({ x: 0, y: 0, w: 34, h: HEIGHT }, { color: '#f2c14e' }),
    newText({ x: 3, y: 10, w: 28, h: 18 }, '27', { size: 15, weight: 900, color: '#17201c', align: 'center', place: 'center' }),
    newText({ x: 3, y: 30, w: 28, h: 8 }, 'December', { size: 4.5, weight: 700, color: '#17201c', align: 'center' }),
    newText({ x: 39, y: 10, w: 56, h: 20 }, 'Name of the event', { size: 7, weight: 800, place: 'bottom' }),
    newText({ x: 39, y: 33, w: 56, h: 14 }, 'Time\nPlace', { size: 4.2 }))],
  ['Picture and words', () => slide('#101418',
    newShape({ x: 50, y: 0, w: 50, h: HEIGHT }, { color: '#39424c' }),
    newText({ x: 5, y: 12, w: 40, h: 16 }, 'Heading', { size: 6, weight: 800, place: 'bottom' }),
    newText({ x: 5, y: 30, w: 40, h: 18 }, 'A few words beside the picture', { size: 3.6, color: '#d8dde2' }))],
  ['Words at the bottom', () => slide('#39424c',
    newShape({ x: 0, y: 39, w: 100, h: HEIGHT - 39 }, { color: '#101418', opacity: 0.8 }),
    newText({ x: 5, y: 41, w: 90, h: 13 }, 'Words over a picture', { size: 5, weight: 700, place: 'center' }))],
]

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

// Black or white, whichever can be read on this colour ("#rrggbb").
export function readable(background: string): string {
  const [r, g, b] = [1, 3, 5].map((i) => parseInt(background.slice(i, i + 2), 16))
  return r * 0.3 + g * 0.59 + b * 0.11 > 140 ? '#101418' : '#ffffff'
}

// Turns the slides of a song or text into ones that can be decorated, looking the way its theme shows them. size is fit() from types.ts.
export function designFrom(s: Slide, theme: Theme | null, size: (text: string, max?: number) => number): Design {
  const look = { font: theme?.font ?? FONTS[0], color: theme?.color ?? '#ffffff', align: theme?.align ?? 'center' }
  const inside = 0.92 // those slides are measured inside their margins
  const room = s.caption ? 41 : 48.25
  const words = { ...look, size: Math.round(size(s.also ? `${s.text}\n\n${s.also}` : s.text, theme?.size) * inside * 10) / 10, weight: theme?.weight ?? 500 }
  const parts: Part[] = s.also // two languages meet in the middle
    ? [newText({ x: 4, y: 4, w: 92, h: room / 2 - 1 }, s.text, { ...words, place: 'bottom' }),
       newText({ x: 4, y: 5 + room / 2, w: 92, h: room / 2 - 1 }, s.also, { ...words, place: 'top', opacity: 0.85 })]
    : [newText({ x: 4, y: 4, w: 92, h: room }, s.text, { ...words, place: theme?.place ?? 'center' })]
  if (s.caption) parts.push(newText({ x: 4, y: 46.5, w: 92, h: 6 }, s.caption, { ...look, size: 3.2 * inside, opacity: 0.8 }))
  return { background: theme?.background ?? '#000000', picture: theme?.picture ?? null, dim: theme?.dim ?? 0.5, parts }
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
