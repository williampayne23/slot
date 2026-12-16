/** A sound made in the page: a row of steps, each a note at a loudness, played with one wave. */
export const STEPS = 32
export const PITCHES = 48
export const LOUDEST = 7
export const RATE = 22050
export const WAVES = ['square', 'pulse', 'triangle', 'saw', 'sine', 'noise'] as const
export type Wave = (typeof WAVES)[number]

export interface Step {
  /** Semitones above the lowest note, or null for a rest. */
  pitch: number | null
  volume: number
}

export interface Pattern {
  wave: Wave
  /** How long each step lasts, 1 (fast) to 32 (slow). */
  speed: number
  steps: Step[]
  /** How many of the steps are played, rests at the end included. */
  length?: number
  /** The note the scale starts on, 0 (C) to 11 (B), and the scale drawing keeps to. */
  key?: number
  scale?: ScaleName
}

/** Scales as semitones above the key. */
export const SCALES = {
  'every note': [0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11],
  major: [0, 2, 4, 5, 7, 9, 11],
  minor: [0, 2, 3, 5, 7, 8, 10],
  'major pentatonic': [0, 2, 4, 7, 9],
  'minor pentatonic': [0, 3, 5, 7, 10],
  blues: [0, 3, 5, 6, 7, 10],
} as const
export type ScaleName = keyof typeof SCALES
export const KEYS = ['C', 'C#', 'D', 'D#', 'E', 'F', 'F#', 'G', 'G#', 'A', 'A#', 'B']

export function inScale(pitch: number, key: number, scale: ScaleName): boolean {
  return (SCALES[scale] as readonly number[]).includes((((pitch - key) % 12) + 12) % 12)
}

/** The note of the scale nearest a pitch; the lower one when two are as near. */
export function snap(pitch: number, key: number, scale: ScaleName): number {
  for (let away = 0; away < 12; away++) {
    for (const to of [pitch - away, pitch + away]) {
      if (to >= 0 && to < PITCHES && inScale(to, key, scale)) return to
    }
  }
  return pitch
}

/** A pitch moved up or down by a number of notes of the scale, or null where that leaves the range. */
export function shiftPitch(pitch: number, by: number, key: number, scale: ScaleName): number | null {
  let at = snap(pitch, key, scale)
  const way = Math.sign(by)
  for (let left = Math.abs(by); left > 0; left--) {
    do at += way
    while (at >= 0 && at < PITCHES && !inScale(at, key, scale))
    if (at < 0 || at >= PITCHES) return null
  }
  return at
}

/**
 * Steps with every note moved by a number of notes of the scale. They move together: if one
 * would leave the range, they all move less far, so the tune keeps its shape.
 */
export function transposed(steps: Step[], by: number, key: number, scale: ScaleName): Step[] {
  for (let n = by; n !== 0; n -= Math.sign(by)) {
    const pitches = steps.map(s => (s.pitch === null ? null : shiftPitch(s.pitch, n, key, scale)))
    if (steps.every((s, i) => s.pitch === null || pitches[i] !== null)) return steps.map((s, i) => ({ ...s, pitch: pitches[i]! }))
  }
  return steps.map(s => ({ ...s }))
}

/** Notes laid over other steps, starting at one of them. A rest among them leaves what is under it. */
export function laid(under: Step[], notes: Step[], from: number): Step[] {
  return under.map((s, i) => {
    const note = notes[i - from]
    return note && note.pitch !== null ? { ...note } : { ...s }
  })
}

const STEP_SECONDS = 0.008
const LOWEST_HZ = 65.406 // C2
const EDGE = 0.003 // seconds of fade at each end of a note, so it does not click

export function emptyPattern(): Pattern {
  return { wave: 'square', speed: 10, length: 16, key: 0, scale: 'every note', steps: Array.from({ length: STEPS }, () => ({ pitch: null, volume: 5 })) }
}

export function hertz(pitch: number): number {
  return LOWEST_HZ * 2 ** (pitch / 12)
}

export function noteName(pitch: number): string {
  return `${KEYS[pitch % 12]}${2 + Math.floor(pitch / 12)}`
}

