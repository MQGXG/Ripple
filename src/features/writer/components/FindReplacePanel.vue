<script setup lang="ts">
import { nextTick, onBeforeUnmount, ref, watch } from 'vue'

import SidebarResizeHandle from '@/components/ui/SidebarResizeHandle.vue'
import { useResizableWidth } from '@/composables/useResizableWidth'
import WriterNavIcon from '@/features/writer/components/WriterNavIcon.vue'
import type { EditorAdapter } from '@/features/writer/services/editor/editorAdapter'

const props = defineProps<{
  open: boolean
  editor: EditorAdapter | null
}>()

const emit = defineEmits<{
  close: []
}>()

const PANEL_MIN_WIDTH = 260
const PANEL_MAX_WIDTH = 480
const {
  width: panelWidth,
  resizing,
  onPointerDown: onResizePointerDown,
  onNudge: onResizeNudge,
} = useResizableWidth({
  storageKey: 'ripple.writer.find.width',
  defaultWidth: 320,
  min: PANEL_MIN_WIDTH,
  max: PANEL_MAX_WIDTH,
  side: 'right',
})

const query = ref('')
const replacement = ref('')
const message = ref('')
const matchCount = ref(0)
const queryInput = ref<HTMLInputElement | null>(null)

watch(
  [() => props.open, () => props.editor, query],
  () => {
    updateCount()

    if (!props.open) {
      props.editor?.clearMatchHighlights()
      return
    }

    if (query.value) {
      props.editor?.highlightMatches(query.value)
    } else {
      props.editor?.clearMatchHighlights()
    }

    void nextTick(() => queryInput.value?.focus())
  },
  { immediate: true },
)

onBeforeUnmount(() => {
  props.editor?.clearMatchHighlights()
})

watch(query, () => {
  message.value = ''
})

function updateCount() {
  matchCount.value =
    props.open && query.value && props.editor ? props.editor.countMatches(query.value) : 0
}

function find(direction: 'next' | 'prev') {
  if (!props.editor || !query.value) return

  const found = props.editor.findText(query.value, direction)
  message.value = found ? '' : '未找到匹配'
}

function replaceCurrent() {
  if (!props.editor || !query.value) return

  const replaced = props.editor.replaceText(query.value, replacement.value)
  message.value = replaced ? '已替换 1 处' : '未找到匹配'
  props.editor.highlightMatches(query.value)
  updateCount()
}

function replaceAll() {
  if (!props.editor || !query.value) return

  const count = props.editor.replaceAll(query.value, replacement.value)
  message.value = count > 0 ? `已替换 ${count} 处` : '未找到匹配'
  props.editor.highlightMatches(query.value)
  updateCount()
}
</script>

<template>
  <aside
    v-if="open"
    class="chrome-scope relative flex shrink-0 flex-col overflow-hidden border-l border-line bg-surface"
    :class="{ 'select-none': resizing }"
    :style="{ width: `${panelWidth}px`, maxWidth: '100vw' }"
    role="complementary"
    aria-label="查找替换"
  >
    <header class="flex items-center justify-between border-b border-line px-4 py-3">
      <h2 class="text-sm font-semibold text-ink">查找替换</h2>
      <button
        type="button"
        class="flex h-7 w-7 items-center justify-center rounded text-ink/40 transition hover:bg-surface-muted hover:text-ink"
        title="关闭"
        aria-label="关闭查找替换"
        @click="emit('close')"
      >
        <WriterNavIcon name="close" />
      </button>
    </header>

    <div class="space-y-3 border-b border-line px-4 py-3">
      <label class="block">
        <span class="text-[11px] text-ink/45">查找</span>
        <input
          ref="queryInput"
          v-model="query"
          type="text"
          class="mt-1 w-full rounded border border-line bg-canvas px-2 py-1.5 text-sm text-ink outline-none focus:border-accent"
          placeholder="输入查找词"
          @keydown.enter.prevent="find('next')"
          @keydown.esc.prevent="emit('close')"
        />
      </label>

      <label class="block">
        <span class="text-[11px] text-ink/45">替换</span>
        <input
          v-model="replacement"
          type="text"
          class="mt-1 w-full rounded border border-line bg-canvas px-2 py-1.5 text-sm text-ink outline-none focus:border-accent"
          placeholder="替换为空时，执行删除"
          @keydown.enter.prevent="replaceCurrent"
          @keydown.esc.prevent="emit('close')"
        />
      </label>

      <p class="text-[11px] text-ink/40">
        <template v-if="query">共 {{ matchCount }} 处匹配</template>
        <template v-else>在当前章节内查找</template>
      </p>
    </div>

    <div class="flex flex-wrap gap-2 px-4 py-3">
      <button
        type="button"
        class="rounded border border-line px-2.5 py-1.5 text-xs text-ink/70 transition hover:bg-surface-muted hover:text-ink disabled:cursor-not-allowed disabled:opacity-50"
        :disabled="!query"
        title="上一个"
        @click="find('prev')"
      >
        上一个
      </button>
      <button
        type="button"
        class="rounded border border-line px-2.5 py-1.5 text-xs text-ink/70 transition hover:bg-surface-muted hover:text-ink disabled:cursor-not-allowed disabled:opacity-50"
        :disabled="!query"
        title="下一个"
        @click="find('next')"
      >
        下一个
      </button>
      <button
        type="button"
        class="rounded bg-accent px-2.5 py-1.5 text-xs font-medium text-on-accent transition hover:opacity-90 disabled:cursor-not-allowed disabled:opacity-50"
        :disabled="!query"
        @click="replaceCurrent"
      >
        替换
      </button>
      <button
        type="button"
        class="rounded border border-line px-2.5 py-1.5 text-xs text-ink/70 transition hover:bg-surface-muted hover:text-ink disabled:cursor-not-allowed disabled:opacity-50"
        :disabled="!query"
        @click="replaceAll"
      >
        全部替换
      </button>
    </div>

    <p v-if="message" class="px-4 text-[11px] text-ink/50">{{ message }}</p>

    <footer class="mt-auto border-t border-line px-4 py-2 text-[11px] text-ink/30">
      仅替换当前章节
    </footer>

    <SidebarResizeHandle
      side="right"
      :width="panelWidth"
      :min="PANEL_MIN_WIDTH"
      :max="PANEL_MAX_WIDTH"
      label="调整查找替换面板宽度"
      @start="onResizePointerDown"
      @nudge="onResizeNudge"
    />
  </aside>
</template>
