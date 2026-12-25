import { test } from 'node:test'
import assert from 'node:assert/strict'
import { asText, day, paragraphs, safeName } from '../src/sermon.ts'

const line = (at: number, text: string, verses: string[] = []) => ({ at, text, verses })

test('a minute of phrases becomes one paragraph, with each verse named once', () => {
  const lines = [line(0, 'Open to John 3:16.', ['John 3:16']), line(30, 'John 3:16 again.', ['John 3:16', 'Psalms 23:1']), line(60, 'Amen.')]
  assert.deepEqual(paragraphs(lines), [line(0, 'Open to John 3:16. John 3:16 again.', ['John 3:16', 'Psalms 23:1']), line(60, 'Amen.')])
  assert.equal(lines[0].text, 'Open to John 3:16.') // the saved lines are left alone
  assert.deepEqual(paragraphs([]), [])
})

test('text file', () => {
  const at = new Date(2026, 11, 20, 9, 5).getTime() / 1000
  assert.equal(asText({ id: 1, title: 'Grace', started: at }, [line(at, 'Amen.', ['John 3:16'])]),
    `Grace\n${day(at)}, 09:05\n\n[09:05] Amen.\nVerses: John 3:16\n`)
})

test('file names Windows accepts', () => assert.equal(safeName('John 3:16 / what?'), 'John 3 16 what'))
