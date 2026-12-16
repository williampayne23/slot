<script setup lang="ts">
import { ref, watch } from 'vue'
import { MAIN, MUSIC, kindOf, sectionHome, sectionOf, type Row, type Section } from '@/lib/make'
import {
  Braces, ChevronDown, ChevronRight, File, FileCode, Folder, FolderOpen, Image, ListMusic, MoreHorizontal, Music, Plus,
} from 'lucide-vue-next'

/** A game's files in its five parts, each with its own way to make and add things. */
const props = defineProps<{
  parts: { section: Section; rows: Row[] }[]
  /** The file that is open. */
  open: string[] | null
  closed: ReadonlySet<string>
}>()
const emit = defineEmits<{
  pick: [path: string[]]
  toggle: [path: string[]]
  /** The plus of a part, with where on the screen its menu opens. */
  add: [section: Section, x: number, y: number]
  /** Asks for the menu of a row, at a place on the screen. */
  menu: [row: Row, x: number, y: number]
  /** Files from the computer dropped on a part or a folder in it. */
  drop: [files: FileList, section: Section, folder: string[]]
  /** One of the game's own files or folders dragged onto a part or a folder in it. */
  move: [from: string[], folder: string[]]
}>()

/** How a row being dragged is told apart from files dragged in from the computer. */
const OWN = 'application/x-slot-path'
const over = ref<string | null>(null)
const key = (path: string[]) => path.join('/')

/** The parts that are folded away, showing only their heading. */
const folded = ref(new Set<Section>())

function fold(section: Section, away = !folded.value.has(section)) {
  const next = new Set(folded.value)
  if (away) next.add(section)
  else next.delete(section)
  folded.value = next
}

// A file that gets opened is never left hidden in a folded part.
watch(() => props.open, open => {
  if (open) fold(sectionOf(open, false), false)
})
const fixed = (row: Row) => row.path.length === 1 && row.path[0] === MAIN

const ICONS = { code: FileCode, gfx: Image, sfx: Music, music: ListMusic, data: Braces }

function icon(row: Row) {
  const name = row.path[row.path.length - 1]!.toLowerCase()
  if (name.endsWith('.lua')) return FileCode
  if (name.endsWith('.json')) return Braces
  if (kindOf(name) === 'picture') return Image
  if (kindOf(name) === 'sound') return row.path[0] === MUSIC ? ListMusic : Music
  return File
}

function dragged(e: DragEvent, row: Row) {
  e.dataTransfer?.setData(OWN, JSON.stringify(row.path))
  if (e.dataTransfer) e.dataTransfer.effectAllowed = 'move'
}

function dropped(e: DragEvent, section: Section, folder: string[]) {
  over.value = null
  fold(section, false)
  const own = e.dataTransfer?.getData(OWN)
  if (own) emit('move', JSON.parse(own) as string[], folder)
  else if (e.dataTransfer?.files.length) emit('drop', e.dataTransfer.files, section, folder)
}

function under(e: MouseEvent): [number, number] {
  const box = (e.currentTarget as HTMLElement).getBoundingClientRect()
  return [box.left, box.bottom + 4]
}

function more(e: MouseEvent, row: Row) {
  const box = (e.currentTarget as HTMLElement).getBoundingClientRect()
  emit('menu', row, box.left, box.bottom + 4)
}

const tool = 'rounded-md p-1.5 text-muted-foreground hover:bg-muted hover:text-foreground cursor-pointer'
</script>

<template>
  <div class="space-y-3">
    <section v-for="part in parts" :key="part.section" :aria-label="$t(`make.part.${part.section}.name`)">
      <div
        class="flex items-center rounded-md pl-2"
        :class="over === `:${part.section}` ? 'outline-2 outline-dashed outline-primary -outline-offset-2' : ''"
        @dragover.prevent.stop="over = `:${part.section}`"
        @dragleave="over = null"
        @drop.prevent.stop="dropped($event, part.section, sectionHome(part.section))"
      >
        <button
          type="button"
          class="-ml-1 mr-auto flex min-w-0 flex-1 items-center gap-1.5 rounded-md py-1.5 pl-1 text-left cursor-pointer text-muted-foreground hover:text-foreground"
          :aria-expanded="!folded.has(part.section)"
          @click="fold(part.section)"
        >
          <ChevronRight v-if="folded.has(part.section)" class="h-3.5 w-3.5 shrink-0" />
          <ChevronDown v-else class="h-3.5 w-3.5 shrink-0" />
          <component :is="ICONS[part.section]" class="h-4 w-4 shrink-0" />
          <h2 class="text-sm font-semibold text-foreground">{{ $t(`make.part.${part.section}.name`) }}</h2>
        </button>
        <button
          type="button"
          :class="tool"
          :title="$t('make.addTo', { part: $t(`make.part.${part.section}.name`) })"
          :aria-label="$t('make.addTo', { part: $t(`make.part.${part.section}.name`) })"
          aria-haspopup="menu"
          @click.stop="fold(part.section, false); emit('add', part.section, ...under($event))"
        >
          <Plus class="h-4 w-4" />
        </button>
      </div>

      <ul v-show="!folded.has(part.section)" class="space-y-px" role="tree">
        <li
          v-for="row in part.rows"
          :key="key(row.path)"
          class="group flex items-center"
          role="treeitem"
          :aria-expanded="row.dir ? !closed.has(key(row.path)) : undefined"
          @contextmenu.prevent.stop="fixed(row) || emit('menu', row, $event.clientX, $event.clientY)"
        >
          <button
            type="button"
            class="flex flex-1 min-w-0 items-center gap-1.5 rounded-md py-1.5 pr-2 text-left text-sm cursor-pointer transition-colors"
            :class="[
              !row.dir && open && key(open) === key(row.path) ? 'bg-border text-foreground' : 'text-muted-foreground hover:text-foreground',
              over === key(row.path) ? 'outline-2 outline-dashed outline-primary -outline-offset-2' : '',
            ]"
            :style="{ paddingLeft: `${4 + (row.depth + 1) * 16}px` }"
            :draggable="!fixed(row)"
            @click="row.dir ? emit('toggle', row.path) : emit('pick', row.path)"
            @dragstart="dragged($event, row)"
            @dragover.prevent.stop="row.dir && (over = key(row.path))"
            @dragleave="over = null"
            @drop.prevent.stop="row.dir ? dropped($event, part.section, row.path) : undefined"
          >
            <template v-if="row.dir">
              <ChevronRight v-if="closed.has(key(row.path))" class="h-3.5 w-3.5 shrink-0" />
              <ChevronDown v-else class="h-3.5 w-3.5 shrink-0" />
              <Folder v-if="closed.has(key(row.path))" class="h-4 w-4 shrink-0" />
              <FolderOpen v-else class="h-4 w-4 shrink-0" />
            </template>
            <component :is="icon(row)" v-else class="ml-5 h-4 w-4 shrink-0" />
            <span class="truncate">{{ row.path[row.path.length - 1] }}</span>
          </button>
          <button
            v-if="!fixed(row)"
            type="button"
            class="rounded-md p-1.5 text-muted-foreground opacity-0 group-hover:opacity-100 focus-visible:opacity-100 hover:text-foreground cursor-pointer"
            :aria-label="$t('make.moreFor', { name: row.path[row.path.length - 1] })"
            aria-haspopup="menu"
            @click.stop="more($event, row)"
          >
            <MoreHorizontal class="h-4 w-4" />
          </button>
        </li>
      </ul>
    </section>
  </div>
</template>
