import { mount } from '@vue/test-utils'
import { afterEach, describe, expect, it } from 'vitest'
import { nextTick } from 'vue'

import ContextMenu from '@/components/ui/ContextMenu.vue'

const items = [
  { id: 'open', label: '打开' },
  { id: 'export', label: '导出章节' },
  { id: 'delete', label: '删除章节', danger: true },
]

function mountMenu() {
  return mount(ContextMenu, {
    attachTo: document.body,
    props: { open: true, x: 24, y: 24, items },
  })
}

afterEach(() => {
  document.body.innerHTML = ''
})

describe('ContextMenu', () => {
  it('渲染菜单项并在点击后派发 select 与 close', async () => {
    const wrapper = mountMenu()
    await nextTick()

    const buttons = Array.from(
      document.body.querySelectorAll<HTMLElement>('[role="menuitem"]'),
    )
    expect(buttons.map((button) => button.textContent?.trim())).toEqual([
      '打开',
      '导出章节',
      '删除章节',
    ])

    buttons[1]?.click()

    expect(wrapper.emitted('select')?.[0]).toEqual(['export'])
    expect(wrapper.emitted('close')).toHaveLength(1)
  })

  it('Esc 关闭菜单', async () => {
    const wrapper = mountMenu()
    await nextTick()

    const menu = document.body.querySelector<HTMLElement>('[role="menu"]')
    menu?.dispatchEvent(new KeyboardEvent('keydown', { key: 'Escape', bubbles: true }))

    expect(wrapper.emitted('close')).toHaveLength(1)
  })

  it('方向键在菜单项之间移动焦点', async () => {
    mountMenu()
    await nextTick()

    const buttons = Array.from(
      document.body.querySelectorAll<HTMLElement>('[role="menuitem"]'),
    )
    buttons[0]?.focus()

    buttons[0]?.dispatchEvent(
      new KeyboardEvent('keydown', { key: 'ArrowDown', bubbles: true }),
    )

    expect(document.activeElement).toBe(buttons[1])
  })

  it('关闭时不渲染菜单', () => {
    mount(ContextMenu, {
      attachTo: document.body,
      props: { open: false, x: 0, y: 0, items },
    })

    expect(document.body.querySelector('[role="menu"]')).toBeNull()
  })
})
