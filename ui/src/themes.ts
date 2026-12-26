import type { Item, Theme } from './types'

// All three have ɛ, ɔ, Ɛ and Ɔ and come with the app, so slides look the same on every PC.
export const FONTS = ['Noto Sans Variable', 'Noto Serif Variable', 'Source Sans 3 Variable']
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

// Which theme each kind of item uses. Pictures and videos fill the screen and designed slides have their own look, so they need none.
export type ThemeFor = Record<Exclude<Item['kind'], 'media' | 'design'>, number>
export const DEFAULT_FOR: ThemeFor = { scripture: 1, song: 1, text: 1 }
