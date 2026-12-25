// How a saved transcript is laid out, on screen and in the text file.
export type Sermon = { id: number; title: string; started: number } // times are seconds since 1970
export type Line = { at: number; text: string; verses: string[] }

// Phrases are cut at every breath, which is tiring to read, so a minute of them becomes one paragraph.
export function paragraphs(lines: Line[]): Line[] {
  const all: Line[] = []
  for (const line of lines) {
    const last = all.at(-1)
    if (last && line.at - last.at < 60) {
      last.text += ' ' + line.text
      last.verses = [...new Set([...last.verses, ...line.verses])]
    } else all.push({ ...line })
  }
  return all
}

export const clock = (at: number) => new Date(at * 1000).toLocaleTimeString('en-GB', { hour: '2-digit', minute: '2-digit' })
export const day = (at: number) => new Date(at * 1000).toLocaleDateString('en-GB', { weekday: 'long', day: 'numeric', month: 'long', year: 'numeric' })
export const nameOf = (s: Sermon) => s.title || day(s.started)

export const asText = (s: Sermon, lines: Line[]) =>
  [s.title, `${day(s.started)}, ${clock(s.started)}`].filter(Boolean).join('\n') + '\n\n' +
  paragraphs(lines).map((p) => `[${clock(p.at)}] ${p.text}\n${p.verses.length ? `Verses: ${p.verses.join(', ')}\n` : ''}`).join('\n')

// A name Windows accepts for a file.
export const safeName = (name: string) => name.replace(/[\\/:*?"<>|]/g, ' ').replace(/\s+/g, ' ').trim().slice(0, 100)
