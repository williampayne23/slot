<script lang="ts">
import { autosave } from '@/lib/autosave'
import { computed, onMounted, ref, shallowRef, watch } from 'vue'
import { CELL, CLEAR, PALETTE, clearBox, cutOut, fill, flipAcross, flipDown, paint, pixelAt, stamp, type Box, type Rgba } from '@/lib/sprites'
import Button from '@/components/ui/Button.vue'
import { ClipboardPaste, Copy, Eraser, FlipHorizontal2, FlipVertical2, PaintBucket, Pencil, Pipette, SquareDashed, Trash2, Undo2 } from 'lucide-vue-next'

/** What was last copied. Kept between sprites, so a piece of one can be pasted into another. */
const copied = shallowRef<{ pixels: Uint8ClampedArray; w: number; h: number } | null>(null)
</script>

<script setup lang="ts">

const props = defineProps<{ pixels: ImageData; busy?: boolean }>()
const emit = defineEmits<{ save: [pixels: ImageData]; done: [] }>()

type Tool = 'pencil' | 'eraser' | 'fill' | 'pick' | 'select'
const TOOLS: { tool: Tool; icon: typeof Pencil; label: string }[] = [
  { tool: 'pencil', icon: Pencil, label: 'make.toolPencil' },
  { tool: 'eraser', icon: Eraser, label: 'make.toolEraser' },
  { tool: 'fill', icon: PaintBucket, label: 'make.toolFill' },
  { tool: 'pick', icon: Pipette, label: 'make.toolPick' },
  { tool: 'select', icon: SquareDashed, label: 'make.toolSelect' },
]

const width = props.pixels.width
const height = props.pixels.height
const zoom = Math.max(4, Math.min(24, Math.floor(432 / Math.max(width, height))))
const data = new Uint8ClampedArray(props.pixels.data)
/** The part marked out with the select tool, and its pixels once they have been picked up to move. */
const sel = ref<Box | null>(null)
let lifted: Uint8ClampedArray | null = null
const root = ref<HTMLElement>()
const undo = ref<{ data: Uint8ClampedArray; lifted: Uint8ClampedArray | null; sel: Box | null }[]>([])
const tool = ref<Tool>('pencil')
const color = ref<Rgba>([...PALETTE[7]!.rgb, 255])
const changed = ref(false)
const canvas = ref<HTMLCanvasElement>()
const small = ref<HTMLCanvasElement>()

const css = (c: Rgba | [number, number, number]) => `rgb(${c[0]}, ${c[1]}, ${c[2]})`
const isColor = (rgb: [number, number, number]) => rgb.every((v, i) => v === color.value[i])
const gridStyle = computed(() => ({
  backgroundImage:
    [[0.45, CELL], [0.3, 8], [0.08, 1]]
      .flatMap(([a]) => ['right', 'bottom'].map(to => `linear-gradient(to ${to}, rgba(255,255,255,${a}) 1px, transparent 1px)`))
      .join(', '),
  // A sprite's edge, then every 8 pixels, then every pixel.
  backgroundSize: [CELL, CELL, 8, 8, 1, 1].map(n => `${n * zoom}px ${n * zoom}px`).join(', '),
}))

/** The picture as it looks: with the piece being moved laid where it is now. */
function whole() {
  const out = new Uint8ClampedArray(data)
  if (lifted && sel.value) stamp(out, width, height, lifted, sel.value)
  return out
}

function draw() {
  const image = new ImageData(whole(), width, height)
  for (const c of [canvas.value, small.value]) c?.getContext('2d')?.putImageData(image, 0, 0)
  // Every change to the picture is drawn, so this is where a change is seen and saved soon after.
  if (changed.value) saving.soon()
}

function remember() {
  undo.value.push({ data: new Uint8ClampedArray(data), lifted: lifted && new Uint8ClampedArray(lifted), sel: sel.value && { ...sel.value } })
  if (undo.value.length > 100) undo.value.shift()
  changed.value = true
}

function back() {
  const last = undo.value.pop()
  if (!last) return
  data.set(last.data)
  lifted = last.lifted
  sel.value = last.sel
  draw()
}

/** Picks the marked part up off the picture, so it can be moved or flipped by itself. */
function lift() {
  if (lifted || !sel.value) return
  lifted = cutOut(data, width, height, sel.value)
  clearBox(data, width, height, sel.value)
}

/** Puts a piece that was picked up down where it is. */
function settle() {
  if (lifted && sel.value) stamp(data, width, height, lifted, sel.value)
  lifted = null
}

function deselect() {
  settle()
  sel.value = null
  draw()
}

function copy() {
  const s = sel.value
  if (s) copied.value = { pixels: lifted ? new Uint8ClampedArray(lifted) : cutOut(data, width, height, s), w: s.w, h: s.h }
}

