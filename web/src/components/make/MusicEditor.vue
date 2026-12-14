<script setup lang="ts">
import { computed, nextTick, onBeforeUnmount, onMounted, reactive, ref, watch } from 'vue'
import { CHANNELS, channelVolume, noteName, playedSteps, playing, renderSong, rowSeconds, songToWav, stepSeconds, toWav, type Pattern, type Song } from '@/lib/sfx'
import { speaker } from '@/lib/speaker'
import { autosave } from '@/lib/autosave'
import { nameProblem } from '@/lib/make'
import Button from '@/components/ui/Button.vue'
import Input from '@/components/ui/Input.vue'
import { ArrowDown, ArrowUp, Copy, Pencil, Play, Plus, Repeat, Square, Volume2, X } from 'lucide-vue-next'

const props = defineProps<{ song: Song; name: string | null; sounds: Record<string, Pattern>; taken: string[]; busy?: boolean; volume?: number; rate?: number }>()
const emit = defineEmits<{ save: [name: string, song: Song]; autosave: [name: string, song: Song]; cancel: []; open: [sound: string] }>()

/** One row as it is edited: the sound chosen for each channel, and whether it is switched off. */
interface Line { names: (string | null)[]; off: boolean[] }

const lines = reactive<Line[]>(props.song.rows.map((row, r) => ({
  names: [...row],
  off: row.map((_, c) => !!props.song.off?.[r]?.[c]),
})))
/** How loud each channel is through the whole tune, 0 to 100. */
const volumes = reactive(Array.from({ length: CHANNELS }, (_, c) => Math.round(channelVolume(props.song, c) * 100)))
const title = ref(props.name ?? '')
const looping = ref(true)
const changed = ref(props.name === null)
/** The row whose notes are shown underneath, and where Play starts. */
const chosen = ref(0)

/** The rows as a song. `off` is only kept when something is switched off. */
function songOf(from: Line[]): Song {
  const song: Song = { rows: from.map(l => [...l.names]) }
  if (from.some(l => l.off.some(Boolean))) song.off = from.map(l => [...l.off])
  if (volumes.some(v => v !== 100)) song.volumes = volumes.map(v => v / 100)
  return song
}

const song = computed(() => songOf(lines))
const names = computed(() => Object.keys(props.sounds).sort())
const problem = computed(() => (props.name !== null ? null : nameProblem(title.value, props.taken)))
const lengths = computed(() => rowSeconds(song.value, props.sounds))
const empty = computed(() => lengths.value.every(s => s === 0))

/** What is sounding: the whole song, one row on its own, or one sound on its own. */
type Heard = { what: 'song' } | { what: 'row'; row: number } | { what: 'sound'; row: number; channel: number }
const heard = ref<Heard | null>(null)
/** How many seconds into what is sounding we are. */
const now = ref(0)
let frame = 0

const out = speaker(() => { quiet() })

function quiet() {
  heard.value = null
  cancelAnimationFrame(frame)
}

function stop() {
  out.stop()
  quiet()
}

function tick() {
  now.value = out.time()
  frame = requestAnimationFrame(tick)
}

function start(what: Heard, wav: Uint8Array, loop: boolean, from = 0) {
  stop()
  out.play(wav, loop, props.volume ?? 1, props.rate ?? 1, from)
  heard.value = what
  now.value = from
  frame = requestAnimationFrame(tick)
}

/** How many seconds into the song a row starts. */
function startOf(row: number) {
  return lengths.value.slice(0, row).reduce((a, b) => a + b, 0)
}

function playFrom(row: number, at = startOf(row)) {
  if (empty.value) return stop()
  start({ what: 'song' }, songToWav(song.value, props.sounds), looping.value, at)
}

function playRow(row: number) {
  const one = songOf([lines[row]!])
  if (!renderSong(one, props.sounds).length) return stop()
  start({ what: 'row', row }, songToWav(one, props.sounds), false)
}

function playSound(row: number, channel: number) {
  const sound = props.sounds[lines[row]!.names[channel] ?? '']
  if (!sound) return
  chosen.value = row
  start({ what: 'sound', row, channel }, toWav(sound), false)
}

function toggle() {
  if (heard.value) return stop()
  playFrom(chosen.value)
}

/** Where the song is: the row sounding, and how far into that row. */
const place = computed(() => {
  const h = heard.value
  if (!h) return null
  if (h.what !== 'song') return { row: h.row, into: now.value }
  let left = now.value
  for (let r = 0; r < lengths.value.length; r++) {
    if (left < lengths.value[r]! || r === lengths.value.length - 1) return { row: r, into: left }
    left -= lengths.value[r]!
  }
  return null
})

