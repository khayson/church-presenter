import { test } from 'node:test'
import assert from 'node:assert/strict'
import { BLOCK, Phrases, wav } from '../src/listen.ts'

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
  assert.equal(phrases.flush()!.length / BLOCK, 19)
  assert.equal(phrases.flush(), null)
})

test('wav header', () => {
  const file = wav(new Float32Array([0, 1, -2]))
  const view = new DataView(file.buffer)
  assert.equal(file.length, 50)
  assert.equal(String.fromCharCode(...file.slice(0, 4), ...file.slice(8, 16)), 'RIFFWAVEfmt ')
  assert.equal(view.getUint32(24, true), 16000)
  assert.deepEqual([44, 46, 48].map((at) => view.getInt16(at, true)), [0, 32767, -32767]) // too loud is clipped, not wrapped
})
