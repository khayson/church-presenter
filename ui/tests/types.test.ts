// Run with `npm test` (Node runs TypeScript directly).
import { test } from 'node:test'
import assert from 'node:assert/strict'
import { blocks, nameSlide, setLook, themeFor, splitSlides, songItem, textItem, mediaItem, isVideo, scriptureItem, selectionItem, versesTitle, fit, placement, screensChanged } from '../src/types.ts'

const words = (title: string, lyrics: string, id = 0) => ({ id, title, lyrics, theme: null })

test('several verses are named shortly, and go on one slide or on one each', () => {
  const v = (book: number, chapter: number, verse: number, text = 'x') => ({ book, book_name: book === 43 ? 'John' : 'Romans', chapter, verse, text })
  assert.equal(versesTitle([v(45, 8, 28)]), 'Romans 8:28')
  assert.equal(versesTitle([v(45, 8, 28), v(45, 8, 29), v(45, 8, 30), v(45, 8, 35)]), 'Romans 8:28–30, 35')
  assert.equal(versesTitle([v(43, 3, 16), v(43, 3, 18), v(45, 8, 28)]), 'John 3:16, 18; Romans 8:28')
  assert.equal(versesTitle([v(43, 3, 36), v(43, 4, 1), v(43, 4, 2)]), 'John 3:36–4:2')
  const near = selectionItem([v(45, 8, 28, 'a'), v(45, 8, 31, 'b')], true)
  assert.deepEqual(near.slides, [{ text: '28 a\n31 b', caption: 'Romans 8:28, 31' }])
  assert.equal(near.together!.length, 2)
  assert.ok(!('verses' in near))
  assert.equal(selectionItem([v(43, 3, 16, 'a'), v(45, 8, 28, 'b')], true).slides[0].text, 'John 3:16 a\nRomans 8:28 b')
  const each = selectionItem([v(43, 3, 16, 'a'), v(45, 8, 28, 'b')], false)
  assert.deepEqual([each.title, each.slides.map((s) => s.caption), each.verses!.length], ['John 3:16; Romans 8:28', ['John 3:16', 'Romans 8:28'], 2])
  const twi = (n: number) => ({ ...v(45, 8, n), also: { bible: 'asante_twi', book_name: 'Romafoɔ', text: 't' } })
  assert.equal(selectionItem([twi(28), twi(29)], true).slides[0].also, '28 t\n29 t')
})

test('slides of one song can have designs of their own', () => {
  const plain = 'Verse 1\nAmazing grace\n\nChorus\nMy chains\nare gone'
  const one = setLook(plain, 1, 'Harvest')
  assert.equal(one, 'Verse 1\nAmazing grace\n\n[design: Harvest]\nChorus\nMy chains\nare gone')
  const { slides } = songItem(words('x', one))
  assert.deepEqual(slides.map((s) => [s.look, s.label, s.text]), [[undefined, 'Verse 1', 'Amazing grace'], ['Harvest', 'Chorus', 'My chains\nare gone']])
  assert.equal(setLook(setLook(one, 0, 'Easter'), 1, 'Name [2]').match(/design/g)!.length, 2)
  assert.equal(songItem(words('x', setLook(plain, 1, 'Name [2]'))).slides[1].look, 'Name [2]')
  assert.equal(setLook(one, 1, null), plain)
  assert.equal(setLook(setLook(one, 0, 'Easter'), null, null), plain)
  assert.equal(splitSlides('song', one, 1).split('[design: Harvest]\nChorus\n').length, 3) // both halves keep it
  // The name goes under the design, wherever in the slide the cursor is.
  const { at, insert } = nameSlide('[design: Harvest]\nMy chains', 3, 'Chorus')
  assert.deepEqual([at, insert], [18, 'Chorus\n'])
  const text = textItem(words('x', '[design: Sermon]\nSo then faith\n— Romans 10:17'))
  assert.deepEqual(text.slides, [{ text: 'So then faith', caption: 'Romans 10:17', look: 'Sermon' }])
  const theme = (name: string) => ({ name }) as Parameters<typeof themeFor>[1][0]
  assert.equal(themeFor(slides[1], [theme('Harvest')], null)?.name, 'Harvest')
  assert.equal(themeFor(slides[1], [], theme('Other'))?.name, 'Other') // the theme was deleted
})

test('a verse in two languages has both texts and both names', () => {
  const v = { book: 43, book_name: 'John', chapter: 3, verse: 16, text: 'For God' }
  assert.deepEqual(scriptureItem([v]).slides, [{ text: 'For God', caption: 'John 3:16' }])
  const both = scriptureItem([{ ...v, also: { bible: 'asante_twi', book_name: 'Yohane', text: 'Na sɛnea' } }])
  assert.deepEqual(both.slides, [{ text: 'For God', also: 'Na sɛnea', caption: 'John 3:16 (Yohane 3:16)' }])
  assert.equal(both.title, 'John 3:16')
})

test('song sections become slides, named by their first line', () => {
  const item = songItem(words('Amazing Grace',
    'Verse 1\nAmazing grace\nhow sweet the sound\n\n[Chorus]\nMy chains are gone\n\n\nPre-chorus:\nOh\n\nNo label here\nsecond line', 7))
  assert.equal(item.kind, 'song')
  assert.equal(item.song, 7)
  assert.deepEqual(item.slides.map((s) => s.label), ['Verse 1', 'Chorus', 'Pre-chorus', undefined])
  assert.equal(item.slides[0].text, 'Amazing grace\nhow sweet the sound')
  assert.equal(item.slides[3].text, 'No label here\nsecond line')
})

