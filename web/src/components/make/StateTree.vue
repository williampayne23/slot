<script lang="ts">
import { computed, inject, nextTick, ref, type InjectionKey } from 'vue'
import { ChevronRight, Copy, Save } from 'lucide-vue-next'
import { isNote, typed } from '@/lib/stateFile'

export type StatePath = (string | number)[]
/** What the panel that holds the tree does when a value is changed or a part is to be saved. */
export const STATE_ACTIONS: InjectionKey<{ /** `back` hands the keys back to the game afterwards: the change was finished from the keyboard or with one click. */
  set: (path: StatePath, value: unknown, back: boolean) => void; save: (path: StatePath) => void
  copy: (path: StatePath) => void
}> = Symbol('state-actions')
</script>

<script setup lang="ts">
/** One value of a running game's State and everything inside it, opened a level at a time. */
defineOptions({ name: 'StateTree' })
const props = defineProps<{
  name?: string
  value: unknown
  path?: StatePath
  /** Only to be looked at: a value the game printed, which is no longer part of it to change. */
  fixed?: boolean
  /** Starts closed, to be opened if it is wanted. */
  shut?: boolean
}>()
const held = inject(STATE_ACTIONS, null)
const actions = computed(() => (props.fixed ? null : held))

const path = computed(() => props.path ?? [])
const open = ref(path.value.length < 1 && !props.shut)
const plain = (v: unknown) => v === null || typeof v !== 'object'
const inside = computed<[string, unknown, string | number][]>(() => {
  const v = props.value
  if (Array.isArray(v)) return v.map((item, i) => [String(i + 1), item, i + 1])
  return v && typeof v === 'object' ? Object.entries(v).map(([key, item]) => [key, item, key]) : []
})
/** A list of plain values short enough to read on one line, such as a row of a map. */
const row = computed(() => Array.isArray(props.value) && props.value.every(plain) && JSON.stringify(props.value).length <= 80)
const shown = (v: unknown) => (typeof v === 'string' && !isNote(v) ? JSON.stringify(v) : v === null ? 'nil' : String(v))
const tint = (v: unknown) =>
  typeof v === 'number' ? 'text-amber-300' : isNote(v) ? 'text-muted-foreground italic' : typeof v === 'string' ? 'text-emerald-300' : typeof v === 'boolean' ? 'text-sky-300' : 'text-muted-foreground'
const count = computed(() => (Array.isArray(props.value) ? `[${inside.value.length}]` : `{${inside.value.length}}`))

// Changing a value: click it, type, Enter. The game is told, and shows the change when it next reports.
const editing = ref<{ at: StatePath; was: unknown; text: string } | null>(null)
const box = ref<HTMLInputElement | HTMLInputElement[]>()
const same = (a: StatePath, b: StatePath) => a.length === b.length && a.every((step, i) => step === b[i])

function edit(at: StatePath, was: unknown) {
  if (!actions.value || isNote(was)) return
  if (typeof was === 'boolean') return actions.value.set(at, !was, true)
  editing.value = { at, was, text: typeof was === 'string' ? was : was === null ? '' : String(was) }
  nextTick(() => {
    const input = Array.isArray(box.value) ? box.value[0] : box.value
    input?.focus()
    input?.select()
  })
}

/** Makes the change. Leaving the box by clicking elsewhere keeps the keys where the click put them. */
function commit(back: boolean) {
  const e = editing.value
  editing.value = null
  if (e) actions.value?.set(e.at, typed(e.text, e.was), back)
}
</script>

<template>
  <div v-if="plain(value) || row" class="flex gap-1.5 pl-4">
    <span v-if="name !== undefined" class="shrink-0 text-foreground">{{ name }}:</span>
    <span v-if="row" class="min-w-0 break-words">
      <span class="text-muted-foreground">[</span><template v-for="(item, i) in (value as unknown[])" :key="i"><input
        v-if="editing && same(editing.at, [...path, i + 1])"
        ref="box"
        v-model="editing.text"
        class="w-12 rounded border border-primary bg-background px-1 text-foreground outline-none"
        @keydown.enter.prevent="commit(true)"
        @keydown.esc.prevent="editing = null"
        @keydown.stop
        @blur="commit(false)"
      /><span v-else class="rounded" :class="[tint(item), actions ? 'cursor-text hover:bg-border' : '']" :title="actions ? $t('make.stateEdit') : undefined" @click="edit([...path, i + 1], item)">{{ shown(item) }}</span><span v-if="i < (value as unknown[]).length - 1" class="text-muted-foreground">, </span></template><span class="text-muted-foreground">]</span>
    </span>
    <input
      v-else-if="editing"
      ref="box"
      v-model="editing.text"
      class="min-w-0 flex-1 rounded border border-primary bg-background px-1 text-foreground outline-none"
      @keydown.enter.prevent="commit(true)"
      @keydown.esc.prevent="editing = null"
      @keydown.stop
      @blur="commit(false)"
    />
    <span v-else class="min-w-0 break-words rounded" :class="[tint(value), actions && !isNote(value) ? 'cursor-text hover:bg-border' : '']" :title="actions && !isNote(value) ? $t('make.stateEdit') : undefined" @click="edit(path, value)">{{ shown(value) }}</span>
  </div>
  <div v-else>
    <div class="group flex items-center hover:bg-border/40">
      <button type="button" class="flex min-w-0 flex-1 items-center gap-0.5 text-left cursor-pointer" :aria-expanded="open" @click="open = !open">
        <ChevronRight class="h-3.5 w-3.5 shrink-0 text-muted-foreground transition-transform" :class="open ? 'rotate-90' : ''" />
        <span class="text-foreground">{{ name ?? 'State' }}</span>
        <span class="ml-1 text-muted-foreground">{{ count }}</span>
      </button>
      <button
        v-if="actions"
        type="button"
        class="rounded p-0.5 text-muted-foreground opacity-0 cursor-pointer hover:text-foreground focus:opacity-100 group-hover:opacity-100"
        :title="$t('make.stateCopy', { name: name ?? 'State' })"
        :aria-label="$t('make.stateCopy', { name: name ?? 'State' })"
        @click="actions.copy(path)"
      >
        <Copy class="h-3.5 w-3.5" />
      </button>
      <button
        v-if="actions"
        type="button"
        class="mr-1 rounded p-0.5 text-muted-foreground opacity-0 cursor-pointer hover:text-foreground focus:opacity-100 group-hover:opacity-100"
        :title="$t('make.stateSave', { name: name ?? 'State' })"
        :aria-label="$t('make.stateSave', { name: name ?? 'State' })"
        @click="actions.save(path)"
      >
        <Save class="h-3.5 w-3.5" />
      </button>
    </div>
    <div v-if="open" class="ml-1.5 border-l border-border pl-1">
      <StateTree v-for="[key, item, step] in inside" :key="key" :name="key" :value="item" :path="[...path, step]" :fixed="fixed" />
    </div>
  </div>
</template>
