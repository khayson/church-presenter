// Photos that come with the app: ui/public/photos, with a small copy for lists. All CC0, see CREDITS.txt there.
export const PHOTOS = [
  'bible-on-pew', 'congregation', 'aisle', 'open-bible', 'holy-bible', 'bible-at-sunset',
  'bible-and-mic', 'daffodils', 'cross', 'desert-journey', 'christmas-tree', 'gold-lights',
  'starry-night', 'prayer', 'candle', 'candles', 'birthday-candles', 'sunrise-sea',
  'forest-light', 'golden-sky', 'mountain', 'water', 'wheat-field', 'wheat-at-sunset',
  'microphone', 'white-flower', 'poppy', 'rings', 'fireworks', 'fireworks-blue',
  'balloons', 'baby-feet', 'bread', 'grapes', 'guitar', 'friends',
  'raised-hand', 'stage-lights',
] as const
export type Photo = `photo:${(typeof PHOTOS)[number]}`

// A slide or theme names one of them as "photo:candles"; anything else is a file on this PC.
export const photoUrl = (path: string, small = false) => (path.startsWith('photo:') ? `/photos/${small ? 'small/' : ''}${path.slice(6)}.jpg` : null)
