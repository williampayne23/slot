import { describe, expect, it } from 'vitest'
import { bundle, bundled } from '../usagiBundle'

const bytes = (text: string) => new TextEncoder().encode(text)

describe('packing a game for the runtime', () => {
  it('writes the header, then each file by name order with its lengths', () => {
    const out = bundle(new Map([['sfx/a.wav', new Uint8Array([9, 8])], ['main.lua', bytes('x=1')]]))
    const expected = [
      ...bytes('USAGIBND'), 1, 0, 0, 0, 2, 0, 0, 0,
      8, 0, 0, 0, ...bytes('main.lua'), 3, 0, 0, 0, 0, 0, 0, 0, ...bytes('x=1'),
      9, 0, 0, 0, ...bytes('sfx/a.wav'), 2, 0, 0, 0, 0, 0, 0, 0, 9, 8,
    ]
    expect([...out]).toEqual(expected)
  })
  it('takes what the runtime reads and leaves the rest', () => {
    expect(bundled(['main.lua'])).toBe(true)
    expect(bundled(['enemies.lua'])).toBe(true)
    expect(bundled(['sprites.png'])).toBe(true)
    expect(bundled(['sfx', 'jump.wav'])).toBe(true)
    expect(bundled(['notes.txt'])).toBe(false)
    expect(bundled(['sfx', 'jump.mp3'])).toBe(false)
    expect(bundled(['world', 'tiles.lua'])).toBe(true)
    expect(bundled(['data', 'levels', '01.json'])).toBe(true)
    expect(bundled(['data', 'map.tmx'])).toBe(true)
    expect(bundled(['shaders', 'glow.fs'])).toBe(true)
    expect(bundled(['art', 'title.png'])).toBe(false)
    expect(bundled(['data', '.DS_Store'])).toBe(false)
  })
})
