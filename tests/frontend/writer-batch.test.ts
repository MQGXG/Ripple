import { describe, expect, it, vi } from 'vitest'

import { runBatchSequential } from '@/features/writer/services/batch'

describe('runBatchSequential', () => {
  it('runs operations one at a time in selection order', async () => {
    let active = 0
    let peak = 0
    const seen: string[] = []

    const failed = await runBatchSequential(['a', 'b', 'c'], async (id) => {
      active += 1
      peak = Math.max(peak, active)
      seen.push(id)
      await Promise.resolve()
      active -= 1
    })

    expect(peak).toBe(1)
    expect(seen).toEqual(['a', 'b', 'c'])
    expect(failed).toBe(0)
  })

  it('continues after failures and counts them', async () => {
    const operation = vi.fn(async (id: string) => {
      if (id === 'b') throw new Error('failed')
    })

    const failed = await runBatchSequential(['a', 'b', 'c'], operation)

    expect(failed).toBe(1)
    expect(operation).toHaveBeenCalledTimes(3)
    expect(operation.mock.calls.map(([id]) => id)).toEqual(['a', 'b', 'c'])
  })

  it('does nothing for an empty selection', async () => {
    const operation = vi.fn()

    expect(await runBatchSequential([], operation)).toBe(0)
    expect(operation).not.toHaveBeenCalled()
  })
})
