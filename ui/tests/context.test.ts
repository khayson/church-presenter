import { test } from 'node:test'
import assert from 'node:assert/strict'
import { inContext } from '../src/context.ts'

test('a number is read where the Bible is open', () => {
  const matthew5 = { name: 'Matthew', chapter: 5, chapters: 28, last: 48 }
  const says = (typed: string) => inContext(typed, matthew5)
  for (const typed of ['9', 'v9', 'verse 9', 'vs. 9']) assert.equal(says(typed), 'Matthew 5:9', typed)
  assert.equal(says('9-12'), 'Matthew 5:9-12')
  assert.equal(says('verses 9 to 12'), 'Matthew 5:9-12')
  for (const typed of ['6:3', '6 3', '6.3', 'chapter 6 verse 3', 'ch 6 v 3']) assert.equal(says(typed), 'Matthew 6:3', typed)
  assert.equal(says('chapter 7'), 'Matthew 7')
  for (const typed of ['John 3:16', 'love', '1 john', '1 cor 13', 'verse', '3 days']) assert.equal(says(typed), typed)
})

test('a number that can not be a verse is a chapter, and after a book it always is', () => {
  assert.equal(inContext('20', { name: 'Psalms', chapter: 1, chapters: 150, last: 6 }), 'Psalms 20')
  assert.equal(inContext('200', { name: 'Psalms', chapter: 1, chapters: 150, last: 6 }), '200')
  assert.equal(inContext('5', { name: 'Matthew', chapter: null, chapters: 28, last: 0 }), 'Matthew 5')
  assert.equal(inContext('5 9', { name: 'Matthew', chapter: null, chapters: 28, last: 0 }), 'Matthew 5:9')
  assert.equal(inContext('9', null), '9')
})
