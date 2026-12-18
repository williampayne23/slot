import { describe, expect, it } from 'vitest'
import { PLAIN_MUSIC, PLAIN_SOUND, PLAIN_SPRITE, animatable, animationCode, musicCode, soundCode, spriteCode } from '../snippets'

const one = { col: 2, row: 1, cols: 1, rows: 1 }
const big = { col: 0, row: 2, cols: 2, rows: 3 }

describe('the code that draws a sprite', () => {
  it('is the simplest call that does what was asked', () => {
    expect(spriteCode(one, 8)).toBe('gfx.spr(11, x, y)')
    expect(spriteCode(one, 8, { ...PLAIN_SPRITE, x: 'player.x', y: '40' })).toBe('gfx.spr(11, player.x, 40)')
    expect(spriteCode(one, 8, { ...PLAIN_SPRITE, alpha: 0.5 })).toBe('gfx.spr(11, x, y, 0.5)')
    expect(spriteCode(big, 8)).toBe('gfx.sspr(0, 32, 32, 48, x, y)')
  })
  it('moves to the longer call for a flip, a turn or a tint', () => {
    expect(spriteCode(one, 8, { ...PLAIN_SPRITE, flipX: true })).toBe('gfx.spr_ex(11, x, y, true, false, 0, gfx.COLOR_TRUE_WHITE, 1)')
    expect(spriteCode(one, 8, { ...PLAIN_SPRITE, turn: 90, tint: 'RED', alpha: 0.75 }))
      .toBe('gfx.spr_ex(11, x, y, false, false, math.rad(90), gfx.COLOR_RED, 0.75)')
  })
  it('stretches by drawing from the sheet at a new size', () => {
    expect(spriteCode(one, 8, { ...PLAIN_SPRITE, scale: 2 }))
      .toBe('gfx.sspr_ex(32, 16, 16, 16, x, y, 32, 32, false, false, 0, gfx.COLOR_TRUE_WHITE, 1)')
    expect(spriteCode(big, 8, { ...PLAIN_SPRITE, flipY: true }))
      .toBe('gfx.sspr_ex(0, 32, 32, 48, x, y, 32, 48, false, true, 0, gfx.COLOR_TRUE_WHITE, 1)')
  })
  it('falls back to x and y when a place is left empty', () => {
    expect(spriteCode(one, 8, { ...PLAIN_SPRITE, x: ' ', y: '' })).toBe('gfx.spr(11, x, y)')
  })
})

describe('the code that plays a sound or music', () => {
  it('plays a sound plainly, or with its volume, pitch and side', () => {
    expect(soundCode('jump')).toBe('sfx.play("jump")')
    expect(soundCode('jump', { ...PLAIN_SOUND, pitch: 1.5, pan: -1 })).toBe('sfx.play_ex("jump", 1, 1.5, -1)')
  })
  it('can wait for a button', () => {
    expect(soundCode('jump', { ...PLAIN_SOUND, when: 'BTN1' })).toBe('if input.pressed(input.BTN1) then\n  sfx.play("jump")\nend')
    expect(soundCode('jump', { ...PLAIN_SOUND, when: 'KEY_L' })).toBe('if input.key_pressed(input.KEY_L) then\n  sfx.play("jump")\nend')
  })
  it('loops music or plays it once', () => {
    expect(musicCode('theme')).toBe('music.loop("theme")')
    expect(musicCode('theme', { ...PLAIN_MUSIC, loop: false })).toBe('music.play("theme")')
    expect(musicCode('theme', { ...PLAIN_MUSIC, volume: 0.5 })).toBe('music.play_ex("theme", 0.5, 1, 0, true)')
  })
  it('keeps an awkward name a valid string', () => {
    expect(soundCode('say "hi"')).toBe('sfx.play("say \\"hi\\"")')
  })
})

describe('the code that animates a row of sprites', () => {
  const run = { col: 2, row: 1, cols: 4, rows: 1 }
  it('counts round the frames by the clock', () => {
    expect(animationCode(run, 8, 8)).toBe('local frame = 11 + math.floor(usagi.elapsed * 8) % 4\ngfx.spr(frame, x, y)')
  })
  it('keeps the flips and tints chosen', () => {
    expect(animationCode(run, 8, 12, { ...PLAIN_SPRITE, flipX: true, scale: 3 }))
      .toBe('local frame = 11 + math.floor(usagi.elapsed * 12) % 4\ngfx.spr_ex(frame, x, y, true, false, 0, gfx.COLOR_TRUE_WHITE, 1)')
  })
  it('needs several squares in one row', () => {
    expect(animatable(run)).toBe(true)
    expect(animatable({ ...run, cols: 1 })).toBe(false)
    expect(animatable({ ...run, rows: 2 })).toBe(false)
  })
})
