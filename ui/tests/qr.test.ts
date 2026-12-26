import { test } from 'node:test'
import assert from 'node:assert/strict'
import { correct, qr } from '../src/qr.ts'

test('the repair bytes are those of the worked example in the standard texts', () => {
  const hello = [32, 91, 11, 120, 209, 114, 220, 77, 67, 64, 236, 17, 236, 17, 236, 17]
  assert.deepEqual(correct(hello, 10), [196, 35, 39, 119, 235, 215, 231, 226, 93, 23])
})

test('the code has its corners and fits an address', () => {
  const grid = qr('http://192.168.100.100:7373/#k7mq2xwp')
  assert.equal(grid.length, 29)
  assert.ok(grid.every((row) => row.length === 29 && row.every((d) => typeof d === 'boolean')))
  for (const [x, y] of [[0, 0], [22, 0], [0, 22]]) assert.ok(grid[y][x] && !grid[y + 1][x + 1] && grid[y + 3][x + 3])
  assert.throws(() => qr('x'.repeat(54)))
})
