<script setup lang="ts">
import { computed, nextTick, onBeforeUnmount, onMounted, provide, ref, watch } from 'vue'
import { onBeforeRouteLeave, onBeforeRouteUpdate, useRouter } from 'vue-router'
import { useI18n } from 'vue-i18n'
import {
  buildPath, createFolder, deleteFile, imageBlob, listFiles, moveFile, playing, readBytes, readText, runGame, stopGame, writeFile as writeToCard,
  type Playing,
} from '@/api/client'
import {
  DATA, GAMES, MAIN, MUSIC, NESTING, NEW_JSON, SOUNDS, SPRITES, USAGI_DOCS, kindOf, nameProblem, newLua, placeFor, sectionHome, sectionOf,
  sectionRows, template, withEnding, type Entry, type Row, type Section,
} from '@/lib/make'
import Dropdown, { type DropdownItem } from '@/components/ui/Dropdown.vue'
import DiskColour from '@/components/make/DiskColour.vue'
import { SHELL_FILE, SHELL_FOLDER, autoColour, chosenColour, colourable, withColour } from '@/lib/disk'
import FileTree from '@/components/make/FileTree.vue'
import MakeGuide from '@/components/make/MakeGuide.vue'
import ContextMenu from '@/components/ui/ContextMenu.vue'
import { confirm } from '@/lib/confirm'
import { toast } from '@/lib/toast'
import { bundled, nameSaves } from '@/lib/usagiBundle'
import { BASE, STANDALONE } from '@/lib/standalone'
import { RUNTIMES, TARGETS, WEB_PARTS, exported, gamesIn, type Target } from '@/lib/exportGame'
import { unzip, zip } from '@/lib/zip'
import StateTree, { STATE_ACTIONS, type StatePath } from '@/components/make/StateTree.vue'
import { laidOut, partAt, savable } from '@/lib/stateFile'
import Button from '@/components/ui/Button.vue'
import Input from '@/components/ui/Input.vue'
import Modal from '@/components/ui/Modal.vue'
import CodeEditor from '@/components/make/CodeEditor.vue'
import SpriteSheet from '@/components/make/SpriteSheet.vue'
import SpriteEditor from '@/components/make/SpriteEditor.vue'
import SfxEditor from '@/components/make/SfxEditor.vue'
import MusicEditor from '@/components/make/MusicEditor.vue'
import WavPlayer from '@/components/make/WavPlayer.vue'
import { emptyPattern, emptySong, patternIn, songIn, songToWav, toWav, type Pattern, type Song } from '@/lib/sfx'
import { addPictures, clearRegion, emptySquare, openSheet, readRegion, sheetCols, toPng, writeRegion } from '@/lib/spriteCanvas'
import { copyTo, type Region } from '@/lib/sprites'
import AssetUse from '@/components/make/AssetUse.vue'
import { dataMeant, exists, regionOf, type AssetRef, type Assets } from '@/lib/assetRefs'
import {
  Braces, File, FileCode, FileText, Image, Palette, Type,
  ArrowLeft, BookOpen, ChevronDown, Copy, Eraser, FolderInput, FolderPlus, TextCursorInput, ImagePlus, Camera, MonitorPlay, Pause, StepForward, Pencil,
  CircleHelp, Download, Play, Plus, Redo2, RotateCcw, Square, Undo2, Trash2, Upload, X,
} from 'lucide-vue-next'

const props = defineProps<{ game?: string }>()
const { t } = useI18n()
const router = useRouter()

const games = ref<string[]>([])
/** Everything in the game's folder, folders inside folders included. */
const entries = ref<Entry[]>([])
const files = computed(() => entries.value.filter(e => !e.dir).map(e => e.path))
const closed = ref(new Set<string>())
const parts = computed(() => sectionRows(entries.value, closed.value))
const open = ref<string[] | null>(null)
const text = ref('')
const stored = ref('')
const editor = ref<{ undo: () => void; redo: () => void; goTo: (line: number) => void }>()
const picture = ref<string | null>(null)
const audio = ref<string | null>(null)
/** The sound being drawn: a new one when it has no name yet. */
const composing = ref<{ name: string | null; pattern: Pattern; suggest?: string } | null>(null)
const arranging = ref<{ name: string | null; song: Song; sounds: Record<string, Pattern> } | null>(null)
const busy = ref(false)
const status = ref<Playing>({ running: null, starting: false, error: null })
const naming = ref<string | null>(null)
const picker = ref<HTMLInputElement>()
const dragOver = ref(false)

const dirty = computed(() => open.value !== null && kindOf(leaf(open.value)) === 'code' && text.value !== stored.value)
const openKind = computed(() => (open.value ? kindOf(leaf(open.value)) : null))
const problem = computed(() => (naming.value === null ? null : nameProblem(naming.value, games.value)))
const live = computed(() => props.game !== undefined && status.value.running === props.game)

function leaf(path: string[]) {
  return path[path.length - 1]!
}

/** A file directly inside one of the folders the engine reads by name. */
function within(path: string[], home: string) {
  return path.length === 2 && path[0] === home
}

function same(a: string[] | null, b: string[]) {
  return a !== null && a.join('/') === b.join('/')
}

async function attempt<T>(job: () => Promise<T>): Promise<T | undefined> {
  busy.value = true
  try {
    return await job()
  } catch (e) {
    toast(t('make.failed', { why: e instanceof Error ? e.message : String(e) }))
    return undefined
  } finally {
    busy.value = false
  }
}

async function names(...folder: string[]) {
  try {
    return (await listFiles('fs', ...GAMES, ...folder)).entries
  } catch {
    return []
  }
}

async function loadGames() {
  games.value = (await names()).filter(e => e.type === 'dir').map(e => e.name)
}

async function walk(game: string, under: string[] = []): Promise<Entry[]> {
  const found: Entry[] = []
  for (const e of await names(game, ...under)) {
    if (e.name.startsWith('.')) continue
    const path = [...under, e.name]
    found.push({ path, dir: e.type === 'dir' })
    if (e.type === 'dir' && path.length < 8) found.push(...await walk(game, path))
  }
  return found
}

async function loadFiles() {
  const game = props.game
  if (!game) return (entries.value = [])
  const found = await walk(game)
  if (game !== props.game) return
  entries.value = found
  await loadSheet(game)
}

/** The sprite sheet as it is now, for the code editor to show sprites from. */
const sheet = ref<Assets['sheet']>(null)

async function loadSheet(game: string) {
  let next: Assets['sheet'] = null
  if (files.value.some(f => same(f, [SPRITES]))) {
    try {
      const url = await imageBlob(buildPath('fs', ...GAMES, game, SPRITES), new AbortController().signal)
      const img = document.createElement('img')
      if (url) {
        img.src = url
        await img.decode()
        next = { url, width: img.naturalWidth, height: img.naturalHeight }
      }
    } catch {
    }
  }
  if (game !== props.game) return
  if (sheet.value) URL.revokeObjectURL(sheet.value.url)
  sheet.value = next
}

const assets = computed<Assets>(() => ({
  sounds: soundNames.value,
  music: musicNames.value,
  code: files.value.filter(f => leaf(f).endsWith('.lua') && !same(open.value, f)).map(f => stem(f.join('.'))),
  data: files.value.filter(f => f.length > 1 && f[0] === DATA).map(f => f.slice(1).join('/')),
  sheet: sheet.value,
}))

/** Goes from a name or number in the code to what it stands for, keeping what was typed. */
async function jump(to: AssetRef) {
  if (!(await save())) return
  if (to.kind === 'sprite') {
    await show([SPRITES])
    if (sheet.value) sprite.value = regionOf(to, Math.max(1, Math.floor(sheet.value.width / 16)))
  } else if (!exists(to, assets.value)) {
    if (to.kind === 'sound') await newSound(to.name)
    const meant = to.kind === 'data' ? dataMeant(to.name, assets.value) : null
    if (meant) await show([DATA, ...meant.split('/')])
  } else if (to.kind === 'sound') {
    await show([SOUNDS, `${to.name}.wav`])
  } else if (to.kind === 'data') {
    await show([DATA, ...to.name.split('/')])
  } else if (to.kind === 'music') {
    const file = files.value.find(f => within(f, MUSIC) && stem(leaf(f)) === to.name)
    if (file) await show(file)
  } else {
    const path = to.name.split(/[./]/)
    await show([...path.slice(0, -1), `${leaf(path)}.lua`])
  }
}

/** How the player plays the open sound: the way the code beside it would. */
/** The colour chosen for the game's floppy disk, or null while its name picks it. */
const diskChosen = ref<string | null>(null)

async function shellText() {
  try {
    return await readText('fs', ...SHELL_FOLDER, SHELL_FILE)
  } catch {
    return '' // there is no file until a colour is first chosen
  }
}

async function loadDisk() {
  const game = props.game
  diskChosen.value = null
  if (!game || STANDALONE) return
  const chosen = chosenColour(await shellText(), game)
  if (props.game === game) diskChosen.value = chosen
}

async function chooseDisk(colour: string | null) {
  const game = props.game
  if (!game) return
  const done = await attempt(async () => {
    // Read afresh, so choices made on the handheld since are kept.
    await writeFile('fs', SHELL_FOLDER, SHELL_FILE, withColour(await shellText(), game, colour))
    return true
  })
  if (done && props.game === game) diskChosen.value = colour
}

watch(() => props.game, loadDisk, { immediate: true })

