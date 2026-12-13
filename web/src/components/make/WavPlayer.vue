<script setup lang="ts">
import { onBeforeUnmount, ref, watch } from 'vue'
import { Pause, Play, Repeat } from 'lucide-vue-next'

const props = defineProps<{ src: string; volume?: number; rate?: number }>()

const audio = new Audio()
const playing = ref(false)
const looping = ref(false)
const at = ref(0)
const length = ref(0)
let frame = 0

function tick() {
  at.value = audio.currentTime
  if (playing.value) frame = requestAnimationFrame(tick)
}

audio.addEventListener('loadedmetadata', () => { length.value = Number.isFinite(audio.duration) ? audio.duration : 0 })
audio.addEventListener('play', () => { playing.value = true; tick() })
audio.addEventListener('pause', () => { playing.value = false })
audio.addEventListener('ended', () => { playing.value = false; at.value = 0 })

watch(() => props.src, src => {
  audio.pause()
  audio.src = src
  at.value = 0
}, { immediate: true })
watch(looping, on => { audio.loop = on })
// Heard the way the code beside it would play it: a pitch change is a speed change, as in the engine.
watch(() => [props.volume, props.rate, props.src], () => {
  audio.volume = Math.max(0, Math.min(1, props.volume ?? 1))
  audio.preservesPitch = false
  audio.playbackRate = props.rate ?? 1
}, { immediate: true })

function toggle() {
  if (playing.value) audio.pause()
  else audio.play().catch(() => {})
}

function seek(e: PointerEvent) {
  const box = (e.currentTarget as HTMLElement).getBoundingClientRect()
  if (!length.value) return
  audio.currentTime = Math.max(0, Math.min(1, (e.clientX - box.left) / box.width)) * length.value
  at.value = audio.currentTime
}

function clock(seconds: number) {
  return `${Math.floor(seconds / 60)}:${(seconds % 60).toFixed(1).padStart(4, '0')}`
}

onBeforeUnmount(() => {
  cancelAnimationFrame(frame)
  audio.pause()
  audio.removeAttribute('src')
})
</script>

<template>
  <div class="flex w-full max-w-md items-center gap-3 rounded-xl border border-border bg-card px-3 py-2.5">
    <button
      type="button"
      class="grid h-10 w-10 shrink-0 place-items-center rounded-full bg-accent text-accent-foreground cursor-pointer transition-transform hover:bg-accent-light active:scale-95 focus-visible:outline-none focus-visible:ring-2 focus-visible:ring-ring focus-visible:ring-offset-2 focus-visible:ring-offset-background"
      :aria-label="playing ? $t('make.pauseSound') : $t('make.playSound')"
      @click="toggle"
    >
      <Pause v-if="playing" class="h-4 w-4" /><Play v-else class="h-4 w-4 translate-x-px" />
    </button>
    <div
      class="relative h-8 flex-1 cursor-pointer touch-none"
      role="slider"
      :aria-valuemin="0"
      :aria-valuemax="length"
      :aria-valuenow="at"
      @pointerdown="seek"
    >
      <div class="absolute inset-x-0 top-1/2 h-1.5 -translate-y-1/2 rounded-full bg-muted" />
      <div class="absolute left-0 top-1/2 h-1.5 -translate-y-1/2 rounded-full bg-accent" :style="{ width: `${length ? (at / length) * 100 : 0}%` }" />
    </div>
    <span class="shrink-0 font-mono text-xs tabular-nums text-muted-foreground">{{ clock(at) }} / {{ clock(length) }}</span>
    <button
      type="button"
      class="grid h-8 w-8 shrink-0 place-items-center rounded-lg cursor-pointer transition-colors"
      :class="looping ? 'bg-border text-foreground' : 'text-muted-foreground hover:text-foreground'"
      :aria-label="$t('make.soundLoop')"
      :aria-pressed="looping"
      :title="$t('make.soundLoop')"
      @click="looping = !looping"
    >
      <Repeat class="h-4 w-4" />
    </button>
  </div>
</template>
