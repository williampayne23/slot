<script setup lang="ts">
import { onMounted, onUnmounted } from 'vue'
import { X } from 'lucide-vue-next'
import { STANDALONE } from '@/lib/standalone'
import { USAGI_DOCS, USAGI_EXPORT, USAGI_INSTALL } from '@/lib/make'

const emit = defineEmits<{ close: [] }>()

const BUTTON = `editor.button("Heal", function()
  State.health = 3
end)`
const GUARD = `if editor then
  editor.button("Heal", heal)
end`

function onKeydown(e: KeyboardEvent) {
  if (e.key === 'Escape') emit('close')
}
onMounted(() => document.addEventListener('keydown', onKeydown))
onUnmounted(() => document.removeEventListener('keydown', onKeydown))
</script>

<template>
  <div class="fixed inset-0 z-50 flex items-center justify-center bg-black/60 p-4" @click.self="emit('close')">
    <div role="dialog" :aria-label="$t('make.guide.title')" class="max-h-[85vh] w-full max-w-2xl space-y-6 overflow-y-auto rounded-xl border border-border bg-card p-6">
      <div class="flex items-center">
        <h2 class="text-xl font-bold">{{ $t('make.guide.title') }}</h2>
        <button type="button" class="ml-auto cursor-pointer p-1 text-muted-foreground hover:text-foreground" :aria-label="$t('common.close')" @click="emit('close')"><X class="h-5 w-5" /></button>
      </div>

      <section class="space-y-2">
        <h3 class="font-semibold">{{ $t('make.guide.buttonTitle') }}</h3>
        <p class="text-sm text-muted-foreground">{{ $t('make.guide.buttonWhat') }}</p>
        <pre class="guide-code">{{ BUTTON }}</pre>
        <ul class="list-disc space-y-1 pl-5 text-sm text-muted-foreground">
          <li>{{ $t('make.guide.buttonWhere') }}</li>
          <li>{{ $t('make.guide.buttonAgain') }}</li>
          <li>{{ $t(STANDALONE ? 'make.guide.buttonExported' : 'make.guide.buttonHandheld') }}</li>
        </ul>
        <template v-if="STANDALONE">
          <p class="text-sm text-muted-foreground">{{ $t('make.guide.buttonGuard') }}</p>
          <pre class="guide-code">{{ GUARD }}</pre>
        </template>
      </section>

      <template v-if="STANDALONE">
        <section class="space-y-2">
          <h3 class="font-semibold">{{ $t('make.guide.exportTitle') }}</h3>
          <dl class="space-y-2 text-sm">
            <div v-for="kind in ['folder', 'web', 'bundle'] as const" :key="kind">
              <dt class="font-medium">{{ $t(`make.guide.${kind}Name`) }}</dt>
              <dd class="text-muted-foreground">{{ $t(`make.guide.${kind}What`) }}</dd>
            </div>
          </dl>
        </section>

        <section class="space-y-2">
          <h3 class="font-semibold">{{ $t('make.guide.buildTitle') }}</h3>
          <p class="text-sm text-muted-foreground">
            {{ $t('make.guide.buildNeeds') }}
            <a :href="USAGI_INSTALL" target="_blank" rel="noopener noreferrer" class="underline hover:text-foreground">{{ $t('make.guide.install') }}</a>
          </p>
          <p class="text-sm text-muted-foreground">{{ $t('make.guide.runBundle') }}</p>
          <pre class="guide-code">usagi run my-game.usagi</pre>
          <p class="text-sm text-muted-foreground">{{ $t('make.guide.buildFolder') }}</p>
          <pre class="guide-code">usagi export "My Game"</pre>
          <p class="text-sm text-muted-foreground">
            {{ $t('make.guide.buildMore') }}
            <a :href="USAGI_EXPORT" target="_blank" rel="noopener noreferrer" class="underline hover:text-foreground">{{ $t('make.guide.exportDocs') }}</a>
          </p>
        </section>
      </template>

      <p class="text-sm text-muted-foreground">
        {{ $t('make.guide.rest') }}
        <a :href="USAGI_DOCS" target="_blank" rel="noopener noreferrer" class="underline hover:text-foreground">{{ $t('make.docs') }}</a>
      </p>
    </div>
  </div>
</template>

<style scoped>
.guide-code {
  overflow-x: auto;
  border-radius: 0.5rem;
  border: 1px solid var(--color-border);
  background: var(--color-surface-sunken, rgba(0, 0, 0, 0.25));
  padding: 0.6rem 0.8rem;
  font-family: ui-monospace, 'SF Mono', Menlo, monospace;
  font-size: 0.8125rem;
  line-height: 1.5;
}
</style>
