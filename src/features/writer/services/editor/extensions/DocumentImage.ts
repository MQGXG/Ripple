import Image from '@tiptap/extension-image'
import { NodeSelection } from '@tiptap/pm/state'
import type { NodeViewRendererProps } from '@tiptap/vue-3'

import { documentImageDisplayUrl } from '@/features/writer/services/editor/extensions/documentImageSource'

interface DocumentImageOptions {
  /** 是否启用可拖拽缩放的节点视图；Markdown 转换等无界面场景保持关闭。 */
  resizable: boolean
}

const MIN_WIDTH = 10
const MAX_WIDTH = 100

function normalizedWidth(value: unknown): number | null {
  return typeof value === 'number' && Number.isFinite(value) && value > 0 ? value : null
}

function normalizedAlign(value: unknown): 'left' | 'center' | 'right' {
  return value === 'left' || value === 'right' ? value : 'center'
}

/**
 * 可拖拽缩放的图片节点视图。
 * 使用原生 DOM 而不是 Vue 节点视图，保证在 `new Editor` 场景（没有 Vue 上下文）也能渲染。
 */
function createResizableImageView({ node, editor, getPos }: NodeViewRendererProps) {
  let currentNode = node
  let previewWidth: number | null = null
  let resizing = false
  let startX = 0
  let startWidth = 0
  let containerWidth = 1

  let moving = false
  let moveStartPos: number | null = null
  let dropPosition: number | null = null
  let dropIndicator: HTMLElement | null = null
  let moveGhost: HTMLImageElement | null = null

  const wrapper = document.createElement('div')
  wrapper.className = 'writer-image-node'
  wrapper.dataset.align = normalizedAlign(currentNode.attrs.align)

  const frame = document.createElement('span')
  frame.className = 'writer-image-frame'

  const dragHandle = document.createElement('span')
  dragHandle.className = 'writer-image-drag'
  dragHandle.setAttribute('role', 'button')
  dragHandle.setAttribute('tabindex', '-1')
  dragHandle.setAttribute('aria-label', '拖动移动图片')
  dragHandle.setAttribute('title', '拖动移动图片')
  dragHandle.innerHTML =
    '<svg viewBox="0 0 16 16" width="12" height="12" fill="currentColor" aria-hidden="true">' +
    '<circle cx="5.5" cy="4" r="1.2"/><circle cx="10.5" cy="4" r="1.2"/>' +
    '<circle cx="5.5" cy="8" r="1.2"/><circle cx="10.5" cy="8" r="1.2"/>' +
    '<circle cx="5.5" cy="12" r="1.2"/><circle cx="10.5" cy="12" r="1.2"/>' +
    '</svg>'

  const image = document.createElement('img')
  image.draggable = false
  image.alt = ''

  const handle = document.createElement('span')
  handle.className = 'writer-image-resize'
  handle.setAttribute('role', 'slider')
  handle.setAttribute('tabindex', '-1')
  handle.setAttribute('aria-label', '调整图片宽度')
  handle.setAttribute('aria-valuemin', String(MIN_WIDTH))
  handle.setAttribute('aria-valuemax', String(MAX_WIDTH))

  frame.append(dragHandle, image, handle)
  wrapper.append(frame)

  function render() {
    const attrs = currentNode.attrs
    const src = String(attrs.src ?? '')
    const width = previewWidth ?? normalizedWidth(attrs.width)
    const align = normalizedAlign(attrs.align)

    wrapper.dataset.align = align
    frame.style.width = width ? `${width}%` : ''
    image.src = documentImageDisplayUrl(src)
    image.alt = String(attrs.alt ?? '')
    image.dataset.path = src
    handle.classList.toggle('is-left', align === 'right')
    handle.setAttribute('aria-valuenow', String(width ?? MAX_WIDTH))
  }

  function computePercent(clientX: number): number {
    // 居中时以右边缘为手柄，左右同时扩展；右对齐时手柄在左侧，方向相反。
    const delta = wrapper.dataset.align === 'right' ? startX - clientX : clientX - startX
    const factor = wrapper.dataset.align === 'center' ? 2 : 1
    const nextWidth = startWidth + delta * factor
    const percent = Math.round((nextWidth / containerWidth) * 100)

    return Math.min(MAX_WIDTH, Math.max(MIN_WIDTH, percent))
  }

  function onPointerMove(event: PointerEvent) {
    if (!resizing) return

    previewWidth = computePercent(event.clientX)
    render()
  }

  function onPointerUp() {
    if (resizing && previewWidth !== null) {
      const width = previewWidth
      const pos = getPos()

      if (typeof pos === 'number') {
        editor.view.dispatch(
          editor.state.tr.setNodeMarkup(pos, undefined, { ...currentNode.attrs, width }),
        )
      }
    }

    stopResize()
  }

  function onPointerCancel() {
    stopResize()
  }

  function stopResize() {
    resizing = false
    previewWidth = null
    wrapper.classList.remove('is-resizing')
    window.removeEventListener('pointermove', onPointerMove)
    window.removeEventListener('pointerup', onPointerUp)
    window.removeEventListener('pointercancel', onPointerCancel)
    render()
  }

  function onPointerDown(event: PointerEvent) {
    const host = frame.parentElement
    if (!host) return

    event.preventDefault()
    event.stopPropagation()

    startX = event.clientX
    startWidth = frame.getBoundingClientRect().width
    containerWidth = host.getBoundingClientRect().width || 1
    previewWidth =
      normalizedWidth(currentNode.attrs.width) ?? Math.round((startWidth / containerWidth) * 100)
    resizing = true
    wrapper.classList.add('is-resizing')

    window.addEventListener('pointermove', onPointerMove)
    window.addEventListener('pointerup', onPointerUp)
    window.addEventListener('pointercancel', onPointerCancel)
  }

  /** 计算指针落点对应的顶层块边界，图片只在正文块之间移动。 */
  function resolveDropTarget(event: PointerEvent): { pos: number; top: number } | null {
    const at = editor.view.posAtCoords({ left: event.clientX, top: event.clientY })
    if (!at) return null

    const $pos = editor.state.doc.resolve(at.pos)

    if ($pos.depth === 0) {
      const editorRect = editor.view.dom.getBoundingClientRect()
      const top = Math.min(Math.max(event.clientY, editorRect.top), editorRect.bottom)
      return { pos: $pos.pos, top }
    }

    const blockPos = $pos.before(1)
    const block = editor.state.doc.nodeAt(blockPos)
    if (!block) return null

    const dom = editor.view.nodeDOM(blockPos)
    const rect = dom instanceof HTMLElement ? dom.getBoundingClientRect() : null
    const placeAfter = rect ? event.clientY > rect.top + rect.height / 2 : false

    return {
      pos: placeAfter ? blockPos + block.nodeSize : blockPos,
      top: rect ? (placeAfter ? rect.bottom : rect.top) : event.clientY,
    }
  }

  function ensureDropIndicator(): HTMLElement {
    if (dropIndicator) return dropIndicator

    const line = document.createElement('div')
    line.className = 'writer-image-drop-line'
    document.body.appendChild(line)
    dropIndicator = line
    return line
  }

  function showDropIndicator(top: number) {
    const editorRect = editor.view.dom.getBoundingClientRect()
    const line = ensureDropIndicator()

    line.style.left = `${editorRect.left}px`
    line.style.width = `${editorRect.width}px`
    line.style.top = `${top}px`
    line.style.display = 'block'
  }

  function hideDropIndicator() {
    if (dropIndicator) dropIndicator.style.display = 'none'
  }

  function ensureMoveGhost(): HTMLImageElement {
    if (moveGhost) return moveGhost

    const ghost = document.createElement('img')
    ghost.className = 'writer-image-ghost shadow-xl'
    ghost.src = image.src
    ghost.alt = ''
    ghost.draggable = false
    document.body.appendChild(ghost)
    moveGhost = ghost
    return ghost
  }

  function moveGhostTo(clientX: number, clientY: number) {
    const ghost = ensureMoveGhost()
    ghost.style.left = `${clientX + 14}px`
    ghost.style.top = `${clientY + 14}px`
  }

  function removeMoveGhost() {
    moveGhost?.remove()
    moveGhost = null
  }

  function autoScroll(clientY: number) {
    const scroller = editor.view.dom.closest('.writer-editor') as HTMLElement | null
    if (!scroller) return

    const rect = scroller.getBoundingClientRect()

    if (clientY < rect.top + 48) {
      scroller.scrollTop -= 18
    } else if (clientY > rect.bottom - 48) {
      scroller.scrollTop += 18
    }
  }

  function onMove(event: PointerEvent) {
    if (!moving || moveStartPos === null) return

    moveGhostTo(event.clientX, event.clientY)
    const target = resolveDropTarget(event)

    if (
      !target ||
      target.pos === moveStartPos ||
      target.pos === moveStartPos + currentNode.nodeSize
    ) {
      dropPosition = null
      hideDropIndicator()
      return
    }

    dropPosition = target.pos
    showDropIndicator(target.top)
    autoScroll(event.clientY)
  }

  function stopMove() {
    moving = false
    moveStartPos = null
    dropPosition = null
    wrapper.classList.remove('is-moving')
    hideDropIndicator()
    removeMoveGhost()
    window.removeEventListener('pointermove', onMove)
    window.removeEventListener('pointerup', onMoveUp)
    window.removeEventListener('pointercancel', cancelMove)
    window.removeEventListener('blur', cancelMove)
    document.removeEventListener('keydown', onMoveKeydown)
  }

  function cancelMove() {
    stopMove()
  }

  function onMoveKeydown(event: KeyboardEvent) {
    if (event.key === 'Escape') cancelMove()
  }

  function onMoveUp() {
    const from = moveStartPos
    const target = dropPosition
    const source = from === null ? null : editor.state.doc.nodeAt(from)

    stopMove()

    if (from === null || target === null || !source) return
    if (target === from || target === from + source.nodeSize) return

    const tr = editor.state.tr
    tr.delete(from, from + source.nodeSize)

    const adjusted = target > from ? target - source.nodeSize : target

    try {
      tr.insert(adjusted, source)
      tr.setSelection(NodeSelection.create(tr.doc, adjusted))
      editor.view.dispatch(tr)
    } catch {
      // 落点非法时保持图片原位置，不做破坏性修改。
    }
  }

  function startMove(event: PointerEvent) {
    const pos = getPos()
    if (typeof pos !== 'number') return

    event.preventDefault()
    event.stopPropagation()

    moving = true
    moveStartPos = pos
    dropPosition = null
    wrapper.classList.add('is-moving')
    moveGhostTo(event.clientX, event.clientY)

    window.addEventListener('pointermove', onMove)
    window.addEventListener('pointerup', onMoveUp)
    window.addEventListener('pointercancel', cancelMove)
    window.addEventListener('blur', cancelMove)
    document.addEventListener('keydown', onMoveKeydown)
  }

  // 阻止拖动时触发 ProseMirror 的节点选择或原生拖拽。
  function onMouseDown(event: MouseEvent) {
    const target = event.target as Node | null

    if (target === handle || target === dragHandle || dragHandle.contains(target)) {
      event.preventDefault()
      event.stopPropagation()
    }
  }

  handle.addEventListener('pointerdown', onPointerDown)
  dragHandle.addEventListener('pointerdown', startMove)
  wrapper.addEventListener('mousedown', onMouseDown)
  render()

  return {
    dom: wrapper,
    update(updatedNode: typeof currentNode) {
      if (updatedNode.type !== currentNode.type) return false

      currentNode = updatedNode
      render()
      return true
    },
    selectNode() {
      wrapper.classList.add('is-selected')
    },
    deselectNode() {
      wrapper.classList.remove('is-selected')
    },
    destroy() {
      stopMove()
      hideDropIndicator()
      dropIndicator?.remove()
      dropIndicator = null
      handle.removeEventListener('pointerdown', onPointerDown)
      dragHandle.removeEventListener('pointerdown', startMove)
      wrapper.removeEventListener('mousedown', onMouseDown)
      window.removeEventListener('pointermove', onPointerMove)
      window.removeEventListener('pointerup', onPointerUp)
      window.removeEventListener('pointercancel', onPointerCancel)
    },
  }
}

