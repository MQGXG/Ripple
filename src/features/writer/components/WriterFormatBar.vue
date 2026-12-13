<script setup lang="ts">
import { computed, ref } from 'vue'

import { formatButtonClass } from '@/features/writer/components/writerToolbarClasses'
import WriterLinkDialog from '@/features/writer/components/WriterLinkDialog.vue'
import WriterTablePicker from '@/features/writer/components/WriterTablePicker.vue'
import WriterToolbarIcon from '@/features/writer/components/WriterToolbarIcon.vue'
import type { EditorAdapter } from '@/features/writer/services/editor/editorAdapter'

const props = withDefaults(
  defineProps<{
    editor: EditorAdapter | null
    tick: number
    /** 备忘录等没有附件归属的实体不提供图片插入，避免产生无主文件。 */
    enableImages?: boolean
  }>(),
  { enableImages: true },
)

const emit = defineEmits<{
  insertImage: []
}>()

const linkDialogOpen = ref(false)
const linkInitialUrl = ref('')
const tableButton = ref<HTMLElement | null>(null)
const tablePickerOpen = ref(false)
const tableAnchor = ref<{ left: number; top: number } | null>(null)

const imageWidthPresets: ReadonlyArray<{ label: string; width: number | null }> = [
  { label: '25%', width: 25 },
  { label: '50%', width: 50 },
  { label: '75%', width: 75 },
  { label: '100%', width: 100 },
  { label: '原图', width: null },
]

const active = computed(() => {
  void props.tick

  const image = props.editor?.isActive('image') ?? false
  const h1 = props.editor?.isActive('heading', { level: 1 }) ?? false
  const h2 = props.editor?.isActive('heading', { level: 2 }) ?? false
  const h3 = props.editor?.isActive('heading', { level: 3 }) ?? false
  const bullet = props.editor?.isActive('bulletList') ?? false
  const ordered = props.editor?.isActive('orderedList') ?? false
  const quote = props.editor?.isActive('blockquote') ?? false
  const codeBlock = props.editor?.isActive('codeBlock') ?? false

  return {
    bold: props.editor?.isActive('bold') ?? false,
    italic: props.editor?.isActive('italic') ?? false,
    underline: props.editor?.isActive('underline') ?? false,
    strike: props.editor?.isActive('strike') ?? false,
    inlineCode: props.editor?.isActive('code') ?? false,
    h1,
    h2,
    h3,
    // 列表、引用、代码块里的段落不点亮“正文”，避免与块级格式冲突。
    paragraph:
      (props.editor?.isActive('paragraph') ?? false) &&
      !h1 &&
      !h2 &&
      !h3 &&
      !bullet &&
      !ordered &&
      !quote &&
      !codeBlock,
    bullet,
    ordered,
    quote,
    codeBlock,
    link: props.editor?.isActive('link') ?? false,
    table: props.editor?.isActive('table') ?? false,
    image,
    imageWidth: image ? (props.editor?.getImageWidth() ?? null) : null,
    imageAlign: image ? (props.editor?.getImageAlign() ?? 'center') : 'center',
  }
})

function openLinkDialog() {
  linkInitialUrl.value = props.editor?.getLinkHref() ?? ''
  linkDialogOpen.value = true
}

function saveLink(url: string) {
  props.editor?.setLink(url)
  linkDialogOpen.value = false
}

function removeLink() {
  props.editor?.unsetLink()
  linkDialogOpen.value = false
}

function toggleTablePicker() {
  if (tablePickerOpen.value) {
    tablePickerOpen.value = false
    return
  }

  const rect = tableButton.value?.getBoundingClientRect()
  if (!rect) return

  tableAnchor.value = { left: rect.left, top: rect.bottom + 6 }
  tablePickerOpen.value = true
}

function insertTable(rows: number, cols: number) {
  props.editor?.insertTable(rows, cols)
  tablePickerOpen.value = false
}
</script>

