import fs from 'node:fs'
import path from 'node:path'
import { describe, expect, it } from 'vitest'

const read = (file: string) => fs.readFileSync(path.resolve(file), 'utf8')

// 收集所有 type="search" 输入框的 class，确保归一化后焦点态没有丢。
function searchInputs(): Array<{ file: string; tag: string }> {
  const found: Array<{ file: string; tag: string }> = []

  const walk = (dir: string) => {
    for (const entry of fs.readdirSync(dir, { withFileTypes: true })) {
      const full = path.join(dir, entry.name)
      if (entry.isDirectory()) {
        walk(full)
        continue
      }
      if (!entry.name.endsWith('.vue')) continue

      const source = fs.readFileSync(full, 'utf8')
      for (const match of source.matchAll(/<input\b[^>]*?type="search"[^>]*?>/gs)) {
        found.push({ file: path.relative(process.cwd(), full), tag: match[0] })
      }
    }
  }

  walk(path.resolve('src'))
  return found
}

const classOf = (tag: string) => tag.match(/class="([^"]*)"/)?.[1] ?? ''

describe('搜索输入框的原生外观归一化', () => {
  it('WebView2 原生 searchfield 外观与蓝色取消按钮被关闭', () => {
    const css = read('src/styles/main.css')

    // 没有这两条，Chromium 会额外画一个系统蓝 X 和原生装饰，与页面清空按钮重复。
    expect(css).toMatch(/input\[type='search'\]\s*\{[^}]*appearance:\s*none/s)
    expect(css).toMatch(
      /input\[type='search'\]::-webkit-search-cancel-button\s*\{\s*display:\s*none/s,
    )
  })

  it('搜索框不再叠加全局 :focus-visible 轮廓，避免框中框', () => {
    const css = read('src/styles/main.css')

    // unlayered 的 outline 规则压过 Tailwind 的 outline-none，必须在这里显式排除。
    expect(css).toMatch(
      /\.ui-field:focus-visible,\s*input\[type='search'\]:focus-visible\s*\{\s*outline:\s*none/s,
    )
  })

  it('每个搜索输入框仍有可见焦点态', () => {
    const inputs = searchInputs()
    expect(inputs.length).toBeGreaterThan(0)

    for (const { tag } of inputs) {
      const classes = classOf(tag)
      const hasOwnFocus = /\bfocus(?:-within)?:/.test(classes) || classes.includes('ui-field')
      // SearchPage 的输入框由外层容器的 focus-within 表达焦点态。
      const delegated = tag.includes('aria-controls="search-results"')
      expect(hasOwnFocus || delegated, tag).toBe(true)
    }
  })

  it('搜索页只有一个清空入口，且可由辅助技术识别', () => {
    const source = read('src/features/search/pages/SearchPage.vue')
    const clearButtons = source.match(/title="清空"/g) ?? []

    expect(clearButtons).toHaveLength(1)
    expect(source).toContain('aria-label="清空"')
  })
})
