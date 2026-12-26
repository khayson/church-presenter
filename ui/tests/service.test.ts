import { test } from 'node:test'
import assert from 'node:assert/strict'
import { needsBible, nextUp, stopOf } from '../src/service.ts'
import type { Item } from '../src/types.ts'

const item = (title: string, slides = 1, more: Partial<Item> = {}): Item => ({ kind: 'text', title, slides: Array.from({ length: slides }, (_, i) => ({ text: `${i}`, caption: '' })), ...more })
const song = item('Song', 3), sermon = item('Sermon', 4), last = item('News')
const service = [song, sermon, last]
const verse = item('Romans 8:28', 1, { kind: 'scripture', verses: [] })
const at = (i: Item, n: number) => ({ item: i, at: n })

test('Next runs through the service from the first item to the last', () => {
  assert.deepEqual(nextUp(null, null, null, service), at(song, 0))
  assert.deepEqual(nextUp(null, at(song, 0), at(song, 0), service), at(song, 1))
  assert.deepEqual(nextUp(null, at(song, 2), at(song, 2), service), at(sermon, 0))
  assert.equal(nextUp(null, at(last, 0), at(last, 0), service), null)
  assert.equal(nextUp(null, null, null, []), null)
})

test('what the operator chose comes first', () => assert.deepEqual(nextUp(at(verse, 0), at(song, 0), at(song, 0), service), at(verse, 0)))

test('after a verse in the middle of the sermon comes the next verse, not the next item', () =>
  assert.equal(nextUp(null, at(verse, 0), at(sermon, 1), service), null))

test('after a video in the middle of the sermon the sermon goes on where it was', () => {
  assert.deepEqual(nextUp(null, at(item('clip.mp4'), 0), at(sermon, 1), service), at(sermon, 2))
  assert.deepEqual(nextUp(null, at(item('clip.mp4'), 0), at(sermon, 3), service), at(last, 0))
})

test('a passage of the service is followed by the service, one on its own by the Bible', () => {
  const planned = item('John 3:16', 1, { kind: 'scripture', verses: [] })
  assert.deepEqual(nextUp(null, at(planned, 0), at(planned, 0), [planned, last]), at(last, 0))
  assert.equal(nextUp(null, at(verse, 0), null, service), null)
})

test('an edited copy is still found in the service', () => {
  assert.equal(stopOf(service, { ...sermon }), 1)
  assert.equal(stopOf(service, null), -1)
  assert.ok(needsBible(verse) && needsBible(item('Sermon, 27 December')) && !needsBible(song))
})
