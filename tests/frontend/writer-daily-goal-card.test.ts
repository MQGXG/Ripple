import { enableAutoUnmount, mount } from '@vue/test-utils'
import { afterEach, describe, expect, it } from 'vitest'

import WriterDailyGoalCard from '@/features/writer/components/WriterDailyGoalCard.vue'

enableAutoUnmount(afterEach)

function mountCard(overrides: Record<string, unknown> = {}) {
  return mount(WriterDailyGoalCard, {
    props: {
      open: true,
      todayWords: 2000,
      goal: 4000,
      sessionWords: 400,
      sessionFocusSeconds: 600,
      sessionIdleSeconds: 120,
      streakDays: 3,
      loading: false,
      ...overrides,
    },
    global: { stubs: { teleport: true } },
    attachTo: document.body,
  })
}

describe('WriterDailyGoalCard', () => {
  it('renders today progress, session metrics and the remaining message', () => {
    const wrapper = mountCard()

    expect(wrapper.get('[role="dialog"]').attributes('aria-label')).toBe('码字记录')
    expect(wrapper.text()).toContain('2,000')
    expect(wrapper.text()).toContain('完成 50%')
    expect(wrapper.text()).toContain('今日计划')
    expect(wrapper.text()).toContain('4,000')
    expect(wrapper.text()).toContain('还差 2,000 字达成今日计划')
    expect(wrapper.text()).toContain('已连续码字 3 天')
  })

  it('formats session speed and durations', () => {
    const wrapper = mountCard()

    // 400 字 / 600 秒 = 2400 字/时
    expect(wrapper.text()).toContain('2,400')
    expect(wrapper.text()).toContain('00:10:00')
    expect(wrapper.text()).toContain('00:02:00')
  })

  it('marks the goal as reached and reports the overflow', () => {
    const wrapper = mountCard({ todayWords: 5000 })

    expect(wrapper.text()).toContain('已达成')
    expect(wrapper.text()).toContain('今日计划已达成，超额 1,000 字')
  })

  it('shows a friendly empty message when nothing has been written', () => {
    const wrapper = mountCard({ todayWords: 0 })

    expect(wrapper.text()).toContain('今天还没有落笔')
  })

  it('emits editGoal and close', async () => {
    const wrapper = mountCard()

    await wrapper.get('[title="设置每日码字计划"]').trigger('click')
    await wrapper.get('[aria-label="关闭码字记录"]').trigger('click')

    expect(wrapper.emitted('editGoal')).toHaveLength(1)
    expect(wrapper.emitted('close')).toHaveLength(1)
  })

  it('closes on Escape and on an outside pointerdown', async () => {
    const wrapper = mountCard()

    document.dispatchEvent(new KeyboardEvent('keydown', { key: 'Escape' }))
    expect(wrapper.emitted('close')).toHaveLength(1)

    document.body.dispatchEvent(new Event('pointerdown', { bubbles: true }))
    expect(wrapper.emitted('close')).toHaveLength(2)
  })

  it('stays hidden when closed', () => {
    const wrapper = mountCard({ open: false })

    expect(wrapper.find('[role="dialog"]').exists()).toBe(false)
  })

  it('ignores pointerdown on the status bar trigger', () => {
    const wrapper = mountCard()
    const trigger = document.createElement('button')
    trigger.setAttribute('data-daily-goal-trigger', '')
    document.body.appendChild(trigger)

    trigger.dispatchEvent(new Event('pointerdown', { bubbles: true }))

    expect(wrapper.emitted('close')).toBeUndefined()
    trigger.remove()
  })

  it('drags inside the window and resets to the default position on double click', async () => {
    const wrapper = mountCard()
    const handle = wrapper.get('[data-daily-goal-handle]')

    handle.element.dispatchEvent(
      new MouseEvent('pointerdown', { clientX: 100, clientY: 100, bubbles: true }),
    )
    window.dispatchEvent(new MouseEvent('pointermove', { clientX: 200, clientY: 180 }))
    await wrapper.vm.$nextTick()

    // Teleport 桩每次更新会重建节点，因此重新查询。
    let card = wrapper.get('[role="dialog"]')
    expect(card.attributes('style')).toContain('left: 100px')
    expect(card.attributes('style')).toContain('top: 80px')
    expect(card.classes()).not.toContain('bottom-10')

    // 拖出右下角时会被夹回主窗口内。
    window.dispatchEvent(new MouseEvent('pointermove', { clientX: 5000, clientY: 5000 }))
    await wrapper.vm.$nextTick()

    card = wrapper.get('[role="dialog"]')
    expect(card.attributes('style')).toContain('left: 656px')
    expect(card.attributes('style')).toContain('top: 340px')

    await handle.trigger('dblclick')
    card = wrapper.get('[role="dialog"]')
    expect(card.attributes('style')).toBeUndefined()
    expect(card.classes()).toContain('bottom-10')
  })

  it('does not start dragging from the close button', () => {
    const wrapper = mountCard()
    const card = wrapper.get('[role="dialog"]')
    const close = wrapper.get('[aria-label="关闭码字记录"]')

    close.element.dispatchEvent(
      new MouseEvent('pointerdown', { clientX: 100, clientY: 100, bubbles: true }),
    )
    window.dispatchEvent(new MouseEvent('pointermove', { clientX: 300, clientY: 300 }))

    expect(card.attributes('style')).toBeUndefined()
  })
})
