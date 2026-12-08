export type DiffPartType = 'equal' | 'insert' | 'delete'

export interface DiffPart {
  type: DiffPartType
  text: string
}

export interface TextDiffResult {
  parts: DiffPart[]
  simplified: boolean
}

const MAX_FULL_DIFF_CHARS = 200_000
const MAX_PARAGRAPH_CHAR_PRODUCT = 2_000_000

/**
 * 比较当前正文与历史版本。oldText = 当前正文，newText = 历史版本：
 * insert 表示历史版本里有、当前没有（恢复后会新增）；
 * delete 表示当前有、历史版本没有（恢复后会删除）。
 */
export function diffText(
  currentText: string,
  versionText: string,
  maxChars = MAX_FULL_DIFF_CHARS,
): TextDiffResult {
  if (currentText === versionText) {
    return {
      parts: currentText ? [{ type: 'equal', text: currentText }] : [],
      simplified: false,
    }
  }

  const simplified =
    currentText.length > maxChars || versionText.length > maxChars

  const currentParagraphs = splitParagraphs(currentText)
  const versionParagraphs = splitParagraphs(versionText)

  if (currentParagraphs.length * versionParagraphs.length > 1_000_000) {
    return {
      parts: [
        { type: 'delete', text: currentText },
        { type: 'insert', text: versionText },
      ],
      simplified: true,
    }
  }

  const blocks = lcsBlocks(currentParagraphs, versionParagraphs)

  const parts: DiffPart[] = []
  let blockIndex = 0

  while (blockIndex < blocks.length) {
    const block = blocks[blockIndex]

    if (block.type === 'equal') {
      pushPart(parts, 'equal', block.items.join(''))
      blockIndex += 1
      continue
    }

    const deleted: string[] = []
    const inserted: string[] = []

    while (blockIndex < blocks.length && blocks[blockIndex].type !== 'equal') {
      const next = blocks[blockIndex]

      if (next.type === 'delete') deleted.push(...next.items)
      if (next.type === 'insert') inserted.push(...next.items)
      blockIndex += 1
    }

    const paired = Math.min(deleted.length, inserted.length)

    for (let index = 0; index < paired; index += 1) {
      const oldParagraph = deleted[index]
      const newParagraph = inserted[index]

      if (simplified) {
        pushPart(parts, 'delete', oldParagraph)
        pushPart(parts, 'insert', newParagraph)
        continue
      }

      const paragraphDiff = charDiff(oldParagraph, newParagraph)
      for (const part of paragraphDiff.parts) pushPart(parts, part.type, part.text)
    }

    for (let index = paired; index < deleted.length; index += 1) {
      pushPart(parts, 'delete', deleted[index])
    }

    for (let index = paired; index < inserted.length; index += 1) {
      pushPart(parts, 'insert', inserted[index])
    }
  }

  return { parts, simplified }
}

function splitParagraphs(text: string): string[] {
  const lines = text.split('\n')
  return lines.map((line, index) =>
    index < lines.length - 1 ? `${line}\n` : line,
  )
}

interface DiffBlock<T> {
  type: DiffPartType
  items: T[]
}

function lcsBlocks<T>(oldItems: T[], newItems: T[]): DiffBlock<T>[] {
  const rows = oldItems.length
  const cols = newItems.length
  const table = Array.from({ length: rows + 1 }, () => new Uint32Array(cols + 1))

  for (let row = rows - 1; row >= 0; row -= 1) {
    for (let col = cols - 1; col >= 0; col -= 1) {
      table[row][col] =
        oldItems[row] === newItems[col]
          ? table[row + 1][col + 1] + 1
          : Math.max(table[row + 1][col], table[row][col + 1])
    }
  }

  const blocks: DiffBlock<T>[] = []
  let row = 0
  let col = 0

  while (row < rows && col < cols) {
    if (oldItems[row] === newItems[col]) {
      appendBlock(blocks, 'equal', oldItems[row])
      row += 1
      col += 1
    } else if (table[row + 1][col] >= table[row][col + 1]) {
      appendBlock(blocks, 'delete', oldItems[row])
      row += 1
    } else {
      appendBlock(blocks, 'insert', newItems[col])
      col += 1
    }
  }

  while (row < rows) {
    appendBlock(blocks, 'delete', oldItems[row])
    row += 1
  }

  while (col < cols) {
    appendBlock(blocks, 'insert', newItems[col])
    col += 1
  }

  return blocks
}

function appendBlock<T>(blocks: DiffBlock<T>[], type: DiffPartType, item: T) {
  const last = blocks[blocks.length - 1]

  if (last && last.type === type) {
    last.items.push(item)
    return
  }

  blocks.push({ type, items: [item] })
}

function charDiff(oldText: string, newText: string): TextDiffResult {
  if (oldText === newText) {
    return {
      parts: oldText ? [{ type: 'equal', text: oldText }] : [],
      simplified: false,
    }
  }

  const oldChars = Array.from(oldText)
  const newChars = Array.from(newText)

  if (oldChars.length * newChars.length > MAX_PARAGRAPH_CHAR_PRODUCT) {
    return {
      parts: [
        { type: 'delete', text: oldText },
        { type: 'insert', text: newText },
      ],
      simplified: true,
    }
  }

  const rows = oldChars.length
  const cols = newChars.length
  const table = Array.from({ length: rows + 1 }, () => new Uint32Array(cols + 1))

  for (let row = rows - 1; row >= 0; row -= 1) {
    for (let col = cols - 1; col >= 0; col -= 1) {
      table[row][col] =
        oldChars[row] === newChars[col]
          ? table[row + 1][col + 1] + 1
          : Math.max(table[row + 1][col], table[row][col + 1])
    }
  }

  const parts: DiffPart[] = []
  let row = 0
  let col = 0

  while (row < rows && col < cols) {
    if (oldChars[row] === newChars[col]) {
      pushPart(parts, 'equal', oldChars[row])
      row += 1
      col += 1
    } else if (table[row + 1][col] >= table[row][col + 1]) {
      pushPart(parts, 'delete', oldChars[row])
      row += 1
    } else {
      pushPart(parts, 'insert', newChars[col])
      col += 1
    }
  }

  while (row < rows) {
    pushPart(parts, 'delete', oldChars[row])
    row += 1
  }

  while (col < cols) {
    pushPart(parts, 'insert', newChars[col])
    col += 1
  }

  return { parts, simplified: false }
}

function pushPart(parts: DiffPart[], type: DiffPartType, text: string) {
  if (!text) return

  const last = parts[parts.length - 1]

  if (last && last.type === type) {
    last.text += text
    return
  }

  parts.push({ type, text })
}
