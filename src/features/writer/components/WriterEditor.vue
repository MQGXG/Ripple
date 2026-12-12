<script setup lang="ts">
import { onBeforeUnmount, onMounted, ref, watch } from 'vue'

import type { EditorAdapter, EditorTypingEvent, TipTapDoc } from '@/features/writer/services/editor/editorAdapter'
import { createTipTapEditorAdapter } from '@/features/writer/services/editor/tiptapAdapter'
import type { WriterRuleStyle } from '@/features/writer/composables/useWriterTypography'

const props = defineProps<{
  content: Record<string, unknown>
  typographyStyle?: Record<string, string>
  typewriter?: boolean
  ruledLines?: boolean
  ruleStyle?: WriterRuleStyle
}>()

const emit = defineEmits<{
  ready: [editor: EditorAdapter]
  update: []
  typing: [event: EditorTypingEvent]
  selectionChange: []
  blur: []
  contextmenu: [event: MouseEvent]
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
    onTyping: (event) => {
      emit('typing', event)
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
    class="writer-editor min-h-0 flex-1 overflow-y-auto py-8"
    :class="{
      'writer-typewriter': typewriter,
      'writer-ruled': ruledLines,
      [`writer-rule-${ruleStyle}`]: ruledLines,
    }"
    :style="typographyStyle"
    @focusout="emit('blur')"
  >
    <div class="writer-page">
      <div class="writer-title-row">
        <slot name="header" />
      </div>
      <div
        ref="host"
        class="writer-prose-shell"
        @contextmenu.prevent="emit('contextmenu', $event)"
      />
    </div>
  </div>
</template>
