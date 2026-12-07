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
})

function findImage(node: TipTapDoc): TipTapDoc | null {
  if (node.type === 'image') return node
  for (const child of node.content ?? []) {
    const found = findImage(child as TipTapDoc)
    if (found) return found
  }
  return null
}
