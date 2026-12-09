import { libraryAssetUrl } from '@/services/ipc/assets'

/**
 * 文档图片节点只保存资料库相对路径，渲染时转换为 asset URL。
 * 抽到独立模块，避免节点视图与扩展定义互相引用。
 */
export function documentImageDisplayUrl(src: string): string {
  if (!src || !src.startsWith('attachments/')) return ''
  return libraryAssetUrl(src)
}
