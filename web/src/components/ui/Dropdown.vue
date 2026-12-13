<script setup lang="ts">
import { ref, onMounted, onUnmounted, type Component } from 'vue'
import { ChevronDown } from 'lucide-vue-next'
import Button from '@/components/ui/Button.vue'

export interface DropdownItem {
  label: string
  icon?: Component
  danger?: boolean
  /** Starts a new group: a line is drawn above it. */
  divided?: boolean
  onSelect: () => void
}

const props = defineProps<{
  items: DropdownItem[]
  /** Always a menu, even for one item. */
  menu?: boolean
  size?: 'default' | 'sm'
  /** Which edge of the button the menu lines up with. */
  align?: 'left' | 'right'
  solid?: boolean
}>()

const open = ref(false)
const containerRef = ref<HTMLElement | null>(null)

function toggle() {
  open.value = !open.value
}

function select(item: DropdownItem) {
  item.onSelect()
  open.value = false
}

function onOutsideClick(e: MouseEvent) {
  if (containerRef.value && !containerRef.value.contains(e.target as Node)) {
    open.value = false
  }
}

function onKeydown(e: KeyboardEvent) {
  if (e.key === 'Escape') {
    open.value = false
  }
}

onMounted(() => {
  document.addEventListener('mousedown', onOutsideClick)
  document.addEventListener('keydown', onKeydown)
})

onUnmounted(() => {
  document.removeEventListener('mousedown', onOutsideClick)
  document.removeEventListener('keydown', onKeydown)
})
</script>

<template>
  <div ref="containerRef" class="relative inline-block">
    <Button
      v-if="items.length === 1 && !menu"
      variant="outline"
      :class="items[0]!.danger ? 'text-destructive' : 'text-foreground'"
      @click="items[0]!.onSelect()"
    >
      <component :is="items[0]!.icon" v-if="items[0]!.icon" class="h-4 w-4 shrink-0" />
      {{ items[0]!.label }}
    </Button>

    <template v-else>
      <Button :variant="solid ? 'default' : 'outline'" :size="size ?? 'default'" :aria-expanded="open" @click="toggle">
        <slot>
          {{ $t('dialogs.actions') }}
          <ChevronDown class="h-4 w-4" />
        </slot>
      </Button>

      <div
        v-if="open"
        class="absolute top-full mt-1 z-50 min-w-44 max-h-[60vh] overflow-y-auto rounded-lg border border-border bg-card shadow-lg py-1"
        :class="align === 'left' ? 'left-0' : 'right-0'"
      >
        <button
          v-for="item in items"
          :key="item.label"
          type="button"
          class="w-full flex items-center gap-2 whitespace-nowrap px-3 py-2 text-sm text-left hover:bg-muted transition-colors duration-100 cursor-pointer"
          :class="item.danger ? 'text-destructive' : 'text-foreground'"
          @click="select(item)"
        >
          <component :is="item.icon" v-if="item.icon" class="h-4 w-4 shrink-0" />
          {{ item.label }}
        </button>
      </div>
    </template>
  </div>
</template>
