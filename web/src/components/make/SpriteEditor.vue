<script setup lang="ts">
import { autosave } from '@/lib/autosave'
import { computed, onMounted, ref, watch } from 'vue'
import { CELL, CLEAR, PALETTE, fill, flipAcross, paint, pixelAt, type Rgba } from '@/lib/sprites'
import Button from '@/components/ui/Button.vue'
import { Eraser, FlipHorizontal2, PaintBucket, Pencil, Pipette, Trash2, Undo2 } from 'lucide-vue-next'

const props = defineProps<{ pixels: ImageData; busy?: boolean }>()
const emit = defineEmits<{ save: [pixels: ImageData]; done: [] }>()

type Tool = 'pencil' | 'eraser' | 'fill' | 'pick'
const TOOLS: { tool: Tool; icon: typeof Pencil; label: string }[] = [
  { tool: 'pencil', icon: Pencil, label: 'make.toolPencil' },
  { tool: 'eraser', icon: Eraser, label: 'make.toolEraser' },
  { tool: 'fill', icon: PaintBucket, label: 'make.toolFill' },
  { tool: 'pick', icon: Pipette, label: 'make.toolPick' },
]

const width = props.pixels.width
const height = props.pixels.height
const zoom = Math.max(4, Math.min(24, Math.floor(432 / Math.max(width, height))))
const data = new Uint8ClampedArray(props.pixels.data)
const undo = ref<Uint8ClampedArray[]>([])
const tool = ref<Tool>('pencil')
const color = ref<Rgba>([...PALETTE[7]!.rgb, 255])
const changed = ref(false)
const canvas = ref<HTMLCanvasElement>()
const small = ref<HTMLCanvasElement>()

const css = (c: Rgba | [number, number, number]) => `rgb(${c[0]}, ${c[1]}, ${c[2]})`
const isColor = (rgb: [number, number, number]) => rgb.every((v, i) => v === color.value[i])
const gridStyle = computed(() => ({
  backgroundImage:
    `linear-gradient(to right, rgba(255,255,255,0.35) 1px, transparent 1px), linear-gradient(to bottom, rgba(255,255,255,0.35) 1px, transparent 1px), ` +
    `linear-gradient(to right, rgba(255,255,255,0.08) 1px, transparent 1px), linear-gradient(to bottom, rgba(255,255,255,0.08) 1px, transparent 1px)`,
  backgroundSize: `${CELL * zoom}px ${CELL * zoom}px, ${CELL * zoom}px ${CELL * zoom}px, ${zoom}px ${zoom}px, ${zoom}px ${zoom}px`,
}))

function draw() {
  const image = new ImageData(new Uint8ClampedArray(data), width, height)
  for (const c of [canvas.value, small.value]) c?.getContext('2d')?.putImageData(image, 0, 0)
  // Every change to the picture is drawn, so this is where a change is seen and saved soon after.
  if (changed.value) saving.soon()
}

function remember() {
  undo.value.push(new Uint8ClampedArray(data))
  if (undo.value.length > 100) undo.value.shift()
  changed.value = true
}

function back() {
  const last = undo.value.pop()
  if (!last) return
  data.set(last)
  draw()
}

function spot(e: PointerEvent) {
  const box = canvas.value!.getBoundingClientRect()
  const x = Math.floor(((e.clientX - box.left) / box.width) * width)
  const y = Math.floor(((e.clientY - box.top) / box.height) * height)
  return x >= 0 && y >= 0 && x < width && y < height ? { x, y } : null
}

let stroke = false

function touch(at: { x: number; y: number }) {
  paint(data, width, at.x, at.y, tool.value === 'eraser' ? CLEAR : color.value)
  draw()
}

function down(e: PointerEvent) {
  const at = spot(e)
  if (!at) return
  if (tool.value === 'pick') {
    const found = pixelAt(data, width, at.x, at.y)
    if (found[3]) color.value = [found[0], found[1], found[2], 255]
    tool.value = found[3] ? 'pencil' : 'eraser'
    return
  }
  remember()
  if (tool.value === 'fill') {
    fill(data, width, height, at.x, at.y, color.value)
    return draw()
  }
  stroke = true
  canvas.value!.setPointerCapture(e.pointerId)
  touch(at)
}

function move(e: PointerEvent) {
  const at = stroke ? spot(e) : null
  if (at) touch(at)
}

function flip() {
  remember()
  flipAcross(data, width, height)
  draw()
}

function wipe() {
  remember()
  data.fill(0)
  draw()
}

function keys(e: KeyboardEvent) {
  if ((e.metaKey || e.ctrlKey) && e.key.toLowerCase() === 'z') {
    e.preventDefault()
    back()
  }
}

const saving = autosave(() => emit('save', new ImageData(new Uint8ClampedArray(data), width, height)))

function done() {
  saving.now()
  emit('done')
}

defineExpose({ flush: saving.now })

onMounted(draw)
watch(() => props.pixels, () => draw())
</script>

<template>
  <div class="flex flex-wrap items-start gap-5" tabindex="-1" @keydown="keys">
    <div
      class="relative shrink-0 border border-border"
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
        @pointerup="stroke = false"
        @pointercancel="stroke = false"
      />
      <div class="pointer-events-none absolute inset-0" :style="gridStyle" />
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
        <Button size="sm" variant="outline" @click="flip"><FlipHorizontal2 class="h-3.5 w-3.5" />{{ $t('make.flip') }}</Button>
        <Button size="sm" variant="outline" @click="wipe"><Trash2 class="h-3.5 w-3.5" />{{ $t('make.wipe') }}</Button>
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
