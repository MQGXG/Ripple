import { enableAutoUnmount, mount } from '@vue/test-utils'
import { afterEach, describe, expect, it } from 'vitest'

import WriterTablePicker from '@/features/writer/components/WriterTablePicker.vue'

enableAutoUnmount(afterEach)

function mountPicker(anchor = { left: 40, top: 80 }) {
  return mount(WriterTablePicker, {
    props: { open: true, anchor },
    global: { stubs: { teleport: true } },
    attachTo: document.body,
  })
}

describe('WriterTablePicker', () => {
  it('previews the hovered size and emits the picked dimensions', async () => {
    const wrapper = mountPicker()

    expect(wrapper.text()).toContain('选择表格大小')

    await wrapper.get('[aria-label="3行2列"]').trigger('mouseenter')
    expect(wrapper.text()).toContain('2列 x 3行')

    await wrapper.get('[aria-label="3行2列"]').trigger('click')

    expect(wrapper.emitted('pick')).toEqual([[3, 2]])
    expect(wrapper.emitted('close')).toHaveLength(1)
  })

  it('keeps the panel inside the window', () => {
    const wrapper = mountPicker({ left: 2000, top: 80 })

    expect(wrapper.get('[data-writer-table-picker]').attributes('style')).toContain('left: 784px')
  })

  it('closes on Escape and on an outside pointerdown', async () => {
    const wrapper = mountPicker()

    document.dispatchEvent(new KeyboardEvent('keydown', { key: 'Escape' }))
    expect(wrapper.emitted('close')).toHaveLength(1)

    document.body.dispatchEvent(new Event('pointerdown', { bubbles: true }))
    expect(wrapper.emitted('close')).toHaveLength(2)
  })

  it('ignores pointerdown on the toolbar trigger', () => {
    const wrapper = mountPicker()
    const trigger = document.createElement('button')
    trigger.setAttribute('data-writer-table-trigger', '')
    document.body.appendChild(trigger)

    trigger.dispatchEvent(new Event('pointerdown', { bubbles: true }))

    expect(wrapper.emitted('close')).toBeUndefined()
    trigger.remove()
  })
})
