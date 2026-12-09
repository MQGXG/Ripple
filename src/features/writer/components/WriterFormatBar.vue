<script setup lang="ts">
import { computed } from 'vue'

import { formatButtonClass } from '@/features/writer/components/writerToolbarClasses'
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
  <div
    class="reader-hide-scrollbar absolute left-3 top-full z-30 mt-1 flex max-w-[calc(100%-1.5rem)] items-center gap-0.5 overflow-x-auto rounded-lg border border-line bg-canvas/95 px-2 py-1.5 shadow-md backdrop-blur"
    role="toolbar"
    aria-label="正文格式"
  >
    <button
      type="button"
      title="粗体（Ctrl+B）"
      aria-label="粗体"
      :aria-pressed="active.bold"
      :class="formatButtonClass(active.bold)"
      @click="editor?.toggleBold()"
    >
      <strong class="text-[15px] leading-none">B</strong>
    </button>
    <button
      type="button"
      title="斜体（Ctrl+I）"
      aria-label="斜体"
      :aria-pressed="active.italic"
      :class="formatButtonClass(active.italic)"
      @click="editor?.toggleItalic()"
    >
      <em class="text-[15px] leading-none">I</em>
    </button>
    <button
      type="button"
      title="删除线"
      aria-label="删除线"
      :aria-pressed="active.strike"
      :class="formatButtonClass(active.strike)"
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
      :class="formatButtonClass(active.h1)"
      @click="editor?.setHeading(1)"
    >
      <span class="text-[12px] font-semibold tracking-tight">H1</span>
    </button>
    <button
      type="button"
      title="二级标题"
      aria-label="二级标题"
      :aria-pressed="active.h2"
      :class="formatButtonClass(active.h2)"
      @click="editor?.setHeading(2)"
    >
      <span class="text-[12px] font-semibold tracking-tight">H2</span>
    </button>
    <button
      type="button"
      title="三级标题"
      aria-label="三级标题"
      :aria-pressed="active.h3"
      :class="formatButtonClass(active.h3)"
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
      :class="formatButtonClass(active.bullet)"
      @click="editor?.toggleBulletList()"
    >
      <WriterToolbarIcon name="bullet-list" />
    </button>
    <button
      type="button"
      title="有序列表"
      aria-label="有序列表"
      :aria-pressed="active.ordered"
      :class="formatButtonClass(active.ordered)"
      @click="editor?.toggleOrderedList()"
    >
      <WriterToolbarIcon name="ordered-list" />
    </button>
    <button
      type="button"
      title="引用"
      aria-label="引用"
      :aria-pressed="active.quote"
      :class="formatButtonClass(active.quote)"
      @click="editor?.toggleBlockquote()"
    >
      <WriterToolbarIcon name="blockquote" />
    </button>
    <button
      type="button"
      title="代码块"
      aria-label="代码块"
      :aria-pressed="active.code"
      :class="formatButtonClass(active.code)"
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
      :class="formatButtonClass(active.link)"
      @click="setLink"
    >
      <WriterToolbarIcon name="link" />
    </button>
    <button
      v-if="active.link"
      type="button"
      title="移除链接"
      aria-label="移除链接"
      :class="formatButtonClass(false)"
      @click="unsetLink"
    >
      <WriterToolbarIcon name="unlink" />
    </button>
    <button
      type="button"
      title="插入图片"
      aria-label="插入图片"
      :class="formatButtonClass(false)"
      @click="emit('insertImage')"
    >
      <WriterToolbarIcon name="image" />
    </button>
    <button
      type="button"
      title="分割线"
      aria-label="分割线"
      :class="formatButtonClass(false)"
      @click="editor?.setHorizontalRule()"
    >
      <WriterToolbarIcon name="divider" />
    </button>
  </div>
</template>
