<script setup lang="ts">
import { computed, nextTick, onMounted, ref, watch } from 'vue'
import type { ReaderSelection } from '@/features/reader/services/readerAdapter'
import type { ReaderSelectionAction } from '@/features/reader/services/selectionToolbar'
import ReaderIcon from '@/features/reader/components/ReaderIcon.vue'

const props = defineProps<{
  selection: ReaderSelection
  colors: Array<{ name: string; hex: string }>
  selectedColor: string
  busy: boolean
  actions: ReaderSelectionAction[]
}>()

const emit = defineEmits<{
  copy: []
  search: []
  citation: []
  selectColor: [name: string]
  highlight: []
  excerpt: []
  annotate: []
  note: []
  colorTerm: []
  cancel: []
}>()

const toolbarRef = ref<HTMLElement | null>(null)
const position = ref({ left: 0, top: 0 })
const ready = ref(false)

const rect = computed(() => props.selection.rect)
const visible = computed(() => new Set(props.actions))
const groupOne: ReaderSelectionAction[] = ['copy', 'search', 'citation']
const groupThree: ReaderSelectionAction[] = ['excerpt', 'annotate', 'note', 'colorTerm']
const showGroupOne = computed(() => groupOne.some((action) => visible.value.has(action)))
const showHighlight = computed(() => visible.value.has('highlight'))
const showGroupThree = computed(() => groupThree.some((action) => visible.value.has(action)))

async function updatePosition() {
  await nextTick()
  const toolbar = toolbarRef.value

  if (!toolbar) {
    ready.value = false
    return
  }

  const width = toolbar.offsetWidth
  const height = toolbar.offsetHeight
  const margin = 44
  const gap = 8
  const selectionRect = rect.value

  if (!selectionRect) {
    position.value = {
      left: Math.max(margin, window.innerWidth / 2 - width / 2),
      top: Math.max(margin, window.innerHeight - height - 16),
    }
    ready.value = true
    return
  }

  const center = selectionRect.left + selectionRect.width / 2
  const left = Math.min(
    Math.max(margin, center - width / 2),
    Math.max(margin, window.innerWidth - width - margin),
  )
  const spaceAbove = selectionRect.top - margin
  const top =
    spaceAbove < height + gap
      ? selectionRect.top + selectionRect.height + gap
      : selectionRect.top - height - gap

  position.value = { left, top }
  ready.value = true
}

watch(
  () => [props.selection, props.selectedColor] as const,
  () => {
    void updatePosition()
  },
  { deep: true },
)

onMounted(() => {
  void updatePosition()
})
</script>

<template>
  <div
    ref="toolbarRef"
    class="chrome-scope fixed z-40 flex max-w-[calc(100vw-20px)] flex-wrap items-center gap-1 rounded-lg border border-line bg-canvas p-1.5 shadow-lg"
    :class="ready ? '' : 'invisible'"
    :style="{ left: `${position.left}px`, top: `${position.top}px` }"
    role="toolbar"
    aria-label="选中文字操作"
    @mousedown.prevent
  >
    <button
      v-if="visible.has('copy')"
      type="button"
      class="flex h-8 w-8 items-center justify-center rounded text-ink/70 transition hover:bg-surface-muted hover:text-ink disabled:cursor-not-allowed disabled:opacity-40"
      title="复制"
      aria-label="复制"
      :disabled="busy"
      @click="emit('copy')"
    >
      <ReaderIcon name="copy" />
    </button>
    <button
      v-if="visible.has('search')"
      type="button"
      class="flex h-8 w-8 items-center justify-center rounded text-ink/70 transition hover:bg-surface-muted hover:text-ink disabled:cursor-not-allowed disabled:opacity-40"
      title="搜索"
      aria-label="搜索"
      :disabled="busy"
      @click="emit('search')"
    >
      <ReaderIcon name="search" />
    </button>
    <button
      v-if="visible.has('citation')"
      type="button"
      class="flex h-8 w-8 items-center justify-center rounded text-ink/70 transition hover:bg-surface-muted hover:text-ink disabled:cursor-not-allowed disabled:opacity-40"
      title="引用"
      aria-label="引用"
      :disabled="busy"
      @click="emit('citation')"
    >
      <ReaderIcon name="quote" />
    </button>
    <span v-if="showGroupOne && showHighlight" class="mx-1 h-5 w-px bg-line"></span>
    <template v-if="showHighlight">
      <button
        v-for="color in colors"
        :key="color.name"
        type="button"
        class="h-5 w-5 rounded-full border transition hover:scale-110"
        :class="selectedColor === color.name ? 'border-ink/50 ring-1 ring-accent' : 'border-ink/10'"
        :style="{ backgroundColor: color.hex }"
        :title="color.name"
        :aria-label="`选择高亮颜色 ${color.name}`"
        :aria-pressed="selectedColor === color.name"
        @click="emit('selectColor', color.name)"
      ></button>
      <span class="mx-1 h-5 w-px bg-line"></span>
      <button
        type="button"
        class="flex h-8 w-8 items-center justify-center rounded text-accent transition hover:bg-surface-muted disabled:cursor-not-allowed disabled:opacity-40"
        title="高亮"
        aria-label="高亮"
        :disabled="busy"
        @click="emit('highlight')"
      >
        <ReaderIcon name="highlight" />
      </button>
    </template>
    <span
      v-if="(showGroupOne || showHighlight) && showGroupThree"
      class="mx-1 h-5 w-px bg-line"
    ></span>
    <button
      v-if="visible.has('excerpt')"
      type="button"
      class="flex h-8 w-8 items-center justify-center rounded text-ink/70 transition hover:bg-surface-muted hover:text-ink disabled:cursor-not-allowed disabled:opacity-40"
      title="摘录"
      aria-label="摘录"
      :disabled="busy"
      @click="emit('excerpt')"
    >
      <ReaderIcon name="excerpt" />
    </button>
    <button
      v-if="visible.has('annotate')"
      type="button"
      class="flex h-8 w-8 items-center justify-center rounded text-ink/70 transition hover:bg-surface-muted hover:text-ink disabled:cursor-not-allowed disabled:opacity-40"
      title="批注"
      aria-label="批注"
      :disabled="busy"
      @click="emit('annotate')"
    >
      <ReaderIcon name="annotate" />
    </button>
    <button
      v-if="visible.has('note')"
      type="button"
      class="flex h-8 w-8 items-center justify-center rounded text-ink/70 transition hover:bg-surface-muted hover:text-ink disabled:cursor-not-allowed disabled:opacity-40"
      title="笔记"
      aria-label="笔记"
      :disabled="busy"
      @click="emit('note')"
    >
      <ReaderIcon name="note" />
    </button>
    <button
      v-if="visible.has('colorTerm')"
      type="button"
      class="flex h-8 w-8 items-center justify-center rounded text-ink/70 transition hover:bg-surface-muted hover:text-ink disabled:cursor-not-allowed disabled:opacity-40"
      title="上色"
      aria-label="上色"
      :disabled="busy"
      @click="emit('colorTerm')"
    >
      <ReaderIcon name="palette" />
    </button>
    <button
      type="button"
      class="flex h-8 w-8 items-center justify-center rounded text-ink/40 transition hover:bg-surface-muted hover:text-ink"
      title="取消"
      aria-label="取消"
      @click="emit('cancel')"
    >
      <ReaderIcon name="close" />
    </button>
  </div>
</template>
