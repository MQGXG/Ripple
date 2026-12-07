<script setup lang="ts">
import { onBeforeUnmount, onMounted, ref } from 'vue'

import type { EditorAdapter, TipTapDoc } from '@/features/writer/services/editor/editorAdapter'
import { createTipTapEditorAdapter } from '@/features/writer/services/editor/tiptapAdapter'

const props = defineProps<{
  content: Record<string, unknown>
}>()

const emit = defineEmits<{
  ready: [editor: EditorAdapter]
  update: []
  selectionChange: []
}>()

const host = ref<HTMLElement | null>(null)
let adapter: EditorAdapter | null = null

onMounted(() => {
  if (!host.value) return

  adapter = createTipTapEditorAdapter({
    element: host.value,
    content: props.content as unknown as TipTapDoc,
    onUpdate: () => emit('update'),
    onSelectionChange: () => emit('selectionChange'),
  })

  emit('ready', adapter)
})

onBeforeUnmount(() => {
  adapter?.destroy()
  adapter = null
})
</script>

<template>
  <div ref="host" class="writer-editor min-h-0 flex-1 overflow-y-auto px-8 py-6" />
</template>

<style scoped>
.writer-editor :deep(.ProseMirror) {
  min-height: 100%;
  outline: none;
  color: var(--ripple-text);
  line-height: 1.9;
  font-size: 16px;
}

.writer-editor :deep(.ProseMirror p) {
  margin: 0.75em 0;
}

.writer-editor :deep(.ProseMirror h1) {
  margin: 1.2em 0 0.6em;
  font-size: 1.9em;
  font-weight: 650;
  line-height: 1.35;
}

.writer-editor :deep(.ProseMirror h2) {
  margin: 1.1em 0 0.5em;
  font-size: 1.5em;
  font-weight: 650;
  line-height: 1.4;
}

.writer-editor :deep(.ProseMirror h3) {
  margin: 1em 0 0.5em;
  font-size: 1.22em;
  font-weight: 650;
}

.writer-editor :deep(.ProseMirror blockquote) {
  margin: 1em 0;
  border-left: 3px solid var(--ripple-accent);
  padding-left: 1em;
  color: var(--ripple-text);
  opacity: 0.82;
}

.writer-editor :deep(.ProseMirror pre) {
  margin: 1em 0;
  overflow-x: auto;
  border-radius: 8px;
  border: 1px solid var(--ripple-border);
  background: var(--ripple-muted);
  padding: 0.9em 1em;
  font-size: 0.9em;
}

.writer-editor :deep(.ProseMirror code) {
  border-radius: 4px;
  background: var(--ripple-muted);
  padding: 0.12em 0.32em;
  font-size: 0.92em;
}

.writer-editor :deep(.ProseMirror pre code) {
  background: transparent;
  padding: 0;
}

.writer-editor :deep(.ProseMirror hr) {
  margin: 1.6em 0;
  border: 0;
  border-top: 1px solid var(--ripple-border);
}

.writer-editor :deep(.ProseMirror a) {
  color: var(--ripple-accent);
  text-decoration: underline;
  text-underline-offset: 2px;
}

.writer-editor :deep(.ProseMirror img) {
  display: block;
  max-width: 100%;
  margin: 1em auto;
  border-radius: 6px;
}

.writer-editor :deep(.ProseMirror ul),
.writer-editor :deep(.ProseMirror ol) {
  margin: 0.75em 0;
  padding-left: 1.5em;
}

.writer-editor :deep(.ProseMirror ul) {
  list-style: disc;
}

.writer-editor :deep(.ProseMirror ol) {
  list-style: decimal;
}

.writer-editor :deep(.ProseMirror .is-empty::before) {
  content: attr(data-placeholder);
  float: left;
  height: 0;
  color: var(--ripple-text);
  opacity: 0.35;
  pointer-events: none;
}

.writer-editor :deep(.ProseMirror-focused) {
  outline: none;
}
</style>
