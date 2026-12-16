import { describe, expect, it } from 'vitest'
import { badRequires, check } from '../luaCheck'

describe('checking how a Lua file is written', () => {
  it('passes good code, with Usagi\'s own shorthand', () => {
    expect(check('local M = {}\nfunction M.update(dt)\n  State.x += 2 * dt -- move\n  State.n -= 1\n  if State.x >= 5 and State.n ~= 0 then State.x = 0 end\nend\nreturn M')).toBe(null)
    expect(check('local limit <const> = 5 // 2\nfor i = 1, limit do print(i) end\n-- x +=')).toBe(null)
    expect(check('')).toBe(null)
  })
  it('finds the line of a mistake', () => {
    const found = check('function _init()\n  State = { x = 1 \nend')
    expect(found?.line).toBeGreaterThanOrEqual(2)
    expect(found?.message).toMatch(/expected/)
  })
  it('says what to write instead for habits from other languages', () => {
    expect(check('function M.init() {\n  x = 1\n}')?.hint).toMatch(/end/)
    expect(check('function bad() {}')?.hint).toMatch(/end/)
    expect(check('if a != b then end')?.hint).toMatch(/~=/)
    expect(check('if a && b then end')?.hint).toMatch(/and/)
    expect(check('if a then\n  x = 1')?.hint).toMatch(/missing its end/)
    expect(check('if x > 1\n  y = 2\nend')?.hint).toMatch(/then/)
  })
  it('finds a require written with a slash or with .lua on the end', () => {
    expect(badRequires('local T = require("helpers/tiles")')).toEqual([{ line: 1, from: 19, to: 32, name: 'helpers/tiles', fixed: 'helpers.tiles' }])
    expect(badRequires("x = 1\nlocal a = require 'ai.lua'")[0]).toMatchObject({ line: 2, name: 'ai.lua', fixed: 'ai' })
    expect(badRequires('require("./a/b/c.lua")')[0]?.fixed).toBe('a.b.c')
    expect(badRequires('local a = require("helpers.ai")\nlocal b = require("bob")\n-- require("a/b")\nx = 1 -- require("a/b")')).toEqual([])
  })
})
