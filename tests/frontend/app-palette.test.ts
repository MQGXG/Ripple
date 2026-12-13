import fs from 'node:fs'
import path from 'node:path'
import { describe, expect, it } from 'vitest'

import { appThemeTokenColors } from '@/theme/appPalette'

const tokens = fs.readFileSync(path.resolve('src/styles/tokens.css'), 'utf8')

const LIGHT_BLOCK =
  /^:root,\s*\[data-reader-theme='light'\],\s*\[data-writer-theme='light'\]\s*\{([\s\S]*?)\n\}/m
const DARK_BLOCK =
  /^\[data-theme='dark'\],\s*\[data-reader-theme='dark'\],\s*\[data-writer-theme='dark'\]\s*\{([\s\S]*?)\n\}/m

/** 取出一个 token 块里的自定义属性声明。 */
function declarations(block: string): Map<string, string> {
  const map = new Map<string, string>()
  for (const line of block.split('\n')) {
    const match = /^\s*(--[a-z0-9-]+):\s*(.+?);\s*$/i.exec(line)
    if (match) map.set(match[1], match[2])
  }
  return map
}

/** 解析一层 var(--x) 引用，避免测试里重复写十六进制。 */
function resolve(map: Map<string, string>, name: string): string {
  const raw = map.get(name)
  if (!raw) throw new Error(`missing token ${name}`)
  const reference = /^var\((--[a-z0-9-]+)\)$/i.exec(raw.trim())
  return reference ? resolve(map, reference[1]) : raw.trim()
}

function tokenColors(selector: RegExp) {
  const block = selector.exec(tokens)?.[1]
  expect(block, `missing tokens.css block ${selector}`).toBeTruthy()
  const map = declarations(block!)
  return {
    background: resolve(map, '--ripple-canvas'),
    surface: resolve(map, '--ripple-surface'),
    surfaceMuted: resolve(map, '--ripple-muted'),
    text: resolve(map, '--ripple-text'),
    accent: resolve(map, '--ripple-accent'),
    border: resolve(map, '--ripple-border'),
    onAccent: resolve(map, '--ripple-on-accent'),
  }
}

describe('appPalette', () => {
  it('mirrors the light semantic tokens from tokens.css', () => {
    expect(appThemeTokenColors('light')).toMatchObject(tokenColors(LIGHT_BLOCK))
  })

  it('mirrors the dark semantic tokens from tokens.css', () => {
    expect(appThemeTokenColors('dark')).toMatchObject(tokenColors(DARK_BLOCK))
  })

  it('keeps highlight colors aligned with tokens.css', () => {
    const names = ['yellow', 'green', 'blue', 'pink'] as const
    const sides = [
      { side: 'light' as const, selector: LIGHT_BLOCK },
      { side: 'dark' as const, selector: DARK_BLOCK },
    ]

    for (const { side, selector } of sides) {
      const block = selector.exec(tokens)?.[1]
      expect(block, `missing tokens.css block for ${side}`).toBeTruthy()
      const map = declarations(block!)
      for (const name of names) {
        expect(appThemeTokenColors(side).highlight[name]).toBe(
          resolve(map, `--ripple-highlight-${name}`),
        )
      }
    }
  })
})
