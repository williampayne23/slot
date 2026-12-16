/** The side of one sprite, in pixels: the square Usagi cuts `sprites.png` into. */
export const CELL = 16
/** How many sprites wide a new sheet is. A sheet's width is never changed afterwards, because
 *  sprites are numbered along each row and a wider sheet would renumber every one below the top. */
export const NEW_COLS = 8

export interface Block {
  cols: number
  rows: number
  /** The picture is not made of whole squares, so it is fitted into one. */
  fitted: boolean
}

/**
 * The squares a picture takes. It keeps its own size, whatever that is, in as many squares as
 * cover it; only one wider than the whole sheet is shrunk, into a single square.
 */
export function blockFor(width: number, height: number, sheetCols: number): Block {
  const cols = Math.ceil(width / CELL)
  if (width > 0 && height > 0 && cols <= sheetCols) return { cols, rows: Math.ceil(height / CELL), fitted: false }
  return { cols: 1, rows: 1, fitted: true }
}

/** Which squares have anything drawn in them, by row then column, from the sheet's RGBA pixels. */
export function usedCells(rgba: ArrayLike<number>, width: number, height: number): boolean[][] {
  const cols = Math.floor(width / CELL)
  const rows = Math.floor(height / CELL)
  const used = Array.from({ length: rows }, () => Array<boolean>(cols).fill(false))
  for (let y = 0; y < rows * CELL; y++) {
    for (let x = 0; x < cols * CELL; x++) {
      if (rgba[(y * width + x) * 4 + 3]) used[Math.floor(y / CELL)]![Math.floor(x / CELL)] = true
    }
  }
  return used
}

/**
 * The first place, reading along each row, where a block of empty squares fits. The row may be
 * past the end of the sheet, which then grows downwards.
 */
export function findSpace(used: boolean[][], sheetCols: number, block: Block): { col: number; row: number } {
  const free = (row: number, col: number) => !used[row]?.[col]
  for (let row = 0; ; row++) {
    for (let col = 0; col + block.cols <= sheetCols; col++) {
      let fits = true
      for (let r = 0; r < block.rows && fits; r++) {
        for (let c = 0; c < block.cols && fits; c++) fits = free(row + r, col + c)
      }
      if (fits) return { col, row }
    }
  }
}

/** The number `gfx.spr` knows a square by. */
export function spriteNumber(col: number, row: number, sheetCols: number): number {
  return row * sheetCols + col + 1
}

/** How a picture is drawn into one square: as large as fits, centred, never stretched. */
export function fitInCell(width: number, height: number): { x: number; y: number; w: number; h: number } {
  const scale = Math.min(CELL / width, CELL / height)
  const w = Math.max(1, Math.round(width * scale))
  const h = Math.max(1, Math.round(height * scale))
  return { x: Math.floor((CELL - w) / 2), y: Math.floor((CELL - h) / 2), w, h }
}

/** A block of squares on the sheet: one sprite, however large. */
export interface Region {
  col: number
  row: number
  cols: number
  rows: number
}

/** The block between two squares, whichever way round they were picked. */
export function regionBetween(a: { col: number; row: number }, b: { col: number; row: number }): Region {
  const col = Math.min(a.col, b.col)
  const row = Math.min(a.row, b.row)
  return { col, row, cols: Math.abs(a.col - b.col) + 1, rows: Math.abs(a.row - b.row) + 1 }
}

/**
 * Where a copy of a region lands when a square is picked for it: its top left on that square,
 * moved left if it would otherwise hang off the side of the sheet.
 */
export function copyTo(from: Region, square: { col: number; row: number }, sheetCols: number): Region {
  const col = Math.max(0, Math.min(square.col, sheetCols - from.cols))
  return { col, row: square.row, cols: from.cols, rows: from.rows }
}

/** The Lua that draws a region: by number for one square, by its place and size for more. */
export function drawCall(r: Region, sheetCols: number): string {
  if (r.cols === 1 && r.rows === 1) return `gfx.spr(${spriteNumber(r.col, r.row, sheetCols)}, x, y)`
  return `gfx.sspr(${r.col * CELL}, ${r.row * CELL}, ${r.cols * CELL}, ${r.rows * CELL}, x, y)`
}

export type Rgba = [number, number, number, number]
export const CLEAR: Rgba = [0, 0, 0, 0]

