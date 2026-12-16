import { describe, expect, it } from 'vitest'
import { bundle, bundled, nameSaves } from '../usagiBundle'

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

describe('naming a game\'s saves', () => {
  const bytes = (t: string) => new TextEncoder().encode(t)
  const conf = (files: Map<string, Uint8Array>) => files.has('usagi.conf') ? new TextDecoder().decode(files.get('usagi.conf')) : null
  it('names them after the game when it has not chosen', () => {
    const files = new Map([['main.lua', bytes('-- name = Bob')]])
    nameSaves(files, 'The Legend of Bob!')
    expect(conf(files)).toBe('game_id = com.usagiengine.the_legend_of_bob\n')
  })
  it('adds to a settings file that is there', () => {
    const files = new Map([['main.lua', bytes('')], ['usagi.conf', bytes('name = Bob')]])
    nameSaves(files, 'Bob')
    expect(conf(files)).toBe('name = Bob\ngame_id = com.usagiengine.bob\n')
  })
  it('leaves a game that names its own alone', () => {
    const own = new Map([['main.lua', bytes('-- game_id = com.me.bob')]])
    nameSaves(own, 'Bob')
    expect(conf(own)).toBe(null)
    const set = new Map([['main.lua', bytes('')], ['usagi.conf', bytes('game_id = com.me.bob\n')]])
    nameSaves(set, 'Bob')
    expect(conf(set)).toBe('game_id = com.me.bob\n')
  })
})
