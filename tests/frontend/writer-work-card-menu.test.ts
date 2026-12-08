import { mount } from '@vue/test-utils'
import { afterEach, describe, expect, it, vi } from 'vitest'

vi.mock('@/services/ipc/assets', () => ({
  libraryAssetUrl: (path: string) => path,
}))

import WriterWorkCard from '@/features/writer/components/WriterWorkCard.vue'

const work = {
  id: 'work-1',
  title: '山河故人',
  author: '作者',
  description: null,
  coverPath: null,
  groupId: null,
  sortOrder: 0,
  hiddenAt: null,
  volumeCount: 1,
  chapterCount: 3,
  wordCount: 1200,
  createdAt: '2026-01-01T00:00:00Z',
  updatedAt: '2026-01-01T00:00:00Z',
  deletedAt: null,
}

function menuItem(label: string): HTMLElement | undefined {
  return Array.from(document.body.querySelectorAll<HTMLElement>('[role="menuitem"]')).find(
    (item) => item.textContent?.trim() === label,
  )
}

afterEach(() => {
  document.body.innerHTML = ''
})

describe('WriterWorkCard 共享右键菜单', () => {
  it('右键作品卡片后可以修改信息', async () => {
    const wrapper = mount(WriterWorkCard, {
      attachTo: document.body,
      props: { work },
    })

    await wrapper.trigger('contextmenu', { clientX: 12, clientY: 12 })
    expect(menuItem('修改信息')).toBeDefined()

    menuItem('修改信息')?.click()

    expect(wrapper.emitted('edit')?.[0]).toEqual([work])
    wrapper.unmount()
  })

  it('移入回收站使用危险样式并派发 remove', async () => {
    const wrapper = mount(WriterWorkCard, {
      attachTo: document.body,
      props: { work },
    })

    await wrapper.trigger('contextmenu', { clientX: 12, clientY: 12 })
    const remove = menuItem('移入回收站')
    expect(remove?.className).toContain('text-danger/80')

    remove?.click()

    expect(wrapper.emitted('remove')?.[0]).toEqual([work])
    wrapper.unmount()
  })
})
