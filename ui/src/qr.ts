// Draws the square code for the phone remote. Only what that needs: version 3 (29 by 29), up to 53 letters, always the same mask.
// The standard is ISO/IEC 18004; "correct" makes the 15 extra bytes with which a phone repairs what it reads wrong.
const SIZE = 29, DATA = 55, EXTRA = 15

const exp: number[] = [], log: number[] = []
for (let i = 0, x = 1; i < 255; i++, x = x << 1 ^ (x & 128 ? 0x11d : 0)) { exp[i] = x; log[x] = i }
const times = (a: number, b: number) => (a && b ? exp[(log[a] + log[b]) % 255] : 0)

export function correct(data: number[], extra: number): number[] {
  let divisor = [1]
  for (let i = 0; i < extra; i++) divisor = [...divisor, 0].map((d, n) => d ^ (n ? times(divisor[n - 1], exp[i]) : 0))
  const rest = [...data, ...Array(extra).fill(0)]
  for (let i = 0; i < data.length; i++) { const by = rest[i]; divisor.forEach((d, n) => (rest[i + n] ^= times(d, by))) }
  return rest.slice(data.length)
}

// Rows of dark (true) and light squares, without the white edge that belongs around it.
export function qr(text: string): boolean[][] {
  const bytes = [...new TextEncoder().encode(text)]
  if (bytes.length > DATA - 2) throw new Error('Too long for the code')
  // "Bytes follow", how many, the bytes, four zeros; each cut in halves of four bits because the first is only four long.
  const halves = [4, bytes.length >> 4, bytes.length & 15, ...bytes.flatMap((b) => [b >> 4, b & 15]), 0]
  const data = Array.from({ length: halves.length / 2 }, (_, i) => halves[i * 2] << 4 | halves[i * 2 + 1])
  for (let i = 0; data.length < DATA; i++) data.push(i % 2 ? 0x11 : 0xec)
  const bits = [...data, ...correct(data, EXTRA)].flatMap((b) => [7, 6, 5, 4, 3, 2, 1, 0].map((n) => (b >> n & 1) === 1))

  const grid: (boolean | null)[][] = Array.from({ length: SIZE }, () => Array(SIZE).fill(null))
  const set = (x: number, y: number, dark: boolean) => { if (x >= 0 && y >= 0 && x < SIZE && y < SIZE) grid[y][x] = dark }
  for (let i = 0; i < SIZE; i++) { set(6, i, i % 2 === 0); set(i, 6, i % 2 === 0) }
  // The squares in three corners, with a light line around them, and the small one in the fourth.
  for (const [cx, cy, r] of [[3, 3, 4], [SIZE - 4, 3, 4], [3, SIZE - 4, 4], [22, 22, 2]])
    for (let y = -r; y <= r; y++) for (let x = -r; x <= r; x++) {
      const ring = Math.max(Math.abs(x), Math.abs(y))
      set(cx + x, cy + y, r === 2 ? ring !== 1 : ring !== 2 && ring !== 4)
    }
  // Which mask and how much repair (0 and L), twice.
  const kind = [...'111011111000100'].map((b) => b === '1')
  kind.forEach((dark, i) => {
    set(i < 6 ? i : i === 6 ? 7 : 8, i < 8 ? 8 : i === 8 ? 7 : 14 - i, dark)
    if (i < 7) set(8, SIZE - 1 - i, dark)
    else set(SIZE - 15 + i, 8, dark)
  })
  set(8, SIZE - 8, true)
  // The bits go up and down in columns of two from the right, around everything that is there already.
  let at = 0
  for (let right = SIZE - 1, up = true; right > 0; right -= 2, up = !up) {
    if (right === 6) right = 5
    for (let i = 0; i < SIZE; i++) for (const x of [right, right - 1]) {
      const y = up ? SIZE - 1 - i : i
      if (grid[y][x] === null) grid[y][x] = (bits[at++] ?? false) !== ((x + y) % 2 === 0)
    }
  }
  return grid as boolean[][]
}
