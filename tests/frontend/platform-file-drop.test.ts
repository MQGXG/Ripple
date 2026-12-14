import { afterEach, describe, expect, it, vi } from 'vitest'

const mocks = vi.hoisted(() => ({
  handler: null as
    | ((event: {
        payload:
          | { type: 'enter'; paths: string[]; position: { x: number; y: number } }
          | { type: 'over'; position: { x: number; y: number } }
          | { type: 'drop'; paths: string[]; position: { x: number; y: number } }
          | { type: 'leave' }
      }) => void)
    | null,
  unlisten: vi.fn(),
  onDragDropEvent: vi.fn(async (handler: typeof mocks.handler) => {
    mocks.handler = handler
    return mocks.unlisten
  }),
  getCurrentWebview: vi.fn(() => ({ onDragDropEvent: mocks.onDragDropEvent })),
}))

vi.mock('@tauri-apps/api/webview', () => ({
  getCurrentWebview: mocks.getCurrentWebview,
}))

import { onFileDrop } from '@/platform/dragDrop'

describe('platform file drop', () => {
  afterEach(() => {
    delete (window as unknown as Record<string, unknown>).__TAURI_INTERNALS__
    mocks.handler = null
    mocks.unlisten.mockClear()
    mocks.onDragDropEvent.mockClear()
    mocks.getCurrentWebview.mockClear()
  })

  it('maps physical drop positions to CSS pixels', async () => {
    ;(window as unknown as Record<string, unknown>).__TAURI_INTERNALS__ = {}
    const originalRatio = window.devicePixelRatio
    Object.defineProperty(window, 'devicePixelRatio', { value: 2, configurable: true })

    const events: unknown[] = []
    const cleanup = await onFileDrop((event) => events.push(event))

    mocks.handler?.({ payload: { type: 'drop', paths: ['a.png'], position: { x: 200, y: 100 } } })
    mocks.handler?.({ payload: { type: 'leave' } })
    expect(events).toEqual([
      { type: 'drop', paths: ['a.png'], position: { x: 100, y: 50 } },
      { type: 'leave', paths: [], position: null },
    ])

    cleanup()
    expect(mocks.unlisten).toHaveBeenCalledTimes(1)
    Object.defineProperty(window, 'devicePixelRatio', {
      value: originalRatio,
      configurable: true,
    })
  })

  it('returns a noop cleanup outside Tauri runtime', async () => {
    const cleanup = await onFileDrop(() => {})

    expect(mocks.getCurrentWebview).not.toHaveBeenCalled()
    cleanup()
  })
})
