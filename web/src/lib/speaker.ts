/**
 * Plays a WAV made in the page. It goes through an ordinary audio element, the same way the
 * sound player does, so anywhere a sound file can be heard, a sound being drawn can be too.
 */
/** About how long a looping sound is made, so the join an audio element leaves when it loops is rarely reached. */
const LOOP_SECONDS = 600

/**
 * A WAV made here, played end to end many times over, and how long one time through lasts.
 * An audio element leaves a short silence each time it loops; a file that already repeats has none.
 */
function repeated(wav: Uint8Array): { wav: Uint8Array; period: number } {
  const view = new DataView(wav.buffer, wav.byteOffset, wav.byteLength)
  const rate = view.getUint32(24, true)
  const bytes = view.getUint32(40, true)
  const period = bytes / 2 / rate
  if (!bytes || !rate) return { wav, period: 0 }
  const times = Math.max(1, Math.ceil(LOOP_SECONDS / period))
  const out = new Uint8Array(44 + bytes * times)
  out.set(wav.subarray(0, 44))
  const head = new DataView(out.buffer)
  head.setUint32(4, out.length - 8, true)
  head.setUint32(40, bytes * times, true)
  const data = wav.subarray(44, 44 + bytes)
  for (let i = 0; i < times; i++) out.set(data, 44 + bytes * i)
  return { wav: out, period }
}

export function speaker(onStop: () => void) {
  const el = new Audio()
  let url: string | null = null
  /** How long one time through a looping sound lasts; 0 when it is not looping. */
  let period = 0
  el.addEventListener('ended', onStop)

  function stop() {
    el.pause()
    if (url) URL.revokeObjectURL(url)
    url = null
  }

  /**
   * `volume` is 0 to 1; `rate` is the speed, which moves the pitch with it as the engine's does;
   * `from` is how many seconds into the sound to start.
   */
  function play(wav: Uint8Array, loop = false, volume = 1, rate = 1, from = 0) {
    stop()
    period = 0
    if (loop) ({ wav, period } = repeated(wav))
    url = URL.createObjectURL(new Blob([wav as BlobPart], { type: 'audio/wav' }))
    el.src = url
    el.loop = loop
    el.volume = Math.max(0, Math.min(1, volume))
    el.preservesPitch = false
    el.playbackRate = rate
    if (from > 0) el.currentTime = from
    el.play().catch(onStop)
  }

  /** How many seconds into the sound it is now. */
  function time() {
    return period ? el.currentTime % period : el.currentTime
  }

  return { play, stop, time }
}
