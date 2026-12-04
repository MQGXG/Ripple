/**
 * 生成资料库内资源的访问 URL。
 * 当前只覆盖 Windows 的 asset 自定义协议；其它平台接入时再补。
 */
export function libraryAssetUrl(relativePath: string): string {
  const normalized = relativePath.replace(/^\/+/, '')
  const encoded = normalized.split('/').map(encodeURIComponent).join('/')
  return `http://asset.localhost/${encoded}`
}
