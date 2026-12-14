import { describe, expect, it } from 'vitest'
import { RATE, emptyPattern, emptySong, hertz, inScale, noteName, patternIn, playedSteps, render, renderSong, rowSeconds, snap, songIn, songToWav, toWav } from '../sfx'

function tune() {
  const p = emptyPattern()
  delete p.length
  p.steps[0] = { pitch: 21, volume: 7 }
  p.steps[1] = { pitch: 21, volume: 7 }
  p.steps[3] = { pitch: 33, volume: 3 }
  return p
}

describe('a sound made in the page', () => {
  it('names and tunes its notes', () => {
    expect(noteName(0)).toBe('C2')
    expect(noteName(21)).toBe('A3')
    expect(hertz(21)).toBeCloseTo(220, 0)
  })
  it('lasts as long as its last note, and is silent in the rests', () => {
    const p = tune()
    expect(playedSteps(p)).toBe(4)
    const per = Math.round(p.speed * 0.008 * RATE)
    const samples = render(p)
    expect(samples.length).toBe(4 * per)
    expect(Math.max(...samples.subarray(2 * per, 3 * per).map(Math.abs))).toBe(0)
    expect(Math.max(...samples.subarray(0, per).map(Math.abs))).toBeGreaterThan(0.5)
    expect(Math.max(...samples.map(Math.abs))).toBeLessThanOrEqual(1)
  })
  it('is quieter at a lower volume', () => {
    const p = tune()
    const per = Math.round(p.speed * 0.008 * RATE)
    const samples = render(p)
    const peak = (from: number) => Math.max(...samples.subarray(from * per, (from + 1) * per).map(Math.abs))
    expect(peak(3)).toBeLessThan(peak(0) * 0.6)
  })
  it('is an empty sound when nothing is drawn', () => {
    expect(render(emptyPattern()).length).toBe(0)
  })
  it('saves as a plain WAV that also remembers how it was made', () => {
    const p = tune()
    const wav = toWav(p)
    const view = new DataView(wav.buffer)
    const word = (at: number) => String.fromCharCode(...wav.subarray(at, at + 4))
    expect([word(0), word(8), word(12), word(36)]).toEqual(['RIFF', 'WAVE', 'fmt ', 'data'])
    expect(view.getUint32(4, true)).toBe(wav.length - 8)
    expect(view.getUint16(22, true)).toBe(1)
    expect(view.getUint32(24, true)).toBe(RATE)
    expect(view.getUint32(40, true)).toBe(render(p).length * 2)
    expect(patternIn(wav)).toEqual(p)
  })
  it('finds no pattern in a WAV from somewhere else', () => {
    const wav = toWav(tune())
    const dataEnd = 44 + new DataView(wav.buffer).getUint32(40, true)
    expect(patternIn(wav.slice(0, dataEnd))).toBeNull()
    expect(patternIn(new Uint8Array([1, 2, 3]))).toBeNull()
  })
  it('plays the length it is set to, rests at the end included', () => {
    const p = tune()
    const per = Math.round(p.speed * 0.008 * RATE)
    p.length = 8
    expect(render(p).length).toBe(8 * per)
    p.length = 2
    expect(render(p).length).toBe(2 * per)
  })
  it('keeps drawing to the scale chosen', () => {
    expect(inScale(4, 0, 'major')).toBe(true)
    expect(inScale(3, 0, 'major')).toBe(false)
    expect(inScale(5, 2, 'minor')).toBe(true) // F in D minor
    expect(snap(3, 0, 'major')).toBe(2)
    expect(snap(4, 0, 'major')).toBe(4)
    expect(snap(13, 0, 'minor pentatonic')).toBe(12)
    expect(snap(6, 0, 'every note')).toBe(6)
  })
})

describe('music made of sounds', () => {
  const long = () => ({ ...tune(), length: 8 })
  const short = () => ({ ...tune(), length: 2 })
  const per = Math.round(10 * 0.008 * RATE)
  it('plays its rows one after another, each as long as its longest sound', () => {
    const song = { rows: [['long', 'short', null, null], ['short', null, null, null]] }
    expect(renderSong(song, { long: long(), short: short() }).length).toBe(8 * per + 2 * per)
  })
  it('repeats a shorter sound to fill its row', () => {
    const song = { rows: [['long', 'short', null, null]] }
    const alone = renderSong({ rows: [['long', null, null, null]] }, { long: long() })
    const both = renderSong(song, { long: long(), short: short() })
    // Step 5 of the long sound is a rest; the short one, on its third time round, is not.
    const at = 4 * per + Math.floor(per / 2)
    expect(alone[at]).toBe(0)
    expect(Math.max(...both.subarray(4 * per, 5 * per).map(Math.abs))).toBeGreaterThan(0.2)
  })
  it('is silent where a sound has gone missing, and never louder than full', () => {
    const song = { rows: [['long', 'gone', 'long', 'long']] }
    const samples = renderSong(song, { long: long() })
    expect(samples.length).toBe(8 * per)
    expect(Math.max(...samples.map(Math.abs))).toBeLessThanOrEqual(1)
  })
  it('leaves out a sound that is switched off, and remembers that it was', () => {
    const sounds = { long: long(), short: short() }
    const song = { rows: [['long', 'short', null, null]], off: [[true, false, false, false]] }
    expect(renderSong(song, sounds).length).toBe(2 * per)
    expect(rowSeconds(song, sounds)[0]).toBeCloseTo((2 * per) / RATE)
    expect(songIn(songToWav(song, sounds))).toEqual(song)
  })
  it('plays a channel as loud as it is set, and remembers the setting', () => {
    const sounds = { long: long() }
    const full = renderSong({ rows: [['long', null, null, null]] }, sounds)
    const song = { rows: [['long', null, null, null]], volumes: [0.5, 1, 1, 1] }
    const half = renderSong(song, sounds)
    const peak = (s: Float32Array) => Math.max(...s.map(Math.abs))
    expect(peak(half)).toBeCloseTo(peak(full) / 2, 3)
    expect(renderSong({ ...song, volumes: [0, 1, 1, 1] }, sounds).every(v => v === 0)).toBe(true)
    expect(songIn(songToWav(song, sounds))).toEqual(song)
  })
  it('saves as a WAV that remembers its rows', () => {
    const song = { rows: [['long', null, null, null], ['long', 'long', null, null]] }
    const file = songToWav(song, { long: long() })
    expect(songIn(file)).toEqual(song)
    expect(patternIn(file)).toBeNull()
    expect(songIn(toWav(long()))).toBeNull()
    expect(emptySong().rows).toEqual([[null, null, null, null]])
  })
})
