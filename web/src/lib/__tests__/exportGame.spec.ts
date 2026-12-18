import { describe, expect, it } from 'vitest'
import { exported, fused, gameId, gameSize, gamesIn, infoPlist, packed, shellFor, slug, windowed, withoutEditor } from '../exportGame'
import { crc32, unzip, zip } from '../zip'
import { Files, keyOf, memoryStore } from '../../api/local'

const bytes = (s: string) => new TextEncoder().encode(s)
const text = (b: Uint8Array | undefined) => new TextDecoder().decode(b)
const game = () => new Map([
  ['main.lua', bytes('function _draw()\nend\n')],
  ['sprites.png', new Uint8Array([1, 2, 3])],
  ['notes.txt', bytes('not part of the game')],
  ['sfx/jump.wav', new Uint8Array(400).fill(7)],
])
const part = async (path: string) => bytes(path === 'shell.html' ? '<canvas width="640" height="360">' : `[${path}]`)

describe('a zip', () => {
  it('knows the usual check of a known word', () => {
    expect(crc32(bytes('123456789'))).toBe(0xcbf43926)
  })
  it('gives back what went in, and remembers which files are programs', async () => {
    const made = await zip([
      { path: 'a/one.txt', bytes: bytes('hello '.repeat(200)) },
      { path: 'run me', bytes: new Uint8Array([0, 255, 3]), runs: true },
      { path: 'empty', bytes: new Uint8Array() },
    ])
    expect(made.length).toBeLessThan(600)
    const back = await unzip(made)
    expect(back.map(e => e.path)).toEqual(['a/one.txt', 'run me', 'empty'])
    expect(text(back[0]!.bytes)).toBe('hello '.repeat(200))
    expect([...back[1]!.bytes]).toEqual([0, 255, 3])
    expect(back.map(e => e.runs)).toEqual([false, true, false])
  })
  it('refuses what is not a zip', async () => {
    await expect(unzip(bytes('hello there, this is not a zip at all'))).rejects.toThrow()
  })
})

describe('a build of a game', () => {
  it('attaches the game to the runtime with its size and a mark after it', () => {
    const out = fused(bytes('PROGRAM'), bytes('GAME!'))
    expect(text(out.subarray(0, 12))).toBe('PROGRAMGAME!')
    expect(new DataView(out.buffer).getBigUint64(12, true)).toBe(5n)
    expect(text(out.subarray(20))).toBe('USAGIEXE')
  })
  it('marks a Windows program as one with a window', () => {
    const exe = new Uint8Array(0x200)
    exe.set(bytes('MZ'))
    new DataView(exe.buffer).setUint32(0x3c, 0x80, true)
    exe.set([0x50, 0x45, 0, 0], 0x80)
    exe[0x80 + 24 + 0x44] = 3
    expect(windowed(exe)[0x80 + 24 + 0x44]).toBe(2)
    expect(exe[0x80 + 24 + 0x44]).toBe(3)
    expect(() => windowed(bytes('not a program'))).toThrow()
  })
  it('names files safely', () => {
    expect(slug('The Legend of Bob!')).toBe('the-legend-of-bob')
    expect(slug('!!!')).toBe('game')
  })
  it('packs only what the runtime reads, and gives the saves a name', () => {
    const { files } = packed(game(), 'Bird Bounce', 'linux')
    expect([...files.keys()].sort()).toEqual(['main.lua', 'sfx/jump.wav', 'sprites.png', 'usagi.conf'])
    expect(gameId(files)).toBe('com.usagiengine.bird_bounce')
  })
  it('gives a game that uses the editor an empty one, without moving its lines', () => {
    const files = new Map([['main.lua', bytes('-- hi\neditor.button("Heal", heal)\n')]])
    withoutEditor(files)
    const lines = text(files.get('main.lua')).split('\n')
    expect(lines[0]).toBe('editor = editor or { button = function() end } -- hi')
    expect(lines[1]).toBe('editor.button("Heal", heal)')
    withoutEditor(files)
    expect(text(files.get('main.lua')).split('\n')).toEqual(lines)
    const plain = new Map([['main.lua', bytes('x = 1\n')]])
    withoutEditor(plain)
    expect(text(plain.get('main.lua'))).toBe('x = 1\n')
  })
  it('reads the size a game asks for', () => {
    expect(gameSize('return { game_width = 160, game_height = 144 }')).toEqual({ w: 160, h: 144 })
    expect(gameSize('function _draw() end')).toEqual({ w: 320, h: 180 })
    expect(shellFor('<canvas width="640" height="360">', { w: 160, h: 144 })).toBe('<canvas width="320" height="288">')
  })
  it('escapes a name in the Mac app description', () => {
    const plist = infoPlist('Tom & Jerry', 'tom-jerry', 'com.x.y')
    expect(plist).toContain('<string>Tom &amp; Jerry</string>')
    expect(plist).toContain('<key>CFBundleExecutable</key>\n    <string>tom-jerry</string>')
  })
  it('zips the whole folder under the game\'s name', async () => {
    const made = await exported('folder', 'Bird Bounce', game(), part)
    expect(made.name).toBe('Bird Bounce.zip')
    expect((await unzip(made.bytes)).map(e => e.path)).toEqual(['Bird Bounce/main.lua', 'Bird Bounce/notes.txt', 'Bird Bounce/sfx/jump.wav', 'Bird Bounce/sprites.png'])
  })
  it('makes a web build with the page sized for the game', async () => {
    const made = await exported('web', 'Bird Bounce', game(), part)
    const got = await unzip(made.bytes)
    expect(made.name).toBe('bird-bounce-web.zip')
    expect(got.map(e => e.path)).toEqual(['index.html', 'usagi.js', 'usagi.wasm', 'game.usagi'])
    expect(text(got[0]!.bytes)).toBe('<canvas width="640" height="360">')
    expect(text(got[3]!.bytes.subarray(0, 8))).toBe('USAGIBND')
  })
  it('makes a Mac app, a Linux program and a bundle', async () => {
    const mac = await unzip((await exported('macos', 'Bird Bounce', game(), part)).bytes)
    expect(mac.map(e => e.path)).toEqual(['Bird Bounce.app/Contents/Info.plist', 'Bird Bounce.app/Contents/PkgInfo', 'Bird Bounce.app/Contents/MacOS/bird-bounce', 'READ ME.txt'])
    expect(mac.map(e => e.runs)).toEqual([false, false, true, false])
    expect(text(mac[3]!.bytes)).toContain('xattr -cr "/Users/you/Downloads/Bird Bounce.app"')
    expect(text(mac[2]!.bytes.subarray(0, 13))).toBe('[macos/usagi]')
    expect(text(mac[2]!.bytes.subarray(-8))).toBe('USAGIEXE')

    const linux = await exported('linux-aarch64', 'Bird Bounce', game(), part)
    expect(linux.name).toBe('bird-bounce-linux-aarch64.zip')
    expect((await unzip(linux.bytes)).map(e => [e.path, e.runs])).toEqual([['bird-bounce', true]])

    const bundle = await exported('bundle', 'Bird Bounce', game(), part)
    expect(bundle.name).toBe('bird-bounce.usagi')
  })
  it('will not build a game with no main.lua', async () => {
    await expect(exported('web', 'x', new Map([['a.lua', bytes('')]]), part)).rejects.toThrow('main.lua')
  })
})