/** Pastes what was copied where the marked part is, or in the corner, ready to be moved. */
function paste() {
  const c = copied.value
  if (!c) return
  const at = sel.value ?? { x: 0, y: 0 }
  remember()
  settle()
  tool.value = 'select'
  sel.value = { x: at.x, y: at.y, w: c.w, h: c.h }
  lifted = new Uint8ClampedArray(c.pixels)
  draw()
}

function remove() {
  if (!sel.value) return
  remember()
  if (lifted) lifted = null
  else clearBox(data, width, height, sel.value)
  sel.value = null
  draw()
}

/** Where the pointer is in pixels, even off the picture's edge. */
function loose(e: PointerEvent) {
  const box = canvas.value!.getBoundingClientRect()
  return { x: Math.floor(((e.clientX - box.left) / box.width) * width), y: Math.floor(((e.clientY - box.top) / box.height) * height) }
}
const kept = (at: { x: number; y: number }) => ({ x: Math.max(0, Math.min(width - 1, at.x)), y: Math.max(0, Math.min(height - 1, at.y)) })

/** What a drag with the select tool is doing: moving the marked part, or marking a new one out. */
let drag: { move: { dx: number; dy: number } } | { from: { x: number; y: number } } | null = null

function selectDown(e: PointerEvent) {
  const at = loose(e)
  const s = sel.value
  if (s && at.x >= s.x && at.y >= s.y && at.x < s.x + s.w && at.y < s.y + s.h) {
    if (!lifted) {
      remember()
      lift()
    }
    drag = { move: { dx: at.x - s.x, dy: at.y - s.y } }
  } else {
    deselect()
    drag = { from: kept(at) }
  }
  canvas.value!.setPointerCapture(e.pointerId)
}

function selectMove(e: PointerEvent) {
  if (!drag) return
  const at = loose(e)
  if ('move' in drag) {
    sel.value = { ...sel.value!, x: at.x - drag.move.dx, y: at.y - drag.move.dy }
    return draw()
  }
  const to = kept(at)
  const from = drag.from
  if (!sel.value && to.x === from.x && to.y === from.y) return
  sel.value = { x: Math.min(from.x, to.x), y: Math.min(from.y, to.y), w: Math.abs(to.x - from.x) + 1, h: Math.abs(to.y - from.y) + 1 }
}

function spot(e: PointerEvent) {
  const box = canvas.value!.getBoundingClientRect()
  const x = Math.floor(((e.clientX - box.left) / box.width) * width)
  const y = Math.floor(((e.clientY - box.top) / box.height) * height)
  return x >= 0 && y >= 0 && x < width && y < height ? { x, y } : null
}

let stroke = false
/** Shift held when the stroke began rubs out, whichever tool is in hand. */
let rubbing = false
const ink = () => (rubbing || tool.value === 'eraser' ? CLEAR : color.value)

function touch(at: { x: number; y: number }) {
  paint(data, width, at.x, at.y, ink())
  draw()
}

function down(e: PointerEvent) {
  root.value?.focus()
  if (tool.value === 'select') return selectDown(e)
  const at = spot(e)
  if (!at) return
  if (tool.value === 'pick') {
    const found = pixelAt(data, width, at.x, at.y)
    if (found[3]) color.value = [found[0], found[1], found[2], 255]
    tool.value = found[3] ? 'pencil' : 'eraser'
    return
  }
  rubbing = e.shiftKey
  remember()
  if (tool.value === 'fill') {
    fill(data, width, height, at.x, at.y, ink())
    return draw()
  }
  stroke = true
  canvas.value!.setPointerCapture(e.pointerId)
  touch(at)
}

function move(e: PointerEvent) {
  if (tool.value === 'select') return selectMove(e)
  const at = stroke ? spot(e) : null
  if (at) touch(at)
}

/** Flips the marked part, or the whole picture when nothing is marked. */
function flip(turn: typeof flipAcross) {
  remember()
  const s = sel.value
  if (s) {
    lift()
    turn(lifted!, s.w, s.h)
  } else {
    turn(data, width, height)
  }
  draw()
}

function wipe() {
  remember()
  lifted = null
  sel.value = null
  data.fill(0)
  draw()
}

function keys(e: KeyboardEvent) {
  const key = e.key.toLowerCase()
  const does = (job: () => void) => {
    e.preventDefault()
    job()
  }
  if (e.metaKey || e.ctrlKey) {
    if (key === 'z') does(back)
    else if (key === 'v' && copied.value) does(paste)
    else if (key === 'c' && sel.value) does(copy)
    else if (key === 'x' && sel.value) does(() => (copy(), remove()))
  } else if (sel.value && (key === 'delete' || key === 'backspace')) does(remove)
  else if (sel.value && key === 'escape') does(deselect)
}

const saving = autosave(() => emit('save', new ImageData(whole(), width, height)))

function done() {
  saving.now()
  emit('done')
}

defineExpose({ flush: saving.now })

