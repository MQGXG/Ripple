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
