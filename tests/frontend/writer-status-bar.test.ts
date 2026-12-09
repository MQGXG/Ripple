import { mount } from '@vue/test-utils'
import { describe, expect, it } from 'vitest'

import WriterStatusBar from '@/features/writer/components/WriterStatusBar.vue'

function mountStatusBar() {
  return mount(WriterStatusBar, {
    props: {
      wordCount: 12,
      totalWordCount: 3456,
      saveStatus: 'saved',
      saveLabel: '已保存',
      focusMode: false,
      typewriterMode: false,
    },
  })
}

describe('WriterStatusBar', () => {
  it('keeps the typewriter and focus toggles without a duplicate layout entry', () => {
    const wrapper = mountStatusBar()
    const labels = wrapper.findAll('button').map((button) => button.text())

    expect(labels).toContain('打字机')
    expect(labels).toContain('专注')
    expect(labels).not.toContain('排版')
  })

  it('emits the matching toggle event', async () => {
    const wrapper = mountStatusBar()
    const buttons = wrapper.findAll('button')

    await buttons.find((button) => button.text() === '打字机')?.trigger('click')
    await buttons.find((button) => button.text() === '专注')?.trigger('click')

    expect(wrapper.emitted('toggleTypewriter')).toHaveLength(1)
    expect(wrapper.emitted('toggleFocus')).toHaveLength(1)
  })

  it('shows today progress against the daily goal and opens the record card', async () => {
    const wrapper = mount(WriterStatusBar, {
      props: {
        wordCount: 12,
        totalWordCount: 3456,
        saveStatus: 'saved',
        saveLabel: '已保存',
        focusMode: false,
        typewriterMode: false,
        todayWords: 1200,
        dailyGoal: 4000,
      },
    })

    const button = wrapper.get('[aria-label="查看今日码字记录"]')
    expect(button.text()).toContain('今日')
    expect(button.text()).toContain('1,200')
    expect(button.text()).toContain('4,000')

    const bar = button.get('span span')
    expect(bar.attributes('style')).toContain('width: 30%')

    await button.trigger('click')
    expect(wrapper.emitted('openDailyGoal')).toHaveLength(1)
  })

  it('hides the daily goal entry when no goal is configured', () => {
    const wrapper = mountStatusBar()

    expect(wrapper.find('[aria-label="查看今日码字记录"]').exists()).toBe(false)
  })

  it('shows the sensitive word status and opens the word library', async () => {
    const disabled = mountStatusBar()
    const disabledButton = disabled.get('[aria-label="敏感词库"]')
    expect(disabledButton.text()).toContain('敏感词')
    expect(disabledButton.text()).toContain('关')

    const wrapper = mount(WriterStatusBar, {
      props: {
        wordCount: 12,
        totalWordCount: 3456,
        saveStatus: 'saved',
        saveLabel: '已保存',
        focusMode: false,
        typewriterMode: false,
        sensitiveEnabled: true,
        sensitiveCount: 2,
      },
    })

    const button = wrapper.get('[aria-label="敏感词库"]')
    expect(button.text()).toContain('2')
    expect(button.get('strong').classes()).toContain('text-danger')

    await button.trigger('click')
    expect(wrapper.emitted('openSensitiveWords')).toHaveLength(1)
  })
})
