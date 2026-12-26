import { test } from 'node:test'
import assert from 'node:assert/strict'
import { arrow, designFrom, lookOf, designItem, handles, HEIGHT, lineUp, newShape, newText, pack, resize, snap, turnTo, unpack } from '../src/design.ts'
import { existsSync, readdirSync, readFileSync } from 'node:fs'
import { GRAPHICS } from '../src/graphics.ts'
import { PHOTOS, photoUrl } from '../src/photos.ts'
import { TEMPLATES } from '../src/templates.ts'
import { PHOTO_THEMES, STARTERS, themeWith, withPhotoThemes } from '../src/themes.ts'
import { fit, parseSchedule, scheduleText } from '../src/types.ts'

const near = (a: number, b: number) => assert.ok(Math.abs(a - b) < 1e-9, `${a} is not ${b}`)

test('a design keeps everything, and its words are there for the stage and the lists', () => {
  const slides = TEMPLATES.map((t) => t.make())
  assert.deepEqual(unpack(pack(slides)), slides)
  const item = designItem({ id: 4, title: 'Harvest', lyrics: pack(slides), theme: null })
  assert.equal(item.slides.length, slides.length)
  assert.equal(item.slides[1].text, 'Title\nSecond line')
  assert.deepEqual(parseSchedule(scheduleText([item])), [item])
  for (const broken of ['', 'x', '{}', '{"slides":[{}]}']) assert.deepEqual(unpack(broken), [])
})

test('ready-made slides keep their words on the slide and only use graphics there are', () => {
  for (const { name, make } of TEMPLATES) for (const p of make().parts) {
    if (p.type === 'text') assert.ok(p.x >= 0 && p.y >= 0 && p.x + p.w <= 100 && p.y + p.h <= HEIGHT, name)
    if (p.type === 'graphic') assert.equal(p.colors.length, GRAPHICS[p.name].colors.length, name)
  }
  assert.equal(new Set(TEMPLATES.map((t) => t.name)).size, TEMPLATES.length)
})

test('every photo is there, with a small copy and its credit', () => {
  const folder = new URL('../public/', import.meta.url), credits = readFileSync(new URL('photos/CREDITS.txt', folder), 'utf8')
  for (const name of PHOTOS) {
    for (const small of [false, true]) assert.ok(existsSync(new URL('.' + photoUrl(`photo:${name}`, small), folder)), name)
    assert.ok(credits.includes(`\n${name}.jpg: `), name)
  }
  assert.equal(readdirSync(new URL('photos/small/', folder)).length, PHOTOS.length)
  assert.equal(photoUrl('C:\\church\\choir.jpg'), null)
})

test('any words can be shown in a slide design', () => {
  const psalm = 'The LORD is my shepherd; I shall not want. '.repeat(9)
  for (const t of TEMPLATES) {
    const theme = { ...lookOf(t.name, t.make()), id: 1 }, d = designFrom({ text: psalm, also: 'Awurade ne me hwɛfoɔ', caption: 'Psalms 23:1' }, theme, fit)
    const words = d.parts.flatMap((p) => (p.type === 'text' ? [p] : []))
    assert.deepEqual(words.map((p) => p.text), [psalm, 'Awurade ne me hwɛfoɔ', 'Psalms 23:1'], t.name) // none of the design's own words
    assert.equal(d.parts.length - 3, t.make().parts.filter((p) => p.type !== 'text').length, t.name)
    for (const p of words) assert.ok(p.x >= 0 && p.x + p.w <= 100 && p.y >= 0 && p.y + p.h <= HEIGHT && p.h > 5 && p.size > 1, `${t.name} ${JSON.stringify(p)}`)
  }
  const list = lookOf('Announcements', TEMPLATES.find((t) => t.name === 'Announcements')!.make())
  assert.ok(list.room!.y > 10) // under the blue bar
  assert.equal(lookOf('Empty', { background: '#ffffff', picture: null, dim: 0, parts: [] }).color, '#101418')
})

test('the same slide design is one theme', () => {
  const themes = structuredClone(STARTERS), look = lookOf('Harvest', TEMPLATES.find((t) => t.name === 'Harvest')!.make())
  const id = themeWith(themes, look)
  assert.equal(themeWith(JSON.parse(JSON.stringify(themes)), look), id) // after a restart too
  assert.equal(themes.length, STARTERS.length + 1)
})

test('photo themes are added to the own ones without taking their numbers', () => {
  const own = [{ ...STARTERS[0], id: 9, name: 'Ours' }], all = withPhotoThemes(own)
  assert.equal(all[0], own[0])
  assert.equal(new Set(all.map((t) => t.id)).size, 1 + PHOTO_THEMES.length)
})

