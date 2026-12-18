import { describe, expect, it } from 'vitest'
import { API, insertion, offer, signature } from '../luaComplete'

const named = (before: string) => offer(before)?.entries.map(e => e.name) ?? []
const entry = (name: string) => API.find(e => e.name === name)!

describe('what the editor offers', () => {
  it('offers what a table holds after its dot, and nothing else', () => {
    const got = named('  gfx.')
    expect(got).toContain('gfx.clear')
    expect(got).toContain('gfx.spr')
    expect(got).toContain('gfx.COLOR_YELLOW')
    expect(got.every(n => n.startsWith('gfx.'))).toBe(true)
  })
  it('replaces the whole dotted word, so a half-typed name is not doubled', () => {
    expect(offer('x = gfx.cle')?.back).toBe('gfx.cle'.length)
  })
  it('offers the tables, the plain functions, the callbacks and the keywords on a bare word', () => {
    const got = named('lo')
    for (const name of ['gfx', 'input', 'sfx', 'usagi', 'math', 'string', 'print', '_update', 'local']) {
      expect(got).toContain(name)
    }
    expect(got).not.toContain('gfx.clear')
  })
  it('covers Lua and Usagi alike', () => {
    expect(named('math.')).toContain('math.random')
    expect(named('input.')).toEqual(expect.arrayContaining(['input.held', 'input.pressed', 'input.LEFT', 'input.BTN1']))
    expect(named('util.ease.')).toContain('util.ease.sine_in')
  })
  it('leaves out the mouse and the keys the handheld has no button for', () => {
    const keys = named('input.').filter(n => /KEY_|MOUSE/.test(n))
    expect(keys.sort()).toEqual(['A', 'B', 'L', 'R', 'X', 'Y'].map(k => `input.KEY_${k}`))
  })
  it('stays quiet in strings, in comments, after a number and for a table it does not know', () => {
    expect(offer('gfx.text("sco')).toBeNull()
    expect(offer('-- draw the pla')).toBeNull()
    expect(offer('x = 1 -- gfx.')).toBeNull()
    expect(offer('x = 12')).toBeNull()
    expect(offer('State.')).toBeNull()
    expect(offer('x = ')).toBeNull()
  })
  it('offers again once a string has closed', () => {
    expect(named('gfx.text("score", 4, 4, gfx.')).toContain('gfx.COLOR_WHITE')
  })
})

describe('what choosing a name types', () => {
  it('leaves a stop for each thing a function needs, and none for what it can do without', () => {
    expect(insertion(entry('gfx.spr'))).toBe('gfx.spr(${index}, ${x}, ${y})')
    expect(signature(entry('gfx.spr'))).toBe('(index, x, y, alpha?)')
    expect(insertion(entry('sfx.stop_all'))).toBe('sfx.stop_all()')
    expect(insertion(entry('math.random'))).toBe('math.random()')
  })
  it('types a constant as it is', () => {
    expect(insertion(entry('usagi.GAME_W'))).toBe('usagi.GAME_W')
    expect(signature(entry('math.pi'))).toBe('number')
  })
})
