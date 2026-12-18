import usagi from './usagiApi.json'
import { STANDALONE } from './standalone'

export interface Entry {
  name: string
  kind: 'function' | 'constant' | 'keyword' | 'namespace'
  params?: string[]
  optional?: string[]
  type?: string
  info?: string
}

function fn(name: string, params: string, info: string): Entry {
  const all = params.split(',').map(p => p.trim()).filter(Boolean)
  const optional = all.filter(p => p.endsWith('?')).map(p => p.slice(0, -1))
  return { name, kind: 'function', params: all.map(p => p.replace(/\?$/, '')), optional, info }
}

/** The parts of Lua's own library a game is likely to reach for. */
export const LUA: Entry[] = [
  fn('print', 'value', 'Writes values to the log.'),
  fn('type', 'value', 'The kind of a value, as a string: "number", "string", "table", "nil" and so on.'),
  fn('tostring', 'value', 'Turns a value into a string.'),
  fn('tonumber', 'value', 'Turns a string into a number, or nil if it is not one.'),
  fn('pairs', 'table', 'Goes through every key and value of a table: for key, value in pairs(t) do'),
  fn('ipairs', 'list', 'Goes through a list in order: for i, value in ipairs(list) do'),
  fn('next', 'table, key?', 'The next key and value of a table after key.'),
  fn('select', 'n', 'The arguments from number n on; select("#", ...) counts them.'),
  fn('assert', 'value, message?', 'Stops with an error if value is false or nil.'),
  fn('error', 'message', 'Stops with an error message.'),
  fn('pcall', 'f', 'Calls f and catches any error: returns true and results, or false and the error.'),
  fn('require', 'name', 'Loads another .lua file of the game, by its name without .lua.'),
  fn('setmetatable', 'table, metatable', 'Sets the metatable of a table and returns the table.'),
  fn('getmetatable', 'table', 'The metatable of a table.'),
  fn('rawget', 'table, key', 'Reads table[key] without metamethods.'),
  fn('rawset', 'table, key, value', 'Writes table[key] without metamethods.'),
  fn('rawequal', 'a, b', 'Compares without metamethods.'),
  fn('rawlen', 'value', 'Length without metamethods.'),
  fn('math.abs', 'x', 'The size of x without its sign.'),
  fn('math.ceil', 'x', 'Rounds up to a whole number.'),
  fn('math.floor', 'x', 'Rounds down to a whole number.'),
  fn('math.max', 'a, b', 'The largest of its arguments.'),
  fn('math.min', 'a, b', 'The smallest of its arguments.'),
  fn('math.random', 'low?, high?', 'A random number: 0 to 1 with no arguments, or a whole number from low to high.'),
  fn('math.randomseed', 'seed?', 'Restarts the random numbers from a seed.'),
  fn('math.sqrt', 'x', 'Square root.'),
  fn('math.sin', 'angle', 'Sine of an angle in radians.'),
  fn('math.cos', 'angle', 'Cosine of an angle in radians.'),
  fn('math.tan', 'angle', 'Tangent of an angle in radians.'),
  fn('math.atan', 'y, x?', 'The angle, in radians, of the direction (x, y).'),
  fn('math.asin', 'x', 'Arc sine, in radians.'),
  fn('math.acos', 'x', 'Arc cosine, in radians.'),
  fn('math.rad', 'degrees', 'Degrees to radians.'),
  fn('math.deg', 'radians', 'Radians to degrees.'),
  fn('math.fmod', 'a, b', 'The remainder of a divided by b.'),
  fn('math.modf', 'x', 'The whole part and the fraction of x.'),
  fn('math.exp', 'x', 'e to the power x.'),
  fn('math.log', 'x, base?', 'Logarithm of x.'),
  fn('math.tointeger', 'x', 'x as a whole number, or nil if it has a fraction.'),
  fn('math.type', 'x', '"integer", "float", or nil if x is not a number.'),
  { name: 'math.pi', kind: 'constant', type: 'number', info: '3.14159...' },
  { name: 'math.huge', kind: 'constant', type: 'number', info: 'Larger than any other number.' },
  { name: 'math.maxinteger', kind: 'constant', type: 'integer', info: 'The largest whole number.' },
  { name: 'math.mininteger', kind: 'constant', type: 'integer', info: 'The smallest whole number.' },
  fn('string.format', 'pattern, value', 'Builds a string from a pattern: string.format("%d points", score)'),
  fn('string.sub', 's, from, to?', 'The part of s from one position to another.'),
  fn('string.len', 's', 'The length of s.'),
  fn('string.upper', 's', 's in capitals.'),
  fn('string.lower', 's', 's in small letters.'),
  fn('string.rep', 's, count', 's repeated count times.'),
  fn('string.reverse', 's', 's backwards.'),
  fn('string.find', 's, pattern', 'Where pattern first appears in s, or nil.'),
  fn('string.match', 's, pattern', 'The part of s that matches pattern, or nil.'),
  fn('string.gmatch', 's, pattern', 'Goes through every match of pattern in s.'),
  fn('string.gsub', 's, pattern, replacement', 'Replaces every match of pattern in s.'),
  fn('string.byte', 's, i?', 'The number of the character at position i.'),
  fn('string.char', 'code', 'The character with that number.'),
  fn('table.insert', 'list, value', 'Adds value to the end of a list.'),
  fn('table.remove', 'list, position?', 'Takes out and returns an item; the last one if no position is given.'),
  fn('table.sort', 'list, before?', 'Sorts a list in place; before(a, b) says whether a goes first.'),
  fn('table.concat', 'list, separator?', 'Joins a list of strings into one.'),
  fn('table.unpack', 'list', 'Returns the items of a list as separate values.'),
  fn('table.pack', 'value', 'Puts its arguments in a table, with the count in n.'),
  fn('table.move', 'from, first, last, at, to?', 'Copies a run of items to another place or list.'),
  fn('os.time', '', 'The time now, in seconds.'),
  fn('os.clock', '', 'Seconds of processor time used.'),
  fn('os.date', 'format?', 'The date and time as a string.'),
]