const hearing = ref({ volume: 1, pitch: 1 })
/** Bumped to put an editor back to the sound or tune as it was last kept. */
const editorRound = ref(0)

function clearPicture() {
  if (picture.value) URL.revokeObjectURL(picture.value)
  picture.value = null
  if (audio.value) URL.revokeObjectURL(audio.value)
  audio.value = null
  composing.value = null
  arranging.value = null
}

async function show(path: string[]) {
  if (!same(open.value, path)) {
    sprite.value = null
    copying.value = null
    drawing.value = null
  }
  const game = props.game
  if (!game) return
  clearPicture()
  open.value = path
  text.value = stored.value = ''
  if (kindOf(leaf(path)) === 'code') {
    const body = await attempt(() => readText('fs', ...GAMES, game, ...path))
    if (same(open.value, path)) text.value = stored.value = body ?? ''
  } else if (kindOf(leaf(path)) === 'sound') {
    const bytes = await attempt(() => readBytes('fs', ...GAMES, game, ...path))
    if (bytes && same(open.value, path)) {
      const type = { ogg: 'audio/ogg', mp3: 'audio/mpeg', flac: 'audio/flac' }[leaf(path).split('.').pop()!.toLowerCase()] ?? 'audio/wav'
      audio.value = URL.createObjectURL(new Blob([bytes as BlobPart], { type }))
      // A sound or tune made here opens straight in its editor; any other is just played.
      const pattern = within(path, SOUNDS) ? patternIn(bytes) : null
      const song = within(path, MUSIC) ? songIn(bytes) : null
      if (pattern) composing.value = { name: stem(leaf(path)), pattern }
      if (song) {
        const sounds = await attempt(() => soundPatterns(game))
        if (sounds && same(open.value, path)) arranging.value = { name: stem(leaf(path)), song, sounds }
      }
    }
  } else if (kindOf(leaf(path)) === 'picture') {
    picture.value = await imageBlob(buildPath('fs', ...GAMES, game, ...path), new AbortController().signal)
  }
}

async function pick(path: string[]) {
  if (same(open.value, path) || !(await mayLeave())) return
  await show(path)
}

async function enter() {
  open.value = null
  closed.value = new Set()
  clearPicture()
  await loadFiles()
  if (files.value.some(f => same(f, [MAIN]))) await show([MAIN])
}

async function write(): Promise<boolean> {
  const game = props.game
  const path = open.value
  if (!game || !path || !dirty.value) return true
  const body = text.value
  try {
    await writeFile('fs', [...GAMES, game, ...path.slice(0, -1)], leaf(path), body)
  } catch (e) {
    toast(t('make.failed', { why: e instanceof Error ? e.message : String(e) }))
    return false
  }
  if (same(open.value, path)) stored.value = body
  return true
}

/** Saves go one after another, so an older one never lands on top of a newer one. */
let saving: Promise<boolean> = Promise.resolve(true)
let saveSoon: ReturnType<typeof setTimeout> | undefined

/** Saves the open file now. True when what is on the card matches what is on the screen. */
function save(): Promise<boolean> {
  clearTimeout(saveSoon)
  saving = saving.then(write, write)
  return saving
}

// Code saves itself a moment after the typing stops, and before anything else is opened.
watch(text, () => {
  clearTimeout(saveSoon)
  if (dirty.value) saveSoon = setTimeout(save, 700)
})

async function run() {
  const game = props.game
  if (!game || !(await save())) return
  const next = await attempt(() => runGame(game))
  if (next) status.value = next
}

const PLAYER = `${BASE}usagi/play.html`
const canPlayHere = ref(false)
const playRound = ref(0)
const playFrame = ref<HTMLIFrameElement>()
let packed: Map<string, Uint8Array> | null = null
/** Whether the game in the player has been handed its files and is running. */
let running = false
/** The running game's State table, as the player last reported it. */
const playState = ref<unknown>(undefined)
/** The labels of the buttons the running game asked for with `editor.button`. */
const playButtons = ref<string[]>([])
/** Which of the two things under the game is showing. */
const playTab = ref<'state' | 'console'>('state')
/** An error was printed while the console was out of sight, so its tab is marked. */
const unseenErrors = ref(false)
watch(playTab, tab => {
  if (tab !== 'console') return
  unseenErrors.value = false
  nextTick(() => logBox.value?.scrollTo({ top: logBox.value.scrollHeight }))
})

/**
 * Puts text on the clipboard. The page is plain http when it comes from the handheld, where a
 * browser gives no clipboard to ask for, so the old way, copying out of a text box, backs it up.
 */
async function copyText(text: string): Promise<boolean> {
  try {
    await navigator.clipboard.writeText(text)
    return true
  } catch {
  }
  const box = document.createElement('textarea')
  box.value = text
  box.style.cssText = 'position:fixed;top:0;left:0;opacity:0'
  document.body.appendChild(box)
  box.select()
  let done = false
  try {
    done = document.execCommand('copy')
  } catch {
  }
  box.remove()
  return done
}

/** Presses one of the running game's own buttons, which calls the function it was given. */
function pressButton(label: string) {
  playFrame.value?.contentWindow?.postMessage({ type: 'usagi-press', label }, location.origin)
  toGame()
}

/** Hands the keyboard to the game in the player. */
function toGame() {
  playFrame.value?.focus()
  playFrame.value?.contentDocument?.getElementById('canvas')?.focus()
}

/**
 * What the game has printed, newest last. A line printed again and again, as one in _update is
 * sixty times a second, is counted on one row instead of filling the list.
 */
/** `parts` are the values of one print call, when the runtime wrote them out whole: a table among them can be opened. */
interface LogLine { id: number; text: string; times: number; kind: 'said' | 'engine' | 'error'; parts?: unknown[]; at?: CodePlace }
/** A line of one of the game's files that an error or its traceback names. */
interface CodePlace { file: string; line: number }
const placeIn = (text: string): CodePlace | undefined => {
  const m = text.match(/\[string "\/game\/([^"]+)"\]:(\d+)/)
  return m ? { file: m[1]!, line: Number(m[2]) } : undefined
}
/** Where the running game last went wrong, to be marked in the editor. */
const playError = ref<(CodePlace & { message: string }) | null>(null)
const runError = computed(() => (playError.value && open.value && playError.value.file === open.value.join('/') ? playError.value : null))

async function goToLine(at: CodePlace) {
  const path = at.file.split('/')
  if (!same(open.value, path)) {
    if (!(await mayLeave())) return
    await show(path)
    await nextTick()
  }
  editor.value?.goTo(at.line)
}

/** Runs a line of Lua typed at the console in the running game. What it works out is printed. */
const typing = ref('')
const asked = ref<string[]>([])
let askedAt = 0
function runTyped() {
  const code = typing.value.trim()
  if (!code) return
  if (asked.value[asked.value.length - 1] !== code) asked.value = [...asked.value, code].slice(-50)
  askedAt = asked.value.length
  typing.value = ''
  hear(`\x02${code}`)
  playFrame.value?.contentWindow?.postMessage({ type: 'usagi-eval', code }, location.origin)
}
/** Up and down go through what was typed before. */
function recall(by: number) {
  if (!asked.value.length) return
  askedAt = Math.max(0, Math.min(asked.value.length, askedAt + by))
  typing.value = asked.value[askedAt] ?? ''
}

/**
 * Save states: the game's State as it was at a moment, to go back to. They are kept by this
 * browser for each game, so one taken at a hard spot is still there after the code is changed.
 */
interface SaveState { id: number; name: string; text: string }
const saveStates = ref<SaveState[]>([])
const statesKey = () => `slot.make.states.${props.game}`
function loadSaveStates() {
  try {
    saveStates.value = JSON.parse(localStorage.getItem(statesKey()) ?? '[]')
  } catch {
    saveStates.value = []
  }
}
function keepSaveStates() {
  try {
    localStorage.setItem(statesKey(), JSON.stringify(saveStates.value))
  } catch {
  }
}
function takeSaveState() {
  playFrame.value?.contentWindow?.postMessage({ type: 'usagi-snap', id: Date.now() }, location.origin)
}
function gotSaveState(id: number, text: string) {
  const used = new Set(saveStates.value.map(s => s.name))
  let n = 1
  while (used.has(String(n))) n++
  saveStates.value = [...saveStates.value, { id, name: String(n), text }].slice(-12)
  keepSaveStates()
}
function restoreSaveState(s: SaveState) {
  playFrame.value?.contentWindow?.postMessage({ type: 'usagi-restore', text: s.text }, location.origin)
  toGame()
}
function dropSaveState(s: SaveState) {
  saveStates.value = saveStates.value.filter(other => other.id !== s.id)
  keepSaveStates()
}

/** Whether the game is being held still, and how many single frames it has been let on. */
const held = ref(false)
let steps = 0
function hold(paused: boolean, step = false) {
  held.value = paused
  if (step) steps++
  playFrame.value?.contentWindow?.postMessage({ type: 'usagi-hold', paused, steps }, location.origin)
  if (!paused) toGame()
}
const playLog = ref<LogLine[]>([])
const logBox = ref<HTMLElement>()
let heard: string[] = []
let logTimer: ReturnType<typeof setTimeout> | undefined
let logId = 0

