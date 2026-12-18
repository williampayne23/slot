/**
 * Turning a game into something to hand to someone: its folder as a zip, or a build that runs
 * on its own. A build is made the way `usagi export` makes one, by packing the game's files into
 * a bundle and attaching that to a ready-made runtime, so nothing has to be compiled.
 */
import { bundle, bundled, nameSaves } from './usagiBundle'
import { zip, type ZipEntry } from './zip'

export const TARGETS = ['folder', 'web', 'windows', 'macos', 'linux', 'linux-aarch64', 'bundle'] as const
export type Target = typeof TARGETS[number]

/** The targets made by attaching the game to a program, and the file that program is served as. */
export const RUNTIMES: Partial<Record<Target, string>> = {
  windows: 'windows/usagi.exe',
  macos: 'macos/usagi',
  linux: 'linux/usagi',
  'linux-aarch64': 'linux-aarch64/usagi',
}

/** What the web build is made of, beside the game. */
export const WEB_PARTS = ['usagi.js', 'usagi.wasm', 'shell.html'] as const

/** A name safe for a file and a command line: lowercase letters and digits with dashes between. */
export function slug(name: string): string {
  return name.replace(/[^A-Za-z0-9]+/g, '-').replace(/^-+|-+$/g, '').toLowerCase() || 'game'
}

const EXE_MAGIC = 'USAGIEXE'

/** A runtime with a game attached: the program, the bundle, the bundle's size, and a mark that says so. */
export function fused(runtime: Uint8Array, packed: Uint8Array): Uint8Array {
  const out = new Uint8Array(runtime.length + packed.length + 16)
  out.set(runtime, 0)
  out.set(packed, runtime.length)
  const foot = runtime.length + packed.length
  new DataView(out.buffer).setBigUint64(foot, BigInt(packed.length), true)
  out.set(new TextEncoder().encode(EXE_MAGIC), foot + 8)
  return out
}

/**
 * Marks a Windows program as one with a window. The runtime is a console program, so that its
 * own commands can print; left that way, a game would open a black console beside itself.
 */
export function windowed(exe: Uint8Array): Uint8Array {
  const view = new DataView(exe.buffer, exe.byteOffset, exe.byteLength)
  if (exe.length < 0x40 || exe[0] !== 0x4d || exe[1] !== 0x5a) throw new Error('the Windows runtime is not a program')
  const pe = view.getUint32(0x3c, true)
  if (exe.length < pe + 4 || view.getUint32(pe, true) !== 0x00004550) throw new Error('the Windows runtime is not a program')
  const subsystem = pe + 4 + 20 + 0x44
  if (exe.length < subsystem + 2) throw new Error('the Windows runtime is cut short')
  const out = exe.slice()
  out[subsystem] = 2
  out[subsystem + 1] = 0
  return out
}

const escaped = (s: string) => s.replace(/&/g, '&amp;').replace(/</g, '&lt;').replace(/>/g, '&gt;').replace(/"/g, '&quot;').replace(/'/g, '&apos;')

/** What tells a Mac that a folder is an app, which program in it to run and what to call it. */
export function infoPlist(display: string, program: string, id: string): string {
  const pairs: [string, string][] = [
    ['CFBundleDevelopmentRegion', 'en'],
    ['CFBundleDisplayName', display],
    ['CFBundleExecutable', program],
    ['CFBundleIdentifier', id],
    ['CFBundleInfoDictionaryVersion', '6.0'],
    ['CFBundleName', display],
    ['CFBundlePackageType', 'APPL'],
    ['CFBundleShortVersionString', '1.0'],
    ['CFBundleSignature', '????'],
    ['CFBundleVersion', '1'],
    ['LSApplicationCategoryType', 'public.app-category.games'],
    ['LSMinimumSystemVersion', '11.0'],
  ]
  const rows = pairs.map(([key, value]) => `    <key>${key}</key>\n    <string>${escaped(value)}</string>\n`).join('')
  return `<?xml version="1.0" encoding="UTF-8"?>
<!DOCTYPE plist PUBLIC "-//Apple//DTD PLIST 1.0//EN" "http://www.apple.com/DTDs/PropertyList-1.0.dtd">
<plist version="1.0">
<dict>
${rows}    <key>NSHighResolutionCapable</key>
    <true/>
</dict>
</plist>
`
}

const text = (bytes: Uint8Array | undefined) => new TextDecoder().decode(bytes ?? new Uint8Array())

/** The name the game keeps its saves under, which is also what a Mac knows the app by. */
export function gameId(files: Map<string, Uint8Array>): string {
  const inConf = /^\s*game_id\s*=\s*"?([^"\s]+)"?\s*$/m.exec(text(files.get('usagi.conf')))
  const inCode = /\bgame_id\s*=\s*["']([^"']+)["']/.exec(text(files.get('main.lua')))
  return inConf?.[1] ?? inCode?.[1] ?? 'com.usagiengine.game'
}

const SHIM = 'editor = editor or { button = function() end } '

/**
 * Lets a game that asks for buttons in the editor run where there is no editor. The ready-made
 * runtimes are Usagi's own, which have no `editor` table, so the game is given an empty one. It
 * goes at the front of the first line, so every line keeps its number.
 */
export function withoutEditor(files: Map<string, Uint8Array>): void {
  const uses = [...files].some(([name, bytes]) => name.endsWith('.lua') && /\beditor\s*\./.test(text(bytes)))
  const main = files.get('main.lua')
  if (!uses || !main || text(main).startsWith(SHIM)) return
  files.set('main.lua', new TextEncoder().encode(SHIM + text(main)))
}

