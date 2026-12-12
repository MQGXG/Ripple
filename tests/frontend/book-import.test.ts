import { mount } from '@vue/test-utils'
import { beforeEach, describe, expect, it, vi } from 'vitest'
import { defineComponent, h } from 'vue'

const mocks = vi.hoisted(() => ({
  invoke: vi.fn(),
  open: vi.fn(),
  onTaskProgress: vi.fn(async () => () => {}),
}))

vi.mock('@/platform/dialog', () => ({ open: mocks.open }))
vi.mock('@/services/ipc/events', () => ({ onTaskProgress: mocks.onTaskProgress }))
vi.mock('@/services/ipc/invoke', () => ({
  invokeCommand: mocks.invoke,
  toIpcError: (cause: unknown) => ({
    code: 'BOOK_IMPORT_FAILED',
    message: cause instanceof Error ? cause.message : String(cause),
    details: null,
  }),
}))
vi.mock('@/services/ipc/schemas', () => ({
  BookImportResultSchema: { parse: (value: unknown) => value },
}))

import { notices, notify } from '@/composables/useNotice'
import { useBookImport } from '@/features/library/composables/useBookImport'

function setup(onImported = vi.fn()) {
  let api: ReturnType<typeof useBookImport> | undefined
  const Harness = defineComponent({
    setup() {
      api = useBookImport(onImported)
      return () => h('div')
    },
  })
  const wrapper = mount(Harness)

  return { api: api!, wrapper, onImported }
}

describe('useBookImport', () => {
  beforeEach(() => {
    notify.clear()
    mocks.invoke.mockReset()
    mocks.open.mockReset()
    mocks.onTaskProgress.mockClear()
  })

  it('turns a single imported book into a transient notice', async () => {
    mocks.invoke.mockResolvedValueOnce({ book: { title: '观澜集' } })
    const { api, wrapper, onImported } = setup()

    await api.importPaths(['a.epub'])
    await wrapper.vm.$nextTick()

    expect(notices.value.map((item) => item.message)).toContain('已导入《观澜集》')
    expect(api.importStage.value).toBeNull()
    expect(api.importing.value).toBe(false)
    expect(onImported).toHaveBeenCalledTimes(1)
  })

  it('summarizes a batch import instead of lingering in the page header', async () => {
    mocks.invoke
      .mockResolvedValueOnce({ book: { title: '甲' } })
      .mockResolvedValueOnce({ book: { title: '乙' } })
    const { api } = setup()

    await api.importPaths(['a.epub', 'b.epub'])

    expect(notices.value.map((item) => item.message)).toContain('已导入 2 个文件')
    expect(api.importStage.value).toBeNull()
  })

  it('reports the imported files even when a later file fails', async () => {
    mocks.invoke
      .mockResolvedValueOnce({ book: { title: '甲' } })
      .mockRejectedValueOnce(new Error('坏文件'))
    const { api } = setup()

    await api.importPaths(['a.epub', 'b.epub'])

    expect(api.error.value).toContain('导入失败')
    expect(notices.value.map((item) => item.message)).toContain('已导入《甲》，部分文件未导入')
    expect(api.importStage.value).toBeNull()
  })

  it('releases a progress listener that resolves after the page unmounts', async () => {
    let resolveListener: ((unlisten: () => void) => void) | undefined
    mocks.onTaskProgress.mockReturnValueOnce(
      new Promise<() => void>((resolve) => {
        resolveListener = resolve
      }),
    )
    const unlisten = vi.fn()
    const { wrapper } = setup()

    wrapper.unmount()
    resolveListener?.(unlisten)
    await Promise.resolve()

    expect(unlisten).toHaveBeenCalledTimes(1)
  })
})
