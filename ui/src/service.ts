import type { Item } from './types.ts'

// What the Service screen works by: red is what the church sees, amber (Next) is what Space sends.
export type Place = { item: Item; at: number }

export const same = (a: Item | null | undefined, b: Item | null | undefined) => !!a && !!b && a.kind === b.kind && a.title === b.title
export const stopOf = (service: Item[], item: Item | null | undefined) => {
  const at = item ? service.indexOf(item) : -1
  return at >= 0 ? at : service.findIndex((i) => same(i, item)) // the one on the screen may be an older copy
}

// What comes next. waiting: what the operator chose; here: what is live, or was before Clear; stop: how far the order of service is.
// null at the end of a passage that is not in the order of service: there the next verse of the Bible comes.
export function nextUp(waiting: Place | null, here: Place | null, stop: Place | null, service: Item[]): Place | null {
  if (waiting) return waiting
  if (here && here.at + 1 < here.item.slides.length) return { item: here.item, at: here.at + 1 }
  const planned = !here || !stop || same(here.item, stop.item)
  if (!planned && here.item.verses) return null
  if (!planned) return nextUp(null, stop, stop, service) // a song or video put in between: on with where the service was
  const at = stopOf(service, stop?.item ?? here?.item)
  if (at < 0 && here?.item.verses) return null
  const item = service[at + 1]
  return item?.slides.length ? { item, at: 0 } : null
}

// The Bible opens by itself for these.
export const needsBible = (item: Item) => item.kind === 'scripture' || ((item.kind === 'text' || item.kind === 'design') && /sermon/i.test(item.title))