/** The size the game says it is, in its `_config`, or Usagi's own when it does not say. */
export function gameSize(main: string): { w: number; h: number } {
  const n = (key: string) => Number(new RegExp(`\\b${key}\\s*=\\s*(\\d+)`).exec(main)?.[1])
  const w = n('game_width')
  const h = n('game_height')
  return w > 0 && h > 0 ? { w, h } : { w: 320, h: 180 }
}

/** The web page a game plays in, with its canvas sized for the game: twice over, unless the game is large. */
export function shellFor(shell: string, size: { w: number; h: number }): string {
  const scale = Math.max(size.w, size.h) > 640 ? 1 : 2
  return shell.replace('width="640" height="360"', `width="${size.w * scale}" height="${size.h * scale}"`)
}

/**
 * What to do about a Mac's refusal. An app downloaded from the web that no registered developer
 * has signed is called damaged, and only taking the download's mark off it gets it opened.
 */
export function macNote(game: string): string {
  return `${game} for Mac

A Mac will say this app "is damaged and can't be opened". It is not damaged: a Mac says
that of any app downloaded from the web that was not signed by a registered developer.

To open it:

1. Open Terminal (press Cmd+Space and type Terminal).
2. Type  xattr -cr  and a space, then drag ${game}.app onto the Terminal window, so the
   line reads something like

       xattr -cr "/Users/you/Downloads/${game}.app"

3. Press Return. The app now opens with a double click.
`
}

/** The files of a game that go into a build, packed as the runtime reads them. */
export function packed(source: Map<string, Uint8Array>, game: string, target: Target): { files: Map<string, Uint8Array>; bytes: Uint8Array } {
  const files = new Map([...source].filter(([name]) => bundled(name.split('/'))))
  if (!files.has('main.lua')) throw new Error('the game has no main.lua')
  nameSaves(files, game)
  // The web build plays in this page's own runtime, which has the editor's table.
  if (target !== 'web') withoutEditor(files)
  return { files, bytes: bundle(files) }
}

export interface Made {
  name: string
  bytes: Uint8Array
}

/**
 * Makes one thing to download from a game's files. `fetchPart` reads a ready-made piece by its
 * path: a runtime from `RUNTIMES`, or one of `WEB_PARTS`.
 */
export async function exported(
  target: Target,
  game: string,
  source: Map<string, Uint8Array>,
  fetchPart: (path: string) => Promise<Uint8Array>,
): Promise<Made> {
  const short = slug(game)
  if (target === 'folder') {
    const entries = [...source].sort(([a], [b]) => a.localeCompare(b)).map(([path, bytes]) => ({ path: `${game}/${path}`, bytes }))
    return { name: `${game}.zip`, bytes: await zip(entries) }
  }
  const { files, bytes } = packed(source, game, target)
  if (target === 'bundle') return { name: `${short}.usagi`, bytes }
  if (target === 'web') {
    const [js, wasm, shell] = await Promise.all(WEB_PARTS.map(fetchPart))
    const page = shellFor(text(shell), gameSize(text(files.get('main.lua'))))
    return {
      name: `${short}-web.zip`,
      bytes: await zip([
        { path: 'index.html', bytes: new TextEncoder().encode(page) },
        { path: 'usagi.js', bytes: js! },
        { path: 'usagi.wasm', bytes: wasm! },
        { path: 'game.usagi', bytes },
      ]),
    }
  }
  const runtime = await fetchPart(RUNTIMES[target]!)
  let entries: ZipEntry[]
  if (target === 'windows') {
    entries = [{ path: `${short}.exe`, bytes: windowed(fused(runtime, bytes)), runs: true }]
  } else if (target === 'macos') {
    const app = `${game}.app/Contents`
    entries = [
      { path: `${app}/Info.plist`, bytes: new TextEncoder().encode(infoPlist(game, short, gameId(files))) },
      { path: `${app}/PkgInfo`, bytes: new TextEncoder().encode('APPL????') },
      { path: `${app}/MacOS/${short}`, bytes: fused(runtime, bytes), runs: true },
      { path: 'READ ME.txt', bytes: new TextEncoder().encode(macNote(game)) },
    ]
  } else {
    entries = [{ path: short, bytes: fused(runtime, bytes), runs: true }]
  }
  return { name: `${short}-${target}.zip`, bytes: await zip(entries) }
}

/**
 * The games in a zip: each top folder holding a main.lua, with its files by their paths inside
 * it. A zip with main.lua at the top is one game, named after the zip.
 */
export function gamesIn(entries: ZipEntry[], zipName: string): Map<string, Map<string, Uint8Array>> {
  const games = new Map<string, Map<string, Uint8Array>>()
  const clean = entries.filter(e => !e.path.split('/').some(part => part.startsWith('.') || part === '__MACOSX'))
  if (clean.some(e => e.path === 'main.lua')) {
    return games.set(zipName.replace(/\.zip$/i, ''), new Map(clean.map(e => [e.path, e.bytes])))
  }
  for (const e of clean) {
    const parts = e.path.split('/')
    if (parts.length < 2) continue
    const name = parts[0]!
    if (!clean.some(other => other.path === `${name}/main.lua`)) continue
    if (!games.has(name)) games.set(name, new Map())
    games.get(name)!.set(parts.slice(1).join('/'), e.bytes)
  }
  return games
}
