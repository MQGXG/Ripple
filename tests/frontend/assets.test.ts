import { describe, expect, it } from 'vitest'
import { libraryAssetUrl } from '@/services/ipc/assets'

describe('libraryAssetUrl', () => {
  it('builds an asset URL for a library-relative path', () => {
    expect(libraryAssetUrl('books/sample.epub')).toBe('http://asset.localhost/books/sample.epub')
  })

  it('strips leading slashes so callers cannot escape the host root', () => {
    expect(libraryAssetUrl('///books/sample.epub')).toBe('http://asset.localhost/books/sample.epub')
  })

  it('encodes each path segment without encoding the separators', () => {
    expect(libraryAssetUrl('books/书名 测试.epub')).toBe(
      'http://asset.localhost/books/%E4%B9%A6%E5%90%8D%20%E6%B5%8B%E8%AF%95.epub',
    )
    expect(libraryAssetUrl('books/a#b?.epub')).toBe('http://asset.localhost/books/a%23b%3F.epub')
  })
})
