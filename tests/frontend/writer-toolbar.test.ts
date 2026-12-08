import { mount } from '@vue/test-utils'
import { describe, expect, it, vi } from 'vitest'

import WriterToolbar from '@/features/writer/components/WriterToolbar.vue'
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
    canUndo: vi.fn(() => false),
    canRedo: vi.fn(() => false),
    undo: vi.fn(),
    redo: vi.fn(),
    ...overrides,
  } as unknown as EditorAdapter
}

describe('WriterToolbar', () => {
  it('renders larger icon buttons with accessible labels', () => {
    const wrapper = mount(WriterToolbar, {
      props: { editor: createEditor(), tick: 0 },
    })

    expect(wrapper.get('[aria-label="粗体"]').attributes('title')).toContain('粗体')
    expect(wrapper.get('[aria-label="粗体"]').attributes('aria-pressed')).toBe('false')
    expect(wrapper.get('[aria-label="有序列表"]')).toBeTruthy()
    expect(wrapper.get('[aria-label="插入图片"]')).toBeTruthy()
    expect(wrapper.findAll('svg')).toHaveLength(9)
  })

  it('invokes the matching editor command', async () => {
    const editor = createEditor()
    const wrapper = mount(WriterToolbar, { props: { editor, tick: 0 } })

    await wrapper.get('[aria-label="粗体"]').trigger('click')
    await wrapper.get('[aria-label="二级标题"]').trigger('click')
    await wrapper.get('[aria-label="无序列表"]').trigger('click')
    await wrapper.get('[aria-label="分割线"]').trigger('click')
    await wrapper.get('[aria-label="插入图片"]').trigger('click')

    expect(editor.toggleBold).toHaveBeenCalledOnce()
    expect(editor.setHeading).toHaveBeenCalledWith(2)
    expect(editor.toggleBulletList).toHaveBeenCalledOnce()
    expect(editor.setHorizontalRule).toHaveBeenCalledOnce()
    expect(wrapper.emitted('insertImage')).toHaveLength(1)
  })

  it('disables history buttons until undo or redo is available', () => {
    const wrapper = mount(WriterToolbar, {
      props: { editor: createEditor(), tick: 0 },
    })

    expect((wrapper.get('[aria-label="撤销"]').element as HTMLButtonElement).disabled).toBe(true)
    expect((wrapper.get('[aria-label="重做"]').element as HTMLButtonElement).disabled).toBe(true)
  })

  it('shows the unlink action only when a link is active', async () => {
    const editor = createEditor({
      isActive: vi.fn((name: string) => name === 'link'),
    })
    const wrapper = mount(WriterToolbar, { props: { editor, tick: 0 } })

    await wrapper.get('[aria-label="移除链接"]').trigger('click')

    expect(wrapper.get('[aria-label="插入链接"]').attributes('aria-pressed')).toBe('true')
    expect(editor.unsetLink).toHaveBeenCalledOnce()
    expect(wrapper.findAll('svg')).toHaveLength(10)
  })
})
