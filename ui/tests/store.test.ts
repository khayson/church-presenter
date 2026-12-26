import test from 'node:test'
import assert from 'node:assert/strict'
import { bringBack } from '../src/store.ts'

test('lost settings come back, and present ones are never replaced', () => {
  const kept = new Map<string, string>()
  Object.assign(globalThis, { localStorage: { get length() { return kept.size }, setItem: (k: string, v: string) => kept.set(k, v) } })
  bringBack(null)
  bringBack('{"half')
  assert.equal(kept.size, 0)
  bringBack('{"services":"[1]","themes":"[2]"}')
  assert.deepEqual([...kept], [['services', '[1]'], ['themes', '[2]']])
  bringBack('{"services":"[]"}')
  assert.equal(kept.get('services'), '[1]')
})