test('graphics have no ids and no broken numbers', () => {
  for (const [name, g] of Object.entries(GRAPHICS)) assert.doesNotMatch(g.svg, /NaN|undefined| id=/, name)
})

test('a box is pulled into line with the slide and with other boxes', () => {
  const box = { x: 30.5, y: 10, w: 40, h: 7 }
  assert.deepEqual(snap(box, []), { x: 30, y: 10, lines: [{ x: 50 }] })
  assert.deepEqual(snap({ ...box, x: 21, y: 30.3 }, [{ x: 0, y: 20, w: 9, h: 10 }]), { x: 21, y: 30, lines: [{ y: 30 }] })
  assert.deepEqual(snap({ ...box, x: 12 }, []).lines, [])
})

test('resizing keeps the opposite corner where it is, also when turned', () => {
  assert.deepEqual(resize({ x: 10, y: 10, w: 20, h: 10, turn: 0 }, 'se', 5, 5, false), { x: 10, y: 10, w: 25, h: 15 })
  assert.deepEqual(resize({ x: 10, y: 10, w: 20, h: 10, turn: 0 }, 'w', -5, 9, false), { x: 5, y: 10, w: 25, h: 10 })
  assert.deepEqual(resize({ x: 10, y: 10, w: 20, h: 10, turn: 0 }, 'se', 20, 0, true), { x: 10, y: 10, w: 40, h: 20 })
  assert.equal(resize({ x: 10, y: 10, w: 20, h: 10, turn: 0 }, 'e', -99, 0, false).w, 0.4)
  // Turned a quarter: the box's right side points down, so pulling down makes it wider and its top stays.
  const r = resize({ x: 10, y: 10, w: 20, h: 10, turn: 90 }, 'e', 0, 6, false)
  near(r.w, 26); near(r.h, 10)
  near(r.y + r.h / 2 - r.w / 2, 5); near(r.x + r.w / 2, 20)
})

test('slides of a text can be decorated', () => {
  const d = designFrom({ text: 'So then faith', caption: 'Romans 10:17' }, null, fit)
  assert.deepEqual(d.parts.map((p) => p.type === 'text' && p.text), ['So then faith', 'Romans 10:17'])
  assert.equal(designFrom({ text: 'x', caption: '' }, null, fit).parts.length, 1)
})

test('turning follows the mouse, and is easy to make straight', () => {
  const box = { x: 40, y: 20, w: 20, h: 10 } // its middle is at 50, 25
  assert.equal(turnTo(box, 50, 5, false), 0)
  assert.equal(turnTo(box, 50.5, 5, false), 0) // nearly straight
  assert.equal(turnTo(box, 80, 25, false), 90)
  assert.equal(turnTo(box, 20, 25, false), -90)
  assert.equal(turnTo(box, 50, 45, false), 180)
  assert.equal(turnTo(box, 57.28, 5, false), 20)
  assert.equal(turnTo(box, 57.28, 5, true), 15)
})

test('the arrow at a handle points the way the handle goes', () => {
  const at = (turn: number) => ['n', 'ne', 'e', 'se', 's', 'sw', 'w', 'nw'].map((h) => arrow(h, turn).replace('-resize', ''))
  assert.deepEqual(at(0), ['ns', 'nesw', 'ew', 'nwse', 'ns', 'nesw', 'ew', 'nwse'])
  assert.deepEqual(at(90), ['ew', 'nwse', 'ns', 'nesw', 'ew', 'nwse', 'ns', 'nesw'])
  assert.deepEqual(at(-45), at(135))
  assert.deepEqual(at(-180), at(0))
})

test('a thin line has no handles on top of each other', () => {
  assert.equal(handles(300, 200).length, 8)
  assert.deepEqual(handles(300, 4), ['e', 's', 'w'])
  assert.deepEqual(handles(4, 300), ['e', 's', 'n'])
  assert.deepEqual(handles(300, 30), ['nw', 'ne', 'se', 'sw', 'n', 's'])
})

test('lining up', () => {
  const p = newShape({ x: 1, y: 1, w: 20, h: 10 })
  lineUp(p, 'middle'); lineUp(p, 'centre')
  assert.deepEqual([p.x, p.y], [40, (HEIGHT - 10) / 2])
  const t = newText({ x: 1, y: 1, w: 20, h: 10 }, '')
  lineUp(t, 'right'); lineUp(t, 'bottom')
  assert.deepEqual([t.x, t.y], [75, HEIGHT - 15])
})
