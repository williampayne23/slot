<script setup lang="ts">
import { computed, onBeforeUnmount, onMounted, reactive, ref, watch } from 'vue'
import { KEYS, LOUDEST, PITCHES, SCALES, STEPS, WAVES, audible, inScale, laid, noteName, playedSteps, snap, toWav, transposed, type Pattern, type ScaleName, type Step } from '@/lib/sfx'
import { speaker } from '@/lib/speaker'
import { autosave } from '@/lib/autosave'
import { nameProblem } from '@/lib/make'
import Button from '@/components/ui/Button.vue'
import Input from '@/components/ui/Input.vue'
import { BoxSelect, Eraser, Play, Repeat, Square, Trash2 } from 'lucide-vue-next'

const props = defineProps<{ pattern: Pattern; name: string | null; taken: string[]; busy?: boolean; suggest?: string; volume?: number; rate?: number }>()
const emit = defineEmits<{ save: [name: string, pattern: Pattern]; autosave: [name: string, pattern: Pattern]; cancel: [] }>()

const COL = 18
const ROW = 5
const VOL = 9
const GAP = 14
const PITCH_H = PITCHES * ROW
const WIDTH = STEPS * COL
const HEIGHT = PITCH_H + GAP + LOUDEST * VOL

const p = reactive<Pattern>(JSON.parse(JSON.stringify(props.pattern)))
p.length = playedSteps(p) || 16
p.key ??= 0
p.scale ??= 'every note'
const looping = ref(false)
const sounding = ref(false)
const SCALE_NAMES = Object.keys(SCALES) as ScaleName[]
const title = ref(props.name ?? props.suggest ?? '')
const erasing = ref(false)
/** Whether dragging picks steps out and moves them, in place of drawing. */
const selecting = ref(false)
/** The steps picked out, first to last. */
const sel = ref<{ from: number; to: number } | null>(null)
const overSel = ref(false)
const hover = ref<string>('')
const canvas = ref<HTMLCanvasElement>()
const changed = ref(props.name === null)

const problem = computed(() => (props.name !== null ? null : nameProblem(title.value, props.taken)))
const empty = computed(() => !audible(p))

function draw() {
  const ctx = canvas.value?.getContext('2d')
  if (!ctx) return
  ctx.fillStyle = '#1a1a1d'
  ctx.fillRect(0, 0, WIDTH, HEIGHT)
  for (let pitch = 0; pitch < PITCHES; pitch++) {
    const tonic = (pitch - p.key!) % 12 === 0
    ctx.fillStyle = tonic ? '#3d3d4a' : inScale(pitch, p.key!, p.scale!) ? '#2a2a31' : '#1c1c20'
    ctx.fillRect(0, PITCH_H - (pitch + 1) * ROW, WIDTH, ROW - 1)
  }
  ctx.fillStyle = '#26262c'
  ctx.fillRect(0, PITCH_H + GAP, WIDTH, LOUDEST * VOL)
  for (let i = 0; i < STEPS; i++) {
    if (i % 4 === 0) {
      ctx.fillStyle = 'rgba(255,255,255,0.08)'
      ctx.fillRect(i * COL, 0, 1, HEIGHT)
    }
    const step = p.steps[i]!
    if (step.pitch === null) continue
    ctx.globalAlpha = i < p.length! ? 1 : 0.25
    ctx.fillStyle = '#ffec27'
    ctx.fillRect(i * COL + 1, PITCH_H - (step.pitch + 1) * ROW, COL - 2, ROW)
    ctx.fillStyle = 'rgba(255,236,39,0.16)'
    ctx.fillRect(i * COL + 1, PITCH_H - step.pitch * ROW, COL - 2, step.pitch * ROW)
    ctx.fillStyle = '#29adff'
    ctx.fillRect(i * COL + 1, PITCH_H + GAP + (LOUDEST - step.volume) * VOL, COL - 2, step.volume * VOL)
  }
  ctx.globalAlpha = 1
  if (sel.value) {
    const x = sel.value.from * COL
    const w = (sel.value.to - sel.value.from + 1) * COL
    ctx.fillStyle = 'rgba(255,255,255,0.1)'
    ctx.fillRect(x, 0, w, PITCH_H)
    ctx.fillStyle = '#f4f5f9'
    ctx.fillRect(x, 0, 1, PITCH_H)
    ctx.fillRect(x + w - 1, 0, 1, PITCH_H)
    ctx.fillRect(x, 0, w, 1)
    ctx.fillRect(x, PITCH_H - 1, w, 1)
  }
  ctx.fillStyle = 'rgba(10,10,12,0.6)'
  ctx.fillRect(p.length! * COL, 0, WIDTH - p.length! * COL, HEIGHT)
  ctx.fillStyle = '#f4f5f9'
  ctx.fillRect(p.length! * COL - 1, 0, 2, HEIGHT)
}

