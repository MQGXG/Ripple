export interface TextNodeSpan {
  node: Text
  start: number
  end: number
}

export function collectTextSpans(root: HTMLElement): TextNodeSpan[] {
  const walker = document.createTreeWalker(root, NodeFilter.SHOW_TEXT)
  const spans: TextNodeSpan[] = []
  let cursor = 0

  while (walker.nextNode()) {
    const node = walker.currentNode as Text
    const length = node.data.length

    if (length === 0) continue

    spans.push({ node, start: cursor, end: cursor + length })
    cursor += length
  }

  return spans
}

export function textContentLength(root: HTMLElement): number {
  const spans = collectTextSpans(root)
  return spans.length > 0 ? spans[spans.length - 1]!.end : 0
}

/**
 * 把纯文本偏移转换为文本层里的 DOM Range。
 * 偏移以文本层所有文本节点拼接后的字符序号为准，不包含 `<br>`。
 */
export function rangeFromTextOffsets(root: HTMLElement, start: number, end: number): Range | null {
  if (end <= start) return null

  const spans = collectTextSpans(root)
  const startSpan = spans.find((span) => start < span.end)
  const endSpan = [...spans].reverse().find((span) => end > span.start)

  if (!startSpan || !endSpan) return null

  const startOffset = Math.max(0, start - startSpan.start)
  const endOffset = Math.min(endSpan.end - endSpan.start, end - endSpan.start)

  if (startOffset >= startSpan.node.data.length || endOffset <= 0) return null

  const range = document.createRange()
  range.setStart(startSpan.node, startOffset)
  range.setEnd(endSpan.node, endOffset)
  return range
}

/** 选区边界到文本层偏移；用于把浏览器选区写入 locator。 */
export function textOffsetAtPoint(root: HTMLElement, node: Node, offset: number): number | null {
  if (!root.contains(node)) return null

  try {
    const range = document.createRange()
    range.selectNodeContents(root)
    range.setEnd(node, offset)
    return range.toString().length
  } catch {
    return null
  }
}
