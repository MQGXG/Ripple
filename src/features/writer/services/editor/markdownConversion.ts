import { Editor } from '@tiptap/vue-3'
import type { JSONContent } from '@tiptap/vue-3'
import StarterKit from '@tiptap/starter-kit'
import { TableKit } from '@tiptap/extension-table'
import { Markdown } from '@tiptap/markdown'

import { DocumentImage } from './extensions/DocumentImage'

const SUPPORTED_NODES = new Set([
  'doc',
  'paragraph',
  'text',
  'heading',
  'blockquote',
  'bulletList',
  'orderedList',
  'listItem',
  'codeBlock',
  'horizontalRule',
  'hardBreak',
  'image',
  'table',
  'tableRow',
  'tableHeader',
  'tableCell',
])

const SUPPORTED_MARKS = new Set(['bold', 'italic', 'strike', 'code', 'link'])

export interface MarkdownParseResult {
  contentJson: Record<string, unknown>
  warnings: string[]
}

export interface MarkdownSerializeResult {
  markdown: string
  warnings: string[]
}

export function parseMarkdownToDocument(text: string): MarkdownParseResult {
  const editor = new Editor({
    extensions: [
      StarterKit.configure({ link: { openOnClick: false } }),
      TableKit.configure({ table: { resizable: false } }),
      DocumentImage,
      Markdown,
    ],
    content: text,
    contentType: 'markdown',
  })

  try {
    return {
      contentJson: editor.getJSON() as unknown as Record<string, unknown>,
      warnings: detectMarkdownWarnings(text),
    }
  } finally {
    editor.destroy()
  }
}

export function serializeDocumentToMarkdown(
  contentJson: Record<string, unknown>,
): MarkdownSerializeResult {
  const editor = new Editor({
    extensions: [
      StarterKit.configure({ link: { openOnClick: false } }),
      TableKit.configure({ table: { resizable: false } }),
      DocumentImage,
      Markdown,
    ],
    content: contentJson as unknown as JSONContent,
  })

  try {
    return {
      markdown: editor.getMarkdown(),
      warnings: detectJsonWarnings(contentJson),
    }
  } finally {
    editor.destroy()
  }
}

export function detectMarkdownWarnings(text: string): string[] {
  const warnings = new Set<string>()

  if (/^\s*[-*+]\s+\[[ xX]\]/m.test(text)) {
    warnings.add('任务列表暂不支持导入，复选框会按普通列表处理。')
  }

  if (/\[\^[^\]]+\]/.test(text)) {
    warnings.add('脚注暂不支持导入。')
  }

  if (/<[a-z][^>]*>/i.test(text)) {
    warnings.add('原始 HTML 不会被保留，可能被转换为纯文本或丢弃。')
  }

  if (/!\[[^\]]*\]\(\s*(?:https?:)?\/\//i.test(text)) {
    warnings.add('远程图片不会自动抓取，需在编辑器中重新插入。')
  } else if (/!\[[^\]]*\]\((?!attachments\/)[^)]+\)/i.test(text)) {
    warnings.add('本地图片引用不会自动复制，需在编辑器中重新插入。')
  }

  return [...warnings]
}

export function detectJsonWarnings(contentJson: Record<string, unknown>): string[] {
  const warnings = new Set<string>()
  walkJson(contentJson, (node) => {
    const type = typeof node.type === 'string' ? node.type : ''
    if (type && !SUPPORTED_NODES.has(type)) {
      warnings.add(`节点「${type}」不在 Markdown 支持范围内，导出时可能丢失。`)
    }

    if (type === 'image') {
      const attrs = node.attrs as Record<string, unknown> | undefined
      const src = typeof attrs?.src === 'string' ? attrs.src : ''
      if (src && !src.startsWith('attachments/')) {
        warnings.add('文档包含非资料库图片，导出后可能无法显示。')
      }
    }

    if (Array.isArray(node.marks)) {
      for (const mark of node.marks) {
        const markType =
          mark && typeof mark === 'object' && typeof (mark as Record<string, unknown>).type === 'string'
            ? String((mark as Record<string, unknown>).type)
            : ''
        if (markType && !SUPPORTED_MARKS.has(markType)) {
          warnings.add(`文本格式「${markType}」不在 Markdown 支持范围内，导出时可能丢失。`)
        }
      }
    }
  })

  return [...warnings]
}

function walkJson(value: unknown, onNode: (node: Record<string, unknown>) => void): void {
  if (Array.isArray(value)) {
    for (const item of value) walkJson(item, onNode)
    return
  }

  if (!value || typeof value !== 'object') return
  const node = value as Record<string, unknown>
  onNode(node)

  if (Array.isArray(node.content)) {
    for (const child of node.content) walkJson(child, onNode)
  }
}
