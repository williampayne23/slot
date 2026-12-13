/**
 * The colour of an Usagi game's floppy disk on the handheld's shelf. A game keeps the colour
 * its name picks unless one is chosen for it, and a choice is a line in Labels/cart_shell.txt:
 * `Game Name = auto rrggbb solid`. The same file holds the choices made on the handheld.
 */
export const SHELL_FOLDER = ['card', 'Labels']
export const SHELL_FILE = 'cart_shell.txt'

/** The plastics floppy disks came in, as crates/slot-ui/src/shell.rs has them. */
export const DISK_COLOURS = ['#2f3036', '#2c56a8', '#c23a34', '#2e8f5b', '#e3b12b', '#e0742a', '#7a4fa6', '#2a9aa6']

/** The colour a game's name picks for it when none is chosen. */
export function autoColour(name: string): string {
  let h = 0x811c9dc5
  for (const b of new TextEncoder().encode(name)) h = Math.imul(h ^ b, 0x01000193) >>> 0
  return DISK_COLOURS[(h >>> 8) % DISK_COLOURS.length]!
}

function entry(line: string): [string, string] | null {
  const trimmed = line.trim()
  if (!trimmed || '#;['.includes(trimmed[0]!)) return null
  const at = trimmed.indexOf('=')
  if (at < 1) return null
  const key = trimmed.slice(0, at).trim()
  return key ? [key, trimmed.slice(at + 1).trim()] : null
}

const key = (name: string) => name.normalize('NFC')

/** Whether a game of this name can be given a colour: the file cannot hold some names. */
export function colourable(name: string): boolean {
  const found = entry(`${key(name)} = x`)
  return !!found && found[0] === key(name)
}

/** The colour chosen for a game, as #rrggbb, or null when its name picks it. */
export function chosenColour(text: string, name: string): string | null {
  let found: string | null = null
  for (const line of text.split('\n')) {
    const e = entry(line)
    if (!e || key(e[0]) !== key(name)) continue
    const hex = e[1].split(/\s+/)[1] ?? ''
    found = /^[0-9a-fA-F]{6}$/.test(hex) ? `#${hex.toLowerCase()}` : null
  }
  return found
}

/** The file with a game's colour set, or with its line gone when `colour` is null. Other lines are kept. */
export function withColour(text: string, name: string, colour: string | null): string {
  const kept: string[] = []
  let shape = 'auto'
  let finish = 'solid'
  for (const line of text.split('\n')) {
    const e = entry(line)
    if (e && key(e[0]) === key(name)) {
      // What else was chosen for the disk on the handheld stays as it was.
      const words = e[1].split(/\s+/)
      if (words.length === 3) [shape, , finish] = words as [string, string, string]
    } else {
      kept.push(line)
    }
  }
  while (kept.length && !kept[kept.length - 1]!.trim()) kept.pop()
  if (colour) kept.push(`${key(name)} = ${shape} ${colour.replace('#', '').toLowerCase()} ${finish}`)
  return kept.length ? `${kept.join('\n')}\n` : ''
}
