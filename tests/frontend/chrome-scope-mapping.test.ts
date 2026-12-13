import fs from 'node:fs'
import path from 'node:path'
import { describe, expect, it } from 'vitest'

const read = (file: string) => fs.readFileSync(path.resolve(file), 'utf8')

function rootAside(source: string): string {
  return source.match(/<aside[^>]*>/)?.[0] ?? ''
}

describe('浮层与侧边栏取色映射', () => {
  it('chrome-scope 把侧栏与画布分别映射到专用 token', () => {
    const css = read('src/styles/main.css')

    expect(css).toContain('--ripple-sidebar: var(--ripple-chrome-sidebar)')
    expect(css).toContain('--ripple-canvas: var(--ripple-chrome)')
  })

  it('两侧栏根节点都用 bg-sidebar，侧栏颜色与不透明度才生效', () => {
    for (const file of [
      'src/features/reader/components/ReaderSidebar.vue',
      'src/features/writer/components/WriterSidebar.vue',
    ]) {
      const aside = rootAside(read(file))

      expect(aside).toContain('chrome-scope')
      expect(aside).toContain('bg-sidebar')
      // 二次透明度会让 100% 只剩 50%，bg-canvas 会吃到浮层色而不是侧栏色。
      expect(aside).not.toContain('bg-sidebar/50')
      expect(aside).not.toMatch(/\bbg-canvas\b/)
    }
  })

  it('跟随外观的遮罩不再叠加可读性下限', () => {
    const source = read('src/features/reader/composables/useReaderPreferencesBridge.ts')

    expect(source).not.toContain('MIN_READER_SCRIM_ALPHA')
    expect(source).not.toContain('Math.max(scrim')
  })
})