const out = speaker(() => { sounding.value = false })

function sound(pattern: Pattern, loop = false) {
  out.stop()
  sounding.value = false
  if (!audible(pattern)) return
  out.play(toWav(pattern), loop, props.volume ?? 1, props.rate ?? 1)
  sounding.value = loop
}

function stop() {
  out.stop()
  sounding.value = false
}

function play() {
  if (sounding.value) return stop()
  sound(p, looping.value)
}

/** While it loops, what is heard keeps up with what is drawn. */
function refresh() {
  if (sounding.value) sound(p, true)
}

function blip(i: number) {
  const one: Pattern = { wave: p.wave, speed: 12, length: 1, steps: p.steps.map((s, at) => (at === 0 ? { ...p.steps[i]! } : { pitch: null, volume: s.volume })) }
  sound(one)
}

let drawingIn: 'pitch' | 'volume' | null = null
let lastBlip = ''

function at(e: PointerEvent) {
  const box = canvas.value!.getBoundingClientRect()
  const x = ((e.clientX - box.left) / box.width) * WIDTH
  const y = ((e.clientY - box.top) / box.height) * HEIGHT
  return { i: Math.max(0, Math.min(STEPS - 1, Math.floor(x / COL))), y }
}

/**
 * The picked notes while they are being moved: what was under them, and the notes themselves.
 * Until something else is drawn they stay lifted, so notes they pass over come back.
 */
let lifted: { under: Step[]; notes: Step[] } | null = null
let drag: { what: 'pick'; anchor: number } | { what: 'move'; i: number; pitch: number; from: number; notes: Step[]; now: Step[] } | null = null

function pitchAt(y: number) {
  return Math.max(0, Math.min(PITCHES - 1, PITCHES - 1 - Math.floor(y / ROW)))
}

function lift() {
  if (lifted || !sel.value) return
  const { from, to } = sel.value
  lifted = {
    notes: p.steps.slice(from, to + 1).map(s => ({ ...s })),
    under: p.steps.map((s, i) => (i >= from && i <= to ? { pitch: null, volume: s.volume } : { ...s })),
  }
}

function settle() {
  lifted = null
}

function deselect() {
  settle()
  sel.value = null
  drag = null
  draw()
}

/** Puts the lifted notes down moved from where they were, and says what they are now. */
function place(notes: Step[], from: number, across: number, up: number): Step[] {
  const to = Math.max(0, Math.min(STEPS - notes.length, from + across))
  const moved = transposed(notes, up, p.key!, p.scale!)
  p.steps.splice(0, STEPS, ...laid(lifted!.under, moved, to))
  sel.value = { from: to, to: to + notes.length - 1 }
  changed.value = true
  draw()
  return moved
}

/** Moves the picked notes: across by steps, up by notes of the scale. */
function nudge(across: number, up: number) {
  if (!sel.value) return
  lift()
  const before = lifted!.notes
  lifted!.notes = place(before, sel.value.from, across, up)
  const first = lifted!.notes.findIndex(s => s.pitch !== null)
  if (sounding.value) refresh()
  else if (up && first >= 0) blip(sel.value.from + first)
}

function apply(e: PointerEvent) {
  settle()
  const { i, y } = at(e)
  const step = p.steps[i]!
  if (drawingIn === 'pitch') {
    if (erasing.value || e.shiftKey) step.pitch = null
    else {
      step.pitch = snap(pitchAt(y), p.key!, p.scale!)
      if (step.volume === 0) step.volume = 5
      const key = `${i}:${step.pitch}`
      if (key !== lastBlip && !sounding.value) blip(i)
      lastBlip = key
    }
  } else if (drawingIn === 'volume') {
    step.volume = Math.max(0, Math.min(LOUDEST, LOUDEST - Math.floor((y - PITCH_H - GAP) / VOL)))
  }
  changed.value = true
  draw()
}

