import { mount } from '@vue/test-utils'
import { afterEach, describe, expect, it, vi } from 'vitest'

import ChapterReplayPanel from '@/features/writer/components/ChapterReplayPanel.vue'
import type { DocumentVersionDetail, DocumentVersionSummary } from '@/types/app'

const v1: DocumentVersionSummary = {
  id: 'v1',
  documentId: 'doc-1',
  versionNumber: 1,
  isAuto: true,
  changeSummary: null,
  preview: '早期正文',
  createdAt: '2026-12-08T09:00:00Z',
}

const v2: DocumentVersionSummary = {
  id: 'v2',
  documentId: 'doc-1',
  versionNumber: 2,
  isAuto: false,
  changeSummary: '手动快照',
  preview: '最新正文',
  createdAt: '2026-12-08T10:00:00Z',
}

const detail1: DocumentVersionDetail = {
  id: 'v1',
  documentId: 'doc-1',
  versionNumber: 1,
  isAuto: true,
  changeSummary: null,
  contentJson: { type: 'doc', content: [] },
  contentText: '早期正文内容',
  wordCount: 6,
  createdAt: '2026-12-08T09:00:00Z',
}

interface PanelProps {
  versions: DocumentVersionSummary[]
  selectedVersion: DocumentVersionSummary | null
  detail: DocumentVersionDetail | null
  detailLoading: boolean
  restoring: boolean
}

function mountPanel(overrides: Partial<PanelProps> = {}) {
  return mount(ChapterReplayPanel, {
    props: {
      versions: [v2, v1],
      selectedVersion: v1,
      detail: detail1,
      detailLoading: false,
      restoring: false,
      ...overrides,
    },
  })
}

describe('ChapterReplayPanel', () => {
  afterEach(() => {
    vi.useRealTimers()
  })

  it('显示帧列表与只读可复制正文', () => {
    const wrapper = mountPanel()

    expect(wrapper.text()).toContain('自动快照')
    expect(wrapper.text()).toContain('手动快照')
    expect(wrapper.text()).toContain('拖动刻度查看')
    expect(wrapper.text()).toContain('仅保存在当前设备')

    const preview = wrapper.get('.select-text')
    expect(preview.text()).toBe('早期正文内容')
    expect(preview.element.tagName).not.toBe('TEXTAREA')
  })

  it('点击帧派发 select', async () => {
    const wrapper = mountPanel()
    const frame = wrapper.get('[data-version-id="v2"]')

    await frame.trigger('click')

    expect(wrapper.emitted('select')?.[0]).toEqual([v2])
  })

  it('下一帧派发 select', async () => {
    const wrapper = mountPanel()
    const next = wrapper.get('button[title="下一帧"]')

    await next.trigger('click')

    expect(wrapper.emitted('select')?.[0]).toEqual([v2])
  })

  it('拖动刻度跳转到指定帧', async () => {
    const wrapper = mountPanel()

    await wrapper.get('input[type="range"]').setValue('1')

    expect(wrapper.emitted('select')?.[0]).toEqual([v2])
  })

  it('播放后按间隔推进到下一帧', async () => {
    vi.useFakeTimers()
    const wrapper = mountPanel()

    await wrapper.get('button[title="播放"]').trigger('click')
    vi.advanceTimersByTime(1500)

    expect(wrapper.emitted('select')?.[0]).toEqual([v2])

    wrapper.unmount()
  })

  it('空状态提示', () => {
    const wrapper = mountPanel({
      versions: [],
      selectedVersion: null,
      detail: null,
    })

    expect(wrapper.text()).toContain('还没有可回放的版本')
    expect(wrapper.text()).toContain('选择一个时间点查看内容')
  })
})