export const KEYWORDS = [
  'and', 'break', 'do', 'else', 'elseif', 'end', 'false', 'for', 'function', 'goto', 'if', 'in', 'local', 'nil',
  'not', 'or', 'repeat', 'return', 'then', 'true', 'until', 'while',
]

export interface Snippet {
  name: string
  body: string
  info: string
}

/** `${}` marks where the cursor stops, in order. */
export const SNIPPETS: Snippet[] = [
  { name: 'function', body: 'function ${name}(${})\n\t${}\nend', info: 'A new function' },
  { name: 'local function', body: 'local function ${name}(${})\n\t${}\nend', info: 'A function only this file can see' },
  { name: 'if', body: 'if ${condition} then\n\t${}\nend', info: 'Do something only when a condition holds' },
  { name: 'if else', body: 'if ${condition} then\n\t${}\nelse\n\t${}\nend', info: 'One thing or the other' },
  { name: 'for', body: 'for ${i} = 1, ${count} do\n\t${}\nend', info: 'Count from one number to another' },
  { name: 'for each', body: 'for ${i}, ${item} in ipairs(${list}) do\n\t${}\nend', info: 'Go through a list in order' },
  { name: 'for pairs', body: 'for ${key}, ${value} in pairs(${table}) do\n\t${}\nend', info: 'Go through every key of a table' },
  { name: 'while', body: 'while ${condition} do\n\t${}\nend', info: 'Repeat while a condition holds' },
]

/** The key a browser reads for each of the six lettered keys a game can ask about. */
const HERE: Record<string, string> = { A: 'H', B: 'J', X: 'K', Y: 'L', L: 'U', R: 'P' }

/** What an entry says in the build that stands alone, where there is no handheld to speak of. */
function alone(e: Entry): Entry {
  const key = /^input\.KEY_([A-Z])$/.exec(e.name)
  if (key) return { ...e, info: `Read from the ${HERE[key[1]!]} key in a browser, and from the ${key[1]} key in a build for a computer.` }
  if (!e.info?.includes('handheld')) return e
  return { ...e, info: e.info.replace(' Nothing shows on the handheld, so', ' Nothing shows in a game you export, so') }
}

export const API: Entry[] = [...(usagi as Entry[]).map(e => STANDALONE ? alone(e) : e), ...LUA]

/** What a function is called with, as shown beside its name. */
export function signature(e: Entry): string {
  if (e.kind !== 'function') return e.type ?? ''
  const optional = new Set(e.optional)
  return `(${(e.params ?? []).map(p => (optional.has(p) ? `${p}?` : p)).join(', ')})`
}

/** What choosing an entry types, with a stop on each thing that must be filled in. */
export function insertion(e: Entry): string {
  if (e.kind !== 'function') return e.name
  const optional = new Set(e.optional)
  const needed = (e.params ?? []).filter(p => !optional.has(p))
  return `${e.name}(${needed.map(p => `\${${p}}`).join(', ')})`
}

export interface Offer {
  /** How many characters before the cursor the offered names replace. */
  back: number
  entries: Entry[]
  plain: boolean
}

/**
 * What to offer for the text before the cursor. After `gfx.` it is what `gfx` holds; on a bare
 * word it is everything at the top: the tables, the plain functions and the keywords.
 */
export function offer(before: string, entries: Entry[] = API): Offer | null {
  const word = /(?<![\w.])[A-Za-z_][\w.]*$/.exec(before)?.[0] ?? ''
  if (!word || inTextOrComment(before)) return null
  if (word.includes('.')) {
    const root = word.slice(0, word.indexOf('.') + 1)
    const held = entries.filter(e => e.name.startsWith(root))
    return held.length ? { back: word.length, entries: held, plain: false } : null
  }
  const tables = [...new Set(entries.filter(e => e.name.includes('.')).map(e => e.name.split('.')[0]!))]
  return {
    back: word.length,
    plain: true,
    entries: [
      ...entries.filter(e => !e.name.includes('.')),
      ...tables.map(name => ({ name, kind: 'namespace' as const })),
      ...KEYWORDS.map(name => ({ name, kind: 'keyword' as const })),
    ],
  }
}

/** Whether the cursor is inside a string or a comment, where names mean nothing. */
function inTextOrComment(before: string): boolean {
  const line = before.slice(before.lastIndexOf('\n') + 1)
  let open: string | null = null
  for (let i = 0; i < line.length; i++) {
    const c = line[i]!
    if (open) {
      if (c === '\\') i++
      else if (c === open) open = null
    } else if (c === '"' || c === "'") open = c
    else if (c === '-' && line[i + 1] === '-') return true
  }
  return open !== null
}
