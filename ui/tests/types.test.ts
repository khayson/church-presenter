// Run with `npm test` (Node runs TypeScript directly).
import { test } from 'node:test'
import assert from 'node:assert/strict'
import { songItem, textItem, mediaItem, isVideo, scriptureItem } from '../src/types.ts'

test('song sections become slides, named by their first line', () => {
  const item = songItem({ id: 7, title: 'Amazing Grace', lyrics:
    'Verse 1\nAmazing grace\nhow sweet the sound\n\n[Chorus]\nMy chains are gone\n\n\nPre-chorus:\nOh\n\nNo label here\nsecond line' })
  assert.equal(item.kind, 'song')
  assert.equal(item.song, 7)
  assert.deepEqual(item.slides.map((s) => s.label), ['Verse 1', 'Chorus', 'Pre-chorus', undefined])
  assert.equal(item.slides[0].text, 'Amazing grace\nhow sweet the sound')
  assert.equal(item.slides[3].text, 'No label here\nsecond line')
})

test('a lone word like "Chorus" with nothing under it is sung, not a label', () => {
  assert.deepEqual(songItem({ id: 0, title: '', lyrics: 'Chorus' }).slides, [{ text: 'Chorus', caption: '', label: undefined }])
  assert.equal(songItem({ id: 0, title: ' ', lyrics: '' }).title, 'Untitled song')
})

test('Windows line endings split the same way', () => {
  assert.equal(songItem({ id: 0, title: 'x', lyrics: 'Verse 1\r\nYɛda wo ase\r\n\r\nChorus\r\nƆsoro' }).slides.length, 2)
})

test('text items split on blank lines and default their title', () => {
  const item = textItem('', 'Youth meeting\n\n  \nHarvest')
  assert.equal(item.title, 'Announcement')
  assert.deepEqual(item.slides.map((s) => s.text), ['Youth meeting', 'Harvest'])
})

test('media items are one full-screen slide named after the file', () => {
  const path = String.raw`D:\Church\Countdown.MP4`
  const item = mediaItem(path)
  assert.equal(item.title, 'Countdown.MP4')
  assert.equal(item.slides[0].media, path)
  assert.ok(isVideo(item.title) && !isVideo('logo.png'))
})

test('scripture titles show the range', () => {
  const v = (chapter: number, verse: number) => ({ book: 43, book_name: 'John', chapter, verse, text: '' })
  assert.equal(scriptureItem([v(3, 16), v(3, 17)]).title, 'John 3:16–17')
  assert.equal(scriptureItem([v(3, 36), v(4, 1)]).title, 'John 3:36–4:1')
})
