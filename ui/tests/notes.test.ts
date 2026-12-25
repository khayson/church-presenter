import { test } from 'node:test'
import assert from 'node:assert/strict'
import { deflateRawSync } from 'node:zlib'
import { copyTitle, readFile, referencesIn, slidesFrom, sunday, withVerses } from '../src/notes.ts'
import { textItem } from '../src/types.ts'

const slides = (notes: string) => slidesFrom(notes).split('\n\n')

test('a WhatsApp message becomes one slide per announcement, without its marks', () => {
  assert.deepEqual(slides('[10:15, 25/12/2026] Ama Mensah: *ANNOUNCEMENTS*\r\n\r\n1. *Youth meeting* on _Friday_ at 6 pm\r\n2. Harvest is on 10 January.\r\nBring a friend!\r\n3. Choir: ~5pm~ 4 pm'),
    ['ANNOUNCEMENTS', '1. Youth meeting on Friday at 6 pm', '2. Harvest is on 10 January.\nBring a friend!', '3. Choir: 5pm 4 pm'])
  assert.deepEqual(slides('- Youth meeting\n- Harvest'), ['Youth meeting', 'Harvest'])
  assert.deepEqual(slides('Yɛda wo ase *_paa_*'), ['Yɛda wo ase paa'])
})

test('a heading keeps its bullets, and a short announcement stays together', () => {
  assert.deepEqual(slides('Bring:\n* Bible\n* Pen'), ['Bring:\n• Bible\n• Pen'])
  assert.deepEqual(slides('1. Faith\n- hears\n- acts\n2. Hope'), ['1. Faith\n• hears\n• acts', '2. Hope'])
  assert.deepEqual(slides('Youth meeting\nFriday 6 pm\nMain hall'), ['Youth meeting\nFriday 6 pm\nMain hall'])
})

test('long notes are cut between sentences and lines, and lose no words', () => {
  const sentence = 'Faith comes by hearing, and hearing by the word of God, says the apostle. '
  const long = slides(sentence.repeat(7).trim())
  assert.ok(long.length >= 3 && long.every((s) => s.length <= 220 && s.endsWith('.')))
  assert.equal(long.join(' '), sentence.repeat(7).trim())
  assert.deepEqual(slides(Array.from({ length: 8 }, (_, i) => `Line ${i}`).join('\n')).length, 8)
  assert.deepEqual(slides('Point one\n' + 'word '.repeat(20)), ['Point one', 'word '.repeat(20).trim()])
  assert.equal(slidesFrom(''), '')
  assert.equal(slidesFrom(slidesFrom(sentence.repeat(7))), slidesFrom(sentence.repeat(7)), 'doing it twice changes nothing')
})

test('references are found the way people write them', () => {
  const last = (text: string) => referencesIn(text).found.map((tries) => tries.at(-1))
  assert.deepEqual(last('Faith comes by hearing (Rom 10:17).'), ['Rom 10:17'])
  assert.deepEqual(referencesIn('We read Romans 8:28').found[0], ['We read Romans 8:28', 'Romans 8:28'])
  assert.ok(referencesIn('in First Corinthians chapter 13 verse 4').found[0].includes('1 Corinthians 13:4'))
  assert.ok(referencesIn('2nd Timothy 3:16').found[0].includes('2 Timothy 3:16'))
  assert.ok(referencesIn('see 1 Cor. 13:4–7').found[0].includes('1 Cor. 13:4-7'))
  assert.deepEqual(last('John chapter 3 verse 16 to 18'), ['John 3:16-18'])
  assert.deepEqual(last('Yohane 3 v 16'), ['Yohane 3:16'])
  assert.deepEqual(last('Mt. 5:3, 5-7'), ['Mt. 5:3,5-7'])
  assert.deepEqual(last('John 3:16; Romans 5:8'), ['John 3:16', 'Romans 5:8'])
  assert.deepEqual(last('John 3:16-4:2'), ['John 3:16-4:2'])
  for (const none of ['Friday 6:30 pm', 'Sunday 9:30am', 'at 6:30', 'GHS 50', 'Psalm']) assert.deepEqual(last(none), [], none)
})