describe('games brought in from a zip', () => {
  const e = (path: string) => ({ path, bytes: bytes(path) })
  it('finds each folder with a main.lua', () => {
    const got = gamesIn([e('A/main.lua'), e('A/sfx/x.wav'), e('B/readme.txt'), e('__MACOSX/A/._main.lua'), e('A/.DS_Store')], 'both.zip')
    expect([...got.keys()]).toEqual(['A'])
    expect([...got.get('A')!.keys()]).toEqual(['main.lua', 'sfx/x.wav'])
  })
  it('takes a zip with main.lua at the top as one game named after the zip', () => {
    const got = gamesIn([e('main.lua'), e('sfx/x.wav')], 'My Game.zip')
    expect([...got.keys()]).toEqual(['My Game'])
    expect([...got.get('My Game')!.keys()]).toEqual(['main.lua', 'sfx/x.wav'])
  })
})

describe('files kept in the browser', () => {
  const made = async () => {
    const f = new Files(memoryStore())
    await f.write('Games/USAGI/Pong/main.lua', bytes('x'))
    await f.write('Games/USAGI/Pong/sfx/hit.wav', bytes('wave'))
    await f.makeFolder('Games/USAGI/Pong/data')
    return f
  }
  it('drops the card from a path, which is the only place there is', () => {
    expect(keyOf(['card', 'Games', 'USAGI', 'Pong'])).toBe('Games/USAGI/Pong')
    expect(keyOf(['Games/USAGI/Pong', undefined, 'main.lua'])).toBe('Games/USAGI/Pong/main.lua')
  })
  it('lists a folder, folders first, empty ones too', async () => {
    const f = await made()
    expect(await f.list('Games/USAGI/Pong')).toEqual([
      { name: 'data', type: 'dir', size: 0 },
      { name: 'sfx', type: 'dir', size: 0 },
      { name: 'main.lua', type: 'file', size: 1 },
    ])
    expect(await f.list('Games/USAGI/Pong/data')).toEqual([])
    expect(await f.list('')).toEqual([{ name: 'Games', type: 'dir', size: 0 }])
    await expect(f.list('Games/USAGI/Nope')).rejects.toThrow()
  })
  it('reads what was written and says when there is nothing', async () => {
    const f = await made()
    expect(text(await f.read('Games/USAGI/Pong/sfx/hit.wav'))).toBe('wave')
    await expect(f.read('Games/USAGI/Pong/none.lua')).rejects.toThrow()
    await expect(f.read('Games/USAGI/Pong/sfx')).rejects.toThrow()
  })
  it('moves a folder with all that is in it, and leaves the old place standing', async () => {
    const f = await made()
    expect(await f.move('Games/USAGI/Pong/sfx', 'Games/USAGI/Pong/data/sounds')).toEqual({ ok: true })
    expect(text(await f.read('Games/USAGI/Pong/data/sounds/hit.wav'))).toBe('wave')
    expect((await f.list('Games/USAGI/Pong')).map(e => e.name)).toEqual(['data', 'main.lua'])
    await f.move('Games/USAGI/Pong/data/sounds/hit.wav', 'Games/USAGI/Pong/hit.wav')
    expect(await f.list('Games/USAGI/Pong/data/sounds')).toEqual([])
  })
  it('will not move onto a taken name or into itself', async () => {
    const f = await made()
    expect((await f.move('Games/USAGI/Pong/main.lua', 'Games/USAGI/Pong/sfx')).ok).toBe(false)
    expect((await f.move('Games/USAGI/Pong/sfx', 'Games/USAGI/Pong/sfx/inner')).ok).toBe(false)
    expect((await f.move('Games/USAGI/Pong/gone', 'Games/USAGI/Pong/x')).ok).toBe(false)
  })
  it('removes a folder and everything in it', async () => {
    const f = await made()
    await f.remove('Games/USAGI/Pong')
    expect(await f.list('Games/USAGI').catch(() => 'gone')).toEqual([])
  })
})
