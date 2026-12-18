/**
 * The files of the build that stands alone, kept in the browser where the handheld's build keeps
 * them on its card. It answers the same questions the handheld's file API does, so the editor
 * does not know the difference.
 *
 * A file is kept under its path, such as `Games/USAGI/Pong/main.lua`. A folder is kept as an
 * empty entry under its path with a slash on the end, so an empty folder still exists.
 */
import type { FileEntry } from './client'

/** Where the bytes are kept. The browser's is IndexedDB; the tests use a Map. */
export interface Store {
  keys(): Promise<string[]>
  get(key: string): Promise<Uint8Array | undefined>
  set(key: string, bytes: Uint8Array): Promise<void>
  delete(keys: string[]): Promise<void>
}

export function memoryStore(): Store {
  const kept = new Map<string, Uint8Array>()
  return {
    keys: async () => [...kept.keys()],
    get: async key => kept.get(key),
    set: async (key, bytes) => void kept.set(key, bytes),
    delete: async keys => keys.forEach(k => kept.delete(k)),
  }
}

const DB = 'usagi-maker'
const TABLE = 'files'

function browserStore(): Store {
  let opened: Promise<IDBDatabase> | null = null
  const db = () => opened ??= new Promise<IDBDatabase>((resolve, reject) => {
    const req = indexedDB.open(DB, 1)
    req.onupgradeneeded = () => req.result.createObjectStore(TABLE)
    req.onsuccess = () => resolve(req.result)
    req.onerror = () => reject(req.error ?? new Error('storage'))
  })
  const run = async <T>(mode: IDBTransactionMode, job: (table: IDBObjectStore) => IDBRequest<T> | void) => {
    const tx = (await db()).transaction(TABLE, mode)
    return new Promise<T>((resolve, reject) => {
      const req = job(tx.objectStore(TABLE))
      tx.oncomplete = () => resolve((req ? req.result : undefined) as T)
      tx.onerror = tx.onabort = () => reject(tx.error ?? new Error('storage'))
    })
  }
  return {
    keys: async () => (await run<IDBValidKey[]>('readonly', t => t.getAllKeys())).map(String),
    get: key => run<Uint8Array | undefined>('readonly', t => t.get(key)),
    set: (key, bytes) => run<void>('readwrite', t => void t.put(bytes, key)),
    delete: keys => run<void>('readwrite', t => keys.forEach(k => t.delete(k))),
  }
}

const NONE = new Uint8Array()

/** The path a list of folder names makes. The handheld's card is the only place there is, so its name is dropped. */
export function keyOf(segments: (string | undefined)[]): string {
  const parts = segments.filter((s): s is string => !!s).flatMap(s => s.split('/')).filter(Boolean)
  return (parts[0] === 'card' ? parts.slice(1) : parts).join('/')
}

export class Files {
  private store: Store

  constructor(store: Store) {
    this.store = store
  }

  private async under(folder: string): Promise<string[]> {
    const start = folder ? `${folder}/` : ''
    return (await this.store.keys()).filter(k => k.startsWith(start) && k !== start)
  }

  private async isFolder(path: string): Promise<boolean> {
    return (await this.store.keys()).some(k => k.startsWith(`${path}/`))
  }

  /** What is directly inside a folder: folders first, each group by name. */
  async list(path: string): Promise<FileEntry[]> {
    const inside = await this.under(path)
    if (!inside.length && path && !(await this.isFolder(path))) throw new Error('listFiles 404')
    const start = path ? path.length + 1 : 0
    const found = new Map<string, FileEntry>()
    for (const key of inside) {
      const rest = key.slice(start)
      const cut = rest.indexOf('/')
      if (cut >= 0) found.set(rest.slice(0, cut), { name: rest.slice(0, cut), type: 'dir', size: 0 })
      else found.set(rest, { name: rest, type: 'file', size: (await this.store.get(key))?.length ?? 0 })
    }
    const order = (a: FileEntry, b: FileEntry) => a.type === b.type ? a.name.localeCompare(b.name) : a.type === 'dir' ? -1 : 1
    return [...found.values()].sort(order)
  }

  async makeFolder(path: string): Promise<void> {
    if (path) await this.store.set(`${path}/`, NONE)
  }

  async read(path: string): Promise<Uint8Array> {
    const bytes = await this.store.get(path)
    if (!bytes || !path || path.endsWith('/')) throw new Error('readBytes 404')
    return bytes
  }

  async has(path: string): Promise<boolean> {
    return (await this.store.get(path)) !== undefined || this.isFolder(path)
  }

  async write(path: string, bytes: Uint8Array): Promise<void> {
    if (await this.isFolder(path)) throw new Error('a folder has that name')
    await this.store.set(path, bytes)
  }

  /** Removes a file, or a folder and everything in it. */
  async remove(path: string): Promise<void> {
    if (!path) return
    await this.store.delete([path, ...(await this.under(path)), `${path}/`])
    // The folder it was in stays, though it may now be empty.
    const parent = path.slice(0, path.lastIndexOf('/') + 1)
    if (parent) await this.store.set(parent, NONE)
  }

  /** Moves or renames a file or a folder. Nothing is replaced: a taken name is refused. */
  async move(from: string, to: string): Promise<{ ok: boolean; error?: string }> {
    if (from === to) return { ok: true }
    if (!(await this.has(from))) return { ok: false, error: 'not found' }
    if (await this.has(to)) return { ok: false, error: 'something already has that name' }
    if (to.startsWith(`${from}/`)) return { ok: false, error: 'a folder cannot go inside itself' }
    const moved = (await this.store.keys()).filter(k => k === from || k.startsWith(`${from}/`))
    for (const key of moved) {
      await this.store.set(to + key.slice(from.length), (await this.store.get(key)) ?? NONE)
    }
    await this.store.delete(moved)
    // The folder it left stays, though it may now be empty.
    const parent = from.slice(0, from.lastIndexOf('/') + 1)
    if (parent) await this.store.set(parent, NONE)
    return { ok: true }
  }
}

let shared: Files | null = null

/** The files of this browser. */
export function files(): Files {
  return shared ??= new Files(browserStore())
}

/** The picture kinds the editor shows, by ending. */
export function typeOf(name: string): string {
  const ending = name.slice(name.lastIndexOf('.') + 1).toLowerCase()
  return ({ png: 'image/png', jpg: 'image/jpeg', jpeg: 'image/jpeg', gif: 'image/gif', bmp: 'image/bmp', wav: 'audio/wav', ogg: 'audio/ogg', mp3: 'audio/mpeg' } as Record<string, string>)[ending] ?? 'application/octet-stream'
}
