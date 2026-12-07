<script setup lang="ts">
import { computed } from 'vue'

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
    'flex h-7 min-w-7 shrink-0 items-center justify-center rounded px-1.5 text-[11px] font-medium transition disabled:cursor-not-allowed disabled:opacity-40',
    isActive
      ? 'bg-surface-muted text-ink'
      : 'text-ink/55 hover:bg-surface-muted hover:text-ink',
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
    <div class="reader-hide-scrollbar flex min-w-0 flex-1 items-center gap-0.5 overflow-x-auto px-3 py-1.5">
      <slot name="start" />
      <button
        type="button"
        title="粗体"
        :class="buttonClass(active.bold)"
        @click="editor?.toggleBold()"
      >
        <strong>B</strong>
      </button>
      <button
        type="button"
        title="斜体"
        :class="buttonClass(active.italic)"
        @click="editor?.toggleItalic()"
      >
        <em>I</em>
      </button>
      <button
        type="button"
        title="删除线"
        :class="buttonClass(active.strike)"
        @click="editor?.toggleStrike()"
      >
        <span class="line-through">S</span>
      </button>

      <span class="mx-1 h-5 w-px shrink-0 bg-line" />

      <button
        type="button"
        title="一级标题"
        :class="buttonClass(active.h1)"
        @click="editor?.setHeading(1)"
      >
        H1
      </button>
      <button
        type="button"
        title="二级标题"
        :class="buttonClass(active.h2)"
        @click="editor?.setHeading(2)"
      >
        H2
      </button>
      <button
        type="button"
        title="三级标题"
        :class="buttonClass(active.h3)"
        @click="editor?.setHeading(3)"
      >
        H3
      </button>

      <span class="mx-1 h-5 w-px shrink-0 bg-line" />

      <button
        type="button"
        title="无序列表"
        :class="buttonClass(active.bullet)"
        @click="editor?.toggleBulletList()"
      >
        •
      </button>
      <button
        type="button"
        title="有序列表"
        :class="buttonClass(active.ordered)"
        @click="editor?.toggleOrderedList()"
      >
        1.
      </button>
      <button
        type="button"
        title="引用"
        :class="buttonClass(active.quote)"
        @click="editor?.toggleBlockquote()"
      >
        ❝
      </button>
      <button
        type="button"
        title="代码块"
        :class="buttonClass(active.code)"
        @click="editor?.toggleCodeBlock()"
      >
        &lt;/&gt;
      </button>

      <span class="mx-1 h-5 w-px shrink-0 bg-line" />

      <button
        type="button"
        title="链接"
        :class="buttonClass(active.link)"
        @click="setLink"
      >
        ↗
      </button>
      <button
        v-if="active.link"
        type="button"
        title="移除链接"
        :class="buttonClass(false)"
        @click="unsetLink"
      >
        ⨯
      </button>
      <button
        type="button"
        title="插入图片"
        :class="buttonClass(false)"
        @click="emit('insertImage')"
      >
        ▧
      </button>
      <button
        type="button"
        title="分割线"
        :class="buttonClass(false)"
        @click="editor?.setHorizontalRule()"
      >
        —
      </button>

      <span class="mx-1 h-5 w-px shrink-0 bg-line" />

      <button
        type="button"
        title="撤销"
        :class="buttonClass(false)"
        :disabled="!editor?.canUndo()"
        @click="editor?.undo()"
      >
        ↶
      </button>
      <button
        type="button"
        title="重做"
        :class="buttonClass(false)"
        :disabled="!editor?.canRedo()"
        @click="editor?.redo()"
      >
        ↷
      </button>
    </div>

    <div class="flex shrink-0 items-center gap-0.5 border-l border-line px-2 py-1.5">
      <slot name="end" />
    </div>
  </div>
</template>
