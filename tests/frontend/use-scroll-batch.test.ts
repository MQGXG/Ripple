import { mount } from '@vue/test-utils'
import { defineComponent, ref } from 'vue'
import { describe, expect, it } from 'vitest'

import { useScrollBatch } from '@/composables/useScrollBatch'

function mountBatch(totalSize: number, initialKey = 'all') {
  let api!: ReturnType<typeof useScrollBatch>
  const total = ref(totalSize)
  const resetKey = ref(initialKey)

  const wrapper = mount(
    defineComponent({
      setup() {
        api = useScrollBatch({
          total: () => total.value,
          resetKey: () => resetKey.value,
          batchSize: 3,
        })
        return () => null
      },
    }),
  )

  return { api, wrapper, total, resetKey }
}

describe('useScrollBatch', () => {
  it('首屏只渲染一批，滚动加载后逐步增加', () => {
    const { api, wrapper } = mountBatch(8)

    expect(api.shownCount.value).toBe(3)
    expect(api.hasMore.value).toBe(true)

    api.loadMore()
    expect(api.shownCount.value).toBe(6)

    api.loadMore()
    expect(api.shownCount.value).toBe(8)
    expect(api.hasMore.value).toBe(false)

    api.loadMore()
    expect(api.shownCount.value).toBe(8)
    wrapper.unmount()
  })

  it('总数减少时显示数量自动收敛', () => {
    const { api, wrapper, total } = mountBatch(8)

    api.loadMore()
    expect(api.shownCount.value).toBe(6)

    total.value = 2
    expect(api.shownCount.value).toBe(2)
    expect(api.hasMore.value).toBe(false)
    wrapper.unmount()
  })

  it('搜索、分组或排序变化时回到第一批', async () => {
    const { api, wrapper, resetKey } = mountBatch(10)

    api.loadMore()
    api.loadMore()
    expect(api.shownCount.value).toBe(9)

    resetKey.value = 'search'
    await wrapper.vm.$nextTick()
    expect(api.shownCount.value).toBe(3)
    wrapper.unmount()
  })

  it('空列表不显示加载更多', () => {
    const { api, wrapper } = mountBatch(0)

    expect(api.shownCount.value).toBe(0)
    expect(api.hasMore.value).toBe(false)
    wrapper.unmount()
  })
})