function down(e: PointerEvent) {
  const { i, y } = at(e)
  const high = y < PITCH_H + GAP / 2
  canvas.value!.setPointerCapture(e.pointerId)
  if (selecting.value && high) {
    if (sel.value && i >= sel.value.from && i <= sel.value.to) {
      lift()
      drag = { what: 'move', i, pitch: pitchAt(y), from: sel.value.from, notes: lifted!.notes, now: lifted!.notes }
    } else {
      settle()
      sel.value = { from: i, to: i }
      drag = { what: 'pick', anchor: i }
      draw()
    }
    return
  }
  drawingIn = high ? 'pitch' : 'volume'
  apply(e)
}

function move(e: PointerEvent) {
  const { i, y } = at(e)
  hover.value = y < PITCH_H ? `${i + 1}: ${noteName(pitchAt(y))}` : `${i + 1}`
  overSel.value = !!sel.value && y < PITCH_H + GAP / 2 && i >= sel.value.from && i <= sel.value.to
  if (drag?.what === 'pick') {
    sel.value = { from: Math.min(drag.anchor, i), to: Math.max(drag.anchor, i) }
    draw()
  } else if (drag?.what === 'move') {
    // The pointer moves in semitones; the notes move in notes of the scale, about as far.
    const rise = Math.round(((pitchAt(y) - drag.pitch) * SCALES[p.scale!].length) / 12)
    drag.now = place(drag.notes, drag.from, i - drag.i, rise)
  } else if (drawingIn) apply(e)
}

function up() {
  if (drag?.what === 'move' && lifted) lifted.notes = drag.now
  drag = null
  drawingIn = null
  refresh()
}

function choose(tool: 'select' | 'eraser') {
  const on = tool === 'select' ? !selecting.value : !erasing.value
  selecting.value = tool === 'select' && on
  erasing.value = tool === 'eraser' && on
  if (!selecting.value) deselect()
}

function wipe() {
  deselect()
  p.steps.forEach(s => { s.pitch = null })
  changed.value = true
  draw()
}

function keys(e: KeyboardEvent) {
  const el = e.target as HTMLElement
  const typing = ['INPUT', 'SELECT', 'TEXTAREA'].includes(el.tagName) || el.isContentEditable
  if (e.code === 'Space' && !(e.target instanceof HTMLInputElement)) {
    e.preventDefault()
    play()
  } else if (typing) {
    return
  } else if (selecting.value && e.key.toLowerCase() === 'a' && (e.metaKey || e.ctrlKey)) {
    e.preventDefault()
    settle()
    sel.value = { from: 0, to: p.length! - 1 }
    draw()
  } else if (!sel.value) {
    return
  } else if (e.key === 'Escape') {
    deselect()
  } else if (e.key.startsWith('Arrow')) {
    e.preventDefault()
    // Shift moves a whole octave: as many notes as the scale has.
    const far = e.shiftKey ? SCALES[p.scale!].length : 1
    if (e.key === 'ArrowUp') nudge(0, far)
    else if (e.key === 'ArrowDown') nudge(0, -far)
    else nudge(e.key === 'ArrowLeft' ? -1 : 1, 0)
  }
}

function save() {
  emit('save', props.name ?? title.value, JSON.parse(JSON.stringify(p)))
}

// A sound that already has a name saves itself a moment after each change. A silent one is
// left as it was on the card, since a sound with nothing in it cannot be played.
const saving = autosave(() => {
  if (props.name !== null && audible(p)) emit('autosave', props.name, JSON.parse(JSON.stringify(p)))
})
watch(p, () => {
  if (props.name !== null) saving.soon()
}, { deep: true })
defineExpose({ flush: saving.now })

watch(() => [p.wave, p.speed, p.length, p.key, p.scale], () => {
  changed.value = true
  draw()
  refresh()
})
onMounted(() => {
  draw()
  window.addEventListener('keydown', keys)
})
onBeforeUnmount(() => {
  window.removeEventListener('keydown', keys)
  out.stop()
})
</script>

