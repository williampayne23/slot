<script setup lang="ts">
import { computed, onBeforeUnmount, onMounted, reactive, ref, watch } from 'vue'
import { CELL, PALETTE, type Region } from '@/lib/sprites'
import { BUTTONS, PLAIN_MUSIC, PLAIN_SOUND, PLAIN_SPRITE, animatable, animationCode, musicCode, soundCode, spriteCode } from '@/lib/snippets'
import CodeSnippet from '@/components/make/CodeSnippet.vue'
import { RotateCcw } from 'lucide-vue-next'

/** How to use one asset: the code for it, and the choices that change the code. */
const props = defineProps<{
  sprite?: { region: Region; cols: number; sheet: string | null }
  sound?: string
  music?: string
}>()
const emit = defineEmits<{ hear: [how: { volume: number; pitch: number }] }>()

const draw = reactive({ ...PLAIN_SPRITE })
const play = reactive({ ...PLAIN_SOUND })
const tune = reactive({ ...PLAIN_MUSIC })

/** A row of squares can be one wide sprite or the frames of an animation. */
const asFrames = ref(false)
const fps = ref(8)
const canAnimate = computed(() => !!props.sprite && animatable(props.sprite.region))
const animating = computed(() => canAnimate.value && asFrames.value)
const frame = ref(0)

const code = computed(() => {
  if (props.sprite && animating.value) return animationCode(props.sprite.region, props.sprite.cols, fps.value, draw)
  if (props.sprite) return spriteCode(props.sprite.region, props.sprite.cols, draw)
  if (props.sound !== undefined) return soundCode(props.sound, play)
  return musicCode(props.music ?? '', tune)
})

const changed = computed(() => {
  const [now, plain] = props.sprite ? [draw, PLAIN_SPRITE] : props.sound !== undefined ? [play, PLAIN_SOUND] : [tune, PLAIN_MUSIC]
  return JSON.stringify(now) !== JSON.stringify(plain)
})

function reset() {
  Object.assign(draw, PLAIN_SPRITE)
  Object.assign(play, PLAIN_SOUND)
  Object.assign(tune, PLAIN_MUSIC)
}

watch(() => [play.volume, play.pitch, tune.volume, tune.pitch, props.sound], () => {
  const from = props.sound !== undefined ? play : tune
  emit('hear', { volume: from.volume, pitch: from.pitch })
}, { immediate: true })

// The sprite as the code would draw it.
const ZOOM = 4
const preview = ref<HTMLCanvasElement>()
let sheet: HTMLImageElement | null = null

function paint() {
  const canvas = preview.value
  const s = props.sprite
  if (!canvas || !s) return
  const w = animating.value ? CELL : s.region.cols * CELL
  const h = s.region.rows * CELL
  const zoomed = animating.value ? 1 : draw.scale
  const left = (s.region.col + (animating.value ? frame.value % s.region.cols : 0)) * CELL
  const side = Math.ceil(Math.hypot(w, h) * zoomed) + 4
  canvas.width = canvas.height = side
  canvas.style.width = canvas.style.height = `${side * ZOOM}px`
  const ctx = canvas.getContext('2d')!
  ctx.clearRect(0, 0, side, side)
  if (!sheet?.complete || !sheet.naturalWidth) return
  // Tinted on its own first: the tint multiplies the sprite and keeps its outline.
  const own = document.createElement('canvas')
  own.width = w
  own.height = h
  const o = own.getContext('2d')!
  o.drawImage(sheet, left, s.region.row * CELL, w, h, 0, 0, w, h)
  const tint = PALETTE.find(c => c.name === draw.tint)
  if (tint) {
    o.globalCompositeOperation = 'multiply'
    o.fillStyle = `rgb(${tint.rgb.join(',')})`
    o.fillRect(0, 0, w, h)
    o.globalCompositeOperation = 'destination-in'
    o.drawImage(sheet, left, s.region.row * CELL, w, h, 0, 0, w, h)
  }
  ctx.imageSmoothingEnabled = false
  ctx.globalAlpha = draw.alpha
  ctx.translate(side / 2, side / 2)
  ctx.rotate((draw.turn * Math.PI) / 180)
  ctx.scale((draw.flipX ? -1 : 1) * zoomed, (draw.flipY ? -1 : 1) * zoomed)
  ctx.drawImage(own, -w / 2, -h / 2)
}

watch(() => props.sprite?.sheet, url => {
  sheet = null
  if (!url) return paint()
  const img = new Image()
  img.onload = paint
  img.src = url
  sheet = img
}, { immediate: true })
watch([draw, () => props.sprite?.region, animating, frame], paint, { deep: true })
onMounted(paint)

let ticker: ReturnType<typeof setInterval> | undefined
watch([animating, fps], () => {
  clearInterval(ticker)
  frame.value = 0
  if (animating.value) ticker = setInterval(() => { frame.value++ }, 1000 / fps.value)
}, { immediate: true })
onBeforeUnmount(() => clearInterval(ticker))

const field = 'h-8 rounded-md border border-input bg-background px-2 text-sm text-foreground'
const label = 'flex items-center gap-2 text-xs text-muted-foreground'
</script>

