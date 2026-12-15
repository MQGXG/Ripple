import fs from 'node:fs'
import path from 'node:path'
import { describe, expect, it } from 'vitest'

const read = (file: string) => fs.readFileSync(path.resolve(file), 'utf8')

const coverGridPages = [
  'src/features/library/pages/LibraryPage.vue',
  'src/features/writer/pages/WriterDeskPage.vue',
  'src/features/writer/pages/WriterSortPage.vue',
]

describe('封面卡片网格自适应列宽', () => {
  it('main.css 定义 .cover-grid，列宽在 170–220px 区间自动增减', () => {
    const css = read('src/styles/main.css')

    // 固定列数断点在窗口放大后只会把封面拉大；auto-fill + 上下限让列数随内容宽度增长。
    expect(css).toMatch(
      /\.cover-grid\s*\{[^}]*display:\s*grid;[^}]*grid-template-columns:\s*repeat\(\s*auto-fill,\s*minmax\(min\(100%,\s*170px\),\s*220px\)\s*\);/s,
    )
  })

  it('书库、码字台与排序页使用 .cover-grid，不再使用固定列数网格', () => {
    for (const file of coverGridPages) {
      const source = read(file)

      expect(source).toContain('cover-grid')
      expect(source).not.toMatch(/\bxl:grid-cols-5\b/)
    }
  })
})
