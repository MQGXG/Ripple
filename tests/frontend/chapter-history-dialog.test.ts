import { mount } from '@vue/test-utils'
import { describe, expect, it } from 'vitest'

import ChapterHistoryDialog from '@/features/writer/components/ChapterHistoryDialog.vue'

const version = {
  id: 'version-1',
  documentId: 'doc-1',
  versionNumber: 2,
  isAuto: false,
  changeSummary: '手动快照',
  preview: '新版正文',
  createdAt: '2026-12-08T10:00:00Z',
}

const detail = {
  id: 'version-1',
  documentId: 'doc-1',
  versionNumber: 2,
  isAuto: false,
  changeSummary: '手动快照',
  contentJson: { type: 'doc', content: [] },
  contentText: '新版正文',
  wordCount: 4,
  createdAt: '2026-12-08T10:00:00Z',
}

function mountDialog() {
  return mount(ChapterHistoryDialog, {
    props: {
      open: true,
      documentId: 'doc-1',
      versions: [version],
      loading: false,
      selectedVersion: version,
      detail,
      detailLoading: false,
      currentText: '旧版正文',
      restoring: false,
      error: null,
    },
    global: { stubs: { teleport: true } },
  })
}

describe('ChapterHistoryDialog', () => {
  it('显示版本列表、全文和恢复按钮', () => {
    const wrapper = mountDialog()

    expect(wrapper.text()).toContain('章节历史')
    expect(wrapper.text()).toContain('手动快照')
    expect(wrapper.text()).toContain('新版正文')
    expect(wrapper.text()).toContain('恢复该版本')
  })

  it('打开对比后显示新增和删除', async () => {
    const wrapper = mountDialog()

    await wrapper.get('[role="switch"]').trigger('click')

    expect(wrapper.text()).toContain('恢复后新增')
    expect(wrapper.text()).toContain('恢复后删除')
  })

  it('切换到写作回放显示回放面板', async () => {
    const wrapper = mountDialog()
    const replayTab = wrapper.findAll('button').find((item) => item.text() === '写作回放')

    await replayTab!.trigger('click')

    expect(wrapper.text()).toContain('拖动刻度查看')
    expect(wrapper.text()).toContain('新版正文')
    expect(wrapper.text()).toContain('只读预览')
  })

  it('对比开关组锚定右侧，不被图例挤动', async () => {
    const wrapper = mountDialog()

    await wrapper.get('[role="switch"]').trigger('click')

    const switchGroup = wrapper.get('[role="switch"]').element.parentElement as HTMLElement

    expect(switchGroup.className).toContain('ml-auto')
    expect(switchGroup.className).toContain('shrink-0')
  })

  it('点击恢复按钮派发 restore', async () => {
    const wrapper = mountDialog()
    const restore = wrapper.findAll('button').find((button) => button.text() === '恢复该版本')

    await restore!.trigger('click')

    expect(wrapper.emitted('restore')?.[0]).toEqual([version])
  })

  it('Esc 关闭', async () => {
    const wrapper = mountDialog()

    window.dispatchEvent(new KeyboardEvent('keydown', { key: 'Escape' }))

    expect(wrapper.emitted('close')).toHaveLength(1)
  })
})
