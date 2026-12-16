/** Turning a running game's State, or a part of it, into a data file the game can read back. */

/** What the runtime writes in place of a value it cannot show, such as `<function>`. */
export const isNote = (v: unknown): v is string => typeof v === 'string' && /^<[a-z0-9 ]+>$/.test(v)

const plain = (v: unknown) => v === null || typeof v !== 'object'

/** The value without what cannot be saved: a function has no place in a data file. */
export function savable(value: unknown): unknown {
  if (isNote(value)) return null
  if (Array.isArray(value)) return value.map(savable)
  if (value && typeof value === 'object') {
    return Object.fromEntries(Object.entries(value).filter(([key, v]) => !isNote(v) && key !== '…').map(([key, v]) => [key, savable(v)]))
  }
  return value
}

/** JSON laid out to be read and edited: a list of plain values, such as a row of a map, stays on one line. */
export function laidOut(value: unknown, indent = ''): string {
  if (plain(value)) return JSON.stringify(value)
  const inner = `${indent}  `
  if (Array.isArray(value)) {
    if (value.every(plain)) return `[${value.map(v => JSON.stringify(v)).join(', ')}]`
    return `[\n${value.map(v => inner + laidOut(v, inner)).join(',\n')}\n${indent}]`
  }
  const entries = Object.entries(value as object)
  if (!entries.length) return '{}'
  return `{\n${entries.map(([key, v]) => `${inner}${JSON.stringify(key)}: ${laidOut(v, inner)}`).join(',\n')}\n${indent}}`
}

/** What typing into a value's box means: a number, true, false or nil when it reads as one, otherwise the text itself. */
export function typed(text: string, was: unknown): unknown {
  const t = text.trim()
  if (typeof was === 'string' && !isNote(was)) return text
  if (t === 'nil') return null
  if (t === 'true') return true
  if (t === 'false') return false
  if (t !== '' && Number.isFinite(Number(t))) return Number(t)
  const quoted = t.match(/^"(.*)"$/s) ?? t.match(/^'(.*)'$/s)
  return quoted ? quoted[1] : text
}

/** The part of a value that a path of keys leads to. A number is a place in a list, counted from 1. */
export function partAt(value: unknown, path: (string | number)[]): unknown {
  let at = value
  for (const step of path) {
    if (at === null || typeof at !== 'object') return undefined
    at = Array.isArray(at) ? at[Number(step) - 1] : (at as Record<string, unknown>)[step]
  }
  return at
}
