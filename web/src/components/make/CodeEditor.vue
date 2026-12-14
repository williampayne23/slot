<script lang="ts">
import { onBeforeUnmount, onMounted, ref, watch } from 'vue'
import { basicSetup } from 'codemirror'
import { EditorState, RangeSetBuilder, StateEffect } from '@codemirror/state'
import { Decoration, EditorView, ViewPlugin, WidgetType, hoverTooltip, keymap, type DecorationSet, type ViewUpdate } from '@codemirror/view'
import { historyField, indentWithTab, redo as redoChange, undo as undoChange } from '@codemirror/commands'
import { StreamLanguage, indentUnit } from '@codemirror/language'
import { lua } from '@codemirror/legacy-modes/mode/lua'
import { oneDark } from '@codemirror/theme-one-dark'
import {
  autocompletion, completeAnyWord, snippetCompletion, type Completion, type CompletionContext, type CompletionResult,
} from '@codemirror/autocomplete'
import { SNIPPETS, insertion, offer, signature, type Entry } from '@/lib/luaComplete'
import { coloursIn, exists, refAt, refsIn, type AssetRef, type Assets } from '@/lib/assetRefs'
import { CELL, PALETTE } from '@/lib/sprites'
import { useI18n } from 'vue-i18n'

/** JSON, with the names on the left of a colon coloured apart from the text on the right. */
const json = StreamLanguage.define<null>({
  name: 'json',
  startState: () => null,
  token(stream) {
    if (stream.eatSpace()) return null
    if (stream.match(/^"(?:[^"\\]|\\.)*"?/)) return stream.match(/^\s*:/, false) ? 'propertyName' : 'string'
    if (stream.match(/^-?\d+(?:\.\d+)?(?:[eE][+-]?\d+)?/)) return 'number'
    if (stream.match(/^(?:true|false)\b/)) return 'bool'
    if (stream.match(/^null\b/)) return 'null'
    stream.next()
    return null
  },
})

/**
 * Each file's editor as it was left, so its undo history is still there when you come back to
 * it. Kept only when the text is unchanged since: a file altered elsewhere starts afresh.
 */
const left = new Map<string, EditorState>()
</script>

<script setup lang="ts">
const props = defineProps<{ modelValue: string; file?: string; plain?: boolean; json?: boolean; assets?: Assets }>()
const emit = defineEmits<{ 'update:modelValue': [text: string]; save: []; run: []; jump: [ref: AssetRef] }>()
const { t } = useI18n()

const TYPES: Record<Entry['kind'], string> = {
  function: 'function', constant: 'constant', keyword: 'keyword', namespace: 'namespace',
}

function completion(e: Entry): Completion {
  const base = { label: e.name, type: TYPES[e.kind], detail: signature(e), info: e.info || undefined }
  return e.kind === 'function' ? snippetCompletion(insertion(e), base) : base
}

const SNIPPET_OPTIONS = SNIPPETS.map(s =>
  snippetCompletion(s.body, { label: s.name, type: 'text', detail: 'snippet', info: s.info, boost: -1 }),
)

function names(context: CompletionContext): CompletionResult | null {
  const line = context.state.doc.lineAt(context.pos)
  const before = context.state.sliceDoc(Math.max(0, line.from - 2000), context.pos)
  const offered = offer(before)
  if (!offered) return null
  return {
    from: context.pos - offered.back,
    options: [...offered.entries.map(completion), ...(offered.plain ? SNIPPET_OPTIONS : [])],
    validFor: offered.plain ? /^\w*$/ : /^[\w.]*$/,
  }
}

function ownWords(context: CompletionContext) {
  const word = context.matchBefore(/[\w.]+/)
  return word?.text.includes('.') ? null : completeAnyWord(context)
}

// The names and numbers in the code that stand for one of the game's files are links to it.
const NOTHING: Assets = { sounds: [], music: [], code: [], sheet: null }
const has = () => props.assets ?? NOTHING
const assetsChanged = StateEffect.define<null>()
const FOUND = Decoration.mark({ class: 'cm-asset' })
const MISSING = Decoration.mark({ class: 'cm-asset cm-asset-missing' })
const MOD = /Mac|iPhone|iPad/.test(navigator.platform) ? '⌘' : 'Ctrl'

