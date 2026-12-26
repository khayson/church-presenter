// The graphics that come with the app, drawn by us as shapes: sharp at any size, in any colour, and free to give away.
// --a, --b, --c and --d are the part's colours. No ids, gradients or patterns inside: a slide is on screen many times at once.
export type Graphic = {
  group: 'Signs' | 'Patterns' | 'Frames'
  size: [w: number, h: number]
  colors: string[] // to start with
  fit: 'whole' | 'fill' | 'stretch' // in a box of another shape: keep it whole, cut off what sticks out, or stretch
  svg: string
}

const range = (n: number) => Array.from({ length: n }, (_, i) => i)
const draw = (n: number, f: (i: number) => string) => range(n).map(f).join('')
const n2 = (n: number) => +n.toFixed(2)
const rect = (x: number, y: number, w: number, h: number, c: string, more = '') => `<rect x="${n2(x)}" y="${n2(y)}" width="${n2(w)}" height="${n2(h)}" fill="var(--${c})" ${more}/>`
const disc = (x: number, y: number, r: number, c: string, more = '') => `<circle cx="${n2(x)}" cy="${n2(y)}" r="${n2(r)}" fill="var(--${c})" ${more}/>`
const ring = (x: number, y: number, r: number, width: number, c: string) => `<circle cx="${n2(x)}" cy="${n2(y)}" r="${r}" fill="none" stroke="var(--${c})" stroke-width="${width}"/>`
const path = (d: string, c: string, more = '') => `<path d="${d}" fill="var(--${c})" ${more}/>`
const pen = (d: string, width: number, c: string, more = 'stroke-linecap="round" stroke-linejoin="round"') => `<path d="${d}" fill="none" stroke="var(--${c})" stroke-width="${width}" ${more}/>`
const around = (x: number, y: number, r: number, degrees: number) => { const a = (degrees * Math.PI) / 180; return `${n2(x + r * Math.cos(a))} ${n2(y + r * Math.sin(a))}` }
// The same "random" numbers every time, so a pattern never changes.
const chance = (i: number) => { const v = Math.sin(i * 127.1 + 11.7) * 43758.5453; return v - Math.floor(v) }

// The middle of a pattern with loose pieces is left empty, for words.
const inMiddle = (x: number, y: number) => x > 16 && x < 144 && y > 21 && y < 76

// Kente: narrow strips sewn together, where blocks of plain stripes change places with woven figures.
const WEAVES: ((x: number, y: number) => string)[] = [
  (x, y) => rect(x, y, 20, 20, 'a') + draw(3, (i) => rect(x, y + 3 + i * 6, 20, 2, 'c')),
  (x, y) => rect(x, y, 20, 20, 'd') + draw(10, (i) => { const w = 4 + Math.min(i, 9 - i) * 4; return rect(x + 10 - w / 2, y + i * 2, w, 2, 'a') })
    + draw(6, (i) => { const w = 4 + Math.min(i, 5 - i) * 4; return rect(x + 10 - w / 2, y + 4 + i * 2, w, 2, 'b') }),
  (x, y) => rect(x, y, 20, 20, 'b') + draw(4, (i) => rect(x + 2 + i * 5, y, 1.5, 20, 'a')),
  (x, y) => rect(x, y, 20, 20, 'c') + draw(10, (i) => rect(x + Math.min(i, 9 - i) * 2, y + i * 2, 5, 2, 'a') + rect(x + 10 + Math.min(i, 9 - i) * 2 - 1, y + i * 2, 3, 2, 'd')),
]
const kente = (across: number, down: number) => `<g shape-rendering="crispEdges">${draw(across * down, (i) => {
  const x = i % across, y = Math.floor(i / across)
  return WEAVES[(x + y * 2 + (y % 3)) % 4](x * 20, y * 20)
})}${draw(down - 1, (y) => rect(0, (y + 1) * 20 - 0.5, across * 20, 1, 'd'))}</g>`

const leaf = (x: number, y: number, length: number, width: number, degrees: number, c: string) =>
  path(`M0 0C${n2(length * 0.3)} ${-width} ${n2(length * 0.75)} ${-width} ${length} 0C${n2(length * 0.75)} ${width} ${n2(length * 0.3)} ${width} 0 0z`, c, `transform="translate(${n2(x)} ${n2(y)}) rotate(${n2(degrees)})"`)
