<script setup lang="ts">
import { onBeforeUnmount, onMounted, ref, watch } from 'vue'

import type { EditorAdapter, TipTapDoc } from '@/features/writer/services/editor/editorAdapter'
import { createTipTapEditorAdapter } from '@/features/writer/services/editor/tiptapAdapter'

const props = defineProps<{
  content: Record<string, unknown>
  typographyStyle?: Record<string, string>
  typewriter?: boolean
  ruledLines?: boolean
  ruleStyle?: 'solid' | 'dashed'
}>()

const emit = defineEmits<{
  ready: [editor: EditorAdapter]
  update: []
  selectionChange: []
  blur: []
}>()

const host = ref<HTMLElement | null>(null)
let adapter: EditorAdapter | null = null
let frame: number | null = null

function keepCursorCentered() {
  if (!props.typewriter) return

  if (typeof requestAnimationFrame !== 'function') {
    adapter?.centerCursor()
    return
  }

  if (frame !== null) cancelAnimationFrame(frame)

  frame = requestAnimationFrame(() => {
    frame = null
    adapter?.centerCursor()
  })
}

onMounted(() => {
  if (!host.value) return

  adapter = createTipTapEditorAdapter({
    element: host.value,
    content: props.content as unknown as TipTapDoc,
    onUpdate: () => {
      emit('update')
      keepCursorCentered()
    },
    onSelectionChange: () => {
      emit('selectionChange')
      keepCursorCentered()
    },
  })

  emit('ready', adapter)
  keepCursorCentered()
})

watch(
  () => props.typewriter,
  (enabled) => {
    if (enabled) keepCursorCentered()
  },
)

onBeforeUnmount(() => {
  if (frame !== null) cancelAnimationFrame(frame)
  frame = null
  adapter?.destroy()
  adapter = null
})
</script>

<template>
  <div
    class="writer-editor min-h-0 flex-1 overflow-y-auto px-6 py-8 sm:px-10"
    :class="{
      'writer-typewriter': typewriter,
      'writer-ruled': ruledLines,
      'writer-rule-dashed': ruledLines && ruleStyle === 'dashed',
    }"
    :style="typographyStyle"
    @focusout="emit('blur')"
  >
    <div class="writer-page">
      <slot name="header" />
      <div ref="host" class="writer-prose-shell" />
    </div>
  </div>
</template>
