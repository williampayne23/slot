import { describe, expect, it } from 'vitest'
import { laidOut, partAt, savable, typed } from '../stateFile'

describe('saving a part of a game\'s State', () => {
  const state = { map: [[0, 1], [2, 3]], hero: { x: 3, name: 'bob', jump: '<function>' }, list: [1, '<function>'] }
  it('finds the part a path leads to, counting lists from 1', () => {
    expect(partAt(state, [])).toBe(state)
    expect(partAt(state, ['map', 2, 1])).toBe(2)
    expect(partAt(state, ['hero', 'name'])).toBe('bob')
    expect(partAt(state, ['hero', 'x', 'y'])).toBe(undefined)
  })
  it('leaves out what a file cannot hold', () => {
    expect(savable(state)).toEqual({ map: [[0, 1], [2, 3]], hero: { x: 3, name: 'bob' }, list: [1, null] })
  })
  it('lays JSON out with each row of plain values on one line', () => {
    expect(laidOut(savable(state))).toBe('{\n  "map": [\n    [0, 1],\n    [2, 3]\n  ],\n  "hero": {\n    "x": 3,\n    "name": "bob"\n  },\n  "list": [1, null]\n}')
    expect(JSON.parse(laidOut(state))).toEqual(state)
  })
})

describe('typing a new value', () => {
  it('reads numbers, true, false and nil, and keeps text as text', () => {
    expect(typed(' 4.5 ', 1)).toBe(4.5)
    expect(typed('true', 1)).toBe(true)
    expect(typed('nil', 1)).toBe(null)
    expect(typed('hello', 1)).toBe('hello')
    expect(typed('"12"', 1)).toBe('12')
    expect(typed('12', 'bob')).toBe('12')
    expect(typed('', null)).toBe('')
  })
})
