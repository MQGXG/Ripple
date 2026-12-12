import { computed, onBeforeUnmount, ref, watch, type Ref } from 'vue'

export interface UseScrollBatchOptions {
  /** 当前列表总数（过滤 / 排序后的结果）。 */
  total: () => number
  /** 变化时回到第一批，例如搜索、分组、排序或视图切换。 */
  resetKey?: () => unknown
  /** 列表末尾的哨兵元素；进入视口附近时自动加载下一批。 */
  sentinel?: Ref<HTMLElement | null>
  /** 滚动容器；省略时使用视口。 */
  root?: Ref<HTMLElement | null>
  /** 每批渲染条数。 */
  batchSize?: number
  /** 提前触发加载的距离。 */
  rootMargin?: string
}

/**
 * 长列表分批渲染。
 *
 * 数据仍由调用方一次性持有（摘要足够轻量），这里只控制实际挂载的 DOM 数量：
 * 首屏渲染一批，滚动到末尾附近再追加下一批。配合卡片上的
 * `content-visibility: auto` 与图片懒加载，避免几百上千个卡片同时布局、解码。
 *
 * 分页页码不适合书库 / 码字台：搜索、分组、排序和拖拽都依赖连续列表，
 * 滚动追加能保持这些交互不变。
 */
export function useScrollBatch(options: UseScrollBatchOptions) {
  const batchSize = Math.max(1, options.batchSize ?? 80)
  const visibleCount = ref(batchSize)

  const total = computed(options.total)
  const shownCount = computed(() => Math.min(visibleCount.value, total.value))
  const hasMore = computed(() => visibleCount.value < total.value)

  let observer: IntersectionObserver | null = null

  function loadMore() {
    if (!hasMore.value) return
    visibleCount.value = Math.min(visibleCount.value + batchSize, total.value)
  }

  function reset() {
    visibleCount.value = batchSize
  }

  watch(() => options.resetKey?.(), reset)

  function disconnect() {
    observer?.disconnect()
    observer = null
  }

  if (options.sentinel) {
    const sentinel = options.sentinel

    watch(
      sentinel,
      (element) => {
        disconnect()
        if (!element || typeof IntersectionObserver === 'undefined') return

        observer = new IntersectionObserver(
          (entries) => {
            if (entries.some((entry) => entry.isIntersecting)) loadMore()
          },
          {
            root: options.root?.value ?? null,
            rootMargin: options.rootMargin ?? '600px',
          },
        )
        observer.observe(element)
      },
      { immediate: true, flush: 'post' },
    )
  }

  onBeforeUnmount(disconnect)

  return { visibleCount, shownCount, hasMore, loadMore, reset }
}
