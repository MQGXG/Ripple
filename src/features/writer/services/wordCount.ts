/**
 * 与 Rust `domain::document::count_words` 保持一致的混合字数统计：
 * CJK 字符逐字计数，连续字母 / 数字串按 1 个词，忽略空白与标点。
 *
 * 前端只在编辑过程中用于实时提示；持久化的 `word_count` 仍由服务端派生。
 */
export function countWords(text: string): number {
  let count = 0
  let inWord = false

  for (const char of text) {
    if (isCjk(char)) {
      if (inWord) {
        count += 1
        inWord = false
      }
      count += 1
    } else if (isWordCharacter(char)) {
      inWord = true
    } else if (inWord) {
      count += 1
      inWord = false
    }
  }

  if (inWord) count += 1

  return count
}

function isCjk(char: string): boolean {
  const code = char.codePointAt(0)

  if (code === undefined) return false

  return (
    (code >= 0x3040 && code <= 0x30ff) ||
    (code >= 0x3400 && code <= 0x4dbf) ||
    (code >= 0x4e00 && code <= 0x9fff) ||
    (code >= 0xf900 && code <= 0xfaff) ||
    (code >= 0xac00 && code <= 0xd7af) ||
    (code >= 0x20000 && code <= 0x2fa1f)
  )
}

const WORD_CHARACTER = /[\p{L}\p{N}]/u

function isWordCharacter(char: string): boolean {
  return WORD_CHARACTER.test(char)
}