<template>
  <div class="space-y-4">
    <div class="flex flex-wrap items-center gap-2">
      <Input v-if="name === null" v-model="title" :placeholder="$t('make.soundName')" class="!w-44" />
      <div class="flex gap-1">
        <button
          v-for="w in WAVES"
          :key="w"
          type="button"
          class="rounded-lg border px-2.5 py-1.5 text-xs font-medium cursor-pointer transition-colors"
          :class="p.wave === w ? 'border-primary bg-border text-foreground' : 'border-border text-muted-foreground hover:text-foreground'"
          :aria-pressed="p.wave === w"
          @click="p.wave = w; if (!sounding) sound(p)"
        >{{ w }}</button>
      </div>
      <label class="flex items-center gap-2 text-xs text-muted-foreground">
        {{ $t('make.soundSpeed') }}
        <input v-model.number="p.speed" type="range" min="1" max="32" class="w-28 accent-white" style="direction: rtl" />
      </label>
      <label class="flex items-center gap-2 text-xs text-muted-foreground">
        {{ $t('make.soundLength') }}
        <input v-model.number="p.length" type="range" min="1" :max="STEPS" class="w-28 accent-white" />
        <span class="w-4 font-mono">{{ p.length }}</span>
      </label>
      <label class="flex items-center gap-2 text-xs text-muted-foreground">
        {{ $t('make.soundScale') }}
        <select v-model.number="p.key" class="h-8 rounded-md border border-input bg-background px-1.5 text-foreground">
          <option v-for="(k, i) in KEYS" :key="k" :value="i">{{ k }}</option>
        </select>
        <select v-model="p.scale" class="h-8 rounded-md border border-input bg-background px-1.5 text-foreground">
          <option v-for="name in SCALE_NAMES" :key="name" :value="name">{{ name }}</option>
        </select>
      </label>
    </div>

    <canvas
      ref="canvas"
      :width="WIDTH"
      :height="HEIGHT"
      class="max-w-full touch-none border border-border"
      :class="!selecting ? 'cursor-crosshair' : overSel ? 'cursor-move' : 'cursor-cell'"
      :style="{ width: `${WIDTH}px`, imageRendering: 'pixelated' }"
      @pointerdown.prevent="down"
      @pointermove="move"
      @pointerup="up"
      @pointercancel="up"
      @pointerleave="hover = ''"
    />

    <div class="flex flex-wrap items-center gap-2">
      <Button size="sm" :disabled="empty" @click="play">
        <Square v-if="sounding" class="h-3.5 w-3.5" /><Play v-else class="h-3.5 w-3.5" />{{ sounding ? $t('make.stop') : $t('make.soundPlay') }}
      </Button>
      <Button size="sm" variant="outline" :class="looping ? '!border-primary !bg-border' : ''" :aria-pressed="looping" @click="looping = !looping; if (!looping && sounding) play()"><Repeat class="h-3.5 w-3.5" />{{ $t('make.soundLoop') }}</Button>
      <Button size="sm" variant="outline" :class="erasing ? '!border-primary !bg-border' : ''" :aria-pressed="erasing" @click="choose('eraser')"><Eraser class="h-3.5 w-3.5" />{{ $t('make.toolEraser') }}</Button>
      <Button size="sm" variant="outline" :class="selecting ? '!border-primary !bg-border' : ''" :aria-pressed="selecting" :title="$t('make.soundSelectHint')" @click="choose('select')"><BoxSelect class="h-3.5 w-3.5" />{{ $t('make.soundSelect') }}</Button>
      <Button size="sm" variant="outline" @click="wipe"><Trash2 class="h-3.5 w-3.5" />{{ $t('make.wipe') }}</Button>
      <span class="w-16 font-mono text-xs text-muted-foreground">{{ hover }}</span>
      <span v-if="name === null" class="ml-auto flex gap-2">
        <Button size="sm" variant="ghost" @click="emit('cancel')">{{ $t('common.cancel') }}</Button>
        <Button size="sm" :disabled="busy || empty || !changed || problem !== null" @click="save">{{ $t('make.keepSound') }}</Button>
      </span>
    </div>
    <p v-if="name === null && title && problem" class="text-sm text-destructive">{{ $t(`make.name.${problem}`) }}</p>
    <p class="text-sm text-muted-foreground">{{ $t('make.soundHint') }}</p>
  </div>
</template>
