import { describe, expect, it } from 'vitest'
import { blockFor, drawCall, fill, findSpace, fitInCell, flipAcross, pixelAt, regionBetween, spriteNumber, usedCells } from '../sprites'

function sheet(cols: number, rows: number, drawn: [number, number][]) {
  const width = cols * 16
  const rgba = new Uint8Array(width * rows * 16 * 4)
  for (const [col, row] of drawn) rgba[((row * 16 + 5) * width + col * 16 + 5) * 4 + 3] = 255
  return usedCells(rgba, width, rows * 16)
}

describe('adding one picture to the sheet', () => {
  it('goes in the first empty square, reading along each row', () => {
    const used = sheet(4, 2, [[0, 0], [1, 0], [3, 0]])
    expect(findSpace(used, 4, blockFor(16, 16, 4))).toEqual({ col: 2, row: 0 })
  })
  it('starts a new row below when the sheet is full, and never a new column', () => {
    const used = sheet(2, 1, [[0, 0], [1, 0]])
    expect(findSpace(used, 2, blockFor(16, 16, 2))).toEqual({ col: 0, row: 1 })
  })
  it('keeps a picture of several squares together', () => {
    const used = sheet(4, 2, [[1, 0], [0, 1]])
    const block = blockFor(32, 32, 4)
    expect(block).toEqual({ cols: 2, rows: 2, fitted: false })
    expect(findSpace(used, 4, block)).toEqual({ col: 2, row: 0 })
  })
  it('keeps an odd-sized picture at its own size, in the squares that cover it', () => {
    expect(blockFor(20, 31, 8)).toEqual({ cols: 2, rows: 2, fitted: false })
    expect(blockFor(40, 12, 8)).toEqual({ cols: 3, rows: 1, fitted: false })
  })
  it('shrinks only a picture wider than the sheet', () => {
    expect(blockFor(64, 16, 2)).toEqual({ cols: 1, rows: 1, fitted: true })
    expect(fitInCell(64, 32)).toEqual({ x: 0, y: 4, w: 16, h: 8 })
  })
  it('numbers squares as gfx.spr does', () => {
    expect(spriteNumber(0, 0, 8)).toBe(1)
    expect(spriteNumber(7, 0, 8)).toBe(8)
    expect(spriteNumber(0, 1, 8)).toBe(9)
  })
})

describe('a sprite of any size', () => {
  it('is the block between the two squares picked, either way round', () => {
    expect(regionBetween({ col: 3, row: 2 }, { col: 1, row: 0 })).toEqual({ col: 1, row: 0, cols: 3, rows: 3 })
  })
  it('is drawn by number when it is one square and by place and size when it is more', () => {
    expect(drawCall({ col: 1, row: 1, cols: 1, rows: 1 }, 8)).toBe('gfx.spr(10, x, y)')
    expect(drawCall({ col: 2, row: 0, cols: 3, rows: 2 }, 8)).toBe('gfx.sspr(32, 0, 48, 32, x, y)')
  })
})

describe('drawing', () => {
  const red: [number, number, number, number] = [255, 0, 77, 255]
  it('fills the patch it is poured in and stops at other colours', () => {
    // 3 wide, 2 high: a wall down the middle column.
    const data = new Uint8ClampedArray(3 * 2 * 4)
    data.set([1, 1, 1, 255], 4)
    data.set([1, 1, 1, 255], 16)
    fill(data, 3, 2, 0, 0, red)
    expect(pixelAt(data, 3, 0, 1)).toEqual(red)
    expect(pixelAt(data, 3, 1, 0)).toEqual([1, 1, 1, 255])
    expect(pixelAt(data, 3, 2, 0)[3]).toBe(0)
  })
  it('flips left to right', () => {
    const data = new Uint8ClampedArray(3 * 1 * 4)
    data.set(red, 0)
    flipAcross(data, 3, 1)
    expect(pixelAt(data, 3, 2, 0)).toEqual(red)
    expect(pixelAt(data, 3, 0, 0)[3]).toBe(0)
  })
})

describe('copying a sprite', () => {
  it('lands with its top left on the square picked', async () => {
    const { copyTo } = await import('../sprites')
    expect(copyTo({ col: 0, row: 0, cols: 1, rows: 1 }, { col: 3, row: 2 }, 8)).toEqual({ col: 3, row: 2, cols: 1, rows: 1 })
  })
  it('moves left to stay on the sheet when it is wider than the room there', async () => {
    const { copyTo } = await import('../sprites')
    expect(copyTo({ col: 0, row: 0, cols: 2, rows: 2 }, { col: 7, row: 1 }, 8)).toEqual({ col: 6, row: 1, cols: 2, rows: 2 })
  })
})
