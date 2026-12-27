import { test } from 'node:test'
import assert from 'node:assert/strict'
import { Auto, BLOCK, paragraphs, Phrases, wav } from '../src/listen.ts'

const block = (level: number) => new Float32Array(BLOCK).fill(level)
// Feeds one block per level and returns the length of each phrase, in blocks.
function run(levels: number[], phrases = new Phrases()) {
  return levels.map((l) => phrases.push(block(l))).filter((p) => p !== null).map((p) => p.length / BLOCK)
}
const many = (n: number, level: number) => Array(n).fill(level)

test('a pause ends a phrase, with a moment kept from before the first word', () => {
  assert.deepEqual(run([...many(20, 0), ...many(10, 0.1), ...many(20, 0)]), [19]) // 3 before, 10 spoken, 6 of pause
  assert.deepEqual(run(many(200, 0.001)), []) // silence is never sent
})

test('a short breath does not end it, and a noisy hall still has pauses', () => {
  assert.deepEqual(run([...many(10, 0.1), ...many(3, 0), ...many(10, 0.1), ...many(6, 0)]), [29])
  assert.deepEqual(run([...many(10, 0.2), ...many(6, 0.02)]), [16])
})

test('someone who never pauses is cut at the quietest moment, and nothing is lost', () => {
  const phrases = new Phrases()
  const levels = many(100, 0.1)
  levels[80] = 0.05
  assert.deepEqual(run(levels, phrases), [81])
  assert.equal(phrases.soFar()!.length / BLOCK, 19)
  assert.equal(new Phrases().soFar(), null)
})

test('automatic projection waits until it is sure, and shows each passage once', () => {
  const auto = new Auto()
  const said = (titles: string[], finished = false) =>
    auto.next(titles.map((t) => ({ title: t.replace('*', ''), quoted: t.endsWith('*'), whole: !t.includes(':') })), finished)?.title ?? null
  assert.equal(said(['John 3']), null) // a chapter waits for its verse
  assert.equal(said(['John 3']), null)
  assert.equal(said(['John 3:1']), null) // may still become 3:16
  assert.equal(said(['John 3:16']), null)
  assert.equal(said(['John 3:16']), 'John 3:16')
  assert.equal(said(['John 3:16']), null)
  assert.equal(said(['John 3:16', 'Romans 5:8'], true), 'Romans 5:8') // the finished phrase is sure at once
  assert.equal(said(['Psalms 23:1*'], true), 'Psalms 23:1')
  assert.equal(said(['Psalms 23:1*'], true), null) // still reading it
  assert.equal(said(['Psalms 23:1'], true), 'Psalms 23:1') // named again
})

test('wav header', () => {
  const file = wav(new Float32Array([0, 1, -2]))
  const view = new DataView(file.buffer)
  assert.equal(file.length, 50)
  assert.equal(String.fromCharCode(...file.slice(0, 4), ...file.slice(8, 16)), 'RIFFWAVEfmt ')
  assert.equal(view.getUint32(24, true), 16000)
  assert.deepEqual([44, 46, 48].map((at) => view.getInt16(at, true)), [0, 32767, -32767]) // too loud is clipped, not wrapped
})

test('short sentences read as one paragraph, and a verse stays right under its words', () => {
  const line = (text: string, ...heard: string[]) => ({ text, heard })
  assert.deepEqual(paragraphs([line('All things.'), line('Turn to John 3:16.', 'John 3:16'), line('Amen.')]),
    [line('All things. Turn to John 3:16.', 'John 3:16'), line('Amen.')])
  assert.equal(paragraphs([line('a'.repeat(150)), line('b')]).length, 2, 'not one endless paragraph')
})
