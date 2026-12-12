import { afterEach, describe, expect, it } from 'vitest'

import type { EditorTypingEvent, TipTapDoc } from '@/features/writer/services/editor/editorAdapter'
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

  it('emits typing events for inserted text', () => {
    const host = document.createElement('div')
    document.body.appendChild(host)
    hosts.push(host)
    const events: EditorTypingEvent[] = []
    const adapter = createTipTapEditorAdapter({
      element: host,
      content: { type: 'doc', content: [] },
      onTyping: (event) => events.push(event),
    })

    adapter.insertText('今天写一点')

    expect(events).toHaveLength(1)
    expect(events[0]).toMatchObject({
      text: '今天写一点',
      source: 'insert',
    })
    expect(typeof events[0].clientX).toBe('number')
    expect(typeof events[0].clientY).toBe('number')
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

  it('stores image width and alignment', () => {
    const host = document.createElement('div')
    document.body.appendChild(host)
    hosts.push(host)
    const adapter = createTipTapEditorAdapter({
      element: host,
      content: { type: 'doc', content: [] },
    })

    adapter.setImage('attachments/abc.png', '', 50)
    expect(findImage(adapter.getJSON() as TipTapDoc)?.attrs?.width).toBe(50)
    expect(adapter.getImageWidth()).toBe(50)
    expect(adapter.getImageAlign()).toBe('center')

    const imageNode = host.querySelector('.writer-image-node') as HTMLElement | null
    expect(imageNode).not.toBeNull()
    expect(imageNode?.dataset.align).toBe('center')
    expect(host.querySelector('.writer-image-drag')?.getAttribute('aria-label')).toBe(
      '拖动移动图片',
    )
    expect((host.querySelector('.writer-image-frame') as HTMLElement).style.width).toBe('50%')

    adapter.setImageWidth(75)
    expect(findImage(adapter.getJSON() as TipTapDoc)?.attrs?.width).toBe(75)
    expect(adapter.getImageWidth()).toBe(75)
    expect((host.querySelector('.writer-image-frame') as HTMLElement).style.width).toBe('75%')

    adapter.setImageAlign('right')
    expect(findImage(adapter.getJSON() as TipTapDoc)?.attrs?.align).toBe('right')
    expect(adapter.getImageAlign()).toBe('right')
    expect(imageNode?.dataset.align).toBe('right')
    expect(host.querySelector('.writer-image-resize')?.classList.contains('is-left')).toBe(true)

    adapter.setImageWidth(null)
    expect(findImage(adapter.getJSON() as TipTapDoc)?.attrs?.width).toBeNull()

    adapter.destroy()
  })

  it('resizes an image through the node view handle', () => {
    const host = document.createElement('div')
    document.body.appendChild(host)
    hosts.push(host)
    const adapter = createTipTapEditorAdapter({
      element: host,
      content: { type: 'doc', content: [] },
    })

    adapter.setImage('attachments/abc.png', '', 50)

    const wrapper = host.querySelector('.writer-image-node') as HTMLElement
    const frame = host.querySelector('.writer-image-frame') as HTMLElement
    const handle = host.querySelector('.writer-image-resize') as HTMLElement

    frame.getBoundingClientRect = () =>
      ({ x: 0, y: 0, top: 0, left: 0, right: 300, bottom: 0, width: 300, height: 0 }) as DOMRect
    wrapper.getBoundingClientRect = () =>
      ({ x: 0, y: 0, top: 0, left: 0, right: 600, bottom: 0, width: 600, height: 0 }) as DOMRect

    handle.dispatchEvent(
      new MouseEvent('pointerdown', { clientX: 300, clientY: 100, bubbles: true }),
    )
    // 居中时左右同时扩展，位移 60px 对应宽度 +120px（50% -> 70%）。
    window.dispatchEvent(new MouseEvent('pointermove', { clientX: 360, clientY: 100 }))
    window.dispatchEvent(new MouseEvent('pointerup'))

    expect(findImage(adapter.getJSON() as TipTapDoc)?.attrs?.width).toBe(70)
    expect(frame.style.width).toBe('70%')

    adapter.destroy()
  })

  it('starts and cancels an image move drag without changing the document', () => {
    const host = document.createElement('div')
    document.body.appendChild(host)
    hosts.push(host)
    const adapter = createTipTapEditorAdapter({
      element: host,
      content: { type: 'doc', content: [] },
    })

    adapter.setImage('attachments/abc.png', '', 50)

    const before = adapter.getJSON()
    const handle = host.querySelector('.writer-image-drag') as HTMLElement

    handle.dispatchEvent(
      new MouseEvent('pointerdown', { clientX: 100, clientY: 100, bubbles: true }),
    )
    expect(host.querySelector('.writer-image-node')?.classList.contains('is-moving')).toBe(true)

    window.dispatchEvent(new MouseEvent('pointerup'))

    expect(adapter.getJSON()).toEqual(before)
    expect(host.querySelector('.writer-image-node')?.classList.contains('is-moving')).toBe(false)
    expect(document.querySelector('.writer-image-drop-line')).toBeNull()

    adapter.destroy()
  })

  it('inserts a linked URL when the selection is empty', () => {
    const host = document.createElement('div')
    document.body.appendChild(host)
    hosts.push(host)
    const adapter = createTipTapEditorAdapter({
      element: host,
      content: { type: 'doc', content: [] },
    })

    adapter.setLink('https://example.com')

    const json = adapter.getJSON() as TipTapDoc
    const textNode = json.content?.[0]?.content?.[0]
    expect(textNode?.text).toBe('https://example.com')
    expect(textNode?.marks?.[0]).toEqual(
      expect.objectContaining({
        type: 'link',
        attrs: expect.objectContaining({ href: 'https://example.com' }),
      }),
    )
    expect(adapter.getLinkHref()).toBe('https://example.com')

    adapter.destroy()
  })

  it('highlights sensitive words and clears the decorations', () => {
    const host = document.createElement('div')
    document.body.appendChild(host)
    hosts.push(host)
    const adapter = createTipTapEditorAdapter({
      element: host,
      content: {
        type: 'doc',
        content: [{ type: 'paragraph', content: [{ type: 'text', text: '这里有赌博和网络赌博' }] }],
      },
    })

    const count = adapter.setSensitiveHighlights(
      [
        { word: '赌博', label: '赌博违禁' },
        { word: '网络赌博', label: '赌博违禁' },
      ],
      '#e6b84a',
    )

    expect(count).toBe(2)
    expect(host.querySelectorAll('.sensitive-match')).toHaveLength(2)

    adapter.clearSensitiveHighlights()

    expect(host.querySelectorAll('.sensitive-match')).toHaveLength(0)
    adapter.destroy()
  })

  it('inserts and edits a basic table', () => {    const host = document.createElement('div')
    document.body.appendChild(host)
    hosts.push(host)
    const adapter = createTipTapEditorAdapter({
      element: host,
      content: { type: 'doc', content: [] },
    })

    adapter.insertTable(2, 3)

    const findTable = () =>
      (adapter.getJSON() as TipTapDoc).content?.find((node) => node.type === 'table')
    const rowCount = () => findTable()?.content?.length ?? 0
    const cellCount = () => findTable()?.content?.[0]?.content?.length ?? 0

    expect(rowCount()).toBe(2)
    expect(cellCount()).toBe(3)
    expect(findTable()?.content?.[0]?.content?.[0]?.type).toBe('tableHeader')

    adapter.addTableRow()
    expect(rowCount()).toBe(3)

    adapter.addTableColumn()
    expect(cellCount()).toBe(4)

    adapter.deleteTableRow()
    expect(rowCount()).toBe(2)

    adapter.deleteTableColumn()
    expect(cellCount()).toBe(3)

    adapter.deleteTable()
    expect(findTable()).toBeUndefined()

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

  it('highlights character names and recognized aliases with one color', () => {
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
          content: [{ type: 'text', text: '林砚看着小砚，没有叫老林。' }],
        },
      ],
    })

    const count = adapter.setCharacterHighlights([
      {
        characterId: 'c1',
        name: '林砚',
        color: '#5b8ff9',
        words: ['林砚', '小砚'],
      },
    ])

    expect(count).toBe(2)
    expect(host.querySelectorAll('.character-match')).toHaveLength(2)

    adapter.clearCharacterHighlights()
    expect(host.querySelectorAll('.character-match')).toHaveLength(0)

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
