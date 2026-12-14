import { onMounted, onUnmounted, ref, toValue, watch } from 'vue'
import type { MaybeRefOrGetter, Ref } from 'vue'
import { onFileDrop } from '@/platform/dragDrop'
import type { FileDropPoint } from '@/platform/dragDrop'
import type { UnlistenFn } from '@/platform/events'

export interface FileDropZoneOptions {
  /** 拖放目标元素；模板上同时标记 `data-file-drop-zone` 供整页拖放避让。 */
  target: Ref<HTMLElement | null>
  /** 可选开关：拖拽进行中与正在处理时关闭。 */
  enabled?: MaybeRefOrGetter<boolean>
  onDrop: (paths: string[]) => void
}

const dropZones = new Set<HTMLElement>()

function containsPoint(element: HTMLElement, point: FileDropPoint): boolean {
  const rect = element.getBoundingClientRect()
  return (
    point.x >= rect.left &&
    point.x <= rect.right &&
    point.y >= rect.top &&
    point.y <= rect.bottom
  )
}

/** 判断原生文件拖放位置是否落在某个已注册的局部拖放区内（例如封面区域）。 */
export function isOverFileDropZone(point: FileDropPoint): boolean {
  for (const element of dropZones) {
    if (!element.isConnected) {
      dropZones.delete(element)
      continue
    }

    if (containsPoint(element, point)) return true
  }

  return false
}

/**
 * 局部文件拖放区：仅在指针位于目标元素内时响应 drop，并暴露 dragOver 用于样式反馈。
 */
export function useFileDropZone(options: FileDropZoneOptions) {
  const dragOver = ref(false)
  let unlisten: UnlistenFn | null = null
  let disposed = false
  const isEnabled = () => toValue(options.enabled ?? true)

  watch(
    options.target,
    (element, previous) => {
      if (previous) dropZones.delete(previous)
      if (element) dropZones.add(element)
    },
    { immediate: true, flush: 'post' },
  )

  onMounted(() => {
    void onFileDrop((event) => {
      if (event.type === 'leave') {
        dragOver.value = false
        return
      }

      if (!isEnabled() || !event.position) {
        dragOver.value = false
        return
      }

      const element = options.target.value
      const inside = element ? containsPoint(element, event.position) : false

      if (event.type === 'enter' || event.type === 'over') {
        dragOver.value = inside
        return
      }

      dragOver.value = false
      if (inside) options.onDrop(event.paths)
    }).then((cleanup) => {
      if (disposed) cleanup()
      else unlisten = cleanup
    })
  })

  onUnmounted(() => {
    disposed = true
    unlisten?.()
    unlisten = null
    dragOver.value = false
    if (options.target.value) dropZones.delete(options.target.value)
  })

  return { dragOver }
}
