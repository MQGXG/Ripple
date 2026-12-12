import { flushPromises, mount } from '@vue/test-utils'
import { beforeEach, describe, expect, it, vi } from 'vitest'

import { notices, notify } from '@/composables/useNotice'

const { getDocumentHistoryStats, cleanupDocumentHistory } = vi.hoisted(() => ({
  getDocumentHistoryStats: vi.fn(),
  cleanupDocumentHistory: vi.fn(),
}))

vi.mock('@/features/writer/services/documentHistory', () => ({
  getDocumentHistoryStats,
  cleanupDocumentHistory,
}))

import HistorySettingsDialog from '@/features/writer/components/HistorySettingsDialog.vue'

const stats = {
  totalCount: 12,
  totalBytes: 2048,
  autoCount: 8,
  manualCount: 4,
  documentCount: 3,
  documentBytes: 512,
  documentAutoCount: 2,
  documentManualCount: 1,
  oldestAt: '2026-01-01T00:00:00Z',
  newestAt: '2026-01-02T00:00:00Z',
}

function mountDialog(documentId: string | null = 'doc-1') {
  return mount(HistorySettingsDialog, {
    props: { open: true, documentId },
    global: { stubs: { teleport: true } },
  })
}

describe('HistorySettingsDialog', () => {
  beforeEach(() => {
    notify.clear()
    getDocumentHistoryStats.mockReset().mockResolvedValue(stats)
    cleanupDocumentHistory.mockReset().mockResolvedValue({ removed: 2, freedBytes: 1024 })
  })

  it('显示占用统计与设置项', async () => {
    const wrapper = mountDialog()
    await flushPromises()

    expect(wrapper.text()).toContain('历史设置')
    expect(wrapper.text()).toContain('历史备份')
    expect(wrapper.text()).toContain('2.0 KB')
    expect(wrapper.text()).toContain('512 B')
    expect(wrapper.text()).toContain('每章保留自动版本')
    expect(wrapper.text()).toContain('容量上限')
    expect(wrapper.text()).toContain('仅保存在当前设备')
  })

  it('清理本章需要确认后才调用服务', async () => {
    const confirm = vi.spyOn(window, 'confirm').mockReturnValue(true)
    const wrapper = mountDialog()
    await flushPromises()

    const button = wrapper
      .findAll('button')
      .find((item) => item.text().includes('清空本章自动备份'))

    await button!.trigger('click')
    await flushPromises()

    expect(cleanupDocumentHistory).toHaveBeenCalledWith({
      scope: 'document',
      documentId: 'doc-1',
      olderThanDays: 30,
    })
    expect(notices.value.map((item) => item.message)).toContain('已清理 2 条自动快照，释放 1.0 KB')

    confirm.mockRestore()
  })

  it('取消确认时不调用清理', async () => {
    const confirm = vi.spyOn(window, 'confirm').mockReturnValue(false)
    const wrapper = mountDialog()
    await flushPromises()

    const button = wrapper
      .findAll('button')
      .find((item) => item.text().includes('清空所有章节的自动备份'))

    await button!.trigger('click')
    await flushPromises()

    expect(cleanupDocumentHistory).not.toHaveBeenCalled()

    confirm.mockRestore()
  })

  it('Esc 关闭设置浮层', async () => {
    const wrapper = mountDialog()
    await flushPromises()

    window.dispatchEvent(new KeyboardEvent('keydown', { key: 'Escape' }))

    expect(wrapper.emitted('close')).toHaveLength(1)

    wrapper.unmount()
  })
})