function marks(doc: string): DecorationSet {
  const set = new RangeSetBuilder<Decoration>()
  for (const r of refsIn(doc)) set.add(r.from, r.to, exists(r, has()) ? FOUND : MISSING)
  return set.finish()
}

const links = ViewPlugin.fromClass(class {
  decorations: DecorationSet
  constructor(view: EditorView) {
    this.decorations = marks(view.state.doc.toString())
  }
  update(u: ViewUpdate) {
    if (u.docChanged || u.transactions.some(tr => tr.effects.some(e => e.is(assetsChanged)))) this.decorations = marks(u.state.doc.toString())
  }
}, { decorations: v => v.decorations })

/** Whether following a reference does anything: to the asset, or to where a missing one is made. */
function leads(r: AssetRef) {
  return exists(r, has()) || r.kind === 'sound' || r.kind === 'sprite'
}

function card(r: AssetRef): HTMLElement {
  const there = exists(r, has())
  const dom = document.createElement('div')
  dom.className = 'cm-asset-card'
  const sheet = has().sheet
  if (r.kind === 'sprite' && there && sheet) {
    const cols = Math.max(1, Math.floor(sheet.width / CELL))
    const at = 'index' in r
      ? { sx: ((r.index - 1) % cols) * CELL, sy: Math.floor((r.index - 1) / cols) * CELL, sw: CELL, sh: CELL }
      : r.rect
    const zoom = Math.max(1, Math.min(4, Math.floor(96 / Math.max(at.sw, at.sh))))
    const thumb = document.createElement('div')
    thumb.className = 'cm-asset-thumb'
    Object.assign(thumb.style, {
      width: `${at.sw * zoom}px`,
      height: `${at.sh * zoom}px`,
      backgroundImage: `url(${sheet.url})`,
      backgroundSize: `${sheet.width * zoom}px ${sheet.height * zoom}px`,
      backgroundPosition: `-${at.sx * zoom}px -${at.sy * zoom}px`,
    })
    dom.appendChild(thumb)
  }
  const words = document.createElement('div')
  const title = document.createElement('div')
  title.className = 'cm-asset-title'
  if (r.kind === 'sprite') {
    title.textContent = !there ? t('make.ref.noSprite') : 'index' in r ? t('make.ref.sprite', { n: r.index }) : `${t('make.ref.sprites')} ${r.rect.sw}×${r.rect.sh}`
  } else if (there) {
    title.textContent = `${t(`make.ref.${r.kind}`)}: ${r.kind === 'sound' ? `sfx/${r.name}.wav` : r.kind === 'music' ? `music/${r.name}` : `${r.name}.lua`}`
  } else {
    title.textContent = t({ sound: 'make.ref.noSound', music: 'make.ref.noMusic', code: 'make.ref.noCode' }[r.kind], { name: r.name })
  }
  words.appendChild(title)
  if (leads(r)) {
    const row = document.createElement('div')
    row.className = 'cm-asset-row'
    const go = document.createElement('button')
    go.type = 'button'
    go.textContent = there ? t('make.ref.open') : r.kind === 'sound' ? t('make.ref.make') : t('make.ref.openSprites')
    go.onclick = () => emit('jump', r)
    const hint = document.createElement('span')
    hint.textContent = t('make.ref.hint', { key: MOD })
    row.append(go, hint)
    words.appendChild(row)
  }
  dom.appendChild(words)
  return dom
}

const hover = hoverTooltip((view, pos) => {
  const r = refAt(refsIn(view.state.doc.toString()), pos)
  return r ? { pos: r.from, end: r.to, above: true, create: () => ({ dom: card(r) }) } : null
})

const follow = EditorView.domEventHandlers({
  mousedown(e, view) {
    if (!(e.metaKey || e.ctrlKey) || e.button !== 0) return false
    const pos = view.posAtCoords({ x: e.clientX, y: e.clientY })
    const r = pos === null ? null : refAt(refsIn(view.state.doc.toString()), pos)
    if (!r || !leads(r)) return false
    e.preventDefault()
    emit('jump', r)
    return true
  },
})

