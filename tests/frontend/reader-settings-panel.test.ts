import { describe, expect, it } from 'vitest'
import { mount } from '@vue/test-utils'

import ReaderSettingsPanel from '@/features/reader/components/ReaderSettingsPanel.vue'
import { defaultReaderPreferences } from '@/features/reader/services/readerPreferences'

function preferences(overrides: Record<string, unknown> = {}) {
  return {
    ...defaultReaderPreferences,
    selectionActions: [...defaultReaderPreferences.selectionActions],
    ...overrides,
  }
}

function mountPanel(overrides: Record<string, unknown> = {}) {
  return mount(ReaderSettingsPanel, {
    props: {
      modelValue: preferences(),
      themeSide: 'light',
      ...overrides,
    },
    global: {
      stubs: {
        ReaderBackgroundPanel: true,
      },
    },
  })
}

function findButton(wrapper: ReturnType<typeof mountPanel>, label: string) {
  return wrapper.findAll('button').find((button) => button.text().includes(label))
}

async function openTab(wrapper: ReturnType<typeof mountPanel>, label: string) {
  const tab = wrapper.findAll('[role="tab"]').find((button) => button.text().includes(label))
  expect(tab).toBeTruthy()
  await tab!.trigger('click')
}

describe('ReaderSettingsPanel', () => {
  it('opens on typography with icon tabs and switches tabs', async () => {
    const wrapper = mountPanel()

    expect(wrapper.findAll('[role="tab"]')).toHaveLength(5)
    expect(wrapper.find('[role="tab"][aria-selected="true"]').text()).toContain('排版')
    expect(wrapper.text()).toContain('正文排版')
    expect(wrapper.text()).toContain('页面与留白')

    await openTab(wrapper, '字体')
    expect(wrapper.find('[role="tab"][aria-selected="true"]').text()).toContain('字体')
    expect(wrapper.text()).toContain('PREVIEW')
    expect(wrapper.text()).toContain('系统黑体')
  })

  it('emits typography range updates', async () => {
    const wrapper = mountPanel()
    const fontSize = wrapper.find('input[aria-label="字号"]')

    await fontSize.setValue('22')

    expect(wrapper.emitted('update:modelValue')?.at(-1)?.[0]).toMatchObject({ fontSize: 22 })
  })

  it('selects a font and alignment', async () => {
    const wrapper = mountPanel()
    await openTab(wrapper, '字体')

    await findButton(wrapper, '宋体')!.trigger('click')
    expect(wrapper.emitted('update:modelValue')?.at(-1)?.[0]).toMatchObject({
      fontFamily: 'serif',
    })

    await findButton(wrapper, '两端对齐')!.trigger('click')
    expect(wrapper.emitted('update:modelValue')?.at(-1)?.[0]).toMatchObject({
      textAlign: 'justify',
    })
  })

  it('toggles reading behavior and selection actions', async () => {
    const wrapper = mountPanel()
    await openTab(wrapper, '阅读')

    const toggle = wrapper
      .findAll('[role="switch"]')
      .find((button) => button.text().includes('隐藏滚动条'))
    await toggle!.trigger('click')
    expect(wrapper.emitted('update:modelValue')?.at(-1)?.[0]).toMatchObject({
      hideScrollbar: true,
    })

    const copyChip = wrapper.findAll('button').find((button) => button.text().trim() === '复制')
    await copyChip!.trigger('click')
    const updated = wrapper.emitted('update:modelValue')?.at(-1)?.[0] as {
      selectionActions: string[]
    }
    expect(updated.selectionActions).not.toContain('copy')
  })

  it('selects a reading palette and clears a custom background', async () => {
    const wrapper = mountPanel({
      modelValue: preferences({ paletteId: 'paper', customBackgroundEnabled: true }),
    })
    await openTab(wrapper, '配色')

    await findButton(wrapper, '青禾')!.trigger('click')
    expect(wrapper.emitted('update:modelValue')?.at(-1)?.[0]).toMatchObject({
      paletteId: 'eye',
      customBackgroundEnabled: false,
    })
  })

  it('adjusts the custom background opacity', async () => {
    const wrapper = mountPanel({
      modelValue: preferences({
        customBackgroundEnabled: true,
        customBackgroundOpacity: 1,
      }),
    })
    await openTab(wrapper, '配色')

    const opacity = wrapper.find('input[aria-label="自定义阅读背景色不透明度"]')
    expect(opacity.exists()).toBe(true)
    await opacity.setValue('0.5')

    expect(wrapper.emitted('update:modelValue')?.at(-1)?.[0]).toMatchObject({
      customBackgroundOpacity: 0.5,
    })
  })

  it('opens chapter rules only for text documents', async () => {
    const wrapper = mountPanel({ canEditChapterRules: true })

    await findButton(wrapper, '章节规则')!.trigger('click')
    expect(wrapper.emitted('open-chapter-rules')).toHaveLength(1)

    const disabled = mountPanel()
    expect(disabled.text()).not.toContain('章节规则')
  })

  it('offers the appearance background only when the app has a custom image', async () => {
    const hidden = mountPanel()
    await openTab(hidden, '背景')
    expect(hidden.text()).not.toContain('使用应用外观背景')

    const wrapper = mountPanel({
      appearanceBackgroundUrl: 'http://asset.localhost/backgrounds/appearance.png',
    })
    await openTab(wrapper, '背景')

    const toggle = wrapper
      .findAll('[role="switch"]')
      .find((button) => button.text().includes('使用应用外观背景'))
    expect(toggle).toBeTruthy()
    await toggle!.trigger('click')

    expect(wrapper.emitted('update:modelValue')?.at(-1)?.[0]).toMatchObject({
      inheritAppearanceBackground: false,
    })

    const fixed = mountPanel({
      appearanceBackgroundUrl: 'http://asset.localhost/backgrounds/appearance.png',
      modelValue: preferences({ paletteMode: 'light' }),
    })
    await openTab(fixed, '背景')
    expect(fixed.text()).not.toContain('使用应用外观背景')
  })

  it('emits reset and close', async () => {
    const wrapper = mountPanel()

    await findButton(wrapper, '恢复默认设置')!.trigger('click')
    await wrapper.find('button[aria-label="关闭阅读设置"]').trigger('click')

    expect(wrapper.emitted('reset')).toHaveLength(1)
    expect(wrapper.emitted('close')).toHaveLength(1)
  })
})