/**
 * 文档图片节点：文档 JSON 只存资料库相对路径，渲染时转为 asset URL；
 * 禁止 base64 与外部协议，避免路径无法追踪或把图片写进文档。
 */
export const DocumentImage = Image.extend<DocumentImageOptions>({
  addOptions() {
    return {
      ...this.parent?.(),
      resizable: false,
    }
  },
  addNodeView() {
    if (!this.options.resizable) return null

    return createResizableImageView
  },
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
      /**
       * 显示宽度，单位为正文宽度的百分比。
       * 不设置时沿用正文默认（100%）；旧文档没有该属性也能正常渲染。
       */
      width: {
        default: null,
        parseHTML: (element: HTMLElement) => {
          const dataWidth = Number(element.getAttribute('data-width'))
          if (Number.isFinite(dataWidth) && dataWidth > 0) return dataWidth

          const styleWidth = element.style.width
          if (styleWidth.endsWith('%')) {
            const percent = Number(styleWidth.slice(0, -1))
            if (Number.isFinite(percent) && percent > 0) return percent
          }

          return null
        },
        renderHTML: (attributes: Record<string, unknown>) => {
          const width = attributes.width

          if (typeof width !== 'number' || !Number.isFinite(width) || width <= 0) return {}

          return {
            'data-width': String(width),
            style: `width: ${width}%`,
          }
        },
      },
      /** 块级对齐方式；默认居中，和旧文档的展示保持一致。 */
      align: {
        default: 'center',
        parseHTML: (element: HTMLElement) => normalizedAlign(element.getAttribute('data-align')),
        renderHTML: (attributes: Record<string, unknown>) => ({
          'data-align': normalizedAlign(attributes.align),
        }),
      },
    }
  },
})
