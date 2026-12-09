import { mount } from '@vue/test-utils'
import { describe, expect, it, vi } from 'vitest'

import WriterFormatBar from '@/features/writer/components/WriterFormatBar.vue'
import type { EditorAdapter } from '@/features/writer/services/editor/editorAdapter'

function createEditor(overrides: Record<string, unknown> = {}): EditorAdapter {
  return {
    isActive: vi.fn(() => false),
    toggleBold: vi.fn(),
    toggleItalic: vi.fn(),
    toggleStrike: vi.fn(),
    setHeading: vi.fn(),
    toggleBulletList: vi.fn(),
    toggleOrderedList: vi.fn(),
    toggleBlockquote: vi.fn(),
    toggleCodeBlock: vi.fn(),
    setLink: vi.fn(),
    unsetLink: vi.fn(),
    setHorizontalRule: vi.fn(),
    ...overrides,
  } as unknown as EditorAdapter
}

describe('WriterFormatBar', () => {
  it('renders the format toolbar with accessible pressed states', () => {
    const wrapper = mount(WriterFormatBar, {
      props: { editor: createEditor(), tick: 0 },
    })

    expect(wrapper.get('[role="toolbar"]').attributes('aria-label')).toBe('正文格式')
    expect(wrapper.get('[aria-label="粗体"]').attributes('aria-pressed')).toBe('false')
    expect(wrapper.get('[aria-label="有序列表"]')).toBeTruthy()
    expect(wrapper.get('[aria-label="插入图片"]')).toBeTruthy()
    expect(wrapper.findAll('button')).toHaveLength(13)
  })

  it('invokes the matching editor command', async () => {
    const editor = createEditor()
    const wrapper = mount(WriterFormatBar, { props: { editor, tick: 0 } })

    await wrapper.get('[aria-label="粗体"]').trigger('click')
    await wrapper.get('[aria-label="三级标题"]').trigger('click')
    await wrapper.get('[aria-label="引用"]').trigger('click')
    await wrapper.get('[aria-label="分割线"]').trigger('click')

    expect(editor.toggleBold).toHaveBeenCalledOnce()
    expect(editor.setHeading).toHaveBeenCalledWith(3)
    expect(editor.toggleBlockquote).toHaveBeenCalledOnce()
    expect(editor.setHorizontalRule).toHaveBeenCalledOnce()
  })

  it('emits insertImage without touching the editor', async () => {
    const editor = createEditor()
    const wrapper = mount(WriterFormatBar, { props: { editor, tick: 0 } })

    await wrapper.get('[aria-label="插入图片"]').trigger('click')

    expect(wrapper.emitted('insertImage')).toHaveLength(1)
  })

  it('shows the unlink action only when a link is active', () => {
    const editor = createEditor({
      isActive: vi.fn((name: string) => name === 'link'),
    })
    const wrapper = mount(WriterFormatBar, { props: { editor, tick: 0 } })

    expect(wrapper.get('[aria-label="插入链接"]').attributes('aria-pressed')).toBe('true')
    expect(wrapper.get('[aria-label="移除链接"]')).toBeTruthy()
    expect(wrapper.findAll('button')).toHaveLength(14)
  })
})
