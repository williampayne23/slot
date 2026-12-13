<script setup lang="ts">
import { nextTick, onMounted, onUnmounted, ref } from 'vue'
import type { DropdownItem } from '@/components/ui/Dropdown.vue'

/** A menu that opens where it was asked for: at the pointer, or under a button. */
const props = defineProps<{ items: DropdownItem[]; x: number; y: number }>()
const emit = defineEmits<{ close: [] }>()

const panel = ref<HTMLElement>()
const at = ref({ left: props.x, top: props.y })

function outside(e: MouseEvent) {
  if (panel.value && !panel.value.contains(e.target as Node)) emit('close')
}
function keys(e: KeyboardEvent) {
  if (e.key === 'Escape') emit('close')
}

onMounted(async () => {
  document.addEventListener('mousedown', outside, true)
  document.addEventListener('keydown', keys)
  await nextTick()
  // Kept on the screen when it opens near an edge.
  const box = panel.value!.getBoundingClientRect()
  at.value = {
    left: Math.max(4, Math.min(props.x, window.innerWidth - box.width - 4)),
    top: Math.max(4, Math.min(props.y, window.innerHeight - box.height - 4)),
  }
  panel.value!.querySelector('button')?.focus()
})
onUnmounted(() => {
  document.removeEventListener('mousedown', outside, true)
  document.removeEventListener('keydown', keys)
})

function select(item: DropdownItem) {
  emit('close')
  item.onSelect()
}
</script>

<template>
  <div
    ref="panel"
    role="menu"
    class="fixed z-50 min-w-44 rounded-lg border border-border bg-card py-1 shadow-lg"
    :style="{ left: `${at.left}px`, top: `${at.top}px` }"
    @contextmenu.prevent
  >
    <button
      v-for="item in items"
      :key="item.label"
      type="button"
      role="menuitem"
      class="flex w-full items-center gap-2 whitespace-nowrap px-3 py-2 text-left text-sm cursor-pointer transition-colors duration-100 hover:bg-muted focus-visible:bg-muted focus-visible:outline-none"
      :class="[item.danger ? 'text-destructive' : 'text-foreground', item.divided ? 'mt-1 border-t border-border pt-2.5' : '']"
      @click="select(item)"
    >
      <component :is="item.icon" v-if="item.icon" class="h-4 w-4 shrink-0" />
      {{ item.label }}
    </button>
  </div>
</template>
