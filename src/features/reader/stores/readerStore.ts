import { defineStore } from 'pinia'

export type ReaderStoreMode = 'epub' | 'text' | 'pdf' | null

interface ReaderStoreState {
  bookId: string
  bookTitle: string
  mode: ReaderStoreMode
  percentage: number
  label: string
  loading: boolean
  error: string | null
}

const EMPTY_STATE: ReaderStoreState = {
  bookId: '',
  bookTitle: '',
  mode: null,
  percentage: 0,
  label: '',
  loading: true,
  error: null,
}

/**
 * 阅读器跨组件只读上下文。业务状态仍由页面与 composable 持有，
 * 这里只发布面板需要共享的快照，避免在 Store 内堆积业务逻辑。
 */
export const useReaderStore = defineStore('reader', {
  state: (): ReaderStoreState => ({ ...EMPTY_STATE }),
  actions: {
    sync(patch: Partial<ReaderStoreState>) {
      Object.assign(this, patch)
    },
    reset() {
      Object.assign(this, EMPTY_STATE)
    },
  },
})
