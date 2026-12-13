<script setup lang="ts">
import { onBeforeUnmount, onMounted, ref, watch } from 'vue'

import WriterFormatBar from '@/features/writer/components/WriterFormatBar.vue'
import WriterNavButton from '@/features/writer/components/WriterNavButton.vue'
import WriterToolbarIcon from '@/features/writer/components/WriterToolbarIcon.vue'
import { formatButtonClass } from '@/features/writer/components/writerToolbarClasses'
import type { EditorAdapter } from '@/features/writer/services/editor/editorAdapter'

const props = withDefaults(
  defineProps<{
    editor: EditorAdapter | null
    tick: number
    /** 其他浮层（设置、查找、历史等）打开时收起格式条，避免叠层。 */
    suppressFormatBar?: boolean
    /** 备忘录等没有附件归属的实体关闭图片入口。 */
    enableImages?: boolean
  }>(),
  { enableImages: true },
)

const emit = defineEmits<{
  insertImage: []
}>()

const formatOpen = ref(false)
const root = ref<HTMLElement | null>(null)

function toggleFormat() {
  formatOpen.value = !formatOpen.value
}

function closeFormat() {
  formatOpen.value = false
}

/** 点击工具栏与格式条以外的区域时收起，避免长期遮挡正文。 */
function onPointerDown(event: PointerEvent) {
  if (!formatOpen.value) return

  const target = event.target as Node | null
  if (target && root.value?.contains(target)) return
  // 链接弹窗 / 表格选择器被 Teleport 到 body，点它们不应收起格式条。
  if (target instanceof Element && target.closest('[data-writer-link-dialog]')) return
  if (target instanceof Element && target.closest('[data-writer-table-picker]')) return

  closeFormat()
}

function onKeydown(event: KeyboardEvent) {
  if (event.key !== 'Escape' || !formatOpen.value) return
  // 弹窗或表格选择器打开时由它们自己处理 Esc，避免两层一起关闭。
  if (document.querySelector('[data-writer-link-dialog]')) return
  if (document.querySelector('[data-writer-table-picker]')) return

  // 先收起格式条；外层弹窗（如备忘录编辑）据 defaultPrevented 跳过同一次 Esc。
  event.preventDefault()
  closeFormat()
}

watch(
  () => props.suppressFormatBar,
  (suppressed) => {
    if (suppressed) closeFormat()
  },
)

onMounted(() => {
  document.addEventListener('pointerdown', onPointerDown)
  document.addEventListener('keydown', onKeydown)
})

onBeforeUnmount(() => {
  document.removeEventListener('pointerdown', onPointerDown)
  document.removeEventListener('keydown', onKeydown)
})
</script>

<template>
  <div ref="root" class="chrome-scope relative border-b border-line bg-canvas/60">
    <div class="flex items-center">
      <div
        class="reader-hide-scrollbar flex min-w-0 flex-1 items-center gap-0.5 overflow-x-auto px-3 py-1.5"
        role="toolbar"
        aria-label="正文工具栏"
      >
        <slot name="start" />

        <WriterNavButton
          icon="format"
          label="格式"
          title="显示 / 隐藏富文本工具栏"
          :active="formatOpen"
          @click="toggleFormat"
        />

        <span class="mx-1 h-6 w-px shrink-0 bg-line" />

        <!-- 撤销 / 重做属于写作高频操作，常驻主工具栏。 -->
        <button
          type="button"
          title="撤销（Ctrl+Z）"
          aria-label="撤销"
          :class="formatButtonClass(false)"
          :disabled="!editor?.canUndo()"
          @click="editor?.undo()"
        >
          <WriterToolbarIcon name="undo" />
        </button>
        <button
          type="button"
          title="重做（Ctrl+Shift+Z）"
          aria-label="重做"
          :class="formatButtonClass(false)"
          :disabled="!editor?.canRedo()"
          @click="editor?.redo()"
        >
          <WriterToolbarIcon name="redo" />
        </button>
      </div>

      <div class="flex shrink-0 items-center gap-0.5 border-l border-line px-2 py-1.5">
        <slot name="end" />
      </div>
    </div>

    <WriterFormatBar
      v-if="formatOpen"
      :editor="editor"
      :tick="tick"
      :enable-images="enableImages"
      @insert-image="emit('insertImage')"
    />
  </div>
</template>
