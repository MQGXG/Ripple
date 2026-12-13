import { libraryAssetUrl } from '@/services/ipc/assets'

/** 背景图公共的最小槽位形状，阅读器与码字台共用同一套绘制规则。 */
export interface BackgroundLayerSlot {
  relativePath: string | null
  opacity: number
  fill: 'cover' | 'contain' | 'tile'
  blur: number
}

/** 生成铺在页面根节点上的背景层样式；无图时返回 null。 */
export function backgroundSlotStyle(slot: BackgroundLayerSlot | null) {
  if (!slot?.relativePath) return null

  const url = libraryAssetUrl(slot.relativePath)

  return {
    backgroundImage: `url("${url}")`,
    backgroundSize: slot.fill === 'tile' ? 'auto' : slot.fill,
    backgroundRepeat: slot.fill === 'tile' ? 'repeat' : 'no-repeat',
    backgroundPosition: 'center',
    opacity: String(slot.opacity),
    filter: slot.blur > 0 ? `blur(${slot.blur}px)` : undefined,
    transform: slot.blur > 0 ? 'scale(1.04)' : undefined,
  }
}
