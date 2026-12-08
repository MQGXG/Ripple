import { mount } from '@vue/test-utils'
import { describe, expect, it, vi } from 'vitest'

import FindReplacePanel from '@/features/writer/components/FindReplacePanel.vue'
import type { EditorAdapter } from '@/features/writer/services/editor/editorAdapter'

function makeEditor() {
  return {
    findText: vi.fn(() => true),
    replaceText: vi.fn(() => true),
    replaceAll: vi.fn(() => 3),
    countMatches: vi.fn(() => 2),
    highlightMatches: vi.fn(() => 2),
    clearMatchHighlights: vi.fn(),
  } as unknown as EditorAdapter
}

function mountPanel(editor = makeEditor()) {
  return mount(FindReplacePanel, {
    props: { open: true, editor },
  })
}

function button(wrapper: ReturnType<typeof mountPanel>, label: string) {
  return wrapper.findAll('button').find((item) => item.text() === label)
}

describe('FindReplacePanel', () => {
  it('输入查找词后显示匹配数量', async () => {
    const editor = makeEditor()
    const wrapper = mountPanel(editor)

    await wrapper.findAll('input')[0]!.setValue('江湖')

    expect(editor.countMatches).toHaveBeenCalledWith('江湖')
    expect(editor.highlightMatches).toHaveBeenCalledWith('江湖')
    expect(wrapper.text()).toContain('共 2 处匹配')
  })

  it('上一个与下一个调用对应方向', async () => {
    const editor = makeEditor()
    const wrapper = mountPanel(editor)
    await wrapper.findAll('input')[0]!.setValue('江湖')

    await button(wrapper, '下一个')!.trigger('click')
    expect(editor.findText).toHaveBeenCalledWith('江湖', 'next')

    await button(wrapper, '上一个')!.trigger('click')
    expect(editor.findText).toHaveBeenCalledWith('江湖', 'prev')
  })

  it('替换与全部替换调用编辑器', async () => {
    const editor = makeEditor()
    const wrapper = mountPanel(editor)
    await wrapper.findAll('input')[0]!.setValue('江湖')
    await wrapper.findAll('input')[1]!.setValue('山河')

    await button(wrapper, '替换')!.trigger('click')
    expect(editor.replaceText).toHaveBeenCalledWith('江湖', '山河')
    expect(wrapper.text()).toContain('已替换 1 处')

    await button(wrapper, '全部替换')!.trigger('click')
    expect(editor.replaceAll).toHaveBeenCalledWith('江湖', '山河')
    expect(wrapper.text()).toContain('已替换 3 处')
  })

  it('未找到时提示', async () => {
    const editor = makeEditor()
    vi.mocked(editor.findText).mockReturnValue(false)
    const wrapper = mountPanel(editor)
    await wrapper.findAll('input')[0]!.setValue('缺失')

    await button(wrapper, '下一个')!.trigger('click')

    expect(wrapper.text()).toContain('未找到匹配')
  })

  it('关闭按钮派发 close', async () => {
    const wrapper = mountPanel()

    await wrapper.get('button[title="关闭"]').trigger('click')

    expect(wrapper.emitted('close')).toHaveLength(1)
  })

  it('关闭面板时清除全部匹配高亮', async () => {
    const editor = makeEditor()
    const wrapper = mountPanel(editor)
    await wrapper.findAll('input')[0]!.setValue('江湖')

    await wrapper.setProps({ open: false })

    expect(editor.clearMatchHighlights).toHaveBeenCalled()
  })
})