function hear(text: string) {
  heard.push(text)
  // Gathered for a moment, so a game that prints every frame does not redraw the page every frame.
  logTimer ??= setTimeout(() => {
    logTimer = undefined
    const lines = [...playLog.value]
    const firstNew = logId
    for (const raw of heard.splice(0)) {
      const line = raw.replace(/\x1b\[[0-9;]*m/g, '')
      const last = lines[lines.length - 1]
      if (last && last.text === line && !line.startsWith('\x02')) lines[lines.length - 1] = { ...last, times: last.times + 1 }
      else if (line.startsWith('\x02')) lines.push({ id: logId++, text: `> ${line.slice(1)}`, times: 1, kind: 'engine' })
      else if (line.startsWith('\x01')) lines.push({ id: logId++, text: line, times: 1, kind: 'said', parts: printed(line.slice(1)) })
      else {
        const kind = kindOfLine(line, last)
        const at = kind === 'error' ? placeIn(line) : undefined
        lines.push({ id: logId++, text: line, times: 1, kind, at })
        if (at && last?.kind !== 'error') playError.value = { ...at, message: line.replace(/^.*\[string "[^"]*"\]:\d+:\s*/, '') }
        if (/^\[usagi\] reloaded /.test(line)) playError.value = null
      }
    }
    const box = logBox.value
    const atEnd = !box || box.scrollHeight - box.scrollTop - box.clientHeight < 24
    playLog.value = lines.slice(-300)
    if (playTab.value !== 'console' && lines.some(l => l.kind === 'error' && l.id >= firstNew)) unseenErrors.value = true
    if (atEnd) nextTick(() => logBox.value?.scrollTo({ top: logBox.value.scrollHeight }))
  }, 150)
}

function printed(text: string): unknown[] {
  try {
    const parts = JSON.parse(text)
    return Array.isArray(parts) ? parts : [parts]
  } catch {
    return [text]
  }
}
const isTable = (v: unknown) => v !== null && typeof v === 'object'
/** A printed value that is not a table, as Lua's own print shows it. */
const said = (v: unknown) => (v === null ? 'nil' : String(v))

/** An error, with the traceback under it, stands out; what the engine says of itself stays quiet. */
function kindOfLine(line: string, before: LogLine | undefined): LogLine['kind'] {
  if (/\berror\b.*:|panicked/i.test(line) && !/^\s/.test(line)) return 'error'
  if (before?.kind === 'error' && (/^\s/.test(line) || line.startsWith('stack traceback'))) return 'error'
  return /^(\[usagi\]|WARNING:|INFO:)/.test(line) ? 'engine' : 'said'
}

function clearLog() {
  unseenErrors.value = false
  playError.value = null
  heard = []
  playLog.value = []
}

/** The part of State being saved as a data file, and the name being typed for the file. */
const keeping = ref<{ path: StatePath; name: string } | null>(null)
const keepName = computed(() => {
  const name = keeping.value?.name.trim() ?? ''
  return name && !name.toLowerCase().endsWith('.json') ? `${name}.json` : name
})
const keepPath = computed(() => [DATA, ...keepName.value.split('/')])
const keepProblem = computed(() => {
  const parts = keepName.value.split('/')
  return !keepName.value || parts.some(part => !part || part.startsWith('.') || /[\\:*?"<>|]/.test(part))
})
const keepReplaces = computed(() => files.value.some(f => same(f, keepPath.value)))

provide(STATE_ACTIONS, {
  // Copied plain: what the tree hands over is wrapped by Vue, which a message cannot carry.
  set: (path, value, back) => {
    playFrame.value?.contentWindow?.postMessage(JSON.parse(JSON.stringify({ type: 'usagi-set', path, value })), location.origin)
    if (back) toGame()
  },
  save: path => {
    const last = path[path.length - 1]
    keeping.value = { path, name: `${typeof last === 'string' ? last : 'state'}.json` }
    playTab.value = 'state'
  },
  copy: async path => {
    const done = await copyText(laidOut(savable(partAt(playState.value, path))))
    toast(done ? t('make.stateCopied') : t('make.failed', { why: t('make.stateNotCopied') }))
  },
})

/** Writes the chosen part of State into the game's data folder, as it is in the running game now. */
async function keepState() {
  const game = props.game
  const k = keeping.value
  if (!game || !k || keepProblem.value) return
  const path = keepPath.value
  const body = `${laidOut(savable(partAt(playState.value, k.path)))}\n`
  const done = await attempt(async () => {
    await ensure(game, path.slice(0, -1))
    await writeFile('fs', [...GAMES, game, ...path.slice(0, -1)], leaf(path), body)
    return true
  })
  if (!done) return
  keeping.value = null
  toast(t('make.stateSaved', { path: path.join('/') }))
  await loadFiles()
  if (same(open.value, path)) text.value = stored.value = body
}

/**
 * Writes a file to the card. When it belongs to the game that is playing in this window, the
 * player is handed it too, and the running game takes the change up without starting over.
 */
async function writeFile(resource: string, folder: string[], name: string, body: Blob | string) {
  await writeToCard(resource, folder, name, body)
  const game = props.game
  const home = [...GAMES, game]
  if (!running || !game || resource !== 'fs' || !home.every((part, i) => folder[i] === part)) return
  const path = [...folder.slice(home.length), name]
  if (!bundled(path)) return
  const bytes = typeof body === 'string' ? new TextEncoder().encode(body).buffer : await body.arrayBuffer()
  if (running) playFrame.value?.contentWindow?.postMessage({ type: 'usagi-file', path: path.join('/'), bytes }, location.origin, [bytes as ArrayBuffer])
}

/** Packs the game as it stands in the editor, saved or not, and plays it in this window. */
async function playHere() {
  const game = props.game
  if (!game) return
  const editing = open.value && openKind.value === 'code' ? open.value.join('/') : null
  const made = await attempt(async () => {
    const parts = new Map<string, Uint8Array>()
    for (const path of files.value.filter(bundled)) {
      const name = path.join('/')
      parts.set(name, name === editing ? new TextEncoder().encode(text.value) : await readBytes('fs', ...GAMES, game, ...path))
    }
    nameSaves(parts, game)
    return parts
  })
  if (!made) return
  packed = made
  running = false
  playState.value = undefined
  playButtons.value = []
  keeping.value = null
  clearLog()
  held.value = false
  steps = 0
  loadSaveStates()
  playRound.value++
}

function fromPlayer(e: MessageEvent) {
  if (e.origin !== location.origin || e.source !== playFrame.value?.contentWindow) return
  if (e.data?.type === 'usagi-ready' && packed) {
    const files = [...packed].map(([path, bytes]) => [path, bytes.slice().buffer] as const)
    playFrame.value.contentWindow?.postMessage({ type: 'usagi-run', files }, location.origin, files.map(f => f[1]))
    running = true
    playFrame.value.focus()
  } else if (e.data?.type === 'usagi-snap') {
    gotSaveState(Number(e.data.id), String(e.data.text))
  } else if (e.data?.type === 'usagi-log') {
    hear(String(e.data.text))
  } else if (e.data?.type === 'usagi-buttons') {
    playButtons.value = Array.isArray(e.data.labels) ? e.data.labels.map(String) : []
  } else if (e.data?.type === 'usagi-state') {
    try {
      playState.value = JSON.parse(e.data.text)
    } catch {
    }
  }
}

function closePlay() {
  playRound.value = 0
  packed = null
  running = false
  playState.value = undefined
  playButtons.value = []
}

async function stop() {
  const next = await attempt(stopGame)
  if (next) status.value = next
}

/** Whether the open file can be left: it is saved first, and only a save that fails keeps you there. */
async function mayLeave() {
  await settle()
  return save()
}

async function create() {
  const name = naming.value
  if (name === null || problem.value) return
  const made = await attempt(async () => {
    await createFolder('fs', ...GAMES, name)
    await writeFile('fs', [...GAMES, name], MAIN, template(name))
    return true
  })
  if (!made) return
  naming.value = null
  await loadGames()
  router.push({ name: 'make', params: { game: name } })
}

/** Makes a folder and the ones above it; one that is there already is left as it is. */
async function ensure(game: string, path: string[]) {
  for (let depth = 1; depth <= path.length; depth++) {
    if (entries.value.some(e => e.dir && same(e.path, path.slice(0, depth)))) continue
    try {
      await createFolder('fs', ...GAMES, game, ...path.slice(0, depth))
    } catch {
    }
  }
}

/**
 * Adds files to the game. Into `into` when a folder was chosen, else each where the engine
 * looks for its kind. With `merge`, loose pictures go into the sprite sheet's next empty squares.
 */
async function add(list: FileList | File[] | null | undefined, into: string[] | null = null, merge = true) {
  const game = props.game
  if (!game || !list) return
  let last: string[] | null = null
  const all = Array.from(list)
  const whole = storeAs
  storeAs = null
  const loose = (f: File) => kindOf(f.name) === 'picture' && same(placeFor(f.name), [DATA, f.name])
  const pictures = whole || !merge || into ? [] : all.filter(loose)
  if (pictures.length) await addSprites(pictures)
  for (const file of all.filter(f => !pictures.includes(f))) {
    const place = whole ? [whole] : placeFor(file.name, into)
    const done = await attempt(async () => {
      await ensure(game, place.slice(0, -1))
      await writeFile('fs', [...GAMES, game, ...place.slice(0, -1)], leaf(place), file)
      return true
    })
    if (done) last = place
  }
  if (picker.value) picker.value.value = ''
  await loadFiles()
  if (last) reveal(last)
  if (last && !dirty.value) await show(last)
}

/** Set when the next pictures picked are a whole sheet, to take the place of the one there. */
let storeAs: string | null = null
const sprite = ref<Region | null>(null)
const cols = ref(8)
const drawing = ref<{ region: Region; pixels: ImageData } | null>(null)

async function currentSheet(game: string) {
  let png: Uint8Array | null = null
  try {
    png = await readBytes('fs', ...GAMES, game, SPRITES)
  } catch {
  }
  return openSheet(png)
}

async function storeSheet(game: string, sheet: HTMLCanvasElement) {
  await writeFile('fs', [...GAMES, game], SPRITES, await toPng(sheet))
  await loadFiles()
  await show([SPRITES])
}

async function storeAndSelect(game: string, sheet: HTMLCanvasElement, region: Region | null) {
  cols.value = sheetCols(sheet)
  await storeSheet(game, sheet)
  sprite.value = region
}

/** Puts each picture into the next empty squares of the game's sheet. */
async function addSprites(pictures: File[]) {
  const game = props.game
  if (!game || !(await mayLeave())) return
  const placed = await attempt(async () => {
    const { sheet, placed } = await addPictures(await currentSheet(game), pictures)
    await storeAndSelect(game, sheet, placed[placed.length - 1] ?? null)
    return placed
  })
  if (placed?.length) toast(t('make.spritesAdded'))
}

async function clearSprite() {
  const game = props.game
  const region = sprite.value
  if (!game || !region) return
  await attempt(async () => {
    const sheet = await currentSheet(game)
    clearRegion(sheet, region)
    await storeAndSelect(game, sheet, region)
  })
}

/** Opens the picked squares to draw in, or the first empty square when none is picked. */
/** The sprite being copied, while a square is being picked for the copy. */
const copying = ref<Region | null>(null)

/** A square picked on the sheet: the place for the copy when one is being made, the selection otherwise. */
async function pickSprite(region: Region | null) {
  const from = copying.value
  const game = props.game
  if (!from || !game) {
    sprite.value = region
    return
  }
  if (!region) return
  copying.value = null
  await attempt(async () => {
    const sheet = await currentSheet(game)
    const to = copyTo(from, region, sheetCols(sheet))
    await storeAndSelect(game, writeRegion(sheet, to, readRegion(sheet, from).pixels), to)
  })
}

async function draw() {
  const game = props.game
  if (!game) return
  await attempt(async () => {
    const sheet = await currentSheet(game)
    cols.value = sheetCols(sheet)
    const region = sprite.value ?? emptySquare(sheet)
    sprite.value = region
    drawing.value = { region, pixels: readRegion(sheet, region).pixels }
  })
}

/** Whichever of the sprite, sound and music editors is showing, to have it save before it is left. */
const assetEditor = ref<{ flush: () => void }>()
/** The editors' own saves, one after another, so two never write the same file at once. */
let assetSaving: Promise<unknown> = Promise.resolve()

function quietly(job: () => Promise<unknown>) {
  assetSaving = assetSaving.then(job).catch(e => toast(t('make.failed', { why: e instanceof Error ? e.message : String(e) })))
  return assetSaving
}

/** Has the editor that is showing save what it has, and waits for it to reach the card. */
async function settle() {
  assetEditor.value?.flush()
  await assetSaving
}

function autosaveDrawing(pixels: ImageData) {
  const game = props.game
  const at = drawing.value?.region
  if (!game || !at) return
  quietly(async () => {
    const sheet = writeRegion(await currentSheet(game), at, pixels)
    await writeFile('fs', [...GAMES, game], SPRITES, await toPng(sheet))
    cols.value = sheetCols(sheet)
    await loadSheet(game)
  })
}

async function doneDrawing() {
  await settle()
  drawing.value = null
  await loadFiles()
  await show([SPRITES])
}

function autosaveSound(name: string, pattern: Pattern) {
  const game = props.game
  if (!game) return
  quietly(() => writeFile('fs', [...GAMES, game, SOUNDS], `${name}.wav`, new Blob([toWav(pattern) as BlobPart], { type: 'audio/wav' })))
}

function autosaveMusic(name: string, song: Song) {
  const game = props.game
  const sounds = arranging.value?.sounds
  if (!game || !sounds) return
  quietly(() => writeFile('fs', [...GAMES, game, MUSIC], `${name}.wav`, new Blob([songToWav(song, sounds) as BlobPart], { type: 'audio/wav' })))
}

const soundNames = computed(() => files.value.filter(f => within(f, SOUNDS) && /\.wav$/i.test(leaf(f))).map(f => stem(leaf(f))))

async function newSound(suggest?: string) {
  if (!(await mayLeave())) return
  clearPicture()
  open.value = null
  hearing.value = { volume: 1, pitch: 1 }
  composing.value = { name: null, pattern: emptyPattern(), suggest }
}

async function keepSound(name: string, pattern: Pattern) {
  const game = props.game
  if (!game) return
  const file = `${name}.wav`
  const kept = await attempt(async () => {
    await writeFile('fs', [...GAMES, game, SOUNDS], file, new Blob([toWav(pattern) as BlobPart], { type: 'audio/wav' }))
    return true
  })
  if (!kept) return
  await loadFiles()
  await show([SOUNDS, file])
}

const stem = (file: string) => file.replace(/\.[^.]+$/, '')
const musicNames = computed(() => files.value.filter(f => within(f, MUSIC)).map(f => stem(leaf(f))))

/** Every sound of the game that was made here, by name, as it is on the card now. */
async function soundPatterns(game: string): Promise<Record<string, Pattern>> {
  const found: Record<string, Pattern> = {}
  for (const path of files.value.filter(f => within(f, SOUNDS))) {
    const pattern = patternIn(await readBytes('fs', ...GAMES, game, ...path))
    if (pattern) found[stem(leaf(path))] = pattern
  }
  return found
}

async function arrange(name: string | null, song: Song) {
  const game = props.game
  if (!game || !(await mayLeave())) return
  const sounds = await attempt(() => soundPatterns(game))
  if (!sounds) return
  if (name === null) {
    clearPicture()
    open.value = null
  }
  arranging.value = { name, song, sounds }
}

async function keepMusic(name: string, song: Song) {
  const game = props.game
  if (!game) return
  const file = `${name}.wav`
  const kept = await attempt(async () => {
    const wav = songToWav(song, await soundPatterns(game))
    await writeFile('fs', [...GAMES, game, MUSIC], file, new Blob([wav as BlobPart], { type: 'audio/wav' }))
    return true
  })
  if (!kept) return
  await loadFiles()
  await show([MUSIC, file])
}

function chooseSheet() {
  chooseAs(SPRITES)
}

/** Where the files about to be picked go, and whether loose pictures join the sprite sheet. */
let picking: { into: string[] | null; merge: boolean } = { into: null, merge: true }

/** Picks one picture to be kept under a name the engine looks for, whatever it was called. */
function chooseAs(name: string) {
  storeAs = name
  choose('.png')
}

function choose(accept: string, into: string[] | null = null, merge = true) {
  if (!picker.value) return
  picking = { into, merge }
  picker.value.accept = accept
  picker.value.click()
}

function toggleFolder(path: string[]) {
  const key = path.join('/')
  const next = new Set(closed.value)
  if (!next.delete(key)) next.add(key)
  closed.value = next
}

/** Opens every folder on the way to a path, so it can be seen. */
function reveal(path: string[]) {
  closed.value = new Set([...closed.value].filter(k => !`${path.join('/')}/`.startsWith(`${k}/`)))
}

const beside = (home: string[]) => entries.value.filter(e => same(e.path.slice(0, -1), home)).map(e => leaf(e.path))

type NewKind = 'lua' | 'json' | 'text' | 'file' | 'folder'
const ENDINGS: Record<NewKind, string> = { lua: '.lua', json: '.json', text: '.txt', file: '', folder: '' }

/** A new file or folder being named, and the folder it is being made in. */
const asking = ref<{ kind: NewKind; name: string; home: string[] } | null>(null)
const askName = computed(() => {
  const a = asking.value
  if (!a) return ''
  return withEnding(a.name, ENDINGS[a.kind])
})
const askProblem = computed(() => {
  const a = asking.value
  return a ? nameProblem(a.name, []) ?? nameProblem(askName.value, beside(a.home)) : null
})

async function ask(kind: NewKind, home: string[] = []) {
  if (kind !== 'folder' && !(await mayLeave())) return
  asking.value = { kind, name: '', home }
}

async function createAsked() {
  const game = props.game
  const a = asking.value
  if (!game || !a || askProblem.value) return
  const name = askName.value
  const made = await attempt(async () => {
    if (a.kind === 'folder') {
      await ensure(game, [...a.home, name])
    } else {
      await ensure(game, a.home)
      await writeFile('fs', [...GAMES, game, ...a.home], name, a.kind === 'lua' ? newLua(name) : a.kind === 'json' ? NEW_JSON : '')
    }
    return true
  })
  if (!made) return
  asking.value = null
  reveal([...a.home, name])
  await loadFiles()
  if (a.kind !== 'folder') await show([...a.home, name])
}

const inside = (path: string[] | null, of: string[]) => path !== null && `${path.join('/')}/`.startsWith(`${of.join('/')}/`)

/** Moves or renames a file or folder, keeping whatever is open in the editor open. */
async function relocate(from: string[], to: string[]) {
  const game = props.game
  if (!game || same(from, to) || inside(to, from)) return
  const taken = entries.value.some(e => !same(e.path, from) && e.path.join('/').toLowerCase() === to.join('/').toLowerCase())
  if (taken) return toast(t('make.fileName.taken'))
  const moved = await attempt(async () => {
    const res = await moveFile('fs', [...GAMES, game, ...from], [...GAMES.slice(1), game, ...to].join('/')) as { ok?: boolean; error?: string }
    if (!res.ok) throw new Error(res.error ?? 'move failed')
    return true
  })
  if (!moved) return
  if (inside(open.value, from)) open.value = [...to, ...open.value!.slice(from.length)]
  reveal(to)
  await loadFiles()
}

const renaming = ref<{ path: string[]; name: string } | null>(null)
const renameProblem = computed(() => {
  const r = renaming.value
  if (!r) return null
  const others = beside(r.path.slice(0, -1)).filter(n => n !== leaf(r.path))
  return nameProblem(r.name, others)
})

async function rename() {
  const r = renaming.value
  if (!r || renameProblem.value) return
  renaming.value = null
  await relocate(r.path, [...r.path.slice(0, -1), r.name])
}

const isDir = (path: string[]) => entries.value.some(e => e.dir && same(e.path, path))
/** The part a folder belongs to: a part's own top, or a folder inside one. */
const partOfFolder = (folder: string[]): Section | null =>
  folder.length === 0 ? null : sectionOf(folder, true)

/**
 * Moves something into a folder, when the folder is in the same part: a sound moved in among
 * the code would no longer be a sound the game can play.
 */
async function moveInto(from: string[], folder: string[]) {
  const part = sectionOf(from, isDir(from))
  const fits = same(folder, sectionHome(part)) || partOfFolder(folder) === part
  if (!fits || !NESTING.includes(part)) return toast(t('make.staysInPart', { part: t(`make.part.${part}.name`) }))
  await relocate(from, [...folder, leaf(from)])
}

/** A file or folder being moved, and the folder picked for it, as a path with slashes. */
const moving = ref<{ path: string[]; to: string } | null>(null)
const moveChoices = computed(() => {
  const m = moving.value
  if (!m) return []
  const part = sectionOf(m.path, isDir(m.path))
  const folders = entries.value
    .filter(e => e.dir && sectionOf(e.path, true) === part && !inside(e.path, m.path) && e.path.length > sectionHome(part).length)
    .map(e => e.path.join('/')).sort()
  return [sectionHome(part).join('/'), ...folders].filter(to => to !== m.path.slice(0, -1).join('/'))
})
const movingPart = computed(() => (moving.value ? sectionOf(moving.value.path, isDir(moving.value.path)) : 'code'))

async function move() {
  const m = moving.value
  if (!m) return
  moving.value = null
  await relocate(m.path, [...m.to.split('/').filter(Boolean), leaf(m.path)])
}

/** The menu of a file, a folder, or the empty space under them. */
const menu = ref<{ items: DropdownItem[]; x: number; y: number } | null>(null)

/** What can be made in a part, or in a folder inside it. */
function newItems(part: Section, home: string[]): DropdownItem[] {
  const folder = { label: t('make.newFolder'), icon: FolderPlus, onSelect: () => ask('folder', home) }
  switch (part) {
    case 'code': return [{ label: t('make.new.lua'), icon: FileCode, onSelect: () => ask('lua', home) }, folder]
    case 'gfx': return [{ label: t('make.new.sprite'), onSelect: newSprite }]
    case 'sfx': return [{ label: t('make.new.sound'), onSelect: () => newSound() }]
    case 'music': return [{ label: t('make.new.music'), onSelect: () => arrange(null, emptySong()) }]
    case 'data': return [
      { label: t('make.new.json'), icon: Braces, onSelect: () => ask('json', home) },
      { label: t('make.new.text'), icon: FileText, onSelect: () => ask('text', home) },
      { label: t('make.new.file'), icon: File, onSelect: () => ask('file', home) },
      folder,
    ]
  }
}

/** What can be added to a part from the computer. */
function uploadItems(part: Section, home: string[]): DropdownItem[] {
  switch (part) {
    case 'code': return [{ label: t('make.upload.lua'), onSelect: () => choose('.lua', home, false) }]
    case 'gfx': return [
      { label: t('make.upload.sprites'), icon: ImagePlus, onSelect: () => choose('.png') },
      { label: t('make.upload.sheet'), icon: Image, onSelect: () => chooseAs(SPRITES) },
      { label: t('make.upload.palette'), icon: Palette, onSelect: () => chooseAs('palette.png') },
      { label: t('make.upload.font'), icon: Type, onSelect: () => chooseAs('font.png') },
    ]
    case 'sfx': return [{ label: t('make.upload.sound'), onSelect: () => choose('.wav', home, false) }]
    case 'music': return [{ label: t('make.upload.music'), onSelect: () => choose('.ogg,.mp3,.flac,.wav', home, false) }]
    case 'data': return [{ label: t('make.upload.files'), onSelect: () => choose('', home, false) }]
  }
}

/** Everything that can be made in or added to a part or a folder in it: the new things, then the uploads. */
function addItems(part: Section, home: string[]): DropdownItem[] {
  const made = newItems(part, home).map(item => ({ icon: Plus, ...item }))
  const uploads = uploadItems(part, home).map((item, i) => ({ icon: Upload, ...item, divided: i === 0 }))
  return [...made, ...uploads]
}

function openMenu(row: Row, x: number, y: number) {
  const part = sectionOf(row.path, row.dir)
  const nests = NESTING.includes(part)
  const inFolder: DropdownItem[] = row.dir && nests ? addItems(part, row.path) : []
  menu.value = { x, y, items: [
    ...inFolder,
    { label: t('make.rename'), icon: TextCursorInput, divided: inFolder.length > 0, onSelect: () => { renaming.value = { path: row.path, name: leaf(row.path) } } },
    ...(nests ? [{ label: t('make.moveTo'), icon: FolderInput, onSelect: () => { moving.value = { path: row.path, to: '' }; moving.value.to = moveChoices.value[0] ?? '' } }] : []),
    { label: t('make.delete'), icon: Trash2, danger: true, onSelect: () => removeFile(row) },
  ] }
}

function dropOn(list: FileList, part: Section, folder: string[]) {
  if (part === 'gfx') add(list)
  else add(list, folder, false)
}

/** Files dropped on the sidebar, not on a part, each go where their kind belongs. */
function dropOnSide(e: DragEvent) {
  dragOver.value = false
  if (!e.dataTransfer?.getData('application/x-slot-path')) add(e.dataTransfer?.files)
}

async function newSprite() {
  if (!same(open.value, [SPRITES])) {
    if (!(await mayLeave())) return
    await show([SPRITES])
  }
  sprite.value = null
  await draw()
}

const gameItems = computed<DropdownItem[]>(() => games.value.filter(name => name !== props.game).map(name => ({
  label: name,
  onSelect: () => { router.push({ name: 'make', params: { game: name } }) },
})))

async function removeFile(row: Row) {
  const game = props.game
  const sure = game && await confirm({
    title: t('make.deleteFile', { name: leaf(row.path) }),
    body: row.dir ? t('make.deleteFolderBody') : undefined,
    confirmLabel: t('make.delete'),
    destructive: true,
  })
  if (!game || !sure) return
  await attempt(() => deleteFile('fs', ...GAMES, game, ...row.path))
  if (inside(open.value, row.path)) {
    stored.value = text.value
    open.value = null
    clearPicture()
  }
  await loadFiles()
}

async function removeGame(name: string) {
  const sure = await confirm({
    title: t('make.deleteGame', { name }),
    body: t('make.deleteGameBody'),
    confirmLabel: t('make.delete'),
    destructive: true,
  })
  if (!sure) return
  if (status.value.running === name) await stop()
  await attempt(() => deleteFile('fs', ...GAMES, name))
  await loadGames()
  if (props.game === name) {
    stored.value = text.value
    router.replace({ name: 'make' })
  }
}

/** Whether the server has a file. One that answers every address with the page itself does not count. */
async function served(url: string): Promise<boolean> {
  try {
    const res = await fetch(url, { method: 'HEAD' })
    return res.ok && !(res.headers.get('content-type') ?? '').includes('html')
  } catch {
    return false
  }
}

const partUrl = (path: string) => `${BASE}${(WEB_PARTS as readonly string[]).includes(path) ? 'usagi' : 'runtimes'}/${path}`

/** What a game can be exported as here: a build is only offered when its ready-made part is on the server. */
const targets = ref<Target[]>(['folder', 'bundle'])

async function findTargets() {
  const has = await Promise.all(TARGETS.map(async target => {
    if (target === 'folder' || target === 'bundle') return true
    // The web build's page is itself html, so it cannot be told from a server's catch-all answer; the two beside it can.
    const needs = target === 'web' ? WEB_PARTS.filter(part => !part.endsWith('.html')) : [RUNTIMES[target]!]
    return (await Promise.all(needs.map(path => served(partUrl(path))))).every(Boolean)
  }))
  targets.value = TARGETS.filter((_, i) => has[i])
}

async function fetchPart(path: string): Promise<Uint8Array> {
  const res = await fetch(partUrl(path))
  if (!res.ok) throw new Error(`${path} ${res.status}`)
  return new Uint8Array(await res.arrayBuffer())
}

function download(name: string, bytes: Uint8Array) {
  const url = URL.createObjectURL(new Blob([bytes as BlobPart]))
  const a = document.createElement('a')
  a.href = url
  a.download = name
  document.body.appendChild(a)
  a.click()
  a.remove()
  setTimeout(() => URL.revokeObjectURL(url), 10_000)
}

/** Every file of a game, by its path inside the game's folder. */
async function sourceOf(game: string): Promise<Map<string, Uint8Array>> {
  const all = new Map<string, Uint8Array>()
  for (const e of await walk(game)) {
    if (!e.dir) all.set(e.path.join('/'), await readBytes('fs', ...GAMES, game, ...e.path))
  }
  return all
}

async function exportAs(target: Target) {
  const game = props.game
  if (!game || !(await save())) return
  const made = await attempt(async () => exported(target, game, await sourceOf(game), fetchPart))
  if (!made) return
  download(made.name, made.bytes)
  if (target === 'macos') toast(t('make.export.macNote'))
}

const exportItems = computed<DropdownItem[]>(() => targets.value.map((target, i) => ({
  label: t(`make.export.${target}`),
  divided: i > 0 && (target === 'bundle' || targets.value[i - 1] === 'folder'),
  onSelect: () => { exportAs(target) },
})))

/** Every game in one zip, each in its folder: a copy to keep, which Import reads back. */
async function backUp() {
  const made = await attempt(async () => {
    const entries = []
    for (const game of games.value) {
      for (const [path, bytes] of await sourceOf(game)) entries.push({ path: `${game}/${path}`, bytes })
    }
    return zip(entries)
  })
  if (made) download(`${t('make.backupName')}.zip`, made)
}

const importer = ref<HTMLInputElement>()
const guide = ref(false)

/** Brings in the games in a zip made by Export or Back up. A game is never replaced: one whose name is taken gets a number. */
async function importZip(list: FileList | null) {
  const file = list?.[0]
  if (importer.value) importer.value.value = ''
  if (!file) return
  const added = await attempt(async () => {
    const found = gamesIn(await unzip(new Uint8Array(await file.arrayBuffer())), file.name)
    if (!found.size) throw new Error(t('make.importNone'))
    const names: string[] = []
    for (const [wanted, parts] of found) {
      let name = wanted
      for (let n = 2; nameProblem(name, [...games.value, ...names]) === 'taken'; n++) name = `${wanted} ${n}`
      if (nameProblem(name, [])) throw new Error(t('make.importName', { name: wanted }))
      await createFolder('fs', ...GAMES, name)
      for (const [path, bytes] of parts) {
        const at = path.split('/')
        await writeToCard('fs', [...GAMES, name, ...at.slice(0, -1)], at[at.length - 1]!, new Blob([bytes as BlobPart]))
      }
      names.push(name)
    }
    return names
  })
  if (!added) return
  await loadGames()
  toast(t('make.imported', { count: added.length, names: added.join(', ') }))
}

function warn(e: BeforeUnloadEvent) {
  if (dirty.value) e.preventDefault()
}

let poll: ReturnType<typeof setInterval> | undefined

onMounted(async () => {
  window.addEventListener('beforeunload', warn)
  window.addEventListener('message', fromPlayer)
  served(`${BASE}usagi/usagi.wasm`).then(ok => { canPlayHere.value = ok })
  if (STANDALONE) findTargets()
  else poll = setInterval(async () => {
    if (document.visibilityState !== 'visible') return
    try {
      status.value = await playing()
    } catch {
    }
  }, 2000)
  await loadGames()
  await enter()
})

onBeforeUnmount(() => {
  window.removeEventListener('beforeunload', warn)
  window.removeEventListener('message', fromPlayer)
  clearInterval(poll)
  clearPicture()
  if (sheet.value) URL.revokeObjectURL(sheet.value.url)
})

watch(() => props.game, () => {
  closePlay()
  enter()
})
onBeforeRouteUpdate(mayLeave)
onBeforeRouteLeave(mayLeave)
</script>

<template>
  <main v-if="!game" class="mx-auto max-w-5xl space-y-6 p-6">
    <div class="flex flex-wrap items-center gap-3">
      <h1 class="text-2xl font-bold">{{ $t('make.games') }}</h1>
      <a :href="USAGI_DOCS" target="_blank" rel="noopener noreferrer" class="inline-flex items-center gap-1.5 text-sm text-muted-foreground hover:text-foreground">
        <BookOpen class="h-4 w-4" />{{ $t('make.docs') }}
      </a>
      <button type="button" class="inline-flex cursor-pointer items-center gap-1.5 text-sm text-muted-foreground hover:text-foreground" @click="guide = true"><CircleHelp class="h-4 w-4" />{{ $t('make.guideButton') }}</button>
      <MakeGuide v-if="guide" @close="guide = false" />
      <div class="ml-auto flex flex-wrap items-center gap-2">
        <template v-if="STANDALONE">
          <Button variant="outline" :disabled="busy" :title="$t('make.importHint')" @click="importer?.click()"><Upload class="h-4 w-4" />{{ $t('make.import') }}</Button>
          <Button v-if="games.length" variant="outline" :disabled="busy" :title="$t('make.backupHint')" @click="backUp"><Download class="h-4 w-4" />{{ $t('make.backup') }}</Button>
          <input ref="importer" type="file" accept=".zip,application/zip" class="hidden" @change="importZip(($event.target as HTMLInputElement).files)" />
        </template>
        <Button @click="naming = ''"><Plus class="h-4 w-4" />{{ $t('make.newGame') }}</Button>
      </div>
    </div>
    <p v-if="STANDALONE" class="rounded-lg border border-border bg-card px-4 py-3 text-sm text-muted-foreground">{{ $t('make.keptHere') }}</p>
    <p v-if="!games.length" class="text-muted-foreground">{{ $t('make.noGames') }}</p>
    <ul class="grid grid-cols-1 gap-3 sm:grid-cols-2 lg:grid-cols-3">
      <li v-for="name in games" :key="name" class="group relative">
        <RouterLink
          :to="{ name: 'make', params: { game: name } }"
          class="flex items-center gap-3 rounded-xl border border-border bg-card px-4 py-4 pr-12 font-medium transition-colors hover:border-muted-foreground/40"
        >
          <Save class="h-5 w-5 shrink-0 text-muted-foreground" />
          <span class="min-w-0 truncate">{{ name }}</span>
          <span v-if="status.running === name" class="h-2 w-2 shrink-0 rounded-full bg-emerald-400" :title="$t('make.running')" />
        </RouterLink>
        <button
          type="button"
          class="absolute right-2 top-1/2 -translate-y-1/2 p-2 text-muted-foreground opacity-0 group-hover:opacity-100 focus-visible:opacity-100 hover:text-destructive cursor-pointer"
          :aria-label="$t('make.deleteGame', { name })"
          @click="removeGame(name)"
        >
          <Trash2 class="h-4 w-4" />
        </button>
      </li>
    </ul>

    <Modal v-if="naming !== null" :title="$t('make.newGameTitle')" @close="naming = null">
      <form class="space-y-2" @submit.prevent="create">
        <Input v-model="naming" :placeholder="$t('make.newGameHint')" autofocus />
        <p v-if="naming && problem" class="text-sm text-destructive">{{ $t(`make.name.${problem}`) }}</p>
      </form>
      <template #footer>
        <Button variant="ghost" @click="naming = null">{{ $t('common.cancel') }}</Button>
        <Button :disabled="busy || problem !== null" @click="create">{{ $t('make.create') }}</Button>
      </template>
    </Modal>
  </main>

  <main v-else class="grid grid-cols-1 md:grid-cols-[260px_minmax(0,1fr)] " :class="STANDALONE ? 'md:h-screen' : 'md:h-[calc(100vh-61px)]'">
    <aside
      class="flex flex-col gap-3 border-b md:border-b-0 md:border-r border-border p-3 md:min-h-0"
      :class="dragOver ? 'outline-2 outline-dashed outline-primary -outline-offset-4' : ''"
      @dragover.prevent="dragOver = true"
      @dragleave="dragOver = false"
      @drop.prevent="dropOnSide"
    >
      <div class="flex items-center gap-1">
        <RouterLink
          :to="{ name: 'make' }"
          class="grid h-9 w-9 shrink-0 place-items-center rounded-lg text-muted-foreground hover:bg-muted hover:text-foreground"
          :aria-label="$t('make.allGames')"
          :title="$t('make.allGames')"
        ><ArrowLeft class="h-4 w-4" /></RouterLink>
        <Dropdown v-if="gameItems.length" :items="gameItems" menu align="left" size="sm" class="min-w-0 flex-1 [&>button]:w-full [&>button]:justify-between [&>button]:text-sm">
          <span class="min-w-0 truncate font-semibold">{{ game }}</span>
          <ChevronDown class="h-4 w-4 shrink-0" />
        </Dropdown>
        <span v-else class="min-w-0 flex-1 truncate px-2 text-sm font-semibold">{{ game }}</span>
        <DiskColour v-if="!STANDALONE && colourable(game)" :colour="diskChosen ?? autoColour(game)" :chosen="diskChosen !== null" :busy="busy" @choose="chooseDisk" />
      </div>

      <FileTree
        class="min-h-0 flex-1 overflow-y-auto"
        :parts="parts"
        :open="open"
        :closed="closed"
        @pick="pick"
        @toggle="toggleFolder"
        @add="(part, x, y) => { menu = { items: addItems(part, sectionHome(part)), x, y } }"
        @menu="openMenu"
        @move="moveInto"
        @drop="dropOn"
      />
      <ContextMenu v-if="menu" :items="menu.items" :x="menu.x" :y="menu.y" @close="menu = null" />
      <input ref="picker" type="file" multiple class="hidden" @change="add(($event.target as HTMLInputElement).files, picking.into, picking.merge)" />
    </aside>

    <section class="flex min-h-[70vh] min-w-0 md:min-h-0 flex-col">
      <div class="flex flex-wrap items-center gap-3 border-b border-border px-4 py-2.5">
        <h1 class="min-w-0 truncate text-lg font-bold">
          {{ game }}<span v-if="open" class="font-normal text-muted-foreground"> / {{ open.join('/') }}</span>
        </h1>
        <span v-if="dirty" class="text-sm text-muted-foreground">{{ $t('make.saving') }}</span>
        <span v-else-if="status.starting" class="text-sm text-muted-foreground">{{ $t('make.starting') }}</span>
        <span v-else-if="live" class="text-sm text-emerald-400">{{ $t('make.running') }}</span>
        <span v-else-if="status.error" class="text-sm text-destructive">{{ status.error }}</span>
        <div class="ml-auto flex items-center gap-2">
          <a
            :href="USAGI_DOCS"
            target="_blank"
            rel="noopener noreferrer"
            :title="$t('make.docsHint')"
            class="mr-1 inline-flex items-center gap-1.5 text-sm text-muted-foreground hover:text-foreground"
          ><BookOpen class="h-4 w-4" />{{ $t('make.docs') }}</a>
          <button type="button" class="mr-1 inline-flex cursor-pointer items-center gap-1.5 text-sm text-muted-foreground hover:text-foreground" @click="guide = true"><CircleHelp class="h-4 w-4" />{{ $t('make.guideButton') }}</button>
          <MakeGuide v-if="guide" @close="guide = false" />
          <template v-if="openKind === 'code'">
            <Button variant="outline" class="!px-2.5" :title="$t('make.undo')" :aria-label="$t('make.undo')" @click="editor?.undo()"><Undo2 class="h-4 w-4" /></Button>
            <Button variant="outline" class="!px-2.5" :title="$t('make.redo')" :aria-label="$t('make.redo')" @click="editor?.redo()"><Redo2 class="h-4 w-4" /></Button>
          </template>
          <Button v-if="live" variant="outline" :disabled="busy" @click="stop"><Square class="h-4 w-4" />{{ $t('make.stop') }}</Button>
          <Dropdown v-if="STANDALONE" :items="exportItems" menu align="right">
            <Download class="h-4 w-4" />{{ $t('make.export.button') }}<ChevronDown class="h-4 w-4" />
          </Dropdown>
          <Button v-if="canPlayHere && !STANDALONE" variant="outline" :disabled="busy" :title="$t('make.runHint')" @click="run"><Play class="h-4 w-4" />{{ $t('make.runOnHandheld') }}</Button>
          <Button v-if="canPlayHere" :disabled="busy" :title="$t('make.playHereHint')" @click="playHere"><MonitorPlay class="h-4 w-4" />{{ $t('make.playHere') }}</Button>
          <Button v-else-if="!STANDALONE" :disabled="busy" :title="$t('make.runHint')" @click="run"><Play class="h-4 w-4" />{{ $t('make.run') }}</Button>
        </div>
      </div>
      <div class="flex min-h-0 flex-1 flex-col lg:flex-row">
        <div class="flex min-h-0 min-w-0 flex-1 flex-col">
        <CodeEditor v-if="openKind === 'code'" ref="editor" v-model="text" :file="`${game}/${open!.join('/')}`" :key="leaf(open!).split('.').pop()" :plain="!leaf(open!).endsWith('.lua')" :json="leaf(open!).endsWith('.json')" :assets="assets" :run-error="runError" class="flex-1" @jump="jump" @save="save" @run="canPlayHere ? playHere() : STANDALONE || run()" />
        <div v-else-if="openKind === 'picture'" class="flex-1 overflow-auto p-6 space-y-4">
          <template v-if="same(open, [SPRITES])">
            <template v-if="drawing">
              <SpriteEditor ref="assetEditor" :key="JSON.stringify(drawing.region)" :pixels="drawing.pixels" :busy="busy" @save="autosaveDrawing" @done="doneDrawing" />
            </template>
            <template v-else>
              <div class="flex flex-wrap items-center gap-2">
                <Button size="sm" :disabled="busy" @click="draw"><Pencil class="h-4 w-4" />{{ sprite ? $t('make.drawSprite') : $t('make.drawNew') }}</Button>
                <Button size="sm" variant="outline" :disabled="busy" :title="$t('make.addSpriteHint')" @click="choose('.png')"><ImagePlus class="h-4 w-4" />{{ $t('make.addSprite') }}</Button>
                <Button size="sm" variant="outline" :disabled="busy" @click="chooseSheet"><Upload class="h-3.5 w-3.5" />{{ $t('make.replaceSheet') }}</Button>
                <Button v-if="sprite" size="sm" variant="outline" :class="copying ? '!border-primary !bg-border' : ''" :aria-pressed="!!copying" :disabled="busy" @click="copying = copying ? null : sprite"><Copy class="h-3.5 w-3.5" />{{ $t('make.copySprite') }}</Button>
                <Button v-if="sprite" size="sm" variant="outline" :disabled="busy" @click="clearSprite"><Eraser class="h-3.5 w-3.5" />{{ $t('make.clearSprite') }}</Button>
              </div>
              <p v-if="copying" class="text-sm text-primary">{{ $t('make.copyWhere') }}</p>
              <SpriteSheet :selected="sprite" :src="picture" @update:selected="pickSprite" @cols="cols = $event" />
              <AssetUse v-if="sprite" :sprite="{ region: sprite, cols, sheet: picture }" />
              <p class="text-sm text-muted-foreground">{{ $t('make.drawHint') }} {{ $t('make.spritesNote') }}</p>
              <p class="text-sm text-muted-foreground">{{ $t('make.addSpriteHint') }}</p>
            </template>
          </template>
          <img v-else-if="picture" :src="picture" alt="" class="max-w-full border border-border bg-surface-sunken" style="image-rendering: pixelated; min-width: 448px" />
        </div>
        <div v-else-if="arranging" class="flex-1 space-y-6 overflow-auto p-6">
          <MusicEditor
            :key="`${arranging.name ?? 'new'}:${editorRound}`"
            :song="arranging.song"
            :name="arranging.name"
            :sounds="arranging.sounds"
            :taken="musicNames"
            :busy="busy"
            :volume="hearing.volume"
            :rate="hearing.pitch"
            ref="assetEditor"
            @save="keepMusic"
            @autosave="autosaveMusic"
            @open="name => pick([SOUNDS, `${name}.wav`])"
            @cancel="arranging = null"
          />
          <AssetUse v-if="arranging.name !== null" :key="arranging.name" :music="arranging.name" @hear="hearing = $event" />
        </div>
        <div v-else-if="composing" class="flex-1 space-y-6 overflow-auto p-6">
          <SfxEditor
            :key="`${composing.name ?? 'new'}:${editorRound}`"
            :pattern="composing.pattern"
            :name="composing.name"
            :taken="soundNames"
            :suggest="composing.suggest"
            :busy="busy"
            :volume="hearing.volume"
            :rate="hearing.pitch"
            ref="assetEditor"
            @save="keepSound"
            @autosave="autosaveSound"
            @cancel="composing = null"
          />
          <AssetUse v-if="composing.name !== null" :key="composing.name" :sound="composing.name" @hear="hearing = $event" />
        </div>
        <div v-else-if="openKind === 'sound'" class="flex-1 space-y-4 p-6">
          <WavPlayer v-if="audio" :src="audio" :volume="hearing.volume" :rate="hearing.pitch" />
          <AssetUse
            :key="open!.join('/')"
            :sound="open![0] === MUSIC ? undefined : stem(leaf(open!))"
            :music="open![0] === MUSIC ? stem(leaf(open!)) : undefined"
            @hear="hearing = $event"
          />
          <p class="text-sm text-muted-foreground">{{ $t('make.notMadeHere') }}</p>
        </div>
        <div v-else class="flex-1 space-y-2 p-6 text-sm text-muted-foreground">
          <template v-if="open">
            <p>{{ $t('make.cantOpen') }}</p>
            <p v-if="open[0] === DATA">{{ $t('make.dataNote', { path: open.slice(1).join('/') }) }}</p>
          </template>
        </div>
        </div>
        <aside v-if="playRound" class="flex min-h-0 shrink-0 flex-col gap-2 border-t lg:border-t-0 lg:border-l border-border p-3 lg:w-[420px] xl:w-[504px]">
          <iframe
            ref="playFrame"
            :key="playRound"
            :src="PLAYER"
            title="Usagi"
            class="aspect-[3/2] w-full rounded-md border border-border bg-black"
          />
          <div class="flex items-center gap-2">
            <p class="flex-1 text-xs text-muted-foreground">{{ $t('make.playKeys') }}</p>
            <Button size="sm" variant="outline" :title="held ? $t('make.resumeHint') : $t('make.pauseHint')" :aria-label="held ? $t('make.resume') : $t('make.pause')" @click="hold(!held)"><component :is="held ? Play : Pause" class="h-3.5 w-3.5" /></Button>
            <Button size="sm" variant="outline" :title="$t('make.stepHint')" :aria-label="$t('make.step')" @click="hold(true, true)"><StepForward class="h-3.5 w-3.5" /></Button>
            <Button size="sm" variant="outline" :disabled="busy" @click="playHere"><RotateCcw class="h-3.5 w-3.5" />{{ $t('make.restart') }}</Button>
            <Button size="sm" variant="ghost" @click="closePlay"><X class="h-3.5 w-3.5" />{{ $t('make.closePlay') }}</Button>
          </div>
          <div v-if="playButtons.length" class="flex flex-wrap gap-1.5" role="group" :aria-label="$t('make.gameButtons')">
            <Button v-for="label in playButtons" :key="label" size="sm" variant="outline" :title="$t('make.gameButtonHint')" @click="pressButton(label)">{{ label }}</Button>
          </div>
          <div class="flex min-h-48 flex-1 flex-col rounded-md border border-border">
            <div class="flex items-center border-b border-border text-xs" role="tablist">
              <button
                v-for="tab in (['state', 'console'] as const)"
                :key="tab"
                type="button"
                role="tab"
                :aria-selected="playTab === tab"
                class="-mb-px border-b-2 px-3 py-1.5 font-medium cursor-pointer"
                :class="playTab === tab ? 'border-primary text-foreground' : 'border-transparent text-muted-foreground hover:text-foreground'"
                @click="playTab = tab"
              >
                {{ tab === 'state' ? 'State' : $t('make.console') }}
                <span v-if="tab === 'console' && unseenErrors && playTab !== 'console'" class="ml-1 inline-block h-1.5 w-1.5 rounded-full bg-red-400 align-middle" />
              </button>
              <span class="flex-1" />
              <button v-if="playTab === 'console' && playLog.length" type="button" class="px-2 text-muted-foreground cursor-pointer hover:text-foreground" @click="clearLog">{{ $t('make.consoleClear') }}</button>
            </div>
            <div v-if="playTab === 'state'" class="flex flex-wrap items-center gap-1.5 border-b border-border px-2 py-1.5 text-xs">
              <Button size="sm" variant="outline" :title="$t('make.saveStateHint')" @click="takeSaveState"><Camera class="h-3.5 w-3.5" />{{ $t('make.saveState') }}</Button>
              <span v-for="s in saveStates" :key="s.id" class="flex items-center rounded-md border border-border">
                <button type="button" class="px-2 py-1 cursor-pointer hover:bg-border" :title="$t('make.saveStateBack', { name: s.name })" :aria-label="$t('make.saveStateBack', { name: s.name })" @click="restoreSaveState(s)">{{ s.name }}</button>
                <button type="button" class="border-l border-border px-1 py-1 text-muted-foreground cursor-pointer hover:text-foreground" :aria-label="$t('make.saveStateDrop', { name: s.name })" @click="dropSaveState(s)"><X class="h-3 w-3" /></button>
              </span>
            </div>
            <div v-if="playTab === 'state'" class="max-h-[45vh] min-h-0 overflow-auto px-1 py-1.5 font-mono text-xs leading-5 lg:max-h-none lg:flex-1">
              <form v-if="keeping" class="mb-1.5 space-y-1.5 border-b border-border px-2 pb-2 font-sans" @submit.prevent="keepState">
                <p class="text-muted-foreground">{{ $t('make.stateSaveAs', { name: keeping.path.length ? keeping.path.join('.') : 'State' }) }}</p>
                <div class="flex items-center gap-1.5">
                  <span class="text-muted-foreground">data/</span>
                  <Input v-model="keeping.name" autofocus class="h-7 flex-1 text-xs" @keydown.esc="keeping = null" />
                  <Button size="sm" type="submit" :disabled="keepProblem || busy">{{ keepReplaces ? $t('make.stateReplace') : $t('make.stateKeep') }}</Button>
                  <Button size="sm" type="button" variant="ghost" @click="keeping = null">{{ $t('common.cancel') }}</Button>
                </div>
              </form>
              <p v-if="playState === undefined || playState === null" class="px-2 font-sans text-muted-foreground">{{ $t('make.noState') }}</p>
              <StateTree v-else :value="playState" />
            </div>
            <div v-if="playTab === 'console'" ref="logBox" class="max-h-[45vh] min-h-0 overflow-auto px-2 py-1.5 font-mono text-xs leading-5 lg:max-h-none lg:flex-1">
              <p v-if="!playLog.length" class="font-sans text-muted-foreground">{{ $t('make.consoleEmpty') }}</p>
              <div v-for="line in playLog" :key="line.id" class="flex gap-2 whitespace-pre-wrap break-words" :class="line.kind === 'error' ? 'text-red-400' : line.kind === 'engine' ? 'text-muted-foreground' : 'text-foreground'">
                <span v-if="line.parts" class="flex min-w-0 flex-1 flex-wrap items-start gap-x-2">
                  <template v-for="(part, i) in line.parts" :key="i">
                    <StateTree v-if="isTable(part)" class="min-w-40 flex-1 whitespace-normal" name="table" :value="part" fixed shut />
                    <span v-else>{{ said(part) }}</span>
                  </template>
                </span>
                <button v-else-if="line.at" type="button" class="min-w-0 flex-1 text-left underline decoration-dotted underline-offset-2 cursor-pointer hover:decoration-solid" :title="$t('make.goToLine', { file: line.at.file, line: line.at.line })" @click="goToLine(line.at)">{{ line.text }}</button>
                <span v-else class="min-w-0 flex-1">{{ line.text }}</span>
                <span v-if="line.times > 1" class="shrink-0 rounded-full bg-border px-1.5 text-[10px] text-muted-foreground">{{ line.times }}</span>
              </div>
            </div>
            <form v-if="playTab === 'console'" class="flex items-center gap-1.5 border-t border-border px-2 py-1 font-mono text-xs" @submit.prevent="runTyped">
              <span class="text-muted-foreground">&gt;</span>
              <input
                v-model="typing"
                class="min-w-0 flex-1 bg-transparent py-1 text-foreground outline-none placeholder:text-muted-foreground"
                :placeholder="$t('make.promptHint')"
                :aria-label="$t('make.promptHint')"
                autocomplete="off"
                spellcheck="false"
                @keydown.up.prevent="recall(-1)"
                @keydown.down.prevent="recall(1)"
              />
            </form>
          </div>
        </aside>
      </div>
    </section>
    <Modal v-if="asking" :title="$t(`make.ask.${asking.kind}`)" @close="asking = null">
      <form class="space-y-2" @submit.prevent="createAsked">
        <Input v-model="asking.name" :placeholder="$t(`make.ask.${asking.kind}Hint`)" autofocus />
        <p class="text-sm text-muted-foreground">{{ $t('make.ask.where', { path: [...asking.home, askName || '…'].join('/') }) }}</p>
        <p v-if="asking.kind === 'json'" class="text-sm text-muted-foreground">{{ $t('make.ask.jsonNote') }}</p>
        <p v-if="asking.name && askProblem" class="text-sm text-destructive">{{ $t(`make.fileName.${askProblem}`) }}</p>
      </form>
      <template #footer>
        <Button variant="ghost" @click="asking = null">{{ $t('common.cancel') }}</Button>
        <Button :disabled="busy || askProblem !== null" @click="createAsked">{{ $t('make.create') }}</Button>
      </template>
    </Modal>

    <Modal v-if="renaming" :title="$t('make.renameTitle', { name: leaf(renaming.path) })" @close="renaming = null">
      <form class="space-y-2" @submit.prevent="rename">
        <Input v-model="renaming.name" autofocus @focus="($event.target as HTMLInputElement).select()" />
        <p v-if="renaming.name && renameProblem" class="text-sm text-destructive">{{ $t(`make.fileName.${renameProblem}`) }}</p>
      </form>
      <template #footer>
        <Button variant="ghost" @click="renaming = null">{{ $t('common.cancel') }}</Button>
        <Button :disabled="busy || renameProblem !== null || renaming.name === leaf(renaming.path)" @click="rename">{{ $t('make.rename') }}</Button>
      </template>
    </Modal>

    <Modal v-if="moving" :title="$t('make.moveTitle', { name: leaf(moving.path) })" @close="moving = null">
      <p v-if="!moveChoices.length" class="text-sm text-muted-foreground">{{ $t('make.nowhereToMove') }}</p>
      <ul v-else class="max-h-72 space-y-px overflow-y-auto" role="radiogroup">
        <li v-for="to in moveChoices" :key="to">
          <label
            class="flex items-center gap-2 rounded-md px-3 py-2 text-sm cursor-pointer"
            :class="moving.to === to ? 'bg-border text-foreground' : 'text-muted-foreground hover:text-foreground'"
          >
            <input v-model="moving.to" type="radio" :value="to" class="accent-white" />
            <span class="truncate">{{ to === sectionHome(movingPart).join('/') ? $t(`make.part.${movingPart}.name`) : to }}</span>
          </label>
        </li>
      </ul>
      <template #footer>
        <Button variant="ghost" @click="moving = null">{{ $t('common.cancel') }}</Button>
        <Button :disabled="busy || !moveChoices.includes(moving.to)" @click="move">{{ $t('make.moveHere') }}</Button>
      </template>
    </Modal>
  </main>
</template>
