import { beforeEach, describe, expect, it } from 'vitest'
import { createPinia, setActivePinia } from 'pinia'
import { useReaderStore } from '@/features/reader/stores/readerStore'

describe('readerStore', () => {
  beforeEach(() => {
    setActivePinia(createPinia())
  })

  it('starts with an empty context', () => {
    const store = useReaderStore()

    expect(store.bookId).toBe('')
    expect(store.mode).toBeNull()
    expect(store.loading).toBe(true)
  })

  it('syncs a partial snapshot without dropping other fields', () => {
    const store = useReaderStore()

    store.sync({ bookId: 'book-1', bookTitle: '观澜' })
    store.sync({ mode: 'epub', percentage: 0.42 })

    expect(store.bookId).toBe('book-1')
    expect(store.bookTitle).toBe('观澜')
    expect(store.mode).toBe('epub')
    expect(store.percentage).toBe(0.42)
  })

  it('resets to the empty context', () => {
    const store = useReaderStore()
    store.sync({ bookId: 'book-1', mode: 'pdf', error: '失败' })

    store.reset()

    expect(store.bookId).toBe('')
    expect(store.mode).toBeNull()
    expect(store.error).toBeNull()
    expect(store.loading).toBe(true)
  })
})
