import { flushPromises, mount } from '@vue/test-utils'
import { defineComponent, h } from 'vue'
import { beforeEach, describe, expect, it } from 'vitest'
import SidebarResizeHandle from '@/components/ui/SidebarResizeHandle.vue'
import {
  clampSidebarWidth,
  readSidebarWidth,
  useResizableWidth,
} from '@/composables/useResizableWidth'

function mountResizable(side: 'left' | 'right', storageKey = 'ripple.test.width') {
  const Host = defineComponent({
    setup() {
      const { width, resizing, onPointerDown, onNudge } = useResizableWidth({
        storageKey,
        defaultWidth: 300,
        min: 260,
        max: 360,
        side,
        step: 10,
      })
      return () =>
        h('div', [
          h('span', { class: 'width' }, String(width.value)),
          h(SidebarResizeHandle, {
            side,
            width: width.value,
            min: 260,
            max: 360,
            onStart: onPointerDown,
            onNudge: onNudge,
            'data-resizing': resizing.value ? 'true' : 'false',
          }),
        ])
    },
  })

  return mount(Host, { attachTo: document.body })
}

describe('可拉伸侧栏宽度', () => {
  beforeEach(() => {
    window.localStorage.clear()
    document.body.innerHTML = ''
  })

  it('宽度钳制在最小与最大之间，非法存储回退默认值', () => {
    expect(clampSidebarWidth(999, 260, 360)).toBe(360)
    expect(clampSidebarWidth(10, 260, 360)).toBe(260)
    expect(clampSidebarWidth(Number.NaN, 260, 360)).toBe(260)

    window.localStorage.setItem('ripple.test.width', '999')
    expect(readSidebarWidth('ripple.test.width', 300, 260, 360)).toBe(360)

    window.localStorage.setItem('ripple.test.width', 'not-a-number')
    expect(readSidebarWidth('ripple.test.width', 300, 260, 360)).toBe(300)
  })

  it('拖动左侧栏向右变宽、向左变窄，并在松开后持久化', async () => {
    const wrapper = mountResizable('left')
    const handle = wrapper.get('[role="separator"]')

    expect(wrapper.get('.width').text()).toBe('300')

    handle.element.dispatchEvent(
      new MouseEvent('pointerdown', { bubbles: true, button: 0, clientX: 100 }),
    )
    await flushPromises()
    window.dispatchEvent(new MouseEvent('pointermove', { clientX: 140 }))
    await flushPromises()
    expect(wrapper.get('.width').text()).toBe('340')

    window.dispatchEvent(new MouseEvent('pointermove', { clientX: 500 }))
    await flushPromises()
    expect(wrapper.get('.width').text()).toBe('360')

    window.dispatchEvent(new MouseEvent('pointerup'))
    await flushPromises()
    expect(window.localStorage.getItem('ripple.test.width')).toBe('360')

    wrapper.unmount()
  })

  it('右侧栏向左拖变宽，方向键调整同样钳制并持久化', async () => {
    window.localStorage.setItem('ripple.test.width', '300')
    const wrapper = mountResizable('right')
    const handle = wrapper.get('[role="separator"]')

    handle.element.dispatchEvent(
      new MouseEvent('pointerdown', { bubbles: true, button: 0, clientX: 400 }),
    )
    await flushPromises()
    window.dispatchEvent(new MouseEvent('pointermove', { clientX: 370 }))
    await flushPromises()
    expect(wrapper.get('.width').text()).toBe('330')
    window.dispatchEvent(new MouseEvent('pointerup'))
    await flushPromises()
    expect(window.localStorage.getItem('ripple.test.width')).toBe('330')

    await handle.trigger('keydown', { key: 'ArrowRight' })
    await flushPromises()
    expect(wrapper.get('.width').text()).toBe('320')

    await handle.trigger('keydown', { key: 'ArrowLeft' })
    await flushPromises()
    expect(wrapper.get('.width').text()).toBe('330')

    wrapper.unmount()
  })

  it('读取上次保存的宽度并钳制越界值', () => {
    window.localStorage.setItem('ripple.test.width', '999')
    const wrapper = mountResizable('left')
    expect(wrapper.get('.width').text()).toBe('360')
    wrapper.unmount()
  })
})
