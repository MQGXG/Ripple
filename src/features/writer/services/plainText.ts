/**
 * 纯文本导入：按非空行拆成段落。
 * 中文小说常见一行一段，避免把整本书塞进一个段落。
 */
export function plainTextToDocument(text: string): Record<string, unknown> {
  const normalized = text.replace(/\r\n?/g, '\n')
  const paragraphs = normalized
    .split('\n')
    .map((line) => line.trim())
    .filter((line) => line.length > 0)

  return {
    type: 'doc',
    content: paragraphs.map((paragraph) => ({
      type: 'paragraph',
      content: [{ type: 'text', text: paragraph }],
    })),
  }
}
