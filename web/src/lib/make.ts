import { STANDALONE } from './standalone'

export const GAMES = ['card', 'Games', 'USAGI']
export const MAIN = 'main.lua'
export const SPRITES = 'sprites.png'
export const SOUNDS = 'sfx'
export const MUSIC = 'music'
const MUSIC_TYPES = ['.ogg', '.mp3', '.flac']

const FORBIDDEN = /[\\/:*?"<>|\u0000-\u001f]/

export type NameProblem = 'empty' | 'characters' | 'ending' | 'taken'

export function nameProblem(name: string, taken: string[]): NameProblem | null {
  if (!name.trim()) return 'empty'
  if (FORBIDDEN.test(name)) return 'characters'
  if (name !== name.trim() || name.endsWith('.')) return 'ending'
  if (taken.some(t => t.toLowerCase() === name.toLowerCase())) return 'taken'
  return null
}

export function template(name: string): string {
  return `-- name = ${name}
-- game_width = 240
-- game_height = 160

-- Your game starts here. ${STANDALONE ? 'Press Play to try it.' : 'Press Run to play it on the handheld.'}
-- _init runs once, _update runs every frame, _draw paints the screen.

function _init()
  State = { x = 112, y = 72 }
end

function _update(dt)
  local speed = 80
  if input.held(input.LEFT) then State.x = State.x - speed * dt end
  if input.held(input.RIGHT) then State.x = State.x + speed * dt end
  if input.held(input.UP) then State.y = State.y - speed * dt end
  if input.held(input.DOWN) then State.y = State.y + speed * dt end
end

function _draw()
  gfx.clear(gfx.COLOR_DARK_BLUE)
  gfx.text("${name.replace(/["\\]/g, '')}", 4, 4, gfx.COLOR_WHITE)
  gfx.rect_fill(State.x, State.y, 16, 16, gfx.COLOR_YELLOW)
end
`
}

export const DATA = 'data'
export const SHADERS = 'shaders'

export type Kind = 'code' | 'picture' | 'sound' | 'other'

/** Files that open as text in the editor. */
const TEXT_TYPES = ['.lua', '.txt', '.json', '.conf', '.csv', '.md', '.fs', '.vs']
/** Files the engine looks for by name at the top of a game. */
const TOP_FILES = [SPRITES, 'palette.png', 'font.png', 'usagi.conf']

export function kindOf(name: string): Kind {
  const lower = name.toLowerCase()
  if (TEXT_TYPES.some(t => lower.endsWith(t))) return 'code'
  if (lower.endsWith('.png')) return 'picture'
  if (lower.endsWith('.wav') || MUSIC_TYPES.some(t => lower.endsWith(t))) return 'sound'
  return 'other'
}

/**
 * Where a file added to a game goes, as path parts under the game's folder. Into the folder
 * that was picked, when one was; otherwise where the engine looks for that kind of file, and
 * `data` for anything it has no special place for, since that is what a game can read.
 */
export function placeFor(fileName: string, folder: string[] | null = null): string[] {
  if (folder) return [...folder, fileName]
  const lower = fileName.toLowerCase()
  if (TOP_FILES.includes(lower) || lower.endsWith('.lua')) return [fileName]
  if (lower.endsWith('.wav')) return [SOUNDS, fileName]
  if (MUSIC_TYPES.some(t => lower.endsWith(t))) return [MUSIC, fileName]
  if (lower.endsWith('.fs') || lower.endsWith('.vs')) return [SHADERS, fileName]
  return [DATA, fileName]
}

/** Where a new data file goes: the folder picked if it is inside `data`, else `data` itself. */
export function dataHome(folder: string[]): string[] {
  return folder[0] === DATA ? folder : [DATA]
}

/** A name with its ending, added when it was left off. */
export function withEnding(name: string, ending: string): string {
  return name.toLowerCase().endsWith(ending) ? name : `${name}${ending}`
}

export function newLua(name: string): string {
  const stem = name.replace(/\.lua$/i, '')
  return `-- ${name}\n-- Use it from main.lua with: local ${stem.replace(/\W/g, '_')} = require("${stem}")\n\nlocal M = {}\n\nreturn M\n`
}

export const NEW_JSON = '{\n}\n'

/** One thing in a game's folder, by its path from the game down. */
export interface Entry {
  path: string[]
  dir: boolean
}

export interface Row extends Entry {
  depth: number
}

/**
 * The files of a game as the rows of a tree: main.lua first, then folders, then files, each
 * in name order, with what is inside a closed folder left out.
 */
export function treeRows(entries: Entry[], closed: ReadonlySet<string>): Row[] {
  const inside = new Map<string, Entry[]>()
  for (const e of entries) {
    const parent = e.path.slice(0, -1).join('/')
    inside.set(parent, [...(inside.get(parent) ?? []), e])
  }
  const rank = (e: Entry) => (e.path.length === 1 && e.path[0] === MAIN ? 0 : e.dir ? 1 : 2)
  const rows: Row[] = []
  const add = (parent: string, depth: number) => {
    const here = [...(inside.get(parent) ?? [])].sort((a, b) =>
      rank(a) - rank(b) || a.path[depth]!.localeCompare(b.path[depth]!, undefined, { sensitivity: 'base' }))
    for (const e of here) {
      rows.push({ ...e, depth })
      if (e.dir && !closed.has(e.path.join('/'))) add(e.path.join('/'), depth + 1)
    }
  }
  add('', 0)
  return rows
}

export interface FolderStep {
  /** Which of the picked files this is. */
  index: number
  /** Where it goes: the game's folder, then any folders inside it. */
  folder: string[]
}

/**
 * How a folder picked from the computer goes onto the card as a game. `paths` are the picked
 * files' paths from the folder down, as the browser gives them. Null when the folder is not a
 * game: it has no main.lua at its top. Hidden files stay behind.
 */
export function folderUploads(paths: string[]): FolderStep[] | null {
  const parts = paths.map(p => p.split('/').filter(Boolean))
  if (!parts.some(p => p.length === 2 && p[1] === MAIN)) return null
  return parts
    .map((p, index) => ({ index, folder: p.slice(0, -1), hidden: p.some(s => s.startsWith('.')) || p.length < 2 }))
    .filter(s => !s.hidden)
    .map(({ index, folder }) => ({ index, folder }))
    .sort((a, b) => a.folder.length - b.folder.length)
}

export const USAGI_DOCS = 'https://book.usagiengine.com'
export const USAGI_INSTALL = 'https://github.com/brettchalupa/usagi#install'
export const USAGI_EXPORT = 'https://github.com/brettchalupa/usagi#export'

/**
 * The parts a game's files are shown in. Usagi keeps code and pictures at the top of the game's
 * folder and the rest in folders of their own, so `code` and `gfx` are both the top.
 */
export const SECTIONS = ['code', 'gfx', 'sfx', 'music', 'data'] as const
export type Section = (typeof SECTIONS)[number]

/** The parts that can have folders inside them: the engine reads sounds and music from one flat folder each. */
export const NESTING: readonly Section[] = ['code', 'data']

/** Where a part's files are kept, from the game's folder down. */
export function sectionHome(section: Section): string[] {
  return section === 'code' || section === 'gfx' ? [] : [section]
}

export function sectionOf(path: string[], dir: boolean): Section {
  const top = path[0]!
  if (path.length > 1 || dir) return top === SOUNDS || top === MUSIC || top === DATA ? top : 'code'
  return kindOf(top) === 'picture' ? 'gfx' : 'code'
}

/** A game's files as its parts, each a tree of rows counted from the part's own top. Every part is there, empty or not. */
export function sectionRows(entries: Entry[], closed: ReadonlySet<string>): { section: Section; rows: Row[] }[] {
  return SECTIONS.map(section => {
    const lift = sectionHome(section).length
    const rows = treeRows(entries.filter(e => sectionOf(e.path, e.dir) === section), closed)
      .filter(r => r.path.length > lift)
      .map(r => ({ ...r, depth: r.depth - lift }))
    return { section, rows }
  })
}

