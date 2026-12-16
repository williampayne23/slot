/** The places in a game's code that name one of its files: a sound, music, a sprite, a data file, another Lua file. */
import { CELL, type Region } from './sprites'

export type AssetRef = { from: number; to: number } & (
  | { kind: 'sound' | 'music' | 'code' | 'data'; name: string }
  | { kind: 'sprite'; index: number }
  | { kind: 'sprite'; rect: { sx: number; sy: number; sw: number; sh: number } }
)

const NAMED: { kind: 'sound' | 'music' | 'code' | 'data'; find: RegExp }[] = [
  { kind: 'sound', find: /\bsfx\.(?:play|play_ex|stop|is_playing)\s*\(\s*(["'])([^"'\n]*)\1/g },
  { kind: 'music', find: /\bmusic\.(?:play|loop|play_ex)\s*\(\s*(["'])([^"'\n]*)\1/g },
  { kind: 'code', find: /\brequire\s*\(?\s*(["'])([^"'\n]*)\1/g },
  // The path is the file's, with its ending, from the data folder: "levels/01.json".
  { kind: 'data', find: /\busagi\.read_(?:json|text)\s*\(\s*(["'])([^"'\n]*)\1/g },
]
// Only a number on its own: `6 + frame` is worked out as the game runs.
const SPRITE = /\bgfx\.spr(?:_ex)?\s*\(\s*(\d+)(?=\s*,)/g
const RECT = /\bgfx\.sspr(?:_ex)?\s*\(\s*((\d+)\s*,\s*(\d+)\s*,\s*(\d+)\s*,\s*(\d+))/g

export function refsIn(text: string): AssetRef[] {
  const found: AssetRef[] = []
  const commented = (at: number) => text.slice(text.lastIndexOf('\n', at - 1) + 1, at).includes('--')
  for (const { kind, find } of NAMED) {
    for (const m of text.matchAll(find)) {
      if (commented(m.index)) continue
      const to = m.index + m[0].length
      found.push({ kind, name: m[2]!, from: to - m[2]!.length - 2, to })
    }
  }
  for (const m of text.matchAll(SPRITE)) {
    if (commented(m.index) || Number(m[1]) < 1) continue
    const to = m.index + m[0].length
    found.push({ kind: 'sprite', index: Number(m[1]), from: to - m[1]!.length, to })
  }
  for (const m of text.matchAll(RECT)) {
    if (commented(m.index) || Number(m[4]) < 1 || Number(m[5]) < 1) continue
    const to = m.index + m[0].length
    found.push({ kind: 'sprite', rect: { sx: Number(m[2]), sy: Number(m[3]), sw: Number(m[4]), sh: Number(m[5]) }, from: to - m[1]!.length, to })
  }
  return found.sort((a, b) => a.from - b.from)
}

export function refAt(refs: AssetRef[], pos: number): AssetRef | null {
  return refs.find(r => pos >= r.from && pos <= r.to) ?? null
}

/** The squares of the sheet a sprite reference covers. */
export function regionOf(ref: Extract<AssetRef, { kind: 'sprite' }>, sheetCols: number): Region {
  if ('index' in ref) return { col: (ref.index - 1) % sheetCols, row: Math.floor((ref.index - 1) / sheetCols), cols: 1, rows: 1 }
  const col = Math.floor(ref.rect.sx / CELL)
  const row = Math.floor(ref.rect.sy / CELL)
  return {
    col, row,
    cols: Math.ceil((ref.rect.sx + ref.rect.sw) / CELL) - col,
    rows: Math.ceil((ref.rect.sy + ref.rect.sh) / CELL) - row,
  }
}

/** What a game has, to tell a reference that leads somewhere from one that does not. */
export interface Assets {
  sounds: string[]
  music: string[]
  /** Lua files other than the one open, as `require` names them: `world.tiles` for world/tiles.lua. */
  code: string[]
  /** Files in the data folder, as the readers name them: `levels/01.json`. */
  data: string[]
  sheet: { url: string; width: number; height: number } | null
}

export function exists(ref: AssetRef, has: Assets): boolean {
  if (ref.kind === 'sound') return has.sounds.includes(ref.name)
  if (ref.kind === 'music') return has.music.includes(ref.name)
  if (ref.kind === 'data') return has.data.includes(ref.name)
  if (ref.kind === 'code') return has.code.includes(ref.name.replace(/\//g, '.'))
  if (!has.sheet) return false
  if ('index' in ref) return ref.index <= Math.floor(has.sheet.width / CELL) * Math.floor(has.sheet.height / CELL)
  if (!('rect' in ref)) return false
  return ref.rect.sx + ref.rect.sw <= has.sheet.width && ref.rect.sy + ref.rect.sh <= has.sheet.height
}

/** The data file a path was most likely meant for when its ending was left off: `world/map` for world/map.json. */
export function dataMeant(name: string, has: Assets): string | null {
  return has.data.find(f => f.startsWith(`${name}.`) && !f.slice(name.length + 1).includes('/')) ?? null
}

/** Each place the code names one of the engine's colours. */
export function coloursIn(text: string): { from: number; to: number; name: string }[] {
  return [...text.matchAll(/\bgfx\.COLOR_([A-Z_]+)\b/g)].map(m => ({ from: m.index, to: m.index + m[0].length, name: m[1]! }))
}