function shape(wave: Wave, phase: number, noise: () => number): number {
  switch (wave) {
    case 'square': return phase < 0.5 ? 1 : -1
    case 'pulse': return phase < 0.25 ? 1 : -1
    case 'triangle': return 1 - 4 * Math.abs(phase - 0.5)
    case 'saw': return 2 * phase - 1
    case 'sine': return Math.sin(2 * Math.PI * phase)
    case 'noise': return noise()
  }
}

/** How many steps a pattern plays: its set length, or up to its last note if it has none set. */
export function playedSteps(p: Pattern): number {
  if (p.length) return Math.max(1, Math.min(STEPS, p.length))
  let last = 0
  p.steps.forEach((s, i) => { if (s.pitch !== null && s.volume > 0) last = i + 1 })
  return last
}

/** Whether any step that is played has a note in it. */
export function audible(p: Pattern): boolean {
  return p.steps.slice(0, playedSteps(p)).some(s => s.pitch !== null && s.volume > 0)
}

/** The pattern as samples between -1 and 1. */
export function render(p: Pattern, rate = RATE): Float32Array {
  const per = Math.max(1, Math.round(p.speed * STEP_SECONDS * rate))
  const out = new Float32Array(audible(p) ? playedSteps(p) * per : 0)
  const edge = Math.min(Math.floor(per / 2), Math.round(EDGE * rate))
  let phase = 0
  let seed = 0x2545f491
  let held = 0
  const noise = () => held
  for (let i = 0; i < out.length; i++) {
    const at = Math.floor(i / per)
    const step = p.steps[at]!
    if (step.pitch === null || step.volume <= 0) continue
    const within = i % per
    const before = p.steps[at - 1]
    const after = at + 1 < playedSteps(p) ? p.steps[at + 1] : undefined
    const joined = (other: Step | undefined) => other?.pitch === step.pitch && other?.volume === step.volume
    let gain = step.volume / LOUDEST
    if (within < edge && !joined(before)) gain *= within / edge
    if (within >= per - edge && !joined(after)) gain *= (per - within) / edge
    const advance = hertz(step.pitch) / rate
    const next = phase + advance
    if (p.wave === 'noise' && Math.floor(next * 8) !== Math.floor(phase * 8)) {
      seed ^= seed << 13; seed ^= seed >>> 17; seed ^= seed << 5
      held = ((seed >>> 0) / 0xffffffff) * 2 - 1
    }
    phase = next % 1
    out[i] = shape(p.wave, phase, noise) * gain * 0.6
  }
  return out
}

const TAG = 'sLOT'
const SONG_TAG = 'sLOS'

function ascii(view: DataView, at: number, text: string) {
  for (let i = 0; i < text.length; i++) view.setUint8(at + i, text.charCodeAt(i))
}

/**
 * A 16-bit mono WAV, with how it was made kept in a chunk of its own after the sound, so the
 * file can be opened and changed again. Players skip chunks they do not know.
 */
function wav(samples: Float32Array, rate: number, tag: string, made: unknown): Uint8Array {
  const note = new TextEncoder().encode(JSON.stringify(made))
  const padded = note.length + (note.length % 2)
  const size = 44 + samples.length * 2 + 8 + padded
  const out = new Uint8Array(size)
  const view = new DataView(out.buffer)
  ascii(view, 0, 'RIFF'); view.setUint32(4, size - 8, true); ascii(view, 8, 'WAVE')
  ascii(view, 12, 'fmt '); view.setUint32(16, 16, true); view.setUint16(20, 1, true); view.setUint16(22, 1, true)
  view.setUint32(24, rate, true); view.setUint32(28, rate * 2, true); view.setUint16(32, 2, true); view.setUint16(34, 16, true)
  ascii(view, 36, 'data'); view.setUint32(40, samples.length * 2, true)
  samples.forEach((s, i) => view.setInt16(44 + i * 2, Math.round(Math.max(-1, Math.min(1, s)) * 32767), true))
  const at = 44 + samples.length * 2
  ascii(view, at, tag); view.setUint32(at + 4, note.length, true)
  out.set(note, at + 8)
  return out
}

