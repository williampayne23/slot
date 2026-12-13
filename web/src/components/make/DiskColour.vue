<script setup lang="ts">
import { onBeforeUnmount, onMounted, ref } from 'vue'
import { DISK_COLOURS } from '@/lib/disk'

/** The game's floppy disk, in its colour. Clicking it opens the colours it can be given. */
const props = defineProps<{ colour: string; chosen: boolean; busy?: boolean }>()
const emit = defineEmits<{ choose: [colour: string | null] }>()

const open = ref(false)
const root = ref<HTMLElement>()

function choose(colour: string | null) {
  emit('choose', colour)
  open.value = false
}

function outside(e: Event) {
  if (open.value && !root.value?.contains(e.target as Node)) open.value = false
}

function escape(e: KeyboardEvent) {
  if (e.key === 'Escape') open.value = false
}

onMounted(() => {
  document.addEventListener('pointerdown', outside)
  document.addEventListener('keydown', escape)
})
onBeforeUnmount(() => {
  document.removeEventListener('pointerdown', outside)
  document.removeEventListener('keydown', escape)
})
</script>

<template>
  <div ref="root" class="relative shrink-0">
    <button
      type="button"
      class="grid h-9 w-9 place-items-center rounded-lg hover:bg-muted cursor-pointer"
      :title="$t('make.disk.title')"
      :aria-label="$t('make.disk.title')"
      aria-haspopup="dialog"
      :aria-expanded="open"
      @click="open = !open"
    >
      <!-- A 3.5 inch floppy: the body in the game's colour, a metal shutter and a paper label. -->
      <svg viewBox="0 0 20 20" class="h-5 w-5" aria-hidden="true">
        <path d="M2 3a1 1 0 0 1 1-1h12.5L18 4.5V17a1 1 0 0 1-1 1H3a1 1 0 0 1-1-1z" :fill="props.colour" stroke="rgba(255,255,255,0.35)" stroke-width="0.6" />
        <rect x="6" y="2.3" width="8" height="5" rx="0.5" fill="#c9ccd1" />
        <rect x="11" y="3.2" width="1.8" height="3.2" fill="#3a3d44" />
        <rect x="4.5" y="10" width="11" height="7.7" rx="0.6" fill="#f1efe8" />
      </svg>
    </button>
    <div v-if="open" role="dialog" :aria-label="$t('make.disk.title')" class="absolute right-0 top-full z-30 mt-1 w-52 space-y-3 rounded-lg border border-border bg-card p-3 shadow-lg">
      <p class="text-xs text-muted-foreground">{{ $t('make.disk.hint') }}</p>
      <div class="grid grid-cols-4 gap-2">
        <button
          v-for="c in DISK_COLOURS"
          :key="c"
          type="button"
          class="h-8 rounded-md border cursor-pointer disabled:opacity-50"
          :class="chosen && c === colour ? 'border-foreground ring-2 ring-primary' : 'border-border'"
          :style="{ background: c }"
          :disabled="busy"
          :aria-label="c"
          :aria-pressed="chosen && c === colour"
          @click="choose(c)"
        />
      </div>
      <label class="flex items-center gap-2 text-sm">
        <input type="color" :value="colour" :disabled="busy" class="h-8 w-10 cursor-pointer rounded border border-border bg-transparent" @change="choose(($event.target as HTMLInputElement).value)">
        {{ $t('make.disk.any') }}
      </label>
      <button type="button" class="w-full rounded-md border border-border px-2 py-1.5 text-sm cursor-pointer hover:bg-muted disabled:opacity-50" :disabled="busy || !chosen" @click="choose(null)">{{ $t('make.disk.auto') }}</button>
    </div>
  </div>
</template>
