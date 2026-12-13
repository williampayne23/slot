import { describe, expect, it } from 'vitest'
import { DISK_COLOURS, autoColour, chosenColour, colourable, withColour } from '../disk'

describe("a game's floppy disk colour", () => {
  it('is picked by the name when none is chosen, the same every time', () => {
    expect(DISK_COLOURS).toContain(autoColour('Paddle Clash'))
    expect(autoColour('Paddle Clash')).toBe(autoColour('Paddle Clash'))
    // FNV-1a of "a" is 0xe40c292c; its second byte from the bottom picks the colour.
    expect(autoColour('a')).toBe(DISK_COLOURS[0xe40c29 % 8])
  })
  it('is read from the line with the game name', () => {
    const text = '# shells\nGem Caves = auto 2E8F5B solid\nOther = rounded 000000 clear\n'
    expect(chosenColour(text, 'Gem Caves')).toBe('#2e8f5b')
    expect(chosenColour(text, 'Rock Dodger')).toBeNull()
    expect(chosenColour('Gem Caves = auto\n', 'Gem Caves')).toBeNull()
  })
  it('is set without touching other lines, keeping the shape and finish chosen on the handheld', () => {
    const text = '# shells\nGem Caves = rounded 2e8f5b glitter\nOther = auto 000000 clear\n'
    expect(withColour(text, 'Gem Caves', '#C23A34')).toBe('# shells\nOther = auto 000000 clear\nGem Caves = rounded c23a34 glitter\n')
    expect(withColour('', 'Rock Dodger', '#2c56a8')).toBe('Rock Dodger = auto 2c56a8 solid\n')
  })
  it('goes back to the name picking it when the line is taken out', () => {
    expect(withColour('Gem Caves = auto 2e8f5b solid\n', 'Gem Caves', null)).toBe('')
  })
  it('cannot be chosen for a name the file cannot hold', () => {
    expect(colourable('Paddle Clash')).toBe(true)
    expect(colourable('1 = 2')).toBe(false)
    expect(colourable('#hash')).toBe(false)
  })
})