// Taking up another tool puts down whatever was being moved.
watch(tool, now => now !== 'select' && deselect())

onMounted(draw)
watch(() => props.pixels, () => draw())
</script>

<template>
  <div ref="root" class="flex flex-wrap items-start gap-5 outline-none" tabindex="-1" @keydown="keys">
    <div
      class="relative shrink-0 overflow-hidden border border-border"
      :style="{
        width: `${width * zoom}px`,
        height: `${height * zoom}px`,
        backgroundImage: 'repeating-conic-gradient(#2c2c33 0% 25%, #242429 0% 50%)',
        backgroundSize: `${zoom * 2}px ${zoom * 2}px`,
      }"
    >
      <canvas
        ref="canvas"
        :width="width"
        :height="height"
        class="absolute inset-0 h-full w-full touch-none cursor-crosshair"
        style="image-rendering: pixelated"
        @pointerdown.prevent="down"
        @pointermove="move"
        @pointerup="stroke = false; drag = null"
        @pointercancel="stroke = false; drag = null"
      />
      <div class="pointer-events-none absolute inset-0" :style="gridStyle" />
      <div
        v-if="sel"
        class="pointer-events-none absolute border border-dashed border-white"
        :style="{ left: `${sel.x * zoom}px`, top: `${sel.y * zoom}px`, width: `${sel.w * zoom}px`, height: `${sel.h * zoom}px`, boxShadow: '0 0 0 1px #000' }"
      />
    </div>

    <div class="w-56 space-y-4">
      <div class="flex gap-1.5">
        <button
          v-for="t in TOOLS"
          :key="t.tool"
          type="button"
          class="grid h-10 w-10 place-items-center rounded-lg border cursor-pointer transition-colors"
          :class="tool === t.tool ? 'border-primary bg-border text-foreground' : 'border-border text-muted-foreground hover:text-foreground'"
          :title="$t(t.label)"
          :aria-label="$t(t.label)"
          :aria-pressed="tool === t.tool"
          @click="tool = t.tool"
        >
          <component :is="t.icon" class="h-4 w-4" />
        </button>
      </div>

      <div class="grid grid-cols-8 gap-1">
        <button
          v-for="p in PALETTE"
          :key="p.name"
          type="button"
          class="h-6 w-6 rounded cursor-pointer outline outline-1 outline-white/20"
          :class="isColor(p.rgb) && tool !== 'eraser' ? 'ring-2 ring-primary ring-offset-2 ring-offset-background' : ''"
          :style="{ background: css(p.rgb) }"
          :title="`gfx.COLOR_${p.name}`"
          :aria-label="p.name"
          @click="color = [...p.rgb, 255]; if (tool === 'eraser' || tool === 'pick') tool = 'pencil'"
        />
      </div>

      <div class="flex flex-wrap gap-1.5">
        <Button size="sm" variant="outline" :disabled="!undo.length" @click="back"><Undo2 class="h-3.5 w-3.5" />{{ $t('make.undo') }}</Button>
        <Button size="sm" variant="outline" :title="$t('make.flipNote')" @click="flip(flipAcross)"><FlipHorizontal2 class="h-3.5 w-3.5" />{{ $t('make.flip') }}</Button>
        <Button size="sm" variant="outline" :title="$t('make.flipNote')" @click="flip(flipDown)"><FlipVertical2 class="h-3.5 w-3.5" />{{ $t('make.flipDown') }}</Button>
        <Button size="sm" variant="outline" @click="wipe"><Trash2 class="h-3.5 w-3.5" />{{ $t('make.wipe') }}</Button>
      </div>

      <div v-if="tool === 'select'" class="space-y-2">
        <p class="text-xs text-muted-foreground">{{ $t('make.selectNote') }}</p>
        <div class="flex flex-wrap gap-1.5">
          <Button size="sm" variant="outline" :disabled="!sel" @click="copy"><Copy class="h-3.5 w-3.5" />{{ $t('make.selectCopy') }}</Button>
          <Button size="sm" variant="outline" :disabled="!copied" @click="paste"><ClipboardPaste class="h-3.5 w-3.5" />{{ $t('make.selectPaste') }}</Button>
          <Button size="sm" variant="outline" :disabled="!sel" @click="remove"><Trash2 class="h-3.5 w-3.5" />{{ $t('make.selectDelete') }}</Button>
        </div>
      </div>

      <div class="flex items-end gap-3">
        <canvas ref="small" :width="width" :height="height" class="border border-border bg-black" :style="{ width: `${width * 2}px`, height: `${height * 2}px`, imageRendering: 'pixelated' }" />
        <span class="text-xs text-muted-foreground">{{ width }} × {{ height }}</span>
      </div>

      <div class="flex gap-2">
        <Button @click="done">{{ $t('make.doneSprite') }}</Button>
      </div>
    </div>
  </div>
</template>
