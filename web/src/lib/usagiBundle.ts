/**
 * A game packed the way Usagi's own runtime reads it: a magic word, a version, a count, then
 * each file as its name and its bytes, lengths little-endian. Names are paths from the game's
 * folder, such as `main.lua` or `sfx/jump.wav`.
 */
const MAGIC = 'USAGIBND'
const VERSION = 1

/**
 * What the runtime takes from a game's folder, the same as `usagi export` packs: Lua files
 * anywhere, the few files it knows by name, sounds, music and shaders in their folders, and
 * everything under `data`. Anything else stays out of the bundle.
 */
export function bundled(path: string[]): boolean {
  if (path.some(part => part.startsWith('.'))) return false
  const name = path[path.length - 1]!.toLowerCase()
  const ends = (...types: string[]) => types.some(t => name.endsWith(t))
  if (ends('.lua')) return true
  if (path.length === 1) return ['sprites.png', 'palette.png', 'font.png', 'usagi.conf'].includes(name)
  if (path[0] === 'data') return true
  if (path.length !== 2) return false
  if (path[0] === 'music') return ends('.ogg', '.mp3', '.wav', '.flac')
  if (path[0] === 'shaders') return ends('.fs', '.vs')
  return path[0] === 'sfx' && ends('.wav')
}

export function bundle(files: Map<string, Uint8Array>): Uint8Array {
  const encoder = new TextEncoder()
  const entries = [...files].sort(([a], [b]) => (a < b ? -1 : a > b ? 1 : 0))
    .map(([name, data]) => ({ name: encoder.encode(name), data }))
  const size = entries.reduce((n, e) => n + 4 + e.name.length + 8 + e.data.length, MAGIC.length + 8)
  const out = new Uint8Array(size)
  const view = new DataView(out.buffer)
  out.set(encoder.encode(MAGIC), 0)
  view.setUint32(8, VERSION, true)
  view.setUint32(12, entries.length, true)
  let at = 16
  for (const { name, data } of entries) {
    view.setUint32(at, name.length, true)
    out.set(name, at + 4)
    at += 4 + name.length
    view.setBigUint64(at, BigInt(data.length), true)
    out.set(data, at + 8)
    at += 8 + data.length
  }
  return out
}
