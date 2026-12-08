<script setup lang="ts">
import { computed } from 'vue'

import WriterToolbarIcon from '@/features/writer/components/WriterToolbarIcon.vue'
import type { EditorAdapter } from '@/features/writer/services/editor/editorAdapter'

const props = defineProps<{
  editor: EditorAdapter | null
  tick: number
}>()

const emit = defineEmits<{
  insertImage: []
}>()

const active = computed(() => {
  void props.tick

  return {
    bold: props.editor?.isActive('bold') ?? false,
    italic: props.editor?.isActive('italic') ?? false,
    strike: props.editor?.isActive('strike') ?? false,
    h1: props.editor?.isActive('heading', { level: 1 }) ?? false,
    h2: props.editor?.isActive('heading', { level: 2 }) ?? false,
    h3: props.editor?.isActive('heading', { level: 3 }) ?? false,
    bullet: props.editor?.isActive('bulletList') ?? false,
    ordered: props.editor?.isActive('orderedList') ?? false,
    quote: props.editor?.isActive('blockquote') ?? false,
    code: props.editor?.isActive('codeBlock') ?? false,
    link: props.editor?.isActive('link') ?? false,
  }
})

function buttonClass(isActive: boolean): string {
  return [
    'flex h-8 min-w-8 shrink-0 items-center justify-center rounded-md px-1.5 text-[13px] font-medium transition',
    'focus-visible:outline-none focus-visible:ring-2 focus-visible:ring-accent/40',
    'disabled:cursor-not-allowed disabled:opacity-40',
    isActive
      ? 'bg-accent/12 text-accent'
      : 'text-ink/60 hover:bg-surface-muted hover:text-ink',
  ].join(' ')
}

function setLink() {
  if (!props.editor) return

  const url = window.prompt('输入链接地址（http / https / mailto）')
  if (!url) return

  if (!/^(https?:\/\/|mailto:)/i.test(url.trim())) {
    window.alert('只允许 http、https 或 mailto 链接')
    return
  }

  props.editor.setLink(url.trim())
}

function unsetLink() {
  props.editor?.unsetLink()
}
</script>

<template>
  <div class="flex items-center border-b border-line bg-canvas">
    <div
      class="reader-hide-scrollbar flex min-w-0 flex-1 items-center gap-0.5 overflow-x-auto px-3 py-1.5"
      role="toolbar"
      aria-label="正文格式"
    >
      <slot name="start" />
      <button
        type="button"
        title="粗体（Ctrl+B）"
        aria-label="粗体"
        :aria-pressed="active.bold"
        :class="buttonClass(active.bold)"
        @click="editor?.toggleBold()"
      >
        <strong class="text-[15px] leading-none">B</strong>
      </button>
      <button
        type="button"
        title="斜体（Ctrl+I）"
        aria-label="斜体"
        :aria-pressed="active.italic"
        :class="buttonClass(active.italic)"
        @click="editor?.toggleItalic()"
      >
        <em class="text-[15px] leading-none">I</em>
      </button>
      <button
        type="button"
        title="删除线"
        aria-label="删除线"
        :aria-pressed="active.strike"
        :class="buttonClass(active.strike)"
        @click="editor?.toggleStrike()"
      >
        <span class="text-[15px] leading-none line-through">S</span>
      </button>

      <span class="mx-1 h-6 w-px shrink-0 bg-line" />

      <button
        type="button"
        title="一级标题"
        aria-label="一级标题"
        :aria-pressed="active.h1"
        :class="buttonClass(active.h1)"
        @click="editor?.setHeading(1)"
      >
        <span class="text-[12px] font-semibold tracking-tight">H1</span>
      </button>
      <button
        type="button"
        title="二级标题"
        aria-label="二级标题"
        :aria-pressed="active.h2"
        :class="buttonClass(active.h2)"
        @click="editor?.setHeading(2)"
      >
        <span class="text-[12px] font-semibold tracking-tight">H2</span>
      </button>
      <button
        type="button"
        title="三级标题"
        aria-label="三级标题"
        :aria-pressed="active.h3"
        :class="buttonClass(active.h3)"
        @click="editor?.setHeading(3)"
      >
        <span class="text-[12px] font-semibold tracking-tight">H3</span>
      </button>

      <span class="mx-1 h-6 w-px shrink-0 bg-line" />

      <button
        type="button"
        title="无序列表"
        aria-label="无序列表"
        :aria-pressed="active.bullet"
        :class="buttonClass(active.bullet)"
        @click="editor?.toggleBulletList()"
      >
        <WriterToolbarIcon name="bullet-list" />
      </button>
      <button
        type="button"
        title="有序列表"
        aria-label="有序列表"
        :aria-pressed="active.ordered"
        :class="buttonClass(active.ordered)"
        @click="editor?.toggleOrderedList()"
      >
        <WriterToolbarIcon name="ordered-list" />
      </button>
      <button
        type="button"
        title="引用"
        aria-label="引用"
        :aria-pressed="active.quote"
        :class="buttonClass(active.quote)"
        @click="editor?.toggleBlockquote()"
      >
        <WriterToolbarIcon name="blockquote" />
      </button>
      <button
        type="button"
        title="代码块"
        aria-label="代码块"
        :aria-pressed="active.code"
        :class="buttonClass(active.code)"
        @click="editor?.toggleCodeBlock()"
      >
        <WriterToolbarIcon name="code" />
      </button>

      <span class="mx-1 h-6 w-px shrink-0 bg-line" />

      <button
        type="button"
        title="插入链接"
        aria-label="插入链接"
        :aria-pressed="active.link"
        :class="buttonClass(active.link)"
        @click="setLink"
      >
        <WriterToolbarIcon name="link" />
      </button>
      <button
        v-if="active.link"
        type="button"
        title="移除链接"
        aria-label="移除链接"
        :class="buttonClass(false)"
        @click="unsetLink"
      >
        <WriterToolbarIcon name="unlink" />
      </button>
      <button
        type="button"
        title="插入图片"
        aria-label="插入图片"
        :class="buttonClass(false)"
        @click="emit('insertImage')"
      >
        <WriterToolbarIcon name="image" />
      </button>
      <button
        type="button"
        title="分割线"
        aria-label="分割线"
        :class="buttonClass(false)"
        @click="editor?.setHorizontalRule()"
      >
        <WriterToolbarIcon name="divider" />
      </button>

      <span class="mx-1 h-6 w-px shrink-0 bg-line" />

      <button
        type="button"
        title="撤销（Ctrl+Z）"
        aria-label="撤销"
        :class="buttonClass(false)"
        :disabled="!editor?.canUndo()"
        @click="editor?.undo()"
      >
        <WriterToolbarIcon name="undo" />
      </button>
      <button
        type="button"
        title="重做（Ctrl+Shift+Z）"
        aria-label="重做"
        :class="buttonClass(false)"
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
</template>