/** The row whose notes are on show: the one sounding while the song plays, the chosen one otherwise. */
const shown = computed(() => Math.min(place.value?.row ?? chosen.value, lines.length - 1))

/** The notes of each channel of the row on show, and which of them is sounding now. */
const columns = computed(() => {
  const r = shown.value
  const line = lines[r]!
  return line.names.map((name, c) => {
    const sound = name ? props.sounds[name] ?? null : null
    const steps = sound ? sound.steps.slice(0, playedSteps(sound)) : []
    const h = heard.value
    const live = !!h && place.value?.row === r && (h.what === 'sound' ? h.channel === c : !!playing(song.value, r, c, props.sounds))
    const at = live && sound && steps.length ? Math.floor(place.value!.into / stepSeconds(sound)) % steps.length : -1
    return { name, sound, steps, at, off: line.off[c]! }
  })
})

// The list of notes follows the note that is sounding.
const tracker = ref<HTMLElement>()
watch(() => columns.value.map(c => c.at).join(), () => {
  nextTick(() => tracker.value?.querySelectorAll('[data-now]').forEach(el => el.scrollIntoView({ block: 'nearest' })))
})

function edited() {
  changed.value = true
  // A change is heard straight away, from where the song had got to.
  if (heard.value?.what === 'song') playFrom(0, Math.min(now.value, Math.max(0, startOf(lines.length) - 0.05)))
  else if (heard.value) stop()
}

function blank(): Line {
  return { names: Array<string | null>(CHANNELS).fill(null), off: Array<boolean>(CHANNELS).fill(false) }
}

function addRow() {
  lines.push(blank())
  chosen.value = lines.length - 1
  edited()
}

function copyRow(at: number) {
  lines.splice(at + 1, 0, { names: [...lines[at]!.names], off: [...lines[at]!.off] })
  chosen.value = at + 1
  edited()
}

function moveRow(at: number, by: number) {
  const to = at + by
  if (to < 0 || to >= lines.length) return
  lines.splice(to, 0, ...lines.splice(at, 1))
  chosen.value = to
  edited()
}

function removeRow(at: number) {
  lines.splice(at, 1)
  chosen.value = Math.min(chosen.value, lines.length - 1)
  edited()
}

function save() {
  emit('save', props.name ?? title.value, songOf(lines))
}

// Music that already has a name saves itself a moment after each change, unless nothing in it plays.
const saving = autosave(() => {
  if (props.name === null || empty.value) return
  emit('autosave', props.name, songOf(lines))
  changed.value = false
})
watch([lines, volumes], () => {
  if (props.name !== null) saving.soon()
}, { deep: true })
defineExpose({ flush: saving.now })

function seconds(s: number) {
  return `${s.toFixed(1)}s`
}

function onKey(e: KeyboardEvent) {
  const el = e.target as HTMLElement
  if (e.code !== 'Space' || ['INPUT', 'SELECT', 'TEXTAREA', 'BUTTON'].includes(el.tagName) || el.isContentEditable) return
  e.preventDefault()
  toggle()
}

onMounted(() => window.addEventListener('keydown', onKey))
onBeforeUnmount(() => {
  window.removeEventListener('keydown', onKey)
  stop()
})

const icon = 'flex h-6 w-6 shrink-0 items-center justify-center rounded text-muted-foreground hover:bg-border hover:text-foreground cursor-pointer disabled:pointer-events-none disabled:opacity-25'
</script>