const wave = (y: number, high: number, long: number, shift: number, c: string) =>
  path(`M${-long + shift} ${y}${draw(Math.ceil(160 / long) + 3, () => `q${long / 4} ${-high} ${long / 2} 0t${long / 2} 0`)}V95H-60z`, c)
const spark = (x: number, y: number, r: number, c: string) => path(`M${x} ${y - r}Q${x} ${y} ${x + r} ${y}Q${x} ${y} ${x} ${y + r}Q${x} ${y} ${x - r} ${y}Q${x} ${y} ${x} ${y - r}z`, c)
const HEART = 'M50 92C20 66 6 50 6 32C6 17 17 8 29 8C39 8 46 14 50 22C54 14 61 8 71 8C83 8 94 17 94 32C94 50 80 66 50 92z'

const sign = (colors: string[], svg: string, size: [number, number] = [100, 100]): Graphic => ({ group: 'Signs', size, colors, fit: 'whole', svg })
const pattern = (colors: string[], svg: string, size: [number, number] = [160, 90]): Graphic => ({ group: 'Patterns', size, colors, fit: 'fill', svg })
const frame = (colors: string[], svg: string, size: [number, number], fit: Graphic['fit'] = 'stretch'): Graphic => ({ group: 'Frames', size, colors, fit, svg })

