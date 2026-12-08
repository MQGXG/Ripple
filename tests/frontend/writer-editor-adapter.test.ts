import { afterEach, describe, expect, it } from 'vitest'

import type { TipTapDoc } from '@/features/writer/services/editor/editorAdapter'
import { createTipTapEditorAdapter } from '@/features/writer/services/editor/tiptapAdapter'

const hosts: HTMLElement[] = []

afterEach(() => {
  for (const host of hosts) host.remove()
  hosts.length = 0
})

describe('tiptap editor adapter', () => {
  it('reads and writes TipTap JSON and text', () => {
    const host = document.createElement('div')
    document.body.appendChild(host)
    hosts.push(host)
    const adapter = createTipTapEditorAdapter({
      element: host,
      content: { type: 'doc', content: [] },
    })

    adapter.setContent({
      type: 'doc',
      content: [
        {
          type: 'paragraph',
          content: [{ type: 'text', text: '你好 world' }],
        },
      ],
    })

    expect(adapter.getText()).toContain('你好 world')
    expect(adapter.getJSON().type).toBe('doc')
    adapter.destroy()
  })

  it('keeps image src as a library-relative path in JSON', () => {
    const host = document.createElement('div')
    document.body.appendChild(host)
    hosts.push(host)
    const adapter = createTipTapEditorAdapter({
      element: host,
      content: { type: 'doc', content: [] },
    })

    adapter.setImage('attachments/abc.png', '示例')

    const json = adapter.getJSON() as TipTapDoc
    const image = findImage(json)
    expect(image?.attrs?.src).toBe('attachments/abc.png')
    expect(image?.attrs?.alt).toBe('示例')
    adapter.destroy()
  })

  it('finds, replaces one and replaces all matches', () => {
    const host = document.createElement('div')
    document.body.appendChild(host)
    hosts.push(host)
    const adapter = createTipTapEditorAdapter({
      element: host,
      content: { type: 'doc', content: [] },
    })

    adapter.setContent({
      type: 'doc',
      content: [
        {
          type: 'paragraph',
          content: [{ type: 'text', text: '江湖夜雨 江湖夜雨' }],
        },
      ],
    })

    expect(adapter.countMatches('江湖')).toBe(2)
    expect(adapter.findText('江湖')).toBe(true)
    expect(adapter.replaceText('江湖', '山河')).toBe(true)
    expect(adapter.countMatches('江湖')).toBe(1)
    expect(adapter.replaceAll('江湖', '山河')).toBe(1)
    expect(adapter.getText()).not.toContain('江湖')
    expect(adapter.getText()).toContain('山河夜雨')

    adapter.destroy()
  })

  it('returns false when no match exists', () => {
    const host = document.createElement('div')
    document.body.appendChild(host)
    hosts.push(host)
    const adapter = createTipTapEditorAdapter({
      element: host,
      content: {
        type: 'doc',
        content: [
          {
            type: 'paragraph',
            content: [{ type: 'text', text: '没有关键词' }],
          },
        ],
      },
    })

    expect(adapter.findText('缺失')).toBe(false)
    expect(adapter.replaceText('缺失', 'x')).toBe(false)
    expect(adapter.replaceAll('缺失', 'x')).toBe(0)

    adapter.destroy()
  })

  it('tidies consecutive and edge empty paragraphs', () => {
    const host = document.createElement('div')
    document.body.appendChild(host)
    hosts.push(host)
    const adapter = createTipTapEditorAdapter({
      element: host,
      content: { type: 'doc', content: [] },
    })

    adapter.setContent({
      type: 'doc',
      content: [
        { type: 'paragraph', content: [] },
        { type: 'paragraph', content: [{ type: 'text', text: '第一段' }] },
        { type: 'paragraph', content: [] },
        { type: 'paragraph', content: [] },
        { type: 'paragraph', content: [{ type: 'text', text: '第二段' }] },
        { type: 'paragraph', content: [] },
      ],
    })

    expect(adapter.tidyParagraphs()).toBe(3)
    const json = adapter.getJSON()
    expect(json.content ?? []).toHaveLength(3)
    expect(adapter.getText()).toContain('第一段')
    expect(adapter.getText()).toContain('第二段')

    adapter.destroy()
  })

  it('keeps one paragraph when every paragraph is empty', () => {
    const host = document.createElement('div')
    document.body.appendChild(host)
    hosts.push(host)
    const adapter = createTipTapEditorAdapter({
      element: host,
      content: { type: 'doc', content: [] },
    })

    adapter.setContent({
      type: 'doc',
      content: [
        { type: 'paragraph', content: [] },
        { type: 'paragraph', content: [] },
      ],
    })

    expect(adapter.tidyParagraphs()).toBe(1)
    expect(adapter.getJSON().content ?? []).toHaveLength(1)

    adapter.destroy()
  })

  it('highlights and clears all matches', () => {
    const host = document.createElement('div')
    document.body.appendChild(host)
    hosts.push(host)
    const adapter = createTipTapEditorAdapter({
      element: host,
      content: { type: 'doc', content: [] },
    })

    adapter.setContent({
      type: 'doc',
      content: [
        {
          type: 'paragraph',
          content: [{ type: 'text', text: '江湖夜雨 江湖夜雨' }],
        },
      ],
    })

    expect(adapter.highlightMatches('江湖')).toBe(2)
    expect(host.querySelectorAll('.find-match')).toHaveLength(2)

    adapter.clearMatchHighlights()
    expect(host.querySelectorAll('.find-match')).toHaveLength(0)

    adapter.destroy()
  })
})

function findImage(node: TipTapDoc): TipTapDoc | null {
  if (node.type === 'image') return node
  for (const child of node.content ?? []) {
    const found = findImage(child as TipTapDoc)
    if (found) return found
  }
  return null
}