function madeIn(file: Uint8Array, tag: string): unknown {
  const view = new DataView(file.buffer, file.byteOffset, file.byteLength)
  const word = (at: number) => String.fromCharCode(...file.subarray(at, at + 4))
  if (file.length < 12 || word(0) !== 'RIFF' || word(8) !== 'WAVE') return null
  for (let at = 12; at + 8 <= file.length;) {
    const length = view.getUint32(at + 4, true)
    if (word(at) === tag) {
      try {
        return JSON.parse(new TextDecoder().decode(file.subarray(at + 8, at + 8 + length)))
      } catch {
        return null
      }
    }
    at += 8 + length + (length % 2)
  }
  return null
}

export function toWav(p: Pattern, rate = RATE): Uint8Array {
  return wav(render(p, rate), rate, TAG, p)
}

/** The pattern a WAV was made from, if it was made here. */
export function patternIn(file: Uint8Array): Pattern | null {
  const p = madeIn(file, TAG) as Pattern | null
  const sound = !!p && WAVES.includes(p.wave) && Array.isArray(p.steps) && p.steps.length === STEPS && p.speed >= 1
  return sound ? p : null
}

/** How many sounds play at once in a piece of music. */
export const CHANNELS = 4

/**
 * Music: rows played one after another, each up to four sounds, by name, played together.
 * `off` marks sounds that are switched off: still chosen, but not played. `volumes` is how
 * loud each channel is through the whole tune, 0 to 1; a channel left out is at full.
 */
export interface Song {
  rows: (string | null)[][]
  off?: boolean[][]
  volumes?: number[]
}

/** How loud a channel of a song is, 0 to 1. */
export function channelVolume(song: Song, channel: number): number {
  const v = song.volumes?.[channel]
  return typeof v === 'number' && Number.isFinite(v) ? Math.max(0, Math.min(1, v)) : 1
}

export function emptySong(): Song {
  return { rows: [Array<string | null>(CHANNELS).fill(null)] }
}

/** How long one step of a sound lasts, in seconds. */
export function stepSeconds(p: Pattern, rate = RATE): number {
  return Math.max(1, Math.round(p.speed * STEP_SECONDS * rate)) / rate
}

/** The sound that plays in one place of a song, if one does. */
export function playing(song: Song, row: number, channel: number, sounds: Record<string, Pattern>): Pattern | null {
  const name = song.rows[row]?.[channel]
  if (!name || song.off?.[row]?.[channel]) return null
  const sound = sounds[name]
  return sound && audible(sound) ? sound : null
}

/** How long each row of a song lasts, in seconds: as long as its longest sound. */
export function rowSeconds(song: Song, sounds: Record<string, Pattern>, rate = RATE): number[] {
  return song.rows.map((row, r) => Math.max(0, ...row.map((_, c) => {
    const sound = playing(song, r, c, sounds)
    return sound ? playedSteps(sound) * stepSeconds(sound, rate) : 0
  })))
}

/**
 * A song as samples. A row lasts as long as its longest sound; shorter ones in it repeat to
 * fill the row. A name with no sound to it is silent.
 */
export function renderSong(song: Song, sounds: Record<string, Pattern>, rate = RATE): Float32Array {
  const rows = song.rows.map((row, r) => row
    .map((_, c) => ({ sound: playing(song, r, c, sounds), gain: channelVolume(song, c) }))
    .filter(part => part.sound !== null)
    .map(part => ({ samples: render(part.sound!, rate), gain: part.gain })))
  const lengths = rows.map(row => Math.max(0, ...row.map(part => part.samples.length)))
  const out = new Float32Array(lengths.reduce((a, b) => a + b, 0))
  let at = 0
  rows.forEach((row, r) => {
    for (const { samples, gain } of row) {
      for (let i = 0; i < lengths[r]!; i++) out[at + i]! += samples[i % samples.length]! * 0.7 * gain
    }
    at += lengths[r]!
  })
  return out.map(s => Math.max(-1, Math.min(1, s)))
}

export function songToWav(song: Song, sounds: Record<string, Pattern>, rate = RATE): Uint8Array {
  return wav(renderSong(song, sounds, rate), rate, SONG_TAG, song)
}

export function songIn(file: Uint8Array): Song | null {
  const song = madeIn(file, SONG_TAG) as Song | null
  const sound = !!song && Array.isArray(song.rows) && song.rows.every(r => Array.isArray(r) && r.length === CHANNELS)
  return sound ? song : null
}
