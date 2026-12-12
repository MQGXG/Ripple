import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest'

import { noticeFor, notices, notify } from '@/composables/useNotice'

describe('useNotice', () => {
  beforeEach(() => {
    vi.useFakeTimers()
    notify.clear()
  })

  afterEach(() => {
    notify.clear()
    vi.useRealTimers()
  })

  it('shows a success notice and dismisses it after the default duration', () => {
    notify.success('已保存')

    expect(notices.value).toHaveLength(1)
    expect(notices.value[0]?.kind).toBe('success')
    expect(notices.value[0]?.message).toBe('已保存')

    vi.advanceTimersByTime(2500)
    expect(notices.value).toHaveLength(0)
  })

  it('replaces a notice with the same key and resets its timer', () => {
    notify.success('已导出 1 个文件', { duration: 100, key: 'export' })

    vi.advanceTimersByTime(60)
    notify.success('已导出 2 个文件', { duration: 100, key: 'export' })

    expect(notices.value).toHaveLength(1)
    expect(notices.value[0]?.message).toBe('已导出 2 个文件')

    vi.advanceTimersByTime(60)
    expect(notices.value).toHaveLength(1)

    vi.advanceTimersByTime(40)
    expect(notices.value).toHaveLength(0)
  })

  it('keeps sticky notices until they are dismissed', () => {
    notify.info('正在重启…', { duration: 0, key: 'restart' })

    vi.advanceTimersByTime(10000)
    expect(notices.value).toHaveLength(1)
    expect(noticeFor('restart')?.message).toBe('正在重启…')

    notify.dismissByKey('restart')
    expect(notices.value).toHaveLength(0)
  })

  it('keeps at most three notices and drops the oldest', () => {
    for (let index = 1; index <= 4; index += 1) {
      notify.info(`消息 ${index}`, { duration: 0 })
    }

    expect(notices.value.map((item) => item.message)).toEqual(['消息 2', '消息 3', '消息 4'])
  })

  it('prefers dropping transient notices and keeps sticky ones visible', () => {
    notify.info('常驻 A', { duration: 0 })
    notify.success('临时 1')
    notify.success('临时 2')
    notify.info('常驻 B', { duration: 0 })

    expect(notices.value.map((item) => item.message)).toEqual(['常驻 A', '临时 2', '常驻 B'])
  })

  it('still shows a new notice when all visible notices are sticky', () => {
    notify.info('常驻 A', { duration: 0 })
    notify.info('常驻 B', { duration: 0 })
    notify.info('常驻 C', { duration: 0 })
    notify.success('刚完成')

    expect(notices.value.map((item) => item.message)).toEqual(['常驻 B', '常驻 C', '刚完成'])
  })

  it('pauses and resumes a notice timer', () => {
    const id = notify.success('已保存', { duration: 100 })

    notify.pause(id!)
    vi.advanceTimersByTime(200)
    expect(notices.value).toHaveLength(1)

    notify.resume(id!)
    vi.advanceTimersByTime(100)
    expect(notices.value).toHaveLength(0)
  })

  it('keeps the remaining time when hover pauses the countdown', () => {
    const id = notify.success('已保存', { duration: 100 })

    vi.advanceTimersByTime(60)
    notify.pause(id!)
    vi.advanceTimersByTime(500)
    expect(notices.value).toHaveLength(1)

    notify.resume(id!)
    vi.advanceTimersByTime(39)
    expect(notices.value).toHaveLength(1)

    vi.advanceTimersByTime(1)
    expect(notices.value).toHaveLength(0)
  })

  it('does not restart the countdown when a hovered notice is updated by key', () => {
    const id = notify.success('已导出 1 个文件', { duration: 100, key: 'export' })

    notify.pause(id!)
    notify.success('已导出 2 个文件', { duration: 100, key: 'export' })
    vi.advanceTimersByTime(500)
    expect(notices.value).toHaveLength(1)

    notify.resume(id!)
    vi.advanceTimersByTime(100)
    expect(notices.value).toHaveLength(0)
  })

  it('keeps a hovered sticky notice after the pointer leaves', () => {
    const id = notify.info('正在重启…', { duration: 0, key: 'restart' })

    notify.pause(id!)
    notify.info('正在重启，请稍候…', { duration: 0, key: 'restart' })
    notify.resume(id!)
    vi.advanceTimersByTime(10000)

    expect(noticeFor('restart')?.message).toBe('正在重启，请稍候…')
  })

  it('ignores empty messages', () => {
    expect(notify.success('   ')).toBeNull()
    expect(notices.value).toHaveLength(0)
  })

  it('dismisses a single notice by id', () => {
    const first = notify.success('第一条', { duration: 0 })
    notify.success('第二条', { duration: 0 })

    notify.dismiss(first!)

    expect(notices.value.map((item) => item.message)).toEqual(['第二条'])
  })
})