// Each colour the code names gets a square of that colour in front of it; clicking it offers the others.
const COLOURS = [...PALETTE.map(c => ({ name: c.name, css: `rgb(${c.rgb.join(',')})` })), { name: 'TRUE_WHITE', css: '#ffffff' }]
let chooser: HTMLElement | null = null

function closeChooser() {
  chooser?.remove()
  chooser = null
  document.removeEventListener('mousedown', outsideChooser, true)
  document.removeEventListener('keydown', escapeChooser, true)
}
function outsideChooser(e: MouseEvent) {
  if (chooser && !chooser.contains(e.target as Node)) closeChooser()
}
function escapeChooser(e: KeyboardEvent) {
  if (e.key === 'Escape') closeChooser()
}

function choose(view: EditorView, swatch: HTMLElement) {
  closeChooser()
  const box = swatch.getBoundingClientRect()
  const panel = document.createElement('div')
  panel.className = 'cm-colour-chooser'
  Object.assign(panel.style, { position: 'fixed', left: `${box.left}px`, top: `${box.bottom + 6}px`, zIndex: '60' })
  for (const c of COLOURS) {
    const b = document.createElement('button')
    b.type = 'button'
    b.title = c.name.toLowerCase().replace(/_/g, ' ')
    b.setAttribute('aria-label', b.title)
    b.style.backgroundColor = c.css
    b.onclick = () => {
      // Found afresh from where the square now is, since the code may have moved since it was drawn.
      const at = view.posAtDOM(swatch)
      const now = coloursIn(view.state.doc.toString()).find(x => x.from === at)
      if (now) view.dispatch({ changes: { from: now.from, to: now.to, insert: `gfx.COLOR_${c.name}` } })
      closeChooser()
      view.focus()
    }
    panel.appendChild(b)
  }
  document.body.appendChild(panel)
  chooser = panel
  document.addEventListener('mousedown', outsideChooser, true)
  document.addEventListener('keydown', escapeChooser, true)
}

class Swatch extends WidgetType {
  readonly css: string
  constructor(css: string) {
    super()
    this.css = css
  }
  eq(other: Swatch) {
    return other.css === this.css
  }
  toDOM(view: EditorView) {
    const dot = document.createElement('span')
    dot.className = 'cm-colour'
    dot.style.backgroundColor = this.css
    dot.setAttribute('role', 'button')
    dot.title = t('make.pickColour')
    dot.onmousedown = e => {
      e.preventDefault()
      e.stopPropagation()
      choose(view, dot)
    }
    return dot
  }
  ignoreEvent() {
    return true
  }
}

function swatchesFor(doc: string): DecorationSet {
  const set = new RangeSetBuilder<Decoration>()
  for (const c of coloursIn(doc)) {
    const known = COLOURS.find(x => x.name === c.name)
    if (known) set.add(c.from, c.from, Decoration.widget({ widget: new Swatch(known.css), side: -1 }))
  }
  return set.finish()
}

const swatches = ViewPlugin.fromClass(class {
  decorations: DecorationSet
  constructor(view: EditorView) {
    this.decorations = swatchesFor(view.state.doc.toString())
  }
  update(u: ViewUpdate) {
    if (u.docChanged) this.decorations = swatchesFor(u.state.doc.toString())
  }
}, { decorations: v => v.decorations })

const host = ref<HTMLDivElement>()
let view: EditorView | undefined

