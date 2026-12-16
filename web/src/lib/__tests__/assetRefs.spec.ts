import { describe, expect, it } from 'vitest'
import { coloursIn, dataMeant, exists, refAt, refsIn, regionOf, type Assets } from '../assetRefs'

const code = `local other = require("enemies")
function _init()
  music.loop("theme")
end
function _update(dt)
  if input.pressed(input.BTN1) then sfx.play('jump') end
  -- sfx.play("old")
end
function _draw()
  gfx.spr(11, x, y)
  gfx.spr_ex( 3, x, y, true, false, 0, gfx.COLOR_TRUE_WHITE, 1)
  gfx.sspr(0, 32, 32, 48, x, y)
  gfx.spr(frame, x, y)
  gfx.spr(6 + frame, x, y)
end`

describe('finding what a game\'s code names', () => {
  const refs = refsIn(code)
  it('finds sounds, music, sprites and other files, in order, and skips comments and variables', () => {
    expect(refs.map(r => r.kind === 'sprite' ? ('index' in r ? r.index : r.rect) : `${r.kind}:${r.name}`)).toEqual([
      'code:enemies', 'music:theme', 'sound:jump', 11, 3, { sx: 0, sy: 32, sw: 32, sh: 48 },
    ])
  })
  it('marks just the name or the numbers', () => {
    expect(refs.map(r => code.slice(r.from, r.to))).toEqual(['"enemies"', '"theme"', "'jump'", '11', '3', '0, 32, 32, 48'])
  })
  it('knows which one the cursor is on', () => {
    const at = code.indexOf('theme')
    expect(refAt(refs, at)).toMatchObject({ kind: 'music', name: 'theme' })
    expect(refAt(refs, code.indexOf('_init'))).toBeNull()
  })
  it('turns a sprite into squares of the sheet', () => {
    expect(regionOf({ kind: 'sprite', index: 11, from: 0, to: 0 }, 8)).toEqual({ col: 2, row: 1, cols: 1, rows: 1 })
    expect(regionOf({ kind: 'sprite', rect: { sx: 0, sy: 32, sw: 32, sh: 48 }, from: 0, to: 0 }, 8)).toEqual({ col: 0, row: 2, cols: 2, rows: 3 })
    expect(regionOf({ kind: 'sprite', rect: { sx: 4, sy: 4, sw: 20, sh: 8 }, from: 0, to: 0 }, 8)).toEqual({ col: 0, row: 0, cols: 2, rows: 1 })
  })
  it('tells what is there from what is not', () => {
    const has: Assets = { sounds: ['jump'], music: [], code: ['enemies'], data: ['levels/01.json'], sheet: { url: '', width: 128, height: 32 } }
    expect(refs.map(r => exists(r, has))).toEqual([true, false, true, true, true, false])
    expect(exists(refs[3]!, { ...has, sheet: null })).toBe(false)
  })
})

describe('finding the data files a game reads', () => {
  it('links the path given to the readers', () => {
    const text = 'local a = usagi.read_json("levels/01.json")\nlocal b = usagi.read_text(\'story.txt\')\n-- usagi.read_json("no.json")'
    const found = refsIn(text)
    expect(found.map(r => r.kind === 'data' && r.name)).toEqual(['levels/01.json', 'story.txt'])
    expect(text.slice(found[0]!.from, found[0]!.to)).toBe('"levels/01.json"')
    const has: Assets = { sounds: [], music: [], code: [], data: ['levels/01.json'], sheet: null }
    expect(found.map(r => exists(r, has))).toEqual([true, false])
    expect(dataMeant('levels/01', has)).toBe('levels/01.json')
    expect(dataMeant('levels', has)).toBe(null)
  })
})

describe('finding the colours a game\'s code names', () => {
  it('finds each one and where it is', () => {
    const text = 'gfx.clear(gfx.COLOR_DARK_BLUE)\ngfx.text("hi", 4, 4, gfx.COLOR_WHITE)'
    const found = coloursIn(text)
    expect(found.map(c => c.name)).toEqual(['DARK_BLUE', 'WHITE'])
    expect(text.slice(found[0]!.from, found[0]!.to)).toBe('gfx.COLOR_DARK_BLUE')
  })
})
