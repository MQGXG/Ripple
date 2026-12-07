import { ref } from 'vue'
import { Commands } from '@/services/ipc/commands'
import { invokeCommand, toIpcError } from '@/services/ipc/invoke'
import { BookDetailSchema, BookFileListSchema } from '@/services/ipc/schemas'
import type { BookDetail, BookFile } from '@/types/app'

const READABLE_FORMATS = ['epub', 'pdf', 'txt', 'md']

interface ReaderDocumentOptions {
  bookId: { readonly value: string }
  openEpub: (relativePath: string) => Promise<void>
  openPdf: (relativePath: string) => Promise<void>
  openText: (relativePath: string) => Promise<void>
  afterOpen?: () => Promise<void>
}

/**
 * 打开书籍：读取详情与文件、按格式分派，并保持加载态覆盖后续初始化。
 * 格式打开与后续加载通过回调注入，composable 不依赖具体引擎。
 */
export function useReaderDocument(options: ReaderDocumentOptions) {
  const { bookId, openEpub, openPdf, openText, afterOpen } = options
  const detail = ref<BookDetail | null>(null)
  const activeFile = ref<BookFile | null>(null)
  const loading = ref(true)
  const error = ref<string | null>(null)

  async function open(): Promise<void> {
    loading.value = true
    error.value = null

    try {
      const rawDetail = await invokeCommand<unknown>(Commands.booksGet, { id: bookId.value })
      const book = BookDetailSchema.parse(rawDetail)

      const rawFiles = await invokeCommand<unknown>(Commands.booksGetFiles, {
        id: bookId.value,
      })
      const files = BookFileListSchema.parse(rawFiles)
      const file = files.find((item) =>
        READABLE_FORMATS.includes(item.fileFormat.toLowerCase()),
      )

      if (!file) {
        throw new Error('这本书没有可读取的文件')
      }

      detail.value = book
      activeFile.value = file

      const format = file.fileFormat.toLowerCase()

      if (format === 'epub') {
        await openEpub(file.relativePath)
      } else if (format === 'pdf') {
        await openPdf(file.relativePath)
      } else {
        await openText(file.relativePath)
      }

      if (afterOpen) {
        await afterOpen()
      }
    } catch (cause) {
      error.value = toIpcError(cause).message
    } finally {
      loading.value = false
    }
  }

  return { detail, activeFile, loading, error, open }
}
