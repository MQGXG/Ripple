import Image from '@tiptap/extension-image'

import { libraryAssetUrl } from '@/services/ipc/assets'

/**
 * 文档图片节点：内容 JSON 只保存资料库相对路径，渲染时转换为 asset URL。
 * 禁止 base64 与外部协议，避免把绝对路径或内联数据写进文档。
 */
export function documentImageDisplayUrl(src: string): string {
  if (!src || !src.startsWith('attachments/')) return ''
  return libraryAssetUrl(src)
}

export const DocumentImage = Image.extend({
  addAttributes() {
    return {
      ...this.parent?.(),
      src: {
        default: null,
        parseHTML: (element: HTMLElement) =>
          element.getAttribute('data-path') ?? element.getAttribute('src'),
        renderHTML: (attributes: Record<string, unknown>) => {
          const src = typeof attributes.src === 'string' ? attributes.src : ''
          const display = documentImageDisplayUrl(src)

          if (!display) return {}

          return {
            src: display,
            'data-path': src,
          }
        },
      },
    }
  },
}).configure({
  allowBase64: false,
  inline: false,
})