function extensions() {
  return [
      keymap.of([
        { key: 'Mod-s', preventDefault: true, run: () => (emit('save'), true) },
        { key: 'Mod-Enter', preventDefault: true, run: () => (emit('run'), true) },
        indentWithTab,
      ]),
      basicSetup,
      indentUnit.of('  '),
      ...(props.json ? [json] : []),
      ...(props.plain ? [] : [StreamLanguage.define(lua), autocompletion({ override: [names, ownWords] }), links, hover, follow, swatches]),
      oneDark,
      EditorView.theme({
        '&': { height: '100%', fontSize: '14px', backgroundColor: 'var(--color-surface-sunken)' },
        '.cm-scroller': { fontFamily: 'ui-monospace, SFMono-Regular, Menlo, monospace', lineHeight: '1.5' },
        '.cm-gutters': { backgroundColor: 'var(--color-surface-sunken)', border: 'none' },
        '.cm-colour': { display: 'inline-block', width: '0.8em', height: '0.8em', marginRight: '0.35em', borderRadius: '2px', border: '1px solid rgba(255,255,255,0.45)', verticalAlign: 'middle', cursor: 'pointer' },
        '.cm-asset': { textDecoration: 'underline dotted', textDecorationColor: 'rgba(255,255,255,0.45)', textUnderlineOffset: '3px', cursor: 'pointer' },
        '.cm-asset-missing': { textDecoration: 'underline wavy', textDecorationColor: '#e5a23c' },
        '.cm-tooltip.cm-tooltip-hover': { border: '1px solid var(--color-border)', borderRadius: '8px', backgroundColor: 'var(--color-card)', overflow: 'hidden' },
        '.cm-asset-card': { display: 'flex', alignItems: 'center', gap: '10px', padding: '8px 10px', fontFamily: 'inherit', fontSize: '13px', maxWidth: '340px' },
        '.cm-asset-thumb': { flexShrink: '0', imageRendering: 'pixelated', backgroundColor: 'var(--color-surface-sunken)', border: '1px solid var(--color-border)' },
        '.cm-asset-title': { color: 'var(--color-foreground)' },
        '.cm-asset-row': { display: 'flex', alignItems: 'center', gap: '8px', marginTop: '6px', color: 'var(--color-muted-foreground)', fontSize: '12px' },
        '.cm-asset-row button': { padding: '2px 10px', borderRadius: '6px', border: '1px solid var(--color-border)', color: 'var(--color-foreground)', cursor: 'pointer', fontWeight: '500' },
        '.cm-asset-row button:hover': { backgroundColor: 'var(--color-border)' },
      }),
      EditorView.updateListener.of(update => {
        // Only a change to the text is worth keeping: the blank the editor shows while a file loads is not.
        if (props.file && update.docChanged) left.set(props.file, update.state)
        if (update.docChanged) emit('update:modelValue', update.state.doc.toString())
      }),
  ]
}

function state(text: string) {
  return EditorState.create({ doc: text, extensions: extensions() })
}

/**
 * A file as it was left, with its undo history, in this editor. Only the text and the history
 * are carried over: everything else is made afresh, because what was left may have belonged to
 * an editor that is gone, and would send what is typed to nobody.
 */
function restored(before: EditorState) {
  const fields = { history: historyField }
  return EditorState.fromJSON(before.toJSON(fields), { extensions: extensions() }, fields)
}

onMounted(() => {
  view = new EditorView({ state: state(props.modelValue), parent: host.value! })
})

watch(() => props.modelValue, text => {
  if (!view || text === view.state.doc.toString()) return
  const before = props.file ? left.get(props.file) : undefined
  view.setState(before && before.doc.toString() === text ? restored(before) : state(text))
})

defineExpose({
  undo: () => { if (view) { undoChange(view); view.focus() } },
  redo: () => { if (view) { redoChange(view); view.focus() } },
})

watch(() => props.assets, () => view?.dispatch({ effects: assetsChanged.of(null) }), { deep: true })

onBeforeUnmount(() => {
  closeChooser()
  view?.destroy()
})
</script>

<template>
  <div ref="host" class="h-full min-h-0 overflow-hidden" />
</template>

<style>
/* The colour chooser sits on the page, outside the editor, so it is styled here. */
.cm-colour-chooser {
  display: grid;
  grid-template-columns: repeat(6, 22px);
  gap: 4px;
  padding: 8px;
  border: 1px solid var(--color-border);
  border-radius: 8px;
  background: var(--color-card);
  box-shadow: 0 8px 24px rgba(0, 0, 0, 0.4);
}
.cm-colour-chooser button {
  width: 22px;
  height: 22px;
  border-radius: 4px;
  border: 1px solid rgba(255, 255, 255, 0.35);
  cursor: pointer;
}
.cm-colour-chooser button:hover,
.cm-colour-chooser button:focus-visible {
  outline: 2px solid var(--color-foreground);
  outline-offset: 1px;
}
</style>
