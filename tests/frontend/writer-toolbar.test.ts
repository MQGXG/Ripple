import { mount } from '@vue/test-utils'
import { describe, expect, it, vi } from 'vitest'

import WriterFormatBar from '@/features/writer/components/WriterFormatBar.vue'
import WriterToolbar from '@/features/writer/components/WriterToolbar.vue'
import type { EditorAdapter } from '@/features/writer/services/editor/editorAdapter'

function createEditor(overrides: Record<string, unknown> = {}): EditorAdapter {
  return {
    isActive: vi.fn(() => false),
    toggleBold: vi.fn(),
    toggleItalic: vi.fn(),
    toggleUnderline: vi.fn(),
    toggleStrike: vi.fn(),
    toggleCode: vi.fn(),
    setHeading: vi.fn(),
    setParagraph: vi.fn(),
    clearFormat: vi.fn(),
    toggleBulletList: vi.fn(),
    toggleOrderedList: vi.fn(),
    toggleBlockquote: vi.fn(),
    toggleCodeBlock: vi.fn(),
    insertTable: vi.fn(),
    addTableRow: vi.fn(),
    deleteTableRow: vi.fn(),
    addTableColumn: vi.fn(),
    deleteTableColumn: vi.fn(),
    deleteTable: vi.fn(),
    getLinkHref: vi.fn(() => null),
    setLink: vi.fn(),
    unsetLink: vi.fn(),
    getImageWidth: vi.fn(() => null),
    setImageWidth: vi.fn(),
    getImageAlign: vi.fn(() => 'center'),
    setImageAlign: vi.fn(),
    setHorizontalRule: vi.fn(),
    canUndo: vi.fn(() => false),
    canRedo: vi.fn(() => false),
    undo: vi.fn(),
    redo: vi.fn(),
    ...overrides,
  } as unknown as EditorAdapter
}

const formatButton = '[aria-label="显示 / 隐藏富文本工具栏"]'

describe('WriterToolbar', () => {
  it('keeps undo / redo resident and hides the format bar by default', () => {
    const wrapper = mount(WriterToolbar, {
      props: { editor: createEditor(), tick: 0 },
    })

    expect(wrapper.get(formatButton)).toBeTruthy()
    expect(wrapper.get('[aria-label="撤销"]')).toBeTruthy()
    expect(wrapper.get('[aria-label="重做"]')).toBeTruthy()
    expect(wrapper.findComponent(WriterFormatBar).exists()).toBe(false)
  })

  it('opens the floating format bar and forwards matching editor commands', async () => {
    const editor = createEditor()
    const wrapper = mount(WriterToolbar, { props: { editor, tick: 0 } })

    await wrapper.get(formatButton).trigger('click')
    expect(wrapper.findComponent(WriterFormatBar).exists()).toBe(true)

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

    await wrapper.get(formatButton).trigger('click')
    expect(wrapper.get('[aria-label="插入链接"]').attributes('aria-pressed')).toBe('true')

    await wrapper.get('[aria-label="移除链接"]').trigger('click')

    expect(editor.unsetLink).toHaveBeenCalledOnce()
  })

  it('closes the format bar on Escape or an outside pointerdown', async () => {
    const wrapper = mount(WriterToolbar, {
      props: { editor: createEditor(), tick: 0 },
      attachTo: document.body,
    })

    await wrapper.get(formatButton).trigger('click')
    expect(wrapper.findComponent(WriterFormatBar).exists()).toBe(true)

    document.dispatchEvent(new KeyboardEvent('keydown', { key: 'Escape' }))
    await wrapper.vm.$nextTick()
    expect(wrapper.findComponent(WriterFormatBar).exists()).toBe(false)

    await wrapper.get(formatButton).trigger('click')
    document.body.dispatchEvent(new Event('pointerdown', { bubbles: true }))
    await wrapper.vm.$nextTick()
    expect(wrapper.findComponent(WriterFormatBar).exists()).toBe(false)

    wrapper.unmount()
  })

  it('closes the format bar when another overlay opens', async () => {
    const wrapper = mount(WriterToolbar, {
      props: { editor: createEditor(), tick: 0, suppressFormatBar: false },
    })

    await wrapper.get(formatButton).trigger('click')
    expect(wrapper.findComponent(WriterFormatBar).exists()).toBe(true)

    await wrapper.setProps({ suppressFormatBar: true })

    expect(wrapper.findComponent(WriterFormatBar).exists()).toBe(false)
  })

  it('keeps the format bar open while the link dialog is in use', async () => {
    const wrapper = mount(WriterToolbar, {
      props: { editor: createEditor(), tick: 0 },
      attachTo: document.body,
    })

    await wrapper.get(formatButton).trigger('click')

    const dialog = document.createElement('div')
    dialog.setAttribute('data-writer-link-dialog', '')
    document.body.appendChild(dialog)

    dialog.dispatchEvent(new Event('pointerdown', { bubbles: true }))
    document.dispatchEvent(new KeyboardEvent('keydown', { key: 'Escape' }))
    await wrapper.vm.$nextTick()

    expect(wrapper.findComponent(WriterFormatBar).exists()).toBe(true)

    dialog.remove()
    wrapper.unmount()
  })

  it('keeps the format bar open while the table picker is in use', async () => {
    const wrapper = mount(WriterToolbar, {
      props: { editor: createEditor(), tick: 0 },
      attachTo: document.body,
    })

    await wrapper.get(formatButton).trigger('click')

    const picker = document.createElement('div')
    picker.setAttribute('data-writer-table-picker', '')
    document.body.appendChild(picker)

    picker.dispatchEvent(new Event('pointerdown', { bubbles: true }))
    document.dispatchEvent(new KeyboardEvent('keydown', { key: 'Escape' }))
    await wrapper.vm.$nextTick()

    expect(wrapper.findComponent(WriterFormatBar).exists()).toBe(true)

    picker.remove()
    wrapper.unmount()
  })
})