<template>
  <div
    class="chrome-scope reader-hide-scrollbar absolute left-3 top-full z-30 mt-1 flex max-w-[calc(100%-1.5rem)] items-center gap-0.5 overflow-x-auto rounded-lg border border-line bg-canvas/95 px-2 py-1.5 shadow-md backdrop-blur"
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
      title="下划线（Ctrl+U）"
      aria-label="下划线"
      :aria-pressed="active.underline"
      :class="formatButtonClass(active.underline)"
      @click="editor?.toggleUnderline()"
    >
      <span class="text-[15px] leading-none underline">U</span>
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
    <button
      type="button"
      title="行内代码（Ctrl+E）"
      aria-label="行内代码"
      :aria-pressed="active.inlineCode"
      :class="formatButtonClass(active.inlineCode)"
      @click="editor?.toggleCode()"
    >
      <span class="font-mono text-[12px] leading-none">&lt;/&gt;</span>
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
    <button
      type="button"
      title="正文段落"
      aria-label="正文段落"
      :aria-pressed="active.paragraph"
      :class="formatButtonClass(active.paragraph)"
      @click="editor?.setParagraph()"
    >
      <span class="text-[11px] font-medium">正文</span>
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
      :aria-pressed="active.codeBlock"
      :class="formatButtonClass(active.codeBlock)"
      @click="editor?.toggleCodeBlock()"
    >
      <WriterToolbarIcon name="code" />
    </button>

    <span class="mx-1 h-6 w-px shrink-0 bg-line" />

    <button
      type="button"
      title="插入 / 编辑链接"
      aria-label="插入链接"
      :aria-pressed="active.link"
      :class="formatButtonClass(active.link)"
      @click="openLinkDialog"
    >
      <WriterToolbarIcon name="link" />
    </button>
    <button
      v-if="active.link"
      type="button"
      title="移除链接"
      aria-label="移除链接"
      :class="formatButtonClass(false)"
      @click="removeLink"
    >
      <WriterToolbarIcon name="unlink" />
    </button>
    <button
      v-if="enableImages"
      type="button"
      title="插入图片"
      aria-label="插入图片"
      :class="formatButtonClass(false)"
      @click="emit('insertImage')"
    >
      <WriterToolbarIcon name="image" />
    </button>
    <button
      ref="tableButton"
      type="button"
      title="插入表格"
      aria-label="插入表格"
      :aria-expanded="tablePickerOpen"
      :aria-pressed="tablePickerOpen"
      data-writer-table-trigger
      :class="formatButtonClass(tablePickerOpen)"
      @click="toggleTablePicker"
    >
      <WriterToolbarIcon name="table" />
    </button>

    <template v-if="enableImages && active.image">
      <span class="mx-1 h-6 w-px shrink-0 bg-line" />
      <button
        type="button"
        title="图片左对齐"
        aria-label="图片左对齐"
        :aria-pressed="active.imageAlign === 'left'"
        :class="formatButtonClass(active.imageAlign === 'left')"
        @click="editor?.setImageAlign('left')"
      >
        <WriterToolbarIcon name="align-left" />
      </button>
      <button
        type="button"
        title="图片居中"
        aria-label="图片居中"
        :aria-pressed="active.imageAlign === 'center'"
        :class="formatButtonClass(active.imageAlign === 'center')"
        @click="editor?.setImageAlign('center')"
      >
        <WriterToolbarIcon name="align-center" />
      </button>
      <button
        type="button"
        title="图片右对齐"
        aria-label="图片右对齐"
        :aria-pressed="active.imageAlign === 'right'"
        :class="formatButtonClass(active.imageAlign === 'right')"
        @click="editor?.setImageAlign('right')"
      >
        <WriterToolbarIcon name="align-right" />
      </button>

      <span class="mx-1 h-6 w-px shrink-0 bg-line" />
      <span class="shrink-0 px-1 text-[11px] text-ink/45">宽度</span>
      <button
        v-for="preset in imageWidthPresets"
        :key="preset.label"
        type="button"
        :title="`图片宽度 ${preset.label}`"
        :aria-label="`图片宽度 ${preset.label}`"
        :aria-pressed="active.imageWidth === preset.width"
        :class="formatButtonClass(active.imageWidth === preset.width)"
        @click="editor?.setImageWidth(preset.width)"
      >
        <span class="text-[11px] leading-none">{{ preset.label }}</span>
      </button>
    </template>

    <template v-if="active.table">
      <span class="mx-1 h-6 w-px shrink-0 bg-line" />
      <button
        type="button"
        title="在下方添加一行"
        aria-label="添加行"
        :class="formatButtonClass(false)"
        @click="editor?.addTableRow()"
      >
        <span class="text-[11px] leading-none">+行</span>
      </button>
      <button
        type="button"
        title="删除当前行"
        aria-label="删除行"
        :class="formatButtonClass(false)"
        @click="editor?.deleteTableRow()"
      >
        <span class="text-[11px] leading-none">−行</span>
      </button>
      <button
        type="button"
        title="在右侧添加一列"
        aria-label="添加列"
        :class="formatButtonClass(false)"
        @click="editor?.addTableColumn()"
      >
        <span class="text-[11px] leading-none">+列</span>
      </button>
      <button
        type="button"
        title="删除当前列"
        aria-label="删除列"
        :class="formatButtonClass(false)"
        @click="editor?.deleteTableColumn()"
      >
        <span class="text-[11px] leading-none">−列</span>
      </button>
      <button
        type="button"
        title="删除整个表格"
        aria-label="删除表格"
        :class="formatButtonClass(false)"
        @click="editor?.deleteTable()"
      >
        <span class="text-[11px] leading-none">删表</span>
      </button>
    </template>

    <button
      type="button"
      title="分割线"
      aria-label="分割线"
      :class="formatButtonClass(false)"
      @click="editor?.setHorizontalRule()"
    >
      <WriterToolbarIcon name="divider" />
    </button>
    <button
      type="button"
      title="清除格式"
      aria-label="清除格式"
      :class="formatButtonClass(false)"
      @click="editor?.clearFormat()"
    >
      <WriterToolbarIcon name="clear-format" />
    </button>

    <WriterLinkDialog
      :open="linkDialogOpen"
      :initial-url="linkInitialUrl"
      @save="saveLink"
      @remove="removeLink"
      @close="linkDialogOpen = false"
    />

    <WriterTablePicker
      :open="tablePickerOpen"
      :anchor="tableAnchor"
      @pick="insertTable"
      @close="tablePickerOpen = false"
    />
  </div>
</template>
