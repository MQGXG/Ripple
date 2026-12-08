/**
 * 与 Rust `domain::document::count_words` 保持一致的字数统计：
 * 按非空白字符计数，标点、数字和字母都各算 1 个字。
 *
 * 前端只在编辑过程中用于实时提示；持久化的 `word_count` 仍由服务端派生。
 */
export function countWords(text: string): number {
  let count = 0

  for (const char of text) {
    if (!/\s/u.test(char)) count += 1
  }

  return count
}

interface TextBuffer {
  value: string
}

const BLOCK_TYPES = new Set([
  'doc',
  'paragraph',
  'heading',
  'blockquote',
  'bulletList',
  'orderedList',
  'listItem',
  'codeBlock',
  'horizontalRule',
])

/**
 * 与 Rust `domain::document::document_text` 保持一致的 TipTap JSON 文本提取。
 * 图片取 alt 文本，硬换行与块级节点补换行，保证实时字数与服务端口径一致。
 */
export function documentTextFromJson(value: unknown): string {
  const buffer: TextBuffer = { value: '' }
  walkNode(value, buffer)
  return buffer.value.trimEnd()
}

function walkNode(node: unknown, buffer: TextBuffer): void {
  if (!node || typeof node !== 'object') return

  const record = node as Record<string, unknown>

  if (typeof record.text === 'string') {
    buffer.value += record.text
  }

  if (record.type === 'hardBreak') {
    buffer.value += '\n'
  }

  if (record.type === 'image') {
    const attrs = record.attrs
    if (attrs && typeof attrs === 'object') {
      const alt = (attrs as Record<string, unknown>).alt
      if (typeof alt === 'string') buffer.value += alt
    }
  }

  if (Array.isArray(record.content)) {
    for (const child of record.content) {
      walkNode(child, buffer)
    }
  }

  if (
    typeof record.type === 'string' &&
    BLOCK_TYPES.has(record.type) &&
    !buffer.value.endsWith('\n')
  ) {
    buffer.value += '\n'
  }
}
