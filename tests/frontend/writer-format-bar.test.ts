import { mount } from '@vue/test-utils'
import { describe, expect, it, vi } from 'vitest'

import WriterFormatBar from '@/features/writer/components/WriterFormatBar.vue'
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
    setImageWidth: vi.fn(),
    getImageWidth: vi.fn(() => null),
    getImageAlign: vi.fn(() => 'center'),
    setImageAlign: vi.fn(),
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
    expect(wrapper.get('[aria-label="下划线"]')).toBeTruthy()
    expect(wrapper.get('[aria-label="行内代码"]')).toBeTruthy()
    expect(wrapper.get('[aria-label="正文段落"]')).toBeTruthy()
    expect(wrapper.get('[aria-label="有序列表"]')).toBeTruthy()
    expect(wrapper.get('[aria-label="插入图片"]')).toBeTruthy()
    expect(wrapper.get('[aria-label="清除格式"]')).toBeTruthy()
    expect(wrapper.findAll('button')).toHaveLength(18)
  })

  it('invokes the matching editor command', async () => {
    const editor = createEditor()
    const wrapper = mount(WriterFormatBar, { props: { editor, tick: 0 } })

    await wrapper.get('[aria-label="粗体"]').trigger('click')
    await wrapper.get('[aria-label="下划线"]').trigger('click')
    await wrapper.get('[aria-label="行内代码"]').trigger('click')
    await wrapper.get('[aria-label="三级标题"]').trigger('click')
    await wrapper.get('[aria-label="正文段落"]').trigger('click')
    await wrapper.get('[aria-label="引用"]').trigger('click')
    await wrapper.get('[aria-label="分割线"]').trigger('click')
    await wrapper.get('[aria-label="清除格式"]').trigger('click')

    expect(editor.toggleBold).toHaveBeenCalledOnce()
    expect(editor.toggleUnderline).toHaveBeenCalledOnce()
    expect(editor.toggleCode).toHaveBeenCalledOnce()
    expect(editor.setHeading).toHaveBeenCalledWith(3)
    expect(editor.setParagraph).toHaveBeenCalledOnce()
    expect(editor.toggleBlockquote).toHaveBeenCalledOnce()
    expect(editor.setHorizontalRule).toHaveBeenCalledOnce()
    expect(editor.clearFormat).toHaveBeenCalledOnce()
  })

  it('hides image controls when images are disabled', () => {
    const editor = createEditor({
      isActive: vi.fn((name: string) => name === 'image'),
    })
    const wrapper = mount(WriterFormatBar, {
      props: { editor, tick: 0, enableImages: false },
    })

    expect(wrapper.find('[aria-label="粗体"]').exists()).toBe(true)
    expect(wrapper.find('[aria-label="插入图片"]').exists()).toBe(false)
    expect(wrapper.find('[aria-label="图片宽度 50%"]').exists()).toBe(false)
    expect(wrapper.find('[aria-label="图片居中"]').exists()).toBe(false)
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
    expect(wrapper.findAll('button')).toHaveLength(19)
  })

  it('opens the link dialog instead of window.prompt and saves the URL', async () => {
    const editor = createEditor({
      getLinkHref: vi.fn(() => 'https://example.com'),
    })
    const wrapper = mount(WriterFormatBar, {
      props: { editor, tick: 0 },
      global: { stubs: { teleport: true } },
    })

    await wrapper.get('[aria-label="插入链接"]').trigger('click')

    const input = wrapper.get('#writer-link-input')
    expect((input.element as HTMLInputElement).value).toBe('https://example.com')

    await input.setValue('https://ripple.example.com')
    await wrapper.findAll('button').find((button) => button.text() === '保存')?.trigger('click')

    expect(editor.setLink).toHaveBeenCalledWith('https://ripple.example.com')
    expect(wrapper.find('#writer-link-input').exists()).toBe(false)
  })

  it('rejects invalid link protocols and can remove an existing link', async () => {
    const editor = createEditor({
      isActive: vi.fn((name: string) => name === 'link'),
      getLinkHref: vi.fn(() => 'https://example.com'),
    })
    const wrapper = mount(WriterFormatBar, {
      props: { editor, tick: 0 },
      global: { stubs: { teleport: true } },
    })

    await wrapper.get('[aria-label="插入链接"]').trigger('click')
    await wrapper.get('#writer-link-input').setValue('javascript:alert(1)')
    await wrapper.findAll('button').find((button) => button.text() === '保存')?.trigger('click')

    expect(editor.setLink).not.toHaveBeenCalled()
    expect(wrapper.text()).toContain('只支持 http、https 或 mailto 链接')

    await wrapper.findAll('button').find((button) => button.text() === '移除链接')?.trigger('click')

    expect(editor.unsetLink).toHaveBeenCalledOnce()
  })

  it('shows image alignment and width controls only when an image is selected', async () => {
    const editor = createEditor({
      isActive: vi.fn((name: string) => name === 'image'),
      getImageWidth: vi.fn(() => 50),
      getImageAlign: vi.fn(() => 'right'),
    })
    const wrapper = mount(WriterFormatBar, { props: { editor, tick: 0 } })

    expect(wrapper.findAll('button')).toHaveLength(26)
    expect(wrapper.get('[aria-label="图片宽度 50%"]').attributes('aria-pressed')).toBe('true')
    expect(wrapper.get('[aria-label="图片右对齐"]').attributes('aria-pressed')).toBe('true')

    await wrapper.get('[aria-label="图片宽度 25%"]').trigger('click')
    await wrapper.get('[aria-label="图片左对齐"]').trigger('click')
    await wrapper.get('[aria-label="图片居中"]').trigger('click')

    expect(editor.setImageWidth).toHaveBeenCalledWith(25)
    expect(editor.setImageAlign).toHaveBeenCalledWith('left')
    expect(editor.setImageAlign).toHaveBeenCalledWith('center')
  })

  it('opens the table grid picker and inserts the chosen size', async () => {
    const editor = createEditor()
    const wrapper = mount(WriterFormatBar, {
      props: { editor, tick: 0 },
      global: { stubs: { teleport: true } },
    })

    await wrapper.get('[aria-label="插入表格"]').trigger('click')
    expect(wrapper.find('[data-writer-table-picker]').exists()).toBe(true)

    await wrapper.get('[aria-label="2行3列"]').trigger('mouseenter')
    expect(wrapper.text()).toContain('3列 x 2行')

    await wrapper.get('[aria-label="2行3列"]').trigger('click')

    expect(editor.insertTable).toHaveBeenCalledWith(2, 3)
    expect(wrapper.find('[data-writer-table-picker]').exists()).toBe(false)
  })

  it('shows row and column controls only inside a table', async () => {
    const editor = createEditor({
      isActive: vi.fn((name: string) => name === 'table'),
    })
    const wrapper = mount(WriterFormatBar, { props: { editor, tick: 0 } })

    expect(wrapper.findAll('button')).toHaveLength(23)

    await wrapper.get('[aria-label="添加行"]').trigger('click')
    await wrapper.get('[aria-label="删除行"]').trigger('click')
    await wrapper.get('[aria-label="添加列"]').trigger('click')
    await wrapper.get('[aria-label="删除列"]').trigger('click')
    await wrapper.get('[aria-label="删除表格"]').trigger('click')

    expect(editor.addTableRow).toHaveBeenCalledOnce()
    expect(editor.deleteTableRow).toHaveBeenCalledOnce()
    expect(editor.addTableColumn).toHaveBeenCalledOnce()
    expect(editor.deleteTableColumn).toHaveBeenCalledOnce()
    expect(editor.deleteTable).toHaveBeenCalledOnce()
  })
})
