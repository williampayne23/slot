/** The Lua that uses an asset, built from the choices made beside it on the page. */
import { CELL, spriteNumber, type Region } from './sprites'

export interface SpriteUse {
  /** Where to draw: a number or the name of a variable. */
  x: string
  y: string
  flipX: boolean
  flipY: boolean
  /** Degrees turned, clockwise. */
  turn: number
  /** A gfx.COLOR_ name without the prefix, or '' for none. */
  tint: string
  alpha: number
  scale: number
}

export const PLAIN_SPRITE: SpriteUse = { x: 'x', y: 'y', flipX: false, flipY: false, turn: 0, tint: '', alpha: 1, scale: 1 }

function num(n: number): string {
  return String(Math.round(n * 100) / 100)
}

function quoted(name: string): string {
  return `"${name.replace(/\\/g, '\\\\').replace(/"/g, '\\"')}"`
}

/** The simplest call that draws the region the way asked. */
export function spriteCode(r: Region, sheetCols: number, use: SpriteUse = PLAIN_SPRITE): string {
  const x = use.x.trim() || 'x'
  const y = use.y.trim() || 'y'
  const fancy = use.flipX || use.flipY || use.turn !== 0 || use.tint !== ''
  const extras = `${use.flipX}, ${use.flipY}, ${use.turn === 0 ? '0' : `math.rad(${num(use.turn)})`}, ` +
    `gfx.COLOR_${use.tint || 'TRUE_WHITE'}, ${num(use.alpha)}`
  const faded = use.alpha < 1 ? `, ${num(use.alpha)}` : ''
  if (r.cols === 1 && r.rows === 1 && use.scale === 1) {
    const n = spriteNumber(r.col, r.row, sheetCols)
    return fancy ? `gfx.spr_ex(${n}, ${x}, ${y}, ${extras})` : `gfx.spr(${n}, ${x}, ${y}${faded})`
  }
  const w = r.cols * CELL
  const h = r.rows * CELL
  const from = `${r.col * CELL}, ${r.row * CELL}, ${w}, ${h}`
  if (!fancy && use.scale === 1) return `gfx.sspr(${from}, ${x}, ${y}${faded})`
  return `gfx.sspr_ex(${from}, ${x}, ${y}, ${num(w * use.scale)}, ${num(h * use.scale)}, ${extras})`
}

/**
 * The code that plays a row of squares as the frames of an animation, so many a second.
 * Sprites are numbered along the row, so the frame is the first one plus a count that goes round.
 */
export function animationCode(r: Region, sheetCols: number, fps: number, use: SpriteUse = PLAIN_SPRITE): string {
  const first = spriteNumber(r.col, r.row, sheetCols)
  const one = spriteCode({ ...r, cols: 1, rows: 1 }, sheetCols, { ...use, scale: 1 })
  const call = one.replace(/\((\d+),/, '(frame,')
  return `local frame = ${first} + math.floor(usagi.elapsed * ${num(fps)}) % ${r.cols}\n${call}`
}

/** Whether a region can be played as an animation: more than one square, in a single row. */
export function animatable(r: Region): boolean {
  return r.rows === 1 && r.cols > 1
}

/** What a sound can be set off by. The KEY_ ones are the handheld's lettered buttons, which a game reads as keys. */
export const BUTTONS = ['BTN1', 'BTN2', 'BTN3', 'KEY_Y', 'KEY_L', 'KEY_R', 'LEFT', 'RIGHT', 'UP', 'DOWN'] as const

export interface SoundUse {
  volume: number
  pitch: number
  pan: number
  /** The button that sets it off, or '' to play it wherever the line is put. */
  when: string
}

export const PLAIN_SOUND: SoundUse = { volume: 1, pitch: 1, pan: 0, when: '' }

export function soundCode(name: string, use: SoundUse = PLAIN_SOUND): string {
  const plain = use.volume === 1 && use.pitch === 1 && use.pan === 0
  const call = plain ? `sfx.play(${quoted(name)})` : `sfx.play_ex(${quoted(name)}, ${num(use.volume)}, ${num(use.pitch)}, ${num(use.pan)})`
  const pressed = use.when.startsWith('KEY_') ? 'key_pressed' : 'pressed'
  return use.when ? `if input.${pressed}(input.${use.when}) then\n  ${call}\nend` : call
}

export interface MusicUse {
  loop: boolean
  volume: number
  pitch: number
  pan: number
}

export const PLAIN_MUSIC: MusicUse = { loop: true, volume: 1, pitch: 1, pan: 0 }

export function musicCode(name: string, use: MusicUse = PLAIN_MUSIC): string {
  const plain = use.volume === 1 && use.pitch === 1 && use.pan === 0
  if (plain) return `music.${use.loop ? 'loop' : 'play'}(${quoted(name)})`
  return `music.play_ex(${quoted(name)}, ${num(use.volume)}, ${num(use.pitch)}, ${num(use.pan)}, ${use.loop})`
}
