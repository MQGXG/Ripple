/** 封面可选图片扩展名；与后端 `validate_image_source` 的 PNG / JPG / WebP 校验保持一致。 */
export const COVER_IMAGE_EXTENSIONS = ['png', 'jpg', 'jpeg', 'webp'] as const

const COVER_IMAGE_EXTENSION_SET = new Set<string>(COVER_IMAGE_EXTENSIONS)

export const COVER_IMAGE_UNSUPPORTED_MESSAGE = '封面只支持 PNG、JPG、WebP 图片'

export function isCoverImagePath(path: string): boolean {
  const name = path.split(/[\\/]/).pop() ?? path
  const dot = name.lastIndexOf('.')

  if (dot < 0) return false

  return COVER_IMAGE_EXTENSION_SET.has(name.slice(dot + 1).toLowerCase())
}

/** 从拖入的多个文件路径中取第一张可作为封面的图片。 */
export function firstCoverImagePath(paths: string[]): string | null {
  return paths.find(isCoverImagePath) ?? null
}
