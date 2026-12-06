<script setup lang="ts">
import { computed, onMounted, ref, watch } from 'vue'
import type { ReaderSelectionRect } from '@/features/reader/services/readerTypes'

const props = defineProps<{
  quote: string
  content: string
  busy: boolean
  error: string | null
  editing?: boolean
  rect?: ReaderSelectionRect
}>()

const emit = defineEmits<{
  save: [content: string]
  cancel: []
}>()

const draft = ref(props.content)
const composerRef = ref<HTMLElement | null>(null)
const position = ref({ left: 0, top: 0 })

const title = computed(() => (props.editing ? '编辑笔记' : '写笔记'))

function updatePosition() {
  const composer = composerRef.value
  const rect = props.rect

  if (!composer || !rect) {
    position.value = {
      left: Math.max(12, window.innerWidth / 2 - 190),
      top: Math.max(12, window.innerHeight / 2 - 140),
    }
    return
  }

  const width = composer.offsetWidth
  const height = composer.offsetHeight
  const margin = 12
  const left = Math.min(
    Math.max(margin, rect.left + rect.width / 2 - width / 2),
    Math.max(margin, window.innerWidth - width - margin),
  )
  const top =
    rect.top - height - 10 >= margin
      ? rect.top - height - 10
      : Math.min(rect.top + rect.height + 10, window.innerHeight - height - margin)

  position.value = { left, top }
}

function save() {
  const content = draft.value.trim()

  if (!content) return

  emit('save', content)
}

function onKeydown(event: KeyboardEvent) {
  if (event.isComposing || event.keyCode === 229) return

  if (event.key === 'Escape') {
    event.preventDefault()
    emit('cancel')
  } else if (event.key === 'Enter' && (event.ctrlKey || event.metaKey)) {
    event.preventDefault()
    save()
  }
}

watch(
  () => props.content,
  (value) => {
    draft.value = value
  },
)

onMounted(() => {
  updatePosition()
  composerRef.value?.querySelector('textarea')?.focus()
})
</script>

<template>
  <div
    ref="composerRef"
    class="fixed z-50 w-[380px] max-w-[calc(100vw-24px)] rounded-lg border border-line bg-canvas p-3 shadow-xl"
    :style="{ left: `${position.left}px`, top: `${position.top}px` }"
    role="dialog"
    aria-label="写笔记"
    @keydown="onKeydown"
  >
    <div class="flex items-center justify-between gap-2">
      <p class="text-xs font-medium text-ink/70">{{ title }}</p>
      <span class="text-[10px] text-ink/30">Ctrl / Cmd + Enter 保存，Esc 取消</span>
    </div>

    <p class="mt-2 border-l-2 border-accent/40 pl-2 text-xs leading-5 text-ink/45">
      {{ quote }}
    </p>

    <textarea
      v-model="draft"
      rows="4"
      placeholder="写下你的想法…"
      aria-label="笔记内容"
      class="mt-2 w-full resize-y rounded-md border border-line bg-surface px-2.5 py-2 text-sm leading-6 outline-none focus:border-accent"
    ></textarea>

    <p v-if="error" class="mt-1 text-xs text-danger">{{ error }}</p>

    <div class="mt-2 flex justify-end gap-2">
      <button
        type="button"
        class="rounded-md border border-line px-3 py-1 text-xs text-ink/60 transition hover:bg-surface-muted hover:text-ink"
        :disabled="busy"
        @click="emit('cancel')"
      >
        取消
      </button>
      <button
        type="button"
        class="rounded-md bg-accent px-3 py-1 text-xs font-medium text-on-accent transition hover:opacity-90 disabled:opacity-50"
        :disabled="busy || !draft.trim()"
        @click="save"
      >
        {{ busy ? '保存中…' : '确定' }}
      </button>
    </div>
  </div>
</template>
