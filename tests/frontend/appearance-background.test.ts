import { beforeEach, describe, expect, it, vi } from 'vitest'

const { invokeCommand, open, getSetting } = vi.hoisted(() => ({
  invokeCommand: vi.fn(),
  open: vi.fn(),
  getSetting: vi.fn(),
}))

vi.mock('@/services/ipc/invoke', () => ({ invokeCommand }))
vi.mock('@/platform/dialog', () => ({ open }))
vi.mock('@/services/settings', () => ({ getSetting }))

async function loadModule() {
  vi.resetModules()
  return import('@/theme/appearanceBackground')
}

describe('外观整体背景图', () => {
  beforeEach(() => {
    invokeCommand.mockReset()
    open.mockReset()
    getSetting.mockReset()
    getSetting.mockReturnValue(null)
  })

  it('从设置读取已有背景图相对路径', async () => {
    getSetting.mockReturnValue(JSON.stringify({ relativePath: 'backgrounds/appearance-a.png' }))

    const module = await loadModule()

    expect(module.customBackgroundPath.value).toBe('backgrounds/appearance-a.png')
    expect(module.customBackgroundUrl.value).toBe(
      'http://asset.localhost/backgrounds/appearance-a.png',
    )
  })

  it('忽略损坏或缺失的背景图设置', async () => {
    getSetting.mockReturnValue('not-json')

    const broken = await loadModule()
    expect(broken.customBackgroundPath.value).toBeNull()

    getSetting.mockReturnValue(JSON.stringify({ relativePath: 42 }))
    const malformed = await loadModule()
    expect(malformed.customBackgroundPath.value).toBeNull()
  })

  it('选择图片后调用导入命令并更新路径', async () => {
    open.mockResolvedValue('C:/pictures/wallpaper.png')
    invokeCommand.mockResolvedValue({ relativePath: 'backgrounds/appearance-b.png' })

    const module = await loadModule()
    await expect(module.chooseCustomBackground()).resolves.toBe('backgrounds/appearance-b.png')

    expect(open).toHaveBeenCalledWith(
      expect.objectContaining({
        multiple: false,
        filters: [{ name: '图片', extensions: ['png', 'jpg', 'jpeg', 'webp'] }],
      }),
    )
    expect(invokeCommand).toHaveBeenCalledWith('appearance_background_set_image', {
      path: 'C:/pictures/wallpaper.png',
    })
    expect(module.customBackgroundPath.value).toBe('backgrounds/appearance-b.png')
  })

  it('取消选择时不调用导入命令', async () => {
    open.mockResolvedValue(null)

    const module = await loadModule()
    await expect(module.chooseCustomBackground()).resolves.toBeNull()

    expect(invokeCommand).not.toHaveBeenCalled()
    expect(module.customBackgroundPath.value).toBeNull()
  })

  it('移除背景图后清空路径', async () => {
    getSetting.mockReturnValue(JSON.stringify({ relativePath: 'backgrounds/appearance-c.png' }))
    invokeCommand.mockResolvedValue({ relativePath: null })

    const module = await loadModule()
    expect(module.customBackgroundPath.value).toBe('backgrounds/appearance-c.png')

    await module.clearCustomBackground()

    expect(invokeCommand).toHaveBeenCalledWith('appearance_background_clear_image')
    expect(module.customBackgroundPath.value).toBeNull()
  })
})
