// What a short search means in the Bible that is open: after Matthew 5, "9" is Matthew 5:9 and "6:3" is Matthew 6:3.
// chapter is null while only a book is chosen; last is the last verse of the chapter, as far as it is known.
export type Where = { name: string; chapter: number | null; chapters: number; last: number }

export function inContext(typed: string, at: Where | null): string {
  if (!at) return typed
  const n = String.raw`(\d{1,3})`, range = String.raw`(?:\s*(?:-|–|to)\s*(\d{1,3}))?`, verse = String.raw`(?:verses?|vv?s?)\.?`
  const both = typed.match(new RegExp(`^(?:ch(?:ap(?:ter)?)?\\.?\\s*)?${n}(?:\\s*[:.]\\s*|\\s+${verse}\\s*|\\s+)${n}${range}$`, 'i'))
  if (both) return `${at.name} ${both[1]}:${both[2]}${both[3] ? '-' + both[3] : ''}`
  const chapter = typed.match(new RegExp(`^ch(?:ap(?:ter)?)?\\.?\\s*${n}$`, 'i'))
  if (chapter) return `${at.name} ${chapter[1]}`
  const one = typed.match(new RegExp(`^(${verse})?\\s*${n}${range}$`, 'i'))
  if (!one) return typed
  const number = +one[2]
  if (at.chapter === null) return number <= at.chapters ? `${at.name} ${number}` : typed
  if (number <= at.last || one[1]) return `${at.name} ${at.chapter}:${number}${one[3] ? '-' + one[3] : ''}`
  return number <= at.chapters ? `${at.name} ${number}` : typed
}
