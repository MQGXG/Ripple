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
})
