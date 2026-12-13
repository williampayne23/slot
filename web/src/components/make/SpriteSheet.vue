<script setup lang="ts">
import { computed, onBeforeUnmount, onMounted, ref, watch } from 'vue'
import { CELL, NEW_COLS, regionBetween, spriteNumber, type Region } from '@/lib/sprites'

const props = defineProps<{ src: string | null; selected: Region | null }>()
const emit = defineEmits<{ 'update:selected': [region: Region | null]; cols: [count: number] }>()

const ZOOM = 3
const size = ref({ width: NEW_COLS * CELL, height: CELL })

watch(() => props.src, src => {
  if (!src) size.value = { width: NEW_COLS * CELL, height: CELL }
}, { immediate: true })

const cols = computed(() => Math.max(1, Math.floor(size.value.width / CELL)))
watch(cols, n => emit('cols', n), { immediate: true })
// Spare rows below, so there is always room to pick out a new sprite, a tall one included.
const SPARE_ROWS = 4
const rows = computed(() => Math.max(1, Math.floor(size.value.height / CELL)) + SPARE_ROWS)
const cells = computed(() =>
  Array.from({ length: cols.value * rows.value }, (_, i) => ({ col: i % cols.value, row: Math.floor(i / cols.value) })),
)

function loaded(e: Event) {
  const img = e.target as HTMLImageElement
  size.value = { width: img.naturalWidth, height: img.naturalHeight }
}

let anchor: { col: number; row: number } | null = null

function down(cell: { col: number; row: number }) {
  const s = props.selected
  const again = s && s.cols === 1 && s.rows === 1 && s.col === cell.col && s.row === cell.row
  anchor = again ? null : cell
  emit('update:selected', again ? null : regionBetween(cell, cell))
}

function over(cell: { col: number; row: number }) {
  if (anchor) emit('update:selected', regionBetween(anchor, cell))
}

function up() {
  anchor = null
}

onMounted(() => window.addEventListener('pointerup', up))
onBeforeUnmount(() => window.removeEventListener('pointerup', up))

const box = computed(() => {
  const s = props.selected
  if (!s) return null
  const px = (n: number) => `${n * CELL * ZOOM}px`
  return { left: px(s.col), top: px(s.row), width: px(s.cols), height: px(s.rows) }
})
</script>

<template>
  <div
    class="relative select-none border border-border bg-surface-sunken touch-none"
    :style="{
      width: `${cols * CELL * ZOOM}px`,
      height: `${rows * CELL * ZOOM}px`,
      backgroundImage: 'repeating-conic-gradient(#2c2c33 0% 25%, #242429 0% 50%)',
      backgroundSize: `${CELL * ZOOM / 2}px ${CELL * ZOOM / 2}px`,
    }"
  >
    <img
      v-if="src"
      :src="src"
      alt=""
      draggable="false"
      class="absolute left-0 top-0 max-w-none"
      :style="{ width: `${size.width * ZOOM}px`, height: `${size.height * ZOOM}px`, imageRendering: 'pixelated' }"
      @load="loaded"
    />
    <div class="absolute inset-0 grid" :style="{ gridTemplateColumns: `repeat(${cols}, ${CELL * ZOOM}px)`, gridAutoRows: `${CELL * ZOOM}px` }">
      <button
        v-for="cell in cells"
        :key="`${cell.col},${cell.row}`"
        type="button"
        class="relative cursor-pointer outline outline-1 -outline-offset-1 outline-white/10 hover:outline-white/50"
        :aria-label="`Sprite ${spriteNumber(cell.col, cell.row, cols)}`"
        @pointerdown.prevent="down(cell)"
        @pointerenter="over(cell)"
      >
        <span class="absolute left-0.5 top-0 text-[9px] leading-3 text-white/60" style="text-shadow: 0 0 2px #000">{{ spriteNumber(cell.col, cell.row, cols) }}</span>
      </button>
    </div>
    <div v-if="box" class="pointer-events-none absolute outline outline-2 -outline-offset-1 outline-primary" :style="box" />
  </div>
</template>
