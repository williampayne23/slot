import { CELL, NEW_COLS, blockFor, findSpace, fitInCell, usedCells, type Region } from './sprites'

function canvasOf(width: number, height: number): HTMLCanvasElement {
  const canvas = document.createElement('canvas')
  canvas.width = width
  canvas.height = height
  return canvas
}

function pen(canvas: HTMLCanvasElement): CanvasRenderingContext2D {
  const ctx = canvas.getContext('2d', { willReadFrequently: true })!
  ctx.imageSmoothingEnabled = false
  return ctx
}

/** The game's sheet ready to draw on, or a new empty one when the game has none yet. */
export async function openSheet(png: Uint8Array | null): Promise<HTMLCanvasElement> {
  if (!png) return canvasOf(NEW_COLS * CELL, CELL)
  const image = await createImageBitmap(new Blob([png as BlobPart], { type: 'image/png' }))
  const canvas = canvasOf(Math.max(CELL, image.width), Math.max(CELL, image.height))
  pen(canvas).drawImage(image, 0, 0)
  return canvas
}

function taller(canvas: HTMLCanvasElement, height: number): HTMLCanvasElement {
  if (height <= canvas.height) return canvas
  const grown = canvasOf(canvas.width, height)
  pen(grown).drawImage(canvas, 0, 0)
  return grown
}

/**
 * Draws each picture into the first empty squares of the sheet, growing it downwards when it
 * is full. Returns the sheet and where each picture went.
 */
export async function addPictures(sheet: HTMLCanvasElement, files: File[]): Promise<{ sheet: HTMLCanvasElement; placed: Region[] }> {
  const cols = Math.max(1, Math.floor(sheet.width / CELL))
  const placed: Region[] = []
  for (const file of files) {
    const image = await createImageBitmap(file)
    const block = blockFor(image.width, image.height, cols)
    const used = usedCells(pen(sheet).getImageData(0, 0, sheet.width, sheet.height).data, sheet.width, sheet.height)
    const { col, row } = findSpace(used, cols, block)
    sheet = taller(sheet, (row + block.rows) * CELL)
    const ctx = pen(sheet)
    if (block.fitted) {
      const fit = fitInCell(image.width, image.height)
      ctx.drawImage(image, col * CELL + fit.x, row * CELL + fit.y, fit.w, fit.h)
    } else {
      ctx.drawImage(image, col * CELL, row * CELL)
    }
    placed.push({ col, row, cols: block.cols, rows: block.rows })
  }
  return { sheet, placed }
}

export function sheetCols(sheet: HTMLCanvasElement): number {
  return Math.max(1, Math.floor(sheet.width / CELL))
}

/** The first empty square, for a new sprite; the sheet grows when it lies below the last row. */
export function emptySquare(sheet: HTMLCanvasElement): Region {
  const used = usedCells(pen(sheet).getImageData(0, 0, sheet.width, sheet.height).data, sheet.width, sheet.height)
  return { ...findSpace(used, sheetCols(sheet), { cols: 1, rows: 1, fitted: false }), cols: 1, rows: 1 }
}

/** The pixels of a region, and the sheet grown to hold it if it reached past the end. */
export function readRegion(sheet: HTMLCanvasElement, r: Region): { sheet: HTMLCanvasElement; pixels: ImageData } {
  sheet = taller(sheet, (r.row + r.rows) * CELL)
  return { sheet, pixels: pen(sheet).getImageData(r.col * CELL, r.row * CELL, r.cols * CELL, r.rows * CELL) }
}

export function writeRegion(sheet: HTMLCanvasElement, r: Region, pixels: ImageData): HTMLCanvasElement {
  sheet = taller(sheet, (r.row + r.rows) * CELL)
  pen(sheet).putImageData(pixels, r.col * CELL, r.row * CELL)
  return sheet
}

export function clearRegion(sheet: HTMLCanvasElement, r: Region) {
  pen(sheet).clearRect(r.col * CELL, r.row * CELL, r.cols * CELL, r.rows * CELL)
}

export function toPng(sheet: HTMLCanvasElement): Promise<Blob> {
  return new Promise((resolve, reject) => sheet.toBlob(b => (b ? resolve(b) : reject(new Error('png'))), 'image/png'))
}
