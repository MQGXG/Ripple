import { mount } from '@vue/test-utils'
import { afterEach, beforeEach, describe, expect, it } from 'vitest'

import NoticeHost from '@/components/ui/NoticeHost.vue'
import { notices, notify } from '@/composables/useNotice'

describe('NoticeHost', () => {
  beforeEach(() => notify.clear())
  afterEach(() => notify.clear())

  it('renders a notice, closes it from the button, and applies the top offset', async () => {
    const wrapper = mount(NoticeHost, { props: { topOffset: 56 } })

    notify.success('已保存')
    await wrapper.vm.$nextTick()

    expect(wrapper.text()).toContain('已保存')
    expect(wrapper.find('[style*="top: 56px"]').exists()).toBe(true)

    await wrapper.find('button[aria-label="关闭提示"]').trigger('click')
    expect(notices.value).toHaveLength(0)
  })

  it('marks error notices as alerts', async () => {
    const wrapper = mount(NoticeHost)

    notify.error('导出失败')
    await wrapper.vm.$nextTick()

    const alert = wrapper.find('[role="alert"]')
    expect(alert.exists()).toBe(true)
    expect(alert.text()).toContain('导出失败')
  })
})