<template>
  <div class="max-w-4xl space-y-4">
    <p class="text-sm text-muted-foreground">{{ $t('make.musicHint') }}</p>
    <p v-if="!names.length" class="text-sm text-warn">{{ $t('make.musicNoSounds') }}</p>
    <Input v-if="name === null" v-model="title" :placeholder="$t('make.musicName')" class="!w-44" />

    <div class="overflow-hidden rounded-lg border border-border bg-card">
      <table class="w-full border-collapse text-sm">
        <thead>
          <tr class="border-b border-border text-left text-[11px] font-semibold uppercase tracking-wider text-muted-foreground">
            <th class="w-16 px-3 py-2">#</th>
            <th v-for="c in CHANNELS" :key="c" class="px-1.5 py-2">
              <div class="flex items-center gap-2">
                <span class="shrink-0">{{ $t('make.musicChannel', { n: c }) }}</span>
                <input
                  v-model.number="volumes[c - 1]"
                  type="range"
                  min="0"
                  max="100"
                  step="5"
                  class="h-1 min-w-0 flex-1 cursor-pointer accent-primary"
                  :title="$t('make.musicVolume', { n: c, percent: volumes[c - 1] })"
                  :aria-label="$t('make.musicVolume', { n: c, percent: volumes[c - 1] })"
                  @change="edited"
                >
              </div>
            </th>
            <th class="w-14 px-2 py-2 text-right font-mono normal-case tracking-normal">{{ seconds(startOf(lines.length)) }}</th>
            <th class="w-28"></th>
          </tr>
        </thead>
        <tbody>
          <tr
            v-for="(line, r) in lines"
            :key="r"
            class="group border-b border-border/60 last:border-b-0"
            :class="place?.row === r ? 'bg-primary/15' : shown === r ? 'bg-border/50' : ''"
            :aria-current="place?.row === r ? 'true' : undefined"
            :aria-selected="chosen === r"
            @click="chosen = r"
          >
            <td class="px-1.5 py-1">
              <button
                type="button"
                class="flex h-8 w-full items-center gap-1.5 rounded px-1.5 font-mono text-xs cursor-pointer hover:bg-border"
                :class="place?.row === r ? 'text-primary' : chosen === r ? 'text-foreground' : 'text-muted-foreground'"
                :title="$t('make.musicFromHere', { n: r + 1 })"
                :aria-label="$t('make.musicFromHere', { n: r + 1 })"
                @click.stop="chosen = r; playFrom(r)"
              >
                <Volume2 v-if="place?.row === r" class="h-3.5 w-3.5" />
                <Play v-else class="h-3.5 w-3.5 opacity-0 group-hover:opacity-100" :class="chosen === r ? '!opacity-100' : ''" />
                {{ String(r + 1).padStart(2, '0') }}
              </button>
            </td>
            <td v-for="c in CHANNELS" :key="c" class="px-1 py-1">
              <div class="flex items-center gap-1 rounded-md border border-input bg-background pl-1.5 pr-0.5" :class="line.off[c - 1] ? 'opacity-50' : ''">
                <button
                  type="button"
                  class="h-3 w-3 shrink-0 rounded-full border cursor-pointer disabled:cursor-default"
                  :class="line.names[c - 1] && !line.off[c - 1] ? 'border-primary bg-primary' : 'border-muted-foreground'"
                  :disabled="!line.names[c - 1]"
                  role="switch"
                  :aria-checked="!line.off[c - 1]"
                  :title="line.names[c - 1] ? $t(line.off[c - 1] ? 'make.musicOff' : 'make.musicOn', { name: line.names[c - 1] }) : undefined"
                  :aria-label="$t(line.off[c - 1] ? 'make.musicOff' : 'make.musicOn', { name: line.names[c - 1] ?? '' })"
                  @click.stop="line.off[c - 1] = !line.off[c - 1]; edited()"
                />
                <select
                  v-model="line.names[c - 1]"
                  class="h-8 min-w-0 flex-1 bg-transparent text-sm outline-none cursor-pointer"
                  :class="[line.names[c - 1] ? 'text-foreground' : 'text-muted-foreground', line.off[c - 1] ? 'line-through' : '']"
                  :aria-label="`${$t('make.musicRow', { n: r + 1 })}, ${$t('make.musicChannel', { n: c })}`"
                  @change="line.off[c - 1] = false; edited()"
                >
                  <option :value="null">{{ $t('make.noSound') }}</option>
                  <option v-if="line.names[c - 1] && !names.includes(line.names[c - 1]!)" :value="line.names[c - 1]">{{ line.names[c - 1] }} ?</option>
                  <option v-for="n in names" :key="n" :value="n">{{ n }}</option>
                </select>
                <button
                  type="button"
                  :class="icon"
                  :disabled="!sounds[line.names[c - 1] ?? '']"
                  :title="$t('make.musicHear', { name: line.names[c - 1] ?? '' })"
                  :aria-label="$t('make.musicHear', { name: line.names[c - 1] ?? '' })"
                  @click.stop="playSound(r, c - 1)"
                >
                  <Play class="h-3.5 w-3.5" />
                </button>
              </div>
            </td>
            <td class="px-2 text-right font-mono text-xs text-muted-foreground">{{ seconds(lengths[r] ?? 0) }}</td>
            <td class="px-1.5">
              <div class="flex justify-end opacity-40 group-hover:opacity-100 focus-within:opacity-100">
                <button type="button" :class="icon" :disabled="r === 0" :title="$t('make.musicUp')" :aria-label="$t('make.musicUp')" @click.stop="moveRow(r, -1)"><ArrowUp class="h-3.5 w-3.5" /></button>
                <button type="button" :class="icon" :disabled="r === lines.length - 1" :title="$t('make.musicDown')" :aria-label="$t('make.musicDown')" @click.stop="moveRow(r, 1)"><ArrowDown class="h-3.5 w-3.5" /></button>
                <button type="button" :class="icon" :title="$t('make.musicCopy')" :aria-label="$t('make.musicCopy')" @click.stop="copyRow(r)"><Copy class="h-3.5 w-3.5" /></button>
                <button type="button" :class="[icon, 'hover:!text-destructive']" :disabled="lines.length < 2" :title="$t('make.removeRow')" :aria-label="$t('make.removeRow')" @click.stop="removeRow(r)"><X class="h-3.5 w-3.5" /></button>
              </div>
            </td>
          </tr>
        </tbody>
      </table>
    </div>

    <div class="flex flex-wrap items-center gap-2">
      <Button size="sm" :disabled="empty" @click="toggle">
        <Square v-if="heard" class="h-3.5 w-3.5" /><Play v-else class="h-3.5 w-3.5" />{{ heard ? $t('make.stop') : $t('make.soundPlay') }}
      </Button>
      <Button size="sm" variant="outline" :class="looping ? '!border-primary !bg-border' : ''" :aria-pressed="looping" @click="looping = !looping; heard?.what === 'song' && playFrom(0, now)"><Repeat class="h-3.5 w-3.5" />{{ $t('make.soundLoop') }}</Button>
      <Button size="sm" variant="outline" @click="addRow"><Plus class="h-3.5 w-3.5" />{{ $t('make.addRow') }}</Button>
      <span v-if="name === null" class="ml-auto flex gap-2">
        <Button size="sm" variant="ghost" @click="emit('cancel')">{{ $t('common.cancel') }}</Button>
        <Button size="sm" :disabled="busy || empty || !changed || problem !== null" @click="save">{{ $t('make.keepSound') }}</Button>
      </span>
    </div>
    <p v-if="name === null && title && problem" class="text-sm text-destructive">{{ $t(`make.name.${problem}`) }}</p>

    <!-- The notes of the row on show, a column for each channel, like a tracker. -->
    <div ref="tracker" class="overflow-hidden rounded-lg border border-border bg-card">
      <div class="flex items-center gap-2 border-b border-border px-3 py-2 text-[11px] font-semibold uppercase tracking-wider text-muted-foreground">
        {{ $t('make.musicRow', { n: shown + 1 }) }}
        <button type="button" :class="icon" :title="$t('make.musicRowOnly')" :aria-label="$t('make.musicRowOnly')" @click="playRow(shown)"><Play class="h-3.5 w-3.5" /></button>
      </div>
      <div class="grid grid-cols-4 divide-x divide-border">
        <div v-for="(col, c) in columns" :key="c" class="min-w-0" :class="col.off ? 'opacity-40' : ''">
          <div class="flex h-9 items-center gap-1 border-b border-border/60 px-2">
            <template v-if="col.name">
              <span class="truncate text-sm font-medium">{{ col.name }}</span>
              <span v-if="col.sound" class="truncate text-xs text-muted-foreground">{{ col.sound.wave }}</span>
              <button
                v-if="col.sound"
                type="button"
                :class="[icon, 'ml-auto']"
                :disabled="changed"
                :title="$t(changed ? 'make.musicOpenFirst' : 'make.musicOpen')"
                :aria-label="$t('make.musicOpen')"
                @click="emit('open', col.name)"
              >
                <Pencil class="h-3.5 w-3.5" />
              </button>
            </template>
            <span v-else class="text-xs text-muted-foreground">{{ $t('make.musicChannel', { n: c + 1 }) }}</span>
          </div>
          <p v-if="!col.name" class="px-2 py-2 text-xs text-muted-foreground">{{ $t('make.musicRest') }}</p>
          <p v-else-if="!col.sound" class="px-2 py-2 text-xs text-warn">{{ $t('make.musicGone', { name: col.name }) }}</p>
          <ol v-else class="max-h-64 overflow-y-auto py-1 font-mono text-xs leading-5">
            <li
              v-for="(step, i) in col.steps"
              :key="i"
              class="flex gap-3 px-2"
              :class="col.at === i ? 'bg-primary text-primary-foreground' : i % 4 === 0 ? 'bg-border/40' : ''"
              :data-now="col.at === i ? '' : undefined"
            >
              <span class="w-5 opacity-50">{{ String(i + 1).padStart(2, '0') }}</span>
              <template v-if="step.pitch !== null && step.volume > 0">
                <span class="w-7 font-semibold" :class="col.at === i ? '' : 'text-primary'">{{ noteName(step.pitch) }}</span>
                <span class="opacity-70">{{ step.volume }}</span>
              </template>
              <span v-else class="opacity-30">···</span>
            </li>
          </ol>
        </div>
      </div>
    </div>
  </div>
</template>