test('a slide that is only a reference is recognised', () => {
  for (const yes of ['John 3:16', 'Text: John 3:16', 'Bible Reading: 1 Cor 13:4-7', '(Song of Solomon 2:1)', 'John 3:16; Romans 5:8', 'Main text - John 3 verse 16', 'Closing: 2 Corinthians 5:7'])
    assert.equal(referencesIn(yes).alone, true, yes)
  for (const no of ['God is love, 1 John 4:8', 'Harvest', 'Faith comes by hearing (Rom 10:17)']) assert.equal(referencesIn(no).alone, false, no)
})

test('verses are put in once, and a reference that does not exist stays', async () => {
  const look = async (tries: string[]) => {
    if (tries.includes('Rom 10:17')) return [{ title: 'Romans 10:17', text: 'So then faith' }]
    if (tries.includes('John 1:1-2')) return [{ title: 'John 1:1', text: 'In the beginning' }, { title: 'John 1:2', text: 'The same' }]
    return []
  }
  const first = await withVerses('John 1:1-2\n\nFaith comes (Rom 10:17)\n\nJohn 99:1', look)
  assert.equal(first.words, 'In the beginning\n— John 1:1\n\nThe same\n— John 1:2\n\nFaith comes (Rom 10:17)\n\nSo then faith\n— Romans 10:17\n\nJohn 99:1')
  assert.equal(first.added, 3)
  assert.deepEqual(await withVerses(first.words, look), { words: first.words, added: 0 })
  assert.equal(slidesFrom(first.words), first.words)
  const item = textItem({ id: 0, title: '', lyrics: first.words, theme: null })
  assert.deepEqual(item.slides[0], { text: 'In the beginning', caption: 'John 1:1' })
})

// A zip file with one or more parts, packed the way Office does it.
function zip(parts: Record<string, string>) {
  const locals: Buffer[] = [], central: Buffer[] = []
  let at = 0
  for (const [name, text] of Object.entries(parts)) {
    const data = deflateRawSync(Buffer.from(text))
    const local = Buffer.alloc(30), entry = Buffer.alloc(46)
    local.writeUInt32LE(0x04034b50, 0); local.writeUInt16LE(8, 8); local.writeUInt16LE(name.length, 26)
    entry.writeUInt32LE(0x02014b50, 0); entry.writeUInt16LE(8, 10); entry.writeUInt32LE(data.length, 20)
    entry.writeUInt16LE(name.length, 28); entry.writeUInt32LE(at, 42)
    locals.push(local, Buffer.from(name), data); central.push(entry, Buffer.from(name))
    at += 30 + name.length + data.length
  }
  const end = Buffer.alloc(22)
  end.writeUInt32LE(0x06054b50, 0); end.writeUInt16LE(Object.keys(parts).length, 10); end.writeUInt32LE(at, 16)
  return new Uint8Array(Buffer.concat([...locals, ...central, end]))
}

test('Word and PowerPoint files are read', async () => {
  const word = zip({ '[Content_Types].xml': '<x/>', 'word/document.xml':
    '<w:body><w:p w:rsid="1"><w:pPr><w:b/></w:pPr><w:r><w:t>Faith &amp; </w:t></w:r><w:r><w:t xml:space="preserve">hɔpe</w:t></w:r></w:p><w:p/>' +
    '<w:p><w:pPr><w:numPr></w:numPr></w:pPr><w:r><w:t>One</w:t><w:br/><w:t>two</w:t></w:r></w:p></w:body>' })
  assert.equal(await readFile('a.DOCX', word), 'Faith & hɔpe\n\n• One\ntwo')
  const slide = (t: string) => `<a:p><a:r><a:t>${t}</a:t></a:r></a:p><a:p><a:endParaRPr/></a:p>`
  assert.equal(await readFile('a.pptx', zip({ 'ppt/slides/slide10.xml': slide('Ten'), 'ppt/slides/slide2.xml': slide('Two') + slide('lines') })), 'Two\nlines\n\nTen')
  await assert.rejects(readFile('a.docx', new Uint8Array(50)), /damaged/)
  await assert.rejects(readFile('a.pdf', new Uint8Array(50)), /copy the words/)
})

test('titles are dated for the coming Sunday', () => {
  assert.equal(sunday(new Date(2026, 11, 25)), '27 December')
  assert.equal(sunday(new Date(2026, 11, 27)), '27 December')
  assert.equal(copyTitle('Announcements, 27 December', new Date(2026, 11, 29)), 'Announcements, 3 January')
  assert.equal(copyTitle('Announcements, 27 December', new Date(2026, 11, 26)), 'Announcements, 27 December, copy')
  assert.equal(copyTitle('Church rules'), 'Church rules, copy')
})