export const GRAPHICS: Record<string, Graphic> = {
  'Cross': sign(['#e9b44c'], path('M43 2h14v28h25v14H57v54H43V44H18V30h25z', 'a')),
  'Flared cross': sign(['#e9b44c'], path('M39 2h22l-5 27l27-5v20l-27-5l5 59H39l5-59l-27 5V24l27 5z', 'a')),
  'Crown': sign(['#e9b44c', '#b3282d'], path('M13 72L5 27L29 46L50 12L71 46L95 27L87 72z', 'a') + rect(13, 78, 74, 10, 'a') + disc(5, 23, 5, 'a') + disc(50, 9, 6, 'a') + disc(95, 23, 5, 'a') + draw(3, (i) => disc(30 + i * 20, 62, 4, 'b'))),
  'Dove': sign(['#ffffff'], path('M5 47C10 38 21 35 30 40C33 23 50 8 82 3C79 14 76 22 70 30C79 27 88 27 97 30C89 42 80 50 70 54C68 68 58 76 45 77C37 85 25 91 9 92C19 86 25 79 28 71C20 66 17 58 17 51z', 'a')),
  'Flame': sign(['#e2552b', '#f6c044'], path('M50 3C58 24 84 38 84 64C84 84 69 97 50 97C31 97 16 84 16 64C16 50 25 42 30 30C34 38 38 42 42 43C40 28 43 14 50 3z', 'a') + path('M51 48C56 61 67 67 67 79C67 90 59 97 50 97C41 97 33 90 33 79C33 70 45 63 51 48z', 'b')),
  'Open Bible': sign(['#ffffff', '#8a2432'], path('M50 26L96 22V88C80 84 62 86 50 94C38 86 20 84 4 88V22z', 'b') + path('M48 24C37 14 21 13 8 16V79C21 76 37 77 48 86z', 'a') + path('M52 24C63 14 79 13 92 16V79C79 76 63 77 52 86z', 'a')
    + draw(4, (i) => pen(`M16 ${29 + i * 11}C24 ${27 + i * 11} 32 ${28 + i * 11} 40 ${33 + i * 11}M84 ${29 + i * 11}C76 ${27 + i * 11} 68 ${28 + i * 11} 60 ${33 + i * 11}`, 2.4, 'b'))),
  'Cup and bread': sign(['#e9b44c', '#f7ead0'], disc(50, 19, 17, 'b') + pen('M50 9V29M40 19H60', 2.6, 'a') + path('M25 38H75C75 57 66 67 55 69V82C64 84 71 88 72 96H28C29 88 36 84 45 82V69C34 67 25 57 25 38z', 'a')),
  'Candle': sign(['#f7ead0', '#f2a33a', '#fbe3a2'], path('M50 2C54 14 63 20 63 30C63 38 57 43 50 43C43 43 37 38 37 30C37 20 46 14 50 2z', 'b') + path('M50 20C52 26 56 29 56 34C56 38 53 40 50 40C47 40 44 38 44 34C44 29 48 26 50 20z', 'c') + pen('M50 40V50', 2.5, 'b') + path('M36 50C42 46 58 46 64 50V98H36z', 'a')),
  'Christmas star': sign(['#f6d27a'], path('M50 0L54.500 39L67 33L61 45.500L86 50L61 54.500L67 67L54.500 61L50 100L45.500 61L33 67L39 54.500L14 50L39 45.500L33 33L45.500 39z', 'a')),
  'Heart (Akoma)': sign(['#b3282d'], path(HEART, 'a')),
  'Adinkrahene': sign(['#e9b44c'], disc(50, 50, 12, 'a') + ring(50, 50, 25.5, 9, 'a') + ring(50, 50, 43.5, 9, 'a')),
  'Olive branch': sign(['#6f8f4e', '#4d6a35'], pen('M10 90C34 74 62 48 88 12', 2.6, 'b') + draw(6, (i) => { const t = i / 6, x = 18 + t * 62, y = 84 - t * 64; return leaf(x, y, 25 - i, 6, -100 + i * 3, 'a') + leaf(x + 3, y - 3, 25 - i, 6, 6 - i * 4, 'b') }) + leaf(86, 16, 18, 5, -56, 'a')),
  'Wheat': sign(['#e2a63a', '#b97b1f'], pen('M50 98V26', 2.6, 'b') + draw(6, (i) => leaf(50, 70 - i * 9, 22, 6, -58, 'a') + leaf(50, 70 - i * 9, 22, 6, -122, 'a')) + leaf(50, 27, 24, 6, -90, 'a') + leaf(50, 92, 26, 4, -35, 'b') + leaf(50, 86, 26, 4, -145, 'b')),
  'Palm leaf': sign(['#3f7d4c', '#2d5d38'], '<g transform="translate(8 14) scale(.85)">' + draw(13, (i) => { const y = 88 - i * 6, l = 14 + 30 * Math.sin((i + 2) / 5.2); return leaf(50, y, l, 3.6, -26 - i * 3, 'a') + leaf(50, y, l, 3.6, -154 + i * 3, 'a') }) + leaf(50, 14, 14, 3, -90, 'a') + pen('M50 99V12', 2.2, 'b') + '</g>'),
  'Talking drum': sign(['#b5562b', '#f3dcae', '#5b2a18'], path('M16 14C20 40 41 42 41 50C41 58 20 60 16 86H84C80 60 59 58 59 50C59 42 80 40 84 14z', 'a') + draw(7, (i) => pen(`M${20 + i * 10} 14L${42 + i * 2.7} 50L${20 + i * 10} 86`, 1.8, 'b')) + rect(39, 46, 22, 8, 'c') + rect(12, 6, 76, 10, 'c', 'rx="5"') + rect(12, 84, 76, 10, 'c', 'rx="5"') + rect(18, 8.500, 64, 3, 'b', 'rx="1.5"')),
  'Music': sign(['#ffffff'], path('M34 18L86 6V22L34 34z', 'a') + pen('M37 26V78M83 14V66', 6, 'a', '') + `<g transform="rotate(-18 27 80)"><ellipse cx="27" cy="80" rx="14" ry="10.500" fill="var(--a)"/></g><g transform="rotate(-18 73 68)"><ellipse cx="73" cy="68" rx="14" ry="10.500" fill="var(--a)"/></g>`),
  'Microphone': sign(['#ffffff'], rect(35, 4, 30, 52, 'a', 'rx="15"') + pen('M22 42C22 60 34 71 50 71C66 71 78 60 78 42M50 71V92M34 94H66', 6, 'a')),
  'Wedding rings': sign(['#d9a93f', '#efd08a'], ring(36, 58, 26, 7, 'a') + ring(64, 58, 26, 7, 'b') + pen('M50 36A26 26 0 0 1 61 50', 7, 'a', '') + path('M64 6L73 15L64 27L55 15z', 'b')),
  'Church': sign(['#ffffff', '#e9b44c'], path('M47 2h6v7h7v6h-7v10h-6V15h-7V9h7z', 'b') + path('M50 22L68 42V56L94 68V96H6V68L32 56V42z', 'a') + path('M41 96V78C41 66 59 66 59 78V96z', 'b') + disc(50, 50, 6, 'b') + path('M16 96V80C16 73 26 73 26 80V96zM74 96V80C74 73 84 73 84 80V96z', 'b')),
  'Water': sign(['#8fd0e6', '#ffffff'], path('M50 3C62 26 84 44 84 65C84 84 69 97 50 97C31 97 16 84 16 65C16 44 38 26 50 3z', 'a') + pen('M30 66C31 76 38 83 47 85', 5, 'b')),
  'Gift': sign(['#b3282d', '#f0c75e'], rect(10, 32, 80, 16, 'a') + rect(15, 52, 70, 44, 'a') + rect(43, 32, 14, 64, 'b') + pen('M50 30C36 30 24 24 27 14C31 4 47 12 50 30C53 12 69 4 73 14C76 24 64 30 50 30z', 6, 'b')),
  'Offering basket': sign(['#c08a45', '#7a4f1f', '#f0c75e'], disc(34, 34, 12, 'c') + disc(54, 27, 12, 'c') + disc(70, 37, 11, 'c') + path('M8 44H92L80 92H20z', 'a') + draw(3, (i) => pen(`M${15 + i * 2.6} ${58 + i * 11}H${85 - i * 2.6}`, 2.4, 'b')) + draw(7, (i) => pen(`M${20 + i * 10} 48L${27 + i * 7.7} 90`, 2.4, 'b')) + rect(4, 40, 92, 8, 'b', 'rx="4"')),
  'Phone off': sign(['#ffffff', '#d3323a'], rect(27, 4, 46, 92, 'a', 'rx="8"') + rect(33, 15, 34, 62, 'b', 'rx="2" opacity=".18"') + disc(50, 87, 4, 'b') + pen('M12 88L88 12', 8, 'b')),
  'Clock': sign(['#ffffff'], ring(50, 50, 43, 8, 'a') + pen('M50 24V52L67 62', 7, 'a')),
  'Place': sign(['#ffffff'], path('M50 98C30 70 16 54 16 36C16 16 32 3 50 3C68 3 84 16 84 36C84 54 70 70 50 98zM50 23A13 13 0 1 0 50 49A13 13 0 1 0 50 23z', 'a', 'fill-rule="evenodd"')),
  'Calendar': sign(['#ffffff', '#b3282d'], rect(8, 14, 84, 80, 'a', 'rx="7"') + path('M8 38V21A7 7 0 0 1 15 14H85A7 7 0 0 1 92 21V38z', 'b') + pen('M29 6V22M71 6V22', 7, 'a') + draw(8, (i) => rect(20 + (i % 4) * 17, 50 + Math.floor(i / 4) * 18, 10, 10, 'b', 'rx="2"'))),

  'Kente band': pattern(['#f0b429', '#1f7a45', '#b8292f', '#16130f'], kente(16, 1), [320, 20]),
  'Kente cloth': pattern(['#f0b429', '#1f7a45', '#b8292f', '#16130f'], kente(8, 5), [160, 100]),
  'Adinkra cloth': pattern(['#7a2e22', '#e8c9a0'], rect(0, 0, 160, 90, 'a') + draw(15, (i) => {
    const x = (i % 5) * 32, y = Math.floor(i / 5) * 30
    return i % 2 ? `<g transform="translate(${x + 7} ${y + 6}) scale(.18)" style="--a:var(--b)">${path(HEART, 'a')}</g>` : disc(x + 16, y + 15, 2.3, 'b') + ring(x + 16, y + 15, 5, 1.7, 'b') + ring(x + 16, y + 15, 8.6, 1.7, 'b')
  }) + draw(3, (l) => pen(`${draw(4, (i) => `M${(i + 1) * 32 - 1.4 + l * 1.4} 0V90`)}${draw(2, (i) => `M0 ${(i + 1) * 30 - 1.4 + l * 1.4}H160`)}`, 0.45, 'b'))),
  'Sun rays': pattern(['#f2b632', '#f6c95d'], rect(0, 0, 160, 90, 'a') + draw(18, (i) => path(`M80 92L${around(80, 92, 190, 180 + i * 10)}L${around(80, 92, 190, 185 + i * 10)}z`, 'b'))),
  'Hills': pattern(['#e8a23d', '#b9502f', '#6d2a35', '#331a2d'], rect(0, 0, 160, 90, 'a') + disc(112, 44, 15, 'a', 'style="filter:brightness(1.35)"') + path('M0 56C24 40 44 44 66 54C92 66 120 42 160 50V90H0z', 'b') + path('M0 70C30 56 58 66 84 70C112 74 136 60 160 66V90H0z', 'c') + path('M0 82C34 72 70 84 104 80C128 77 144 78 160 82V90H0z', 'd')),
  'Water waves': pattern(['#0f3b57', '#17567a', '#2478a0', '#4aa3c4'], rect(0, 0, 160, 90, 'a') + wave(46, 9, 56, 0, 'b') + wave(60, 8, 48, 18, 'c') + wave(75, 7, 40, 6, 'd')),
  'Night sky': pattern(['#0d1838', '#f4e3b0'], rect(0, 0, 160, 90, 'a') + draw(140, (i) => inMiddle(chance(i) * 160, chance(i + 200) * 90) ? '' : disc(chance(i) * 160, chance(i + 200) * 90, 0.18 + chance(i + 400) * 0.42, 'b')) + draw(9, (i) => spark(n2(8 + i * 17 + chance(i + 50) * 8), n2(6 + chance(i + 70) * 18), n2(1.6 + chance(i + 90) * 2), 'b'))),
  'Church windows': pattern(['#1b2550', '#c8963e', '#7d2440', '#2f6d7a'], rect(0, 0, 160, 90, 'a') + draw(5, (i) => {
    const x = i * 32 + 3, arch = (by: number, c: string) => path(`M${x + by} 92V${38}A${13 - by} ${15.500 - by} 0 0 1 ${x + 26 - by} 38V92z`, c)
    return arch(0, 'b') + arch(1.3, i % 2 ? 'c' : 'd') + rect(x + 12.4, 23, 1.2, 70, 'b') + rect(x + 1, 38, 24, 1.2, 'b') + rect(x + 1, 62, 24, 1.2, 'b') + path(`M${x + 13} 42L${x + 21} 50.500L${x + 13} 59L${x + 5} 50.500z`, 'b') + path(`M${x + 13} 45L${x + 18.500} 50.500L${x + 13} 56L${x + 7.500} 50.500z`, i % 2 ? 'd' : 'c')
  })),
  'Confetti': pattern(['#f0b429', '#d3323a', '#2f8f5b', '#3b6fd1'], draw(130, (i) => {
    const x = chance(i) * 160, y = chance(i + 300) * 90, c = 'abcd'[i % 4]
    if (inMiddle(x, y)) return ''
    return i % 3 ? rect(x, y, 4.6, 1.7, c, `transform="rotate(${Math.round(chance(i + 600) * 180)} ${n2(x)} ${n2(y)})"`) : disc(x, y, 1.2, c)
  })),
  'Leaves': pattern(['#123d2c', '#1d5a40', '#2c7a55'], rect(0, 0, 160, 90, 'a') + draw(11, (k) => {
    const x = (k % 4) * 46 + (Math.floor(k / 4) % 2) * 22 - 6, y = Math.floor(k / 4) * 34 + 34
    return `<g transform="translate(${x} ${y}) rotate(${-60 + chance(k) * 120}) scale(.62)">${draw(7, (i) => leaf(0, -i * 7, 26 - i * 2, 4, -34, k % 2 ? 'b' : 'c') + leaf(0, -i * 7, 26 - i * 2, 4, -146, k % 2 ? 'b' : 'c'))}</g>`
  })),

  'Brush stroke': frame(['#ffffff'], pen('M3 11C60 1.5 130 1 197 5.5', 3.6, 'a', 'stroke-linecap="round"'), [200, 14]),
  'Ribbon': frame(['#b3282d', '#7d1a20'], path('M0 26H24V74H0L10 50zM200 26H176V74H200L190 50z', 'b') + path('M14 12H186V62H14z', 'a') + path('M14 62H24V74zM186 62H176V74z', 'b', 'style="filter:brightness(.6)"'), [200, 80]),
  'Seal': frame(['#e9b44c'], path(`M${range(48).map((i) => around(50, 50, i % 2 ? 45 : 50, i * 7.5)).join('L')}z`, 'a'), [100, 100], 'whole'),
  'Arch': frame(['#ffffff'], path('M0 140V50A50 50 0 0 1 100 50V140z', 'a'), [100, 140]),
  'Thin frame': frame(['#e9b44c'], pen('M1.500 1.500H158.500V88.500H1.500z', 0.5, 'a', '') + pen('M3.500 3.500H156.500V86.500H3.500z', 0.25, 'a', ''), [160, 90]),
  'Corner leaves': frame(['#6f8f4e', '#4d6a35'], draw(4, (k) => `<g transform="translate(${k % 2 ? 160 : 0} ${k > 1 ? 90 : 0}) scale(${k % 2 ? -1 : 1} ${k > 1 ? -1 : 1})">${draw(6, (i) => leaf(2 + i * 6, 2, 13 - i, 2.8, 62 - i * 5, i % 2 ? 'a' : 'b') + leaf(2, 2 + i * 5, 13 - i, 2.8, 28 + i * 5, i % 2 ? 'b' : 'a'))}</g>`), [160, 90]),
}