/** Usagi's sixteen colours, in the order of its gfx.COLOR_ names. */
export const PALETTE: { name: string; rgb: [number, number, number] }[] = [
  { name: 'BLACK', rgb: [0, 0, 0] },
  { name: 'DARK_BLUE', rgb: [29, 43, 83] },
  { name: 'DARK_PURPLE', rgb: [126, 37, 83] },
  { name: 'DARK_GREEN', rgb: [0, 135, 81] },
  { name: 'BROWN', rgb: [171, 82, 54] },
  { name: 'DARK_GRAY', rgb: [95, 87, 79] },
  { name: 'LIGHT_GRAY', rgb: [194, 195, 199] },
  { name: 'WHITE', rgb: [255, 241, 232] },
  { name: 'RED', rgb: [255, 0, 77] },
  { name: 'ORANGE', rgb: [255, 163, 0] },
  { name: 'YELLOW', rgb: [255, 236, 39] },
  { name: 'GREEN', rgb: [0, 228, 54] },
  { name: 'BLUE', rgb: [41, 173, 255] },
  { name: 'INDIGO', rgb: [131, 118, 156] },
  { name: 'PINK', rgb: [255, 119, 168] },
  { name: 'PEACH', rgb: [255, 204, 170] },
]

export function pixelAt(data: ArrayLike<number>, width: number, x: number, y: number): Rgba {
  const i = (y * width + x) * 4
  return [data[i]!, data[i + 1]!, data[i + 2]!, data[i + 3]!]
}

function same(a: Rgba, b: Rgba): boolean {
  return (a[3] === 0 && b[3] === 0) || (a[0] === b[0] && a[1] === b[1] && a[2] === b[2] && a[3] === b[3])
}

export function paint(data: Uint8ClampedArray, width: number, x: number, y: number, color: Rgba) {
  data.set(color, (y * width + x) * 4)
}

/** Pours a colour over the patch of one colour that (x, y) is in; corners do not join patches. */
export function fill(data: Uint8ClampedArray, width: number, height: number, x: number, y: number, color: Rgba) {
  const from = pixelAt(data, width, x, y)
  if (same(from, color)) return
  const todo = [[x, y]]
  while (todo.length) {
    const [px, py] = todo.pop()!
    if (px! < 0 || py! < 0 || px! >= width || py! >= height || !same(pixelAt(data, width, px!, py!), from)) continue
    paint(data, width, px!, py!, color)
    todo.push([px! + 1, py!], [px! - 1, py!], [px!, py! + 1], [px!, py! - 1])
  }
}

/** A rectangle of a picture, in pixels. It may hang over the picture's edge once it has been moved. */
export interface Box { x: number; y: number; w: number; h: number }

/** The pixels of a rectangle, as a picture of its own. Anything beyond the edge is clear. */
export function cutOut(data: Uint8ClampedArray, width: number, height: number, box: Box): Uint8ClampedArray {
  const out = new Uint8ClampedArray(box.w * box.h * 4)
  for (let y = 0; y < box.h; y++) {
    for (let x = 0; x < box.w; x++) {
      const px = box.x + x
      const py = box.y + y
      if (px < 0 || py < 0 || px >= width || py >= height) continue
      out.set(data.subarray((py * width + px) * 4, (py * width + px) * 4 + 4), (y * box.w + x) * 4)
    }
  }
  return out
}

/** Rubs out a rectangle of a picture. */
export function clearBox(data: Uint8ClampedArray, width: number, height: number, box: Box) {
  for (let y = Math.max(0, box.y); y < Math.min(height, box.y + box.h); y++) {
    data.fill(0, (y * width + Math.max(0, box.x)) * 4, (y * width + Math.min(width, box.x + box.w)) * 4)
  }
}

/** Lays a cut-out piece down on a picture. Its clear pixels leave what is under them. */
export function stamp(data: Uint8ClampedArray, width: number, height: number, piece: Uint8ClampedArray, box: Box) {
  for (let y = 0; y < box.h; y++) {
    for (let x = 0; x < box.w; x++) {
      const px = box.x + x
      const py = box.y + y
      const from = (y * box.w + x) * 4
      if (px < 0 || py < 0 || px >= width || py >= height || !piece[from + 3]) continue
      data.set(piece.subarray(from, from + 4), (py * width + px) * 4)
    }
  }
}

export function flipDown(data: Uint8ClampedArray, width: number, height: number) {
  for (let y = 0; y < Math.floor(height / 2); y++) {
    const top = data.slice(y * width * 4, (y + 1) * width * 4)
    data.copyWithin(y * width * 4, (height - 1 - y) * width * 4, (height - y) * width * 4)
    data.set(top, (height - 1 - y) * width * 4)
  }
}

export function flipAcross(data: Uint8ClampedArray, width: number, height: number) {
  for (let y = 0; y < height; y++) {
    for (let x = 0; x < Math.floor(width / 2); x++) {
      const left = pixelAt(data, width, x, y)
      paint(data, width, x, y, pixelAt(data, width, width - 1 - x, y))
      paint(data, width, width - 1 - x, y, left)
    }
  }
}
