// Run with `npm test` (Node runs TypeScript directly).
import { test } from 'node:test'
import assert from 'node:assert/strict'
import { songItem, textItem, mediaItem, isVideo, scriptureItem, fit, parseSchedule, scheduleText, placement } from '../src/types.ts'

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

test('text size: short text gets the maximum, more lines or letters get less', () => {
  assert.equal(fit('Alleluia'), 6)
  assert.equal(fit('Alleluia', 9), 9)
  const eightLines = Array(8).fill('Yɛda wo ase').join('\n')
  assert.ok(fit(eightLines) * 1.3 * 8 <= 42)
  assert.ok(fit('word '.repeat(110)) < fit('word '.repeat(40)))
})

test('a schedule file reads back what was saved, and other files are refused', () => {
  const items = [textItem('Notices', 'Harvest'), mediaItem('C:/a.png')]
  assert.deepEqual(parseSchedule(scheduleText(items)), items)
  for (const bad of ['', 'hello', 'null', '[]', '{"items":[]}', '{"churchPresenterSchedule":1,"items":[{"kind":"song","title":"x","slides":[]}]}'])
    assert.throws(() => parseSchedule(bad), /not a Church Presenter schedule/)
})

test('outputs go to spare screens and never cover the operator', () => {
  const screen = (name: string, operator = false) => ({ name, width: 1920, height: 1080, operator })
  const desk = screen('A', true)
  assert.deepEqual(placement({}, [desk]), { live: 'off', stage: 'off' })
  assert.deepEqual(placement({}, [desk, screen('B')]), { live: 'B', stage: 'off' })
  assert.deepEqual(placement({}, [desk, screen('B'), screen('C')]), { live: 'B', stage: 'C' })
  assert.deepEqual(placement({ live: 'C' }, [desk, screen('B'), screen('C')]), { live: 'C', stage: 'B' })
  assert.deepEqual(placement({ stage: 'B' }, [desk, screen('B'), screen('C')]), { live: 'C', stage: 'B' })
  assert.deepEqual(placement({ live: 'C', stage: 'window' }, [desk, screen('B')]), { live: 'B', stage: 'window' }, 'C was unplugged')
  assert.deepEqual(placement({ live: 'A' }, [desk]), { live: 'off', stage: 'off' }, 'never the operator screen')
})
