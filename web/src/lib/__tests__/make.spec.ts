import { describe, expect, it } from 'vitest'
import { folderUploads, kindOf, nameProblem, placeFor, dataHome, sectionHome, sectionOf, sectionRows, treeRows, withEnding, template } from '../make'

describe('naming a new game', () => {
  it('takes an ordinary name', () => {
    expect(nameProblem('Space Race 2', ['Star Catcher'])).toBeNull()
  })
  it('refuses what the card cannot store', () => {
    expect(nameProblem('', [])).toBe('empty')
    expect(nameProblem('   ', [])).toBe('empty')
    expect(nameProblem('a/b', [])).toBe('characters')
    expect(nameProblem('what?', [])).toBe('characters')
    expect(nameProblem('..', [])).toBe('ending')
    expect(nameProblem('dot.', [])).toBe('ending')
    expect(nameProblem(' lead', [])).toBe('ending')
  })
  it('refuses a name already used, whatever its capitals, as the card does', () => {
    expect(nameProblem('star catcher', ['Star Catcher'])).toBe('taken')
  })
})

describe('the starting game', () => {
  it('is named and fits the screen', () => {
    const code = template('My "Game"')
    expect(code.startsWith('-- name = My "Game"\n-- game_width = 240\n-- game_height = 160\n')).toBe(true)
    expect(code).toContain('gfx.text("My Game"')
    for (const fn of ['_init', '_update', '_draw']) expect(code).toContain(`function ${fn}(`)
  })
})

describe('adding files to a game', () => {
  it('puts each kind where the engine looks for it', () => {
    expect(placeFor('sprites.png')).toEqual(['sprites.png'])
    expect(placeFor('jump.wav')).toEqual(['sfx', 'jump.wav'])
    expect(placeFor('enemies.lua')).toEqual(['enemies.lua'])
    expect(placeFor('song.mp3')).toEqual(['music', 'song.mp3'])
    expect(placeFor('glow.fs')).toEqual(['shaders', 'glow.fs'])
  })
  it('puts anything else in data, where a game can read it', () => {
    expect(placeFor('levels.json')).toEqual(['data', 'levels.json'])
    expect(placeFor('map.tmx')).toEqual(['data', 'map.tmx'])
    expect(placeFor('title.png')).toEqual(['data', 'title.png'])
  })
  it('puts a file in the folder picked, whatever it is', () => {
    expect(placeFor('jump.wav', ['data', 'voices'])).toEqual(['data', 'voices', 'jump.wav'])
    expect(placeFor('tiles.lua', ['world'])).toEqual(['world', 'tiles.lua'])
    expect(placeFor('notes.txt', [])).toEqual(['notes.txt'])
  })
  it('keeps new data files inside data', () => {
    expect(dataHome([])).toEqual(['data'])
    expect(dataHome(['world'])).toEqual(['data'])
    expect(dataHome(['data', 'levels'])).toEqual(['data', 'levels'])
  })
  it('adds an ending that was left off', () => {
    expect(withEnding('enemies', '.lua')).toBe('enemies.lua')
    expect(withEnding('Enemies.LUA', '.lua')).toBe('Enemies.LUA')
  })
  it('knows what it can show', () => {
    expect(kindOf('main.lua')).toBe('code')
    expect(kindOf('levels.json')).toBe('code')
    expect(kindOf('sprites.png')).toBe('picture')
    expect(kindOf('map.tmx')).toBe('other')
  })
})

describe('a game\'s files as a tree', () => {
  const entries = [
    { path: ['sprites.png'], dir: false },
    { path: ['world'], dir: true },
    { path: ['world', 'tiles.lua'], dir: false },
    { path: ['data'], dir: true },
    { path: ['data', 'levels'], dir: true },
    { path: ['data', 'levels', '01.json'], dir: false },
    { path: ['data', 'Names.txt'], dir: false },
    { path: ['main.lua'], dir: false },
    { path: ['enemies.lua'], dir: false },
  ]
  const shown = (closed: string[]) => treeRows(entries, new Set(closed)).map(r => `${'  '.repeat(r.depth)}${r.path[r.depth]}`)
  it('lists main.lua first, then folders, then files, with what is inside each folder under it', () => {
    expect(shown([])).toEqual([
      'main.lua', 'data', '  levels', '    01.json', '  Names.txt', 'world', '  tiles.lua', 'enemies.lua', 'sprites.png',
    ])
  })
  it('leaves out what is inside a closed folder', () => {
    expect(shown(['data'])).toEqual(['main.lua', 'data', 'world', '  tiles.lua', 'enemies.lua', 'sprites.png'])
    expect(shown(['data/levels'])).toContain('  Names.txt')
    expect(shown(['data/levels'])).not.toContain('    01.json')
  })
})

describe('uploading a game kept as a folder', () => {
  it('sends each file to its place, and leaves hidden files behind', () => {
    const plan = folderUploads(['Maze/sfx/step.wav', 'Maze/main.lua', 'Maze/.DS_Store', 'Maze/sprites.png'])
    expect(plan).toEqual([
      { index: 1, folder: ['Maze'] },
      { index: 3, folder: ['Maze'] },
      { index: 0, folder: ['Maze', 'sfx'] },
    ])
  })
  it('refuses a folder that is not a game', () => {
    expect(folderUploads(['Photos/a.png'])).toBeNull()
    expect(folderUploads(['Stuff/Maze/main.lua'])).toBeNull()
    expect(folderUploads([])).toBeNull()
  })
})

describe('a game\'s files in their parts', () => {
  const entries = [
    { path: ['main.lua'], dir: false },
    { path: ['usagi.conf'], dir: false },
    { path: ['world'], dir: true },
    { path: ['world', 'tiles.lua'], dir: false },
    { path: ['sprites.png'], dir: false },
    { path: ['sfx'], dir: true },
    { path: ['sfx', 'jump.wav'], dir: false },
    { path: ['data'], dir: true },
    { path: ['data', 'levels'], dir: true },
    { path: ['data', 'levels', '01.json'], dir: false },
  ]
  const parts = (closed: string[] = []) => Object.fromEntries(
    sectionRows(entries, new Set(closed)).map(p => [p.section, p.rows.map(r => `${'  '.repeat(r.depth)}${r.path[r.path.length - 1]}`)]),
  )
  it('puts code and pictures at the top and the rest in their folders', () => {
    expect(sectionOf(['main.lua'], false)).toBe('code')
    expect(sectionOf(['world'], true)).toBe('code')
    expect(sectionOf(['sprites.png'], false)).toBe('gfx')
    expect(sectionOf(['sfx', 'jump.wav'], false)).toBe('sfx')
    expect(sectionOf(['data', 'title.png'], false)).toBe('data')
    expect(sectionHome('gfx')).toEqual([])
    expect(sectionHome('music')).toEqual(['music'])
  })
  it('shows every part, empty ones too, without the folder that holds it', () => {
    expect(parts()).toEqual({
      code: ['main.lua', 'world', '  tiles.lua', 'usagi.conf'],
      gfx: ['sprites.png'],
      sfx: ['jump.wav'],
      music: [],
      data: ['levels', '  01.json'],
    })
  })
  it('closes folders inside a part', () => {
    expect(parts(['data/levels']).data).toEqual(['levels'])
  })
})

