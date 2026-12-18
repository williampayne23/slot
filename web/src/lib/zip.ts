/**
 * Zip archives, written and read in the browser: enough of the format for a game's folder and
 * the builds made from it. Files are deflated where the browser can do it and stored as they
 * are where it cannot.
 */
export interface ZipEntry {
  /** The path inside the archive, with forward slashes. */
  path: string
  bytes: Uint8Array
  /** Whether it is a program, which a zip records so that it can still be run once unpacked. */
  runs?: boolean
}

const TABLE = (() => {
  const table = new Uint32Array(256)
  for (let n = 0; n < 256; n++) {
    let c = n
    for (let k = 0; k < 8; k++) c = c & 1 ? 0xedb88320 ^ (c >>> 1) : c >>> 1
    table[n] = c >>> 0
  }
  return table
})()

export function crc32(bytes: Uint8Array): number {
  let c = 0xffffffff
  for (let i = 0; i < bytes.length; i++) c = TABLE[(c ^ bytes[i]!) & 0xff]! ^ (c >>> 8)
  return (c ^ 0xffffffff) >>> 0
}

async function through(bytes: Uint8Array, stream: { readable: ReadableStream<Uint8Array>; writable: WritableStream<BufferSource> }): Promise<Uint8Array> {
  const writer = stream.writable.getWriter()
  // Not awaited: the write only finishes as the other end is read.
  void writer.write(bytes as BufferSource).then(() => writer.close()).catch(() => {})
  return new Uint8Array(await new Response(stream.readable).arrayBuffer())
}

const DEFLATE = 8
const STORED = 0

async function squeezed(bytes: Uint8Array): Promise<{ method: number; data: Uint8Array }> {
  if (typeof CompressionStream === 'undefined' || !bytes.length) return { method: STORED, data: bytes }
  const data = await through(bytes, new CompressionStream('deflate-raw') as never)
  return data.length < bytes.length ? { method: DEFLATE, data } : { method: STORED, data: bytes }
}

/** A date and time the way a zip keeps them. */
function stamp(when: Date): { time: number; date: number } {
  return {
    time: (when.getHours() << 11) | (when.getMinutes() << 5) | (when.getSeconds() >> 1),
    date: ((Math.max(when.getFullYear(), 1980) - 1980) << 9) | ((when.getMonth() + 1) << 5) | when.getDate(),
  }
}

// Made on Unix, so that the mode in the high half of the outside attributes is believed.
const MADE_BY = (3 << 8) | 20
const UTF8 = 1 << 11

export async function zip(entries: ZipEntry[], when = new Date()): Promise<Uint8Array> {
  const encoder = new TextEncoder()
  const { time, date } = stamp(when)
  const parts: Uint8Array[] = []
  const directory: Uint8Array[] = []
  let at = 0
  for (const entry of entries) {
    const name = encoder.encode(entry.path)
    const { method, data } = await squeezed(entry.bytes)
    const crc = crc32(entry.bytes)

    const local = new Uint8Array(30 + name.length)
    const l = new DataView(local.buffer)
    l.setUint32(0, 0x04034b50, true)
    l.setUint16(4, 20, true)
    l.setUint16(6, UTF8, true)
    l.setUint16(8, method, true)
    l.setUint16(10, time, true)
    l.setUint16(12, date, true)
    l.setUint32(14, crc, true)
    l.setUint32(18, data.length, true)
    l.setUint32(22, entry.bytes.length, true)
    l.setUint16(26, name.length, true)
    local.set(name, 30)

    const central = new Uint8Array(46 + name.length)
    const c = new DataView(central.buffer)
    c.setUint32(0, 0x02014b50, true)
    c.setUint16(4, MADE_BY, true)
    c.setUint16(6, 20, true)
    c.setUint16(8, UTF8, true)
    c.setUint16(10, method, true)
    c.setUint16(12, time, true)
    c.setUint16(14, date, true)
    c.setUint32(16, crc, true)
    c.setUint32(20, data.length, true)
    c.setUint32(24, entry.bytes.length, true)
    c.setUint16(28, name.length, true)
    c.setUint32(38, ((0o100000 | (entry.runs ? 0o755 : 0o644)) << 16) >>> 0, true)
    c.setUint32(42, at, true)
    central.set(name, 46)

    parts.push(local, data)
    directory.push(central)
    at += local.length + data.length
  }
  const size = directory.reduce((n, d) => n + d.length, 0)
  const end = new Uint8Array(22)
  const e = new DataView(end.buffer)
  e.setUint32(0, 0x06054b50, true)
  e.setUint16(8, entries.length, true)
  e.setUint16(10, entries.length, true)
  e.setUint32(12, size, true)
  e.setUint32(16, at, true)

  const out = new Uint8Array(at + size + end.length)
  let to = 0
  for (const part of [...parts, ...directory, end]) {
    out.set(part, to)
    to += part.length
  }
  return out
}

/** The files in a zip. Folders, which hold nothing themselves, are left out. */
export async function unzip(bytes: Uint8Array): Promise<ZipEntry[]> {
  const view = new DataView(bytes.buffer, bytes.byteOffset, bytes.byteLength)
  let end = bytes.length - 22
  while (end >= 0 && view.getUint32(end, true) !== 0x06054b50) end--
  if (end < 0) throw new Error('not a zip file')
  const count = view.getUint16(end + 10, true)
  let at = view.getUint32(end + 16, true)
  const decoder = new TextDecoder()
  const found: ZipEntry[] = []
  for (let i = 0; i < count; i++) {
    if (view.getUint32(at, true) !== 0x02014b50) throw new Error('damaged zip file')
    const method = view.getUint16(at + 10, true)
    const packed = view.getUint32(at + 20, true)
    const nameLength = view.getUint16(at + 28, true)
    const skip = view.getUint16(at + 30, true) + view.getUint16(at + 32, true)
    const mode = view.getUint32(at + 38, true) >>> 16
    const local = view.getUint32(at + 42, true)
    const path = decoder.decode(bytes.subarray(at + 46, at + 46 + nameLength))
    at += 46 + nameLength + skip
    if (path.endsWith('/')) continue
    const start = local + 30 + view.getUint16(local + 26, true) + view.getUint16(local + 28, true)
    const data = bytes.subarray(start, start + packed)
    if (method !== STORED && method !== DEFLATE) throw new Error(`${path} is packed in a way this cannot read`)
    const whole = method === STORED ? data.slice() : await through(data, new DecompressionStream('deflate-raw') as never)
    found.push({ path, bytes: whole, runs: (mode & 0o111) !== 0 })
  }
  return found
}