<template>
  <div class="max-w-3xl space-y-3">
    <CodeSnippet :code="code" />

    <div v-if="canAnimate" class="flex flex-wrap items-center gap-3">
      <div class="inline-flex rounded-lg border border-border p-0.5 text-xs font-medium">
        <button
          v-for="frames in [false, true]"
          :key="String(frames)"
          type="button"
          class="rounded-md px-2.5 py-1 cursor-pointer transition-colors"
          :class="asFrames === frames ? 'bg-border text-foreground' : 'text-muted-foreground hover:text-foreground'"
          :aria-pressed="asFrames === frames"
          @click="asFrames = frames"
        >{{ $t(frames ? 'make.use.asFrames' : 'make.use.asOne', { n: sprite!.region.cols }) }}</button>
      </div>
      <label v-if="animating" :class="label">
        {{ $t('make.use.speed') }}
        <input v-model.number="fps" type="range" min="1" max="24" class="w-28 accent-white" />
        <span class="w-20 font-mono">{{ $t('make.use.fps', { n: fps }) }}</span>
      </label>
    </div>

    <div v-if="sprite" class="flex flex-wrap items-start gap-4">
      <canvas ref="preview" class="shrink-0 rounded-md border border-border bg-surface-sunken" style="image-rendering: pixelated" :aria-label="$t('make.use.preview')" />
      <div class="flex min-w-0 flex-1 flex-wrap items-center gap-x-4 gap-y-2">
        <label :class="label">x <input v-model="draw.x" :class="[field, 'w-24 font-mono']" spellcheck="false" /></label>
        <label :class="label">y <input v-model="draw.y" :class="[field, 'w-24 font-mono']" spellcheck="false" /></label>
        <label :class="label"><input v-model="draw.flipX" type="checkbox" class="accent-white" />{{ $t('make.use.flipX') }}</label>
        <label :class="label"><input v-model="draw.flipY" type="checkbox" class="accent-white" />{{ $t('make.use.flipY') }}</label>
        <label :class="label">
          {{ $t('make.use.turn') }}
          <input v-model.number="draw.turn" type="range" min="0" max="345" step="15" class="w-24 accent-white" />
          <span class="w-9 font-mono">{{ draw.turn }}°</span>
        </label>
        <label v-if="!animating" :class="label">
          {{ $t('make.use.size') }}
          <select v-model.number="draw.scale" :class="field">
            <option v-for="n in [1, 2, 3, 4]" :key="n" :value="n">×{{ n }}</option>
          </select>
        </label>
        <label :class="label">
          {{ $t('make.use.tint') }}
          <select v-model="draw.tint" :class="field">
            <option value="">{{ $t('make.use.noTint') }}</option>
            <option v-for="c in PALETTE" :key="c.name" :value="c.name">{{ c.name.toLowerCase().replace('_', ' ') }}</option>
          </select>
        </label>
        <label :class="label">
          {{ $t('make.use.alpha') }}
          <input v-model.number="draw.alpha" type="range" min="0" max="1" step="0.05" class="w-24 accent-white" />
          <span class="w-8 font-mono">{{ draw.alpha }}</span>
        </label>
      </div>
    </div>

    <div v-else class="flex flex-wrap items-center gap-x-4 gap-y-2">
      <label v-if="sound !== undefined" :class="label">
        {{ $t('make.use.when') }}
        <select v-model="play.when" :class="field">
          <option value="">{{ $t('make.use.whenever') }}</option>
          <option v-for="b in BUTTONS" :key="b" :value="b">{{ $t('make.use.pressed', { button: b }) }}</option>
        </select>
      </label>
      <label v-else :class="label"><input v-model="tune.loop" type="checkbox" class="accent-white" />{{ $t('make.use.loop') }}</label>
      <template v-for="how in [sound !== undefined ? play : tune]" :key="0">
        <label :class="label">
          {{ $t('make.use.volume') }}
          <input v-model.number="how.volume" type="range" min="0" max="1" step="0.05" class="w-24 accent-white" />
          <span class="w-8 font-mono">{{ how.volume }}</span>
        </label>
        <label :class="label">
          {{ $t('make.use.pitch') }}
          <input v-model.number="how.pitch" type="range" min="0.5" max="2" step="0.05" class="w-24 accent-white" />
          <span class="w-8 font-mono">{{ how.pitch }}</span>
        </label>
        <label :class="label">
          {{ $t('make.use.pan') }}
          <input v-model.number="how.pan" type="range" min="-1" max="1" step="0.25" class="w-24 accent-white" />
          <span class="w-9 font-mono">{{ how.pan }}</span>
        </label>
      </template>
    </div>

    <div class="flex items-center gap-3 text-xs text-muted-foreground">
      <span class="flex-1">{{ $t(animating ? 'make.use.framesWhere' : sprite ? 'make.use.spriteWhere' : sound !== undefined ? 'make.use.soundWhere' : 'make.use.musicWhere') }}</span>
      <button v-if="changed" type="button" class="inline-flex items-center gap-1 cursor-pointer hover:text-foreground" @click="reset"><RotateCcw class="h-3 w-3" />{{ $t('make.use.reset') }}</button>
    </div>
  </div>
</template>
