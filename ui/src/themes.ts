import type { PHOTOS } from './photos.ts'
import type { Item, Theme } from './types'

// All have ɛ, ɔ, Ɛ and Ɔ (Archivo Black gets them from fonts.css) and come with the app, so slides look the same on every PC.
export const FONTS = ['Noto Sans Variable', 'Noto Serif Variable', 'Source Sans 3 Variable', 'Archivo Black', 'Inter Variable']
// How much wider its letters are than those of Noto Sans, which fit() in types.ts knows.
export const wide = (font: string) => (font === 'Archivo Black' ? 1.17 : 1)
export const fontName = (font: string) => font.replace(' Variable', '')

const base: Theme = {
  id: 1, name: 'White on black', font: FONTS[0], weight: 500, size: 6, color: '#ffffff',
  background: '#000000', picture: null, dim: 0.5, align: 'center', place: 'center',
}

// Starting points. "Bright hall" is for daylight, when dark slides wash out on the wall.
export const STARTERS: Theme[] = [
  base,
  { ...base, id: 2, name: 'Scripture serif', font: FONTS[1], weight: 400, color: '#fff6dc', background: '#14213a', align: 'left' },
  { ...base, id: 3, name: 'Bright hall', weight: 600, color: '#101010', background: '#ffffff' },
  { ...base, id: 4, name: 'Big and bold', font: FONTS[2], weight: 800, size: 8 },
]

// The church's own look, from its style guide: white on black and one brush stroke.
export const CELER: Omit<Theme, 'id'> = {
  name: 'Celer', font: 'Archivo Black', weight: 400, size: 4.5, color: '#ffffff', background: '#000000', picture: null, dim: 0.5, align: 'center', place: 'center', brush: true,
}

// Themes over a photo, with the colour of the photo behind the words.
export const PHOTO_THEMES: Omit<Theme, 'id'>[] = ([
  ['Golden sky', 'golden-sky', '#2a1505', 0.5, FONTS[1]], ['Deep water', 'water', '#04141f', 0.45, FONTS[0]],
  ['Starry night', 'starry-night', '#020a16', 0.4, FONTS[0]], ['Sunrise', 'sunrise-sea', '#2b0f00', 0.5, FONTS[0]],
  ['Wheat field', 'wheat-at-sunset', '#2a1204', 0.6, FONTS[1]], ['Mountain', 'mountain', '#140a1c', 0.55, FONTS[0]],
  ['Cross', 'cross', '#1a0508', 0.55, FONTS[1]], ['Open Bible', 'open-bible', '#120a08', 0.65, FONTS[1]],
  ['Christmas lights', 'gold-lights', '#04161f', 0.6, FONTS[1]], ['Stage lights', 'stage-lights', '#070b1c', 0.6, FONTS[0]],
] as [string, (typeof PHOTOS)[number], string, number, string][]).map(([name, photo, background, dim, font]) => {
  const { id: _, ...rest } = base
  return { ...rest, name, picture: `photo:${photo}`, background, dim, font, weight: 600 }
})

// The church's own themes with these added, under numbers that are still free.
export function withPhotoThemes(themes: Theme[]): Theme[] {
  const free = Math.max(0, ...themes.map((t) => t.id)) + 1
  return [...themes, ...PHOTO_THEMES.map((t, i) => ({ ...t, id: free + i }))]
}

// The number of the theme with this look; it is added when there is none yet.
export function themeWith(themes: Theme[], look: Omit<Theme, 'id'>): number {
  const text = (t: Omit<Theme, 'id'>) => JSON.stringify({ ...t, id: 0, name: '' })
  const there = themes.find((t) => text(t) === text(look))
  if (there) return there.id
  const id = Math.max(0, ...themes.map((t) => t.id)) + 1
  let name = look.name // one of its own, because a slide finds its design by name
  for (let n = 2; themes.some((t) => t.name === name); n++) name = `${look.name} ${n}`
  themes.push({ ...look, name, id })
  return id
}

// Which theme each kind of item uses. Pictures and videos fill the screen and designed slides have their own look, so they need none.
export type ThemeFor = Record<Exclude<Item['kind'], 'media' | 'design' | 'part'>, number>
export const DEFAULT_FOR: ThemeFor = { scripture: 1, song: 1, text: 1 }
