<script setup lang="ts">
import { computed, ref } from 'vue'
import { StreamLanguage } from '@codemirror/language'
import { lua } from '@codemirror/legacy-modes/mode/lua'
import { classHighlighter, highlightTree } from '@lezer/highlight'
import { Check, Copy } from 'lucide-vue-next'

const props = defineProps<{ code: string }>()

const LUA = StreamLanguage.define(lua)

/** The code as runs of text, each with the highlighter's classes for it. */
const runs = computed(() => {
  const out: { text: string; cls: string }[] = []
  let at = 0
  highlightTree(LUA.parser.parse(props.code), classHighlighter, (from, to, cls) => {
    if (from > at) out.push({ text: props.code.slice(at, from), cls: '' })
    out.push({ text: props.code.slice(from, to), cls })
    at = to
  })
  if (at < props.code.length) out.push({ text: props.code.slice(at), cls: '' })
  return out
})

const copied = ref(false)
let timer: ReturnType<typeof setTimeout> | undefined

async function copy() {
  try {
    await navigator.clipboard.writeText(props.code)
  } catch {
    // The handheld serves the page over plain http, where the clipboard API is not offered.
    const area = document.createElement('textarea')
    area.value = props.code
    area.style.position = 'fixed'
    area.style.opacity = '0'
    document.body.appendChild(area)
    area.select()
    document.execCommand('copy')
    area.remove()
  }
  copied.value = true
  clearTimeout(timer)
  timer = setTimeout(() => { copied.value = false }, 1500)
}
</script>

<template>
  <div class="snippet flex items-start gap-2 rounded-lg border border-border bg-surface-sunken py-2 pl-3 pr-2">
    <pre class="min-w-0 flex-1 overflow-x-auto py-1 font-mono text-sm leading-relaxed"><code><span v-for="(run, i) in runs" :key="i" :class="run.cls">{{ run.text }}</span></code></pre>
    <button
      type="button"
      class="inline-flex shrink-0 items-center gap-1.5 rounded-md border border-border px-2 py-1 text-xs font-medium text-muted-foreground cursor-pointer transition-colors hover:text-foreground"
      @click="copy"
    >
      <Check v-if="copied" class="h-3.5 w-3.5 text-emerald-400" /><Copy v-else class="h-3.5 w-3.5" />
      <span aria-live="polite">{{ copied ? $t('make.copied') : $t('make.copy') }}</span>
    </button>
  </div>
</template>

<style scoped>
/* The colours of the editor's theme, so a snippet reads the same as the code it goes into. */
.snippet pre { color: #abb2bf; }
.snippet :deep(.tok-keyword) { color: #c678dd; }
.snippet :deep(.tok-string) { color: #98c379; }
.snippet :deep(.tok-number), .snippet :deep(.tok-bool), .snippet :deep(.tok-atom) { color: #d19a66; }
.snippet :deep(.tok-variableName), .snippet :deep(.tok-propertyName) { color: #e06c75; }
.snippet :deep(.tok-comment) { color: #7d8799; }
.snippet :deep(.tok-operator) { color: #56b6c2; }
</style>
