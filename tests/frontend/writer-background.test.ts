import { beforeEach, describe, expect, it, vi } from 'vitest'

import type { WriterBackground } from '@/types/app'

const { invokeCommand, open } = vi.hoisted(() => ({
  invokeCommand: vi.fn(),
  open: vi.fn(),
}))

vi.mock('@/services/ipc/invoke', () => ({ invokeCommand }))
vi.mock('@/platform/dialog', () => ({ open }))

const validState: WriterBackground = {
  enabled: true,
  light: {
    relativePath: 'backgrounds/writer-light.png',
    opacity: 0.4,
    fill: 'cover',
    blur: 4,
  },
  dark: { relativePath: null, opacity: 0.25, fill: 'contain', blur: 0 },
}

async function loadModule() {
  vi.resetModules()
  return import('@/features/writer/services/writerBackground')
}

describe('码字台背景图服务', () => {
  beforeEach(() => {
    invokeCommand.mockReset()
    open.mockReset()
  })

  it('加载时解析后端状态且只请求一次', async () => {
    invokeCommand.mockResolvedValue(validState)
    const module = await loadModule()
    const background = module.useWriterBackground()

    await background.load()
    await background.load()

    expect(invokeCommand).toHaveBeenCalledTimes(1)
    expect(invokeCommand).toHaveBeenCalledWith('writer_background_get')
    expect(background.state.value.light.relativePath).toBe('backgrounds/writer-light.png')
  })

  it('读取失败时保持默认设置', async () => {
    invokeCommand.mockRejectedValue(new Error('backend down'))
    const module = await loadModule()
    const background = module.useWriterBackground()

    await expect(background.load()).resolves.toBeUndefined()
    expect(background.state.value.enabled).toBe(false)
    expect(background.state.value.light.opacity).toBe(0.25)
  })

  it('预览改动后保存当前状态', async () => {
    invokeCommand.mockResolvedValue(validState)
    const module = await loadModule()
    const background = module.useWriterBackground()
    await background.load()
    invokeCommand.mockClear()

    background.preview('light', { opacity: 0.75 })
    background.previewPair({ enabled: false })
    invokeCommand.mockResolvedValue({ ...validState, enabled: false, light: { ...validState.light, opacity: 0.75 } })

    await background.save()

    expect(invokeCommand).toHaveBeenCalledWith('writer_background_save', {
      settings: expect.objectContaining({
        enabled: false,
        light: expect.objectContaining({ opacity: 0.75 }),
      }),
    })
    expect(background.state.value.light.opacity).toBe(0.75)
  })

  it('选择图片时按侧别调用导入命令，取消则不调用', async () => {
    invokeCommand.mockResolvedValue(validState)
    const module = await loadModule()
    const background = module.useWriterBackground()

    open.mockResolvedValue(null)
    await expect(background.chooseImage('dark')).resolves.toBeNull()
    expect(invokeCommand).not.toHaveBeenCalled()

    open.mockResolvedValue('C:/pictures/wallpaper.png')
    await background.chooseImage('dark')

    expect(open).toHaveBeenCalledWith(
      expect.objectContaining({
        multiple: false,
        filters: [{ name: '图片', extensions: ['png', 'jpg', 'jpeg', 'webp'] }],
      }),
    )
    expect(invokeCommand).toHaveBeenCalledWith('writer_background_set_image', {
      input: { side: 'dark', path: 'C:/pictures/wallpaper.png' },
    })
    expect(background.busy.value).toBe(false)
  })

  it('移除与恢复默认各自调用对应命令', async () => {
    invokeCommand.mockResolvedValue(validState)
    const module = await loadModule()
    const background = module.useWriterBackground()

    await background.clearImage('light')
    expect(invokeCommand).toHaveBeenCalledWith('writer_background_clear_image', {
      input: { side: 'light' },
    })

    invokeCommand.mockResolvedValue({
      ...validState,
      enabled: false,
      light: { relativePath: null, opacity: 0.25, fill: 'cover', blur: 0 },
    })
    await background.reset()
    expect(invokeCommand).toHaveBeenLastCalledWith('writer_background_reset')
    expect(background.state.value.light.relativePath).toBeNull()
  })

  it('生成背景层样式，无图时返回 null', async () => {
    const module = await loadModule()

    expect(module.writerBackgroundSlotStyle(null)).toBeNull()
    expect(module.writerBackgroundSlotStyle(validState.light)).toMatchObject({
      backgroundImage: 'url("http://asset.localhost/backgrounds/writer-light.png")',
      backgroundSize: 'cover',
      backgroundRepeat: 'no-repeat',
      opacity: '0.4',
      filter: 'blur(4px)',
    })
  })
})
