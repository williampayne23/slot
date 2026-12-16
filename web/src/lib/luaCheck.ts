/** Finds the first mistake in how a Lua file is written, before the game is run, and says it plainly. */
import { parse } from 'luaparse'

export interface Problem {
  /** Counted from 1. */
  line: number
  message: string
  /** What to do about it, when the mistake is one that people coming from other languages make. */
  hint?: string
}

/**
 * The file as the parser can read it. Usagi rewrites `x += 1` before Lua sees it, and allows the
 * `<const>` of newer Lua, neither of which this parser knows. Both are blanked out in place, so
 * every line and column stays where it was.
 */
function readable(source: string): string {
  return source
    .split('\n')
    .map(line => {
      const at = line.indexOf('=')
      const op = at > 0 && '+-*/%'.includes(line[at - 1]!) && line[at + 1] !== '=' && !/^\s*--/.test(line)
      return op ? `${line.slice(0, at - 1)} ${line.slice(at)}` : line
    })
    .join('\n')
    .replace(/<\s*(?:const|close)\s*>/g, m => ' '.repeat(m.length))
}

const HINTS: { when: (line: string, message: string) => boolean; hint: string }[] = [
  { when: line => /!=/.test(line), hint: 'Lua writes "not equal" as ~=' },
  { when: line => /&&|\|\|/.test(line), hint: 'Lua uses the words and / or where other languages write && / ||' },
  { when: line => /\)\s*\{/.test(line) || /^\s*\}\s*$/.test(line) || /\b(?:then|do|else)\s*\{/.test(line), hint: 'Lua has no { } around code: a function, if or loop is closed with the word end' },
  { when: line => /\belse\s+if\b/.test(line), hint: 'Lua joins these into one word: elseif' },
  { when: line => /\+\+/.test(line), hint: 'Lua has no ++. Write x += 1' },
  { when: (_, message) => /<eof>/.test(message), hint: 'Something is left open: a function, if, for or while is missing its end' },
  { when: (_, message) => /'then' expected/.test(message), hint: 'An if needs the word then after its condition' },
  { when: (_, message) => /'do' expected/.test(message), hint: 'A for or while needs the word do before its body' },
]

export function check(source: string): Problem | null {
  try {
    parse(readable(source), { luaVersion: '5.3', comments: false })
    return null
  } catch (e) {
    const err = e as { line?: number; message?: string }
    if (typeof err.line !== 'number') return null
    const lines = source.split('\n')
    const line = Math.max(1, Math.min(lines.length, err.line))
    const message = (err.message ?? '').replace(/^\[\d+:\d+\]\s*/, '')
    const hint = HINTS.find(h => h.when(lines[line - 1] ?? '', message))?.hint
    return { line, message, hint }
  }
}

export interface BadRequire {
  /** Counted from 1. */
  line: number
  /** Where the name sits in its line, without its quotes. */
  from: number
  to: number
  name: string
  /** The name as Usagi wants it: folders joined with dots, and no `.lua` on the end. */
  fixed: string
}

/**
 * Every `require` whose name Usagi will refuse or misread: a slash between folder and file,
 * or `.lua` on the end. Usagi wants `require("helpers.tiles")` for `helpers/tiles.lua`.
 */
export function badRequires(source: string): BadRequire[] {
  const found: BadRequire[] = []
  source.split('\n').forEach((text, at) => {
    const comment = text.indexOf('--')
    for (const m of text.matchAll(/\brequire\s*\(?\s*(["'])([^"']*)\1/g)) {
      if (comment >= 0 && comment < m.index) continue
      const name = m[2]!
      const fixed = name.replace(/\.lua$/, '').replace(/^\.?[/\\]+/, '').replace(/[/\\]+/g, '.')
      if (fixed === name || !fixed) continue
      const from = m.index + m[0].length - 1 - name.length
      found.push({ line: at + 1, from, to: from + name.length, name, fixed })
    }
  })
  return found
}