test('a lone word like "Chorus" with nothing under it is sung, not a label', () => {
  assert.deepEqual(songItem(words('', 'Chorus', 0)).slides, [{ text: 'Chorus', caption: '', label: undefined }])
  assert.equal(songItem(words(' ', '', 0)).title, 'Untitled song')
})

test('Windows line endings split the same way', () => {
  assert.equal(songItem(words('x', 'Verse 1\r\nYɛda wo ase\r\n\r\nChorus\r\nƆsoro', 0)).slides.length, 2)
})

test('text items split on blank lines and default their title', () => {
  const item = textItem(words('', 'Youth meeting\n\n  \nHarvest'))
  assert.equal(item.title, 'Announcement')
  assert.deepEqual(item.slides.map((s) => s.text), ['Youth meeting', 'Harvest'])
})

test('each slide knows where its words are, so a click on it can put the cursor there', () => {
  const body = '\n Verse 1\r\nYɛda wo ase\r\n\r\n\n  Harvest  \n'
  assert.deepEqual(blocks(body).map((b) => body.slice(b.start, b.end)), ['Verse 1\r\nYɛda wo ase', 'Harvest'])
  assert.deepEqual(blocks(' \n\n '), [])
})

test('section buttons name the slide the cursor is in, or start the next one', () => {
  const press = (body: string, cursor: number, section: string) => {
    const { at, insert } = nameSlide(body, cursor, section)
    return body.slice(0, at) + insert + body.slice(at)
  }
  assert.equal(press('', 0, 'Verse'), 'Verse 1\n')
  assert.equal(press('one\ntwo\n\nthree', 6, 'Verse'), 'Verse 1\none\ntwo\n\nthree')
  assert.equal(press('Verse 1\none\n\ntwo', 15, 'Verse'), 'Verse 1\none\n\nVerse 2\ntwo')
  assert.equal(press('Verse 1\none', 11, 'Chorus'), 'Verse 1\none\n\nChorus\n')
  assert.equal(press('Verse 1\none\n\n', 13, 'Verse'), 'Verse 1\none\n\nVerse 2\n')
  assert.equal(press('Verse 1\none\n', 12, 'Bridge'), 'Verse 1\none\n\nBridge\n')
})

test('long slides are cut, and every part of a verse keeps its name', () => {
  assert.equal(splitSlides('song', 'Verse 1\na\nb\nc\n\nd', 2), 'Verse 1\na\nb\n\nVerse 1\nc\n\nd')
  assert.equal(splitSlides('text', 'Ending\na\nb', 2), 'Ending\na\n\nb')
})

test('a song keeps its own theme', () => {
  assert.equal(songItem({ ...words('x', 'y'), theme: 4 }).theme, 4)
  assert.ok(!('theme' in songItem(words('x', 'y'))))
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
  // A verse fills the screen, and a word is never too long for it.
  const john = 'For God so loved the world, that he gave his only begotten Son, that whosoever believeth in him should not perish, but have everlasting life.'
  assert.ok(fit(john, 8, 89 / 1.2, 40) > 4.8)
  assert.ok(fit('Mahershalalhashbaz', 11, 40) * 0.5 * 18 <= 40)
  // Two short lines are broken to fill the screen, but the four lines of a verse stay whole.
  const grace = ['Amazing grace, how sweet the sound', 'That saved a wretch like me', 'I once was lost, but now am found', 'Was blind, but now I see']
  assert.equal(fit(grace.slice(0, 2).join('\n'), 8), 8)
  const four = fit(grace.join('\n'), 8)
  assert.ok(four > 5 && four * 15 <= 92, String(four))
  const eightLines = Array(8).fill('Yɛda wo ase').join('\n')
  assert.ok(fit(eightLines) * 1.3 * 8 <= 45)
  assert.ok(fit('word '.repeat(110)) < fit('word '.repeat(40)))
})

test('outputs go to spare screens and never cover the operator', () => {
  const screen = (name: string, operator = false) => ({ name, x: 0, y: 0, width: 1920, height: 1080, operator })
  const desk = screen('A', true)
  assert.deepEqual(placement({}, [desk]), { live: 'off', stage: 'off' })
  assert.deepEqual(placement({}, [desk, screen('B')]), { live: 'B', stage: 'off' })
  assert.deepEqual(placement({}, [desk, screen('B'), screen('C')]), { live: 'B', stage: 'C' })
  assert.deepEqual(placement({ live: 'C' }, [desk, screen('B'), screen('C')]), { live: 'C', stage: 'B' })
  assert.deepEqual(placement({ stage: 'B' }, [desk, screen('B'), screen('C')]), { live: 'C', stage: 'B' })
  assert.deepEqual(placement({ live: 'C', stage: 'window' }, [desk, screen('B')]), { live: 'B', stage: 'window' }, 'C was unplugged')
  assert.deepEqual(placement({ live: 'A' }, [desk]), { live: 'off', stage: 'off' }, 'never the operator screen')
  assert.deepEqual(placement({ live: 'window' }, [desk]), { live: 'window', stage: 'off' }, 'trying things without a projector')
  assert.deepEqual(placement({ live: 'window', stage: 'window' }, [desk, screen('B')]), { live: 'B', stage: 'window' }, 'the projector was plugged in')
  assert.equal(screensChanged([desk], [desk, screen('B')]), true, 'plugged in')
  assert.equal(screensChanged([desk], [{ ...desk, width: 1 }]), true)
  assert.equal(screensChanged([desk], [{ ...desk, operator: false }]), false, 'the desk was moved to another screen')
})
