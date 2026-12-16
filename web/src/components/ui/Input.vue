<script setup lang="ts">
import { nextTick, onMounted, ref } from 'vue'
import { cn } from '@/lib/utils'

const props = defineProps<{
  /** Puts the cursor here when it appears. The plain attribute does nothing for a box added after the page loaded. */
  autofocus?: boolean
  class?: string
  modelValue?: string
  type?: string
  placeholder?: string
}>()

defineEmits<{ 'update:modelValue': [value: string] }>()

const box = ref<HTMLInputElement>()
onMounted(() => {
  // What is already in the box is selected, so typing replaces a suggested name.
  if (props.autofocus) {
    nextTick(() => {
      box.value?.focus()
      box.value?.select()
    })
  }
})
</script>

<template>
  <input
    ref="box"
    :type="type ?? 'text'"
    :value="modelValue"
    :placeholder="placeholder"
    :class="cn(
      'flex h-10 w-full rounded-md border border-input bg-background px-3 py-2 text-sm text-foreground placeholder:text-muted-foreground focus-visible:outline-none focus-visible:ring-2 focus-visible:ring-ring',
      $props.class,
    )"
    @input="$emit('update:modelValue', ($event.target as HTMLInputElement).value)"
  />
</template>
