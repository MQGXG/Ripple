<script setup lang="ts">
import { computed, onBeforeUnmount, onMounted, ref, watch } from 'vue'

import {
  createCharacterRelation,
  deleteCharacterRelation,
  listCharacterRelations,
  updateCharacterRelation,
} from '@/features/writer/services/characters'
import { toIpcError } from '@/services/ipc/invoke'
import type { CharacterRelation, CharacterSummary } from '@/types/app'

const props = defineProps<{
  open: boolean
  workId: string
  characters: CharacterSummary[]
  focusCharacterId: string | null
}>()

const emit = defineEmits<{
  close: []
}>()

interface Point {
  x: number
  y: number
}

interface RelationForm {
  id: string | null
  from: string
  to: string
  /** from 对 to 的称谓。 */
  fromLabel: string
  /** to 对 from 的称谓。 */
  toLabel: string
  description: string
}

type PanelMode = 'search' | 'unconnected'

const WIDTH = 800
const HEIGHT = 600
const BATCH_SIZE = 8
const RELATION_PAGE_SIZE = 4
const MIN_SCALE = 0.6
const MAX_SCALE = 2.2

const relations = ref<CharacterRelation[]>([])
const loading = ref(false)
const error = ref<string | null>(null)
const formError = ref<string | null>(null)
const saving = ref(false)
const query = ref('')
const selectedId = ref<string | null>(null)
const scale = ref(1)
const positions = ref<Record<string, Point>>({})
const draggingId = ref<string | null>(null)
const form = ref<RelationForm | null>(null)
const panelMode = ref<PanelMode>('search')
const expanded = ref(false)
const page = ref(0)
const relationPage = ref(0)
const svgRef = ref<SVGSVGElement | null>(null)

const totalPages = computed(() =>
  Math.max(1, Math.ceil(props.characters.length / BATCH_SIZE)),
)

const pageCharacters = computed(() =>
  props.characters.slice(page.value * BATCH_SIZE, (page.value + 1) * BATCH_SIZE),
)

const pageIds = computed(() => new Set(pageCharacters.value.map((character) => character.id)))

const pageRelations = computed(() =>
  relations.value.filter(
    (relation) =>
      pageIds.value.has(relation.fromCharacterId) && pageIds.value.has(relation.toCharacterId),
  ),
)

const selectedCharacter = computed(
  () => props.characters.find((character) => character.id === selectedId.value) ?? null,
)

const keyword = computed(() => query.value.trim().toLowerCase())

const searchResults = computed(() => {
  const key = keyword.value
  if (!key) return props.characters

  return props.characters.filter(
    (character) =>
      character.name.toLowerCase().includes(key) ||
      character.tagline.toLowerCase().includes(key) ||
      character.introPreview.toLowerCase().includes(key) ||
      character.aliases.some((alias) => alias.name.toLowerCase().includes(key)) ||
      character.tags.some((tag) => tag.name.toLowerCase().includes(key)),
  )
})

const unconnected = computed(() => {
  const connected = new Set<string>()
  for (const relation of relations.value) {
    connected.add(relation.fromCharacterId)
    connected.add(relation.toCharacterId)
  }

  return searchResults.value.filter((character) => !connected.has(character.id))
})

const unconnectedCount = computed(() => {
  const connected = new Set<string>()
  for (const relation of relations.value) {
    connected.add(relation.fromCharacterId)
    connected.add(relation.toCharacterId)
  }

  return props.characters.filter((character) => !connected.has(character.id)).length
})

const panelCharacters = computed(() =>
  panelMode.value === 'unconnected' ? unconnected.value : searchResults.value,
)

const selectedRelations = computed(() =>
  relations.value.filter(
    (relation) =>
      relation.fromCharacterId === selectedId.value ||
      relation.toCharacterId === selectedId.value,
  ),
)

const relationPageCount = computed(() =>
  Math.max(1, Math.ceil(selectedRelations.value.length / RELATION_PAGE_SIZE)),
)

const pagedRelations = computed(() =>
  selectedRelations.value.slice(
    relationPage.value * RELATION_PAGE_SIZE,
    (relationPage.value + 1) * RELATION_PAGE_SIZE,
  ),
)

const nodes = computed(() =>
  pageCharacters.value.map((character) => ({
    character,
    position: positions.value[character.id] ?? { x: WIDTH / 2, y: HEIGHT / 2 },
  })),
)

const edgeViews = computed(() =>
  pageRelations.value
    .map((relation) => {
      const from = positions.value[relation.fromCharacterId]
      const to = positions.value[relation.toCharacterId]
      if (!from || !to) return null

      const dx = to.x - from.x
      const dy = to.y - from.y
      const length = Math.hypot(dx, dy) || 1
      // 法向量把称谓挪开连线，避免文字压在线上。
      const nx = (-dy / length) * 14
      const ny = (dx / length) * 14

      // fromLabel 描述 to，所以靠近 to 端；toLabel 靠近 from 端。
      const at = (t: number) => ({
        x: from.x + dx * t + nx,
        y: from.y + dy * t + ny,
      })

      return {
        relation,
        x1: from.x,
        y1: from.y,
        x2: to.x,
        y2: to.y,
        fromLabelAnchor: at(0.72),
        toLabelAnchor: at(0.28),
      }
    })
    .filter((edge): edge is NonNullable<typeof edge> => edge !== null),
)

const formCharacterName = computed(() => ({
  from: characterName(form.value?.from ?? null),
  to: characterName(form.value?.to ?? null),
}))

/** 双向称谓至少填一侧，且两个角色不能相同。 */
const canSubmitForm = computed(() => {
  const draft = form.value
  if (!draft) return false
  if (!draft.from || !draft.to || draft.from === draft.to) return false
  return draft.fromLabel.trim().length > 0 || draft.toLabel.trim().length > 0
})

const hasEnoughCharacters = computed(() => props.characters.length >= 2)

function characterName(id: string | null): string {
  return props.characters.find((character) => character.id === id)?.name ?? '角色'
}

/** 称谓宽度按字符数估算，中文与英文统一按 12px 处理，避免文字溢出底色。 */
function labelWidth(label: string): number {
  return Math.max(44, Array.from(label).length * 12 + 14)
}

const transform = computed(() => {
  const offsetX = (WIDTH / 2) * (1 - scale.value)
  const offsetY = (HEIGHT / 2) * (1 - scale.value)
  return `translate(${offsetX} ${offsetY}) scale(${scale.value})`
})

watch(
  () => [props.open, props.workId],
  async () => {
    if (!props.open) {
      form.value = null
      selectedId.value = null
      query.value = ''
      expanded.value = false
      panelMode.value = 'search'
      page.value = 0
      relationPage.value = 0
      return
    }

    selectedId.value = props.focusCharacterId
    focusPageOnCharacter(props.focusCharacterId)
    layoutPage()
    await reload()
  },
  { immediate: true },
)

watch(page, () => {
  layoutPage()
  if (selectedId.value && !pageIds.value.has(selectedId.value)) {
    selectedId.value = null
  }
  relationPage.value = 0
})

watch(
  () => props.characters.map((character) => character.id).join(','),
  () => {
    if (!props.open) return
    if (page.value >= totalPages.value) page.value = totalPages.value - 1
    layoutPage()
  },
)

watch(selectedId, () => {
  relationPage.value = 0
})

function focusPageOnCharacter(id: string | null) {
  if (!id) return
  const index = props.characters.findIndex((character) => character.id === id)
  if (index >= 0) page.value = Math.floor(index / BATCH_SIZE)
}

function layoutPage() {
  const list = pageCharacters.value
  const next: Record<string, Point> = {}
  const radius = Math.min(240, 90 + list.length * 16)

  list.forEach((character, index) => {
    const existing = positions.value[character.id]

    if (existing) {
      next[character.id] = existing
      return
    }

    const angle = (Math.PI * 2 * index) / Math.max(list.length, 1) - Math.PI / 2
    next[character.id] = {
      x: WIDTH / 2 + Math.cos(angle) * radius,
      y: HEIGHT / 2 + Math.sin(angle) * radius,
    }
  })

  positions.value = next
}

function resetLayout() {
  positions.value = {}
  layoutPage()
  setScale(1)
}

async function reload() {
  loading.value = true
  error.value = null

  try {
    relations.value = await listCharacterRelations(props.workId)
  } catch (cause) {
    error.value = toIpcError(cause).message
  } finally {
    loading.value = false
  }
}

function toWorld(event: PointerEvent): Point {
  const svg = svgRef.value
  if (!svg) return { x: WIDTH / 2, y: HEIGHT / 2 }

  const rect = svg.getBoundingClientRect()
  const screenX = ((event.clientX - rect.left) / rect.width) * WIDTH
  const screenY = ((event.clientY - rect.top) / rect.height) * HEIGHT
  const offsetX = (WIDTH / 2) * (1 - scale.value)
  const offsetY = (HEIGHT / 2) * (1 - scale.value)

  return {
    x: (screenX - offsetX) / scale.value,
    y: (screenY - offsetY) / scale.value,
  }
}

function clamp(value: number, min: number, max: number): number {
  return Math.min(max, Math.max(min, value))
}

function onNodePointerDown(event: PointerEvent, id: string) {
  event.preventDefault()
  draggingId.value = id
  selectedId.value = id
  ;(event.currentTarget as Element).setPointerCapture?.(event.pointerId)
}

function onCanvasPointerMove(event: PointerEvent) {
  if (!draggingId.value) return
  const point = toWorld(event)
  positions.value = {
    ...positions.value,
    [draggingId.value]: {
      x: clamp(point.x, 32, WIDTH - 32),
      y: clamp(point.y, 32, HEIGHT - 32),
    },
  }
}

function onCanvasPointerUp() {
  draggingId.value = null
}

function setScale(next: number) {
  scale.value = clamp(Number(next.toFixed(2)), MIN_SCALE, MAX_SCALE)
}

function onWheel(event: WheelEvent) {
  event.preventDefault()
  setScale(scale.value + (event.deltaY < 0 ? 0.1 : -0.1))
}

function nodeColor(character: CharacterSummary): string {
  return character.color || 'var(--ripple-accent)'
}

function isNodeDimmed(id: string): boolean {
  if (!selectedId.value || expanded.value) return false
  if (id === selectedId.value) return false

  return !relations.value.some(
    (relation) =>
      (relation.fromCharacterId === selectedId.value && relation.toCharacterId === id) ||
      (relation.toCharacterId === selectedId.value && relation.fromCharacterId === id),
  )
}

function isEdgeDimmed(relation: CharacterRelation): boolean {
  if (!selectedId.value) return false
  return (
    relation.fromCharacterId !== selectedId.value &&
    relation.toCharacterId !== selectedId.value
  )
}

function focusCharacter(id: string) {
  focusPageOnCharacter(id)
  selectedId.value = id
  relationPage.value = 0
}

function changePage(delta: number) {
  page.value = clamp(page.value + delta, 0, totalPages.value - 1)
}

function changeRelationPage(delta: number) {
  relationPage.value = clamp(relationPage.value + delta, 0, relationPageCount.value - 1)
}

function openCreate(fromId: string | null = null) {
  // 进入新增时优先预选当前聚焦角色，另一侧补第一个不同角色，避免空白表单。
  const from = fromId ?? selectedId.value ?? pageCharacters.value[0]?.id ?? props.characters[0]?.id ?? ''
  const to = props.characters.find((character) => character.id !== from)?.id ?? ''
  formError.value = null
  form.value = { id: null, from, to, fromLabel: '', toLabel: '', description: '' }
}

function openEdit(relation: CharacterRelation) {
  formError.value = null
  form.value = {
    id: relation.id,
    from: relation.fromCharacterId,
    to: relation.toCharacterId,
    fromLabel: relation.fromLabel,
    toLabel: relation.toLabel,
    description: relation.description,
  }
}

function closeForm() {
  form.value = null
  formError.value = null
}

async function submitForm() {
  const draft = form.value
  if (!draft || saving.value) return

  const fromLabel = draft.fromLabel.trim()
  const toLabel = draft.toLabel.trim()

  if (!fromLabel && !toLabel) {
    formError.value = '至少填写一个称谓'
    return
  }

  if (!draft.id && (!draft.from || !draft.to)) {
    formError.value = '请选择要建立关系的两个角色'
    return
  }

  if (!draft.id && draft.from === draft.to) {
    formError.value = '不能为角色建立与自身的关系'
    return
  }

  saving.value = true
  formError.value = null

  try {
    if (draft.id) {
      await updateCharacterRelation({
        id: draft.id,
        fromLabel,
        toLabel,
        description: draft.description.trim(),
      })
    } else {
      await createCharacterRelation({
        workId: props.workId,
        fromCharacterId: draft.from,
        toCharacterId: draft.to,
        fromLabel,
        toLabel,
        description: draft.description.trim(),
      })
    }

    form.value = null
    await reload()
  } catch (cause) {
    formError.value = toIpcError(cause).message
  } finally {
    saving.value = false
  }
}

async function removeRelation(relation: CharacterRelation) {
  if (!window.confirm(`删除「${relation.fromName} ↔ ${relation.toName}」的关系？`)) return

  try {
    await deleteCharacterRelation(relation.id)
    if (form.value?.id === relation.id) form.value = null
    await reload()
  } catch (cause) {
    error.value = toIpcError(cause).message
  }
}

function onKeydown(event: KeyboardEvent) {
  if (!props.open || event.key !== 'Escape') return
  if (event.defaultPrevented || event.isComposing) return

  if (form.value) {
    event.preventDefault()
    closeForm()
    return
  }

  event.preventDefault()
  emit('close')
}

onMounted(() => {
  document.addEventListener('keydown', onKeydown)
})

onBeforeUnmount(() => {
  document.removeEventListener('keydown', onKeydown)
})
</script>

<template>
  <div
    v-if="open"
    class="fixed inset-0 z-[60] flex items-center justify-center bg-canvas/70 px-4 py-6 backdrop-blur-sm"
    @click.self="emit('close')"
  >
    <section
      class="relative flex h-[88vh] w-full max-w-6xl flex-col overflow-hidden rounded-xl border border-line bg-surface shadow-xl"
      role="dialog"
      aria-modal="true"
      aria-labelledby="character-relations-title"
    >
      <header class="flex items-center justify-between gap-3 border-b border-line px-5 py-3">
        <h2 id="character-relations-title" class="text-sm font-medium text-ink">角色关系图</h2>
        <button
          type="button"
          class="rounded px-2 py-1 text-base text-ink/45 transition hover:bg-surface-muted hover:text-ink"
          aria-label="关闭"
          @click="emit('close')"
        >
          ×
        </button>
      </header>

      <div class="flex flex-wrap items-center gap-x-4 gap-y-1 px-5 py-2 text-[11px]">
        <button
          type="button"
          class="text-accent transition hover:underline"
          @click="panelMode = 'search'; expanded = false"
        >
          搜索角色
        </button>
        <button
          type="button"
          class="text-accent transition hover:underline"
          @click="panelMode = 'unconnected'; expanded = false"
        >
          未建立关系（{{ unconnectedCount }}）
        </button>
        <button
          type="button"
          class="text-accent transition hover:underline"
          @click="resetLayout"
        >
          适合窗口
        </button>
        <button
          type="button"
          class="text-accent transition hover:underline disabled:opacity-40"
          :disabled="!selectedId"
          @click="selectedId && focusCharacter(selectedId)"
        >
          定位角色
        </button>
        <button
          type="button"
          class="text-accent transition hover:underline"
          @click="expanded = !expanded"
        >
          {{ expanded ? '缩小图区域' : '扩大图区域' }}
        </button>
      </div>

      <div class="flex min-h-0 flex-1 px-3 pb-1">
        <div class="flex min-w-0 flex-1 flex-col overflow-hidden rounded-lg border border-line bg-canvas">
          <div class="flex items-center justify-between border-b border-line px-3 py-2">
            <span class="text-[11px] font-medium text-ink/50">
              {{ selectedCharacter ? `${selectedCharacter.name} 的角色关系` : '全部角色关系' }}
            </span>
            <button
              v-if="selectedId"
              type="button"
              class="text-[11px] text-ink/40 transition hover:text-accent"
              @click="selectedId = null"
            >
              返回全景
            </button>
            <button
              v-else
              type="button"
              class="text-[11px] text-accent transition hover:underline disabled:cursor-not-allowed disabled:opacity-40"
              :disabled="!hasEnoughCharacters"
              :title="hasEnoughCharacters ? '' : '至少需要两个角色才能建立关系'"
              @click="openCreate()"
            >
              ＋ 新建关系
            </button>
          </div>

          <div class="relative min-h-0 flex-1">
            <div v-if="error" class="absolute left-3 top-3 z-10 rounded border border-danger/30 bg-danger-soft px-2 py-1 text-[11px] text-danger">
              {{ error }}
            </div>

            <div
              v-if="pageCharacters.length === 0"
              class="flex h-full items-center justify-center text-xs text-ink/35"
            >
              还没有角色，请先在角色面板创建。
            </div>

            <svg
              v-else
              ref="svgRef"
              class="h-full w-full touch-none select-none"
              :viewBox="`0 0 ${WIDTH} ${HEIGHT}`"
              @pointermove="onCanvasPointerMove"
              @pointerup="onCanvasPointerUp"
              @pointerleave="onCanvasPointerUp"
              @wheel="onWheel"
            >
              <g :transform="transform">
                <g>
                  <line
                    v-for="edge in edgeViews"
                    :key="`line-${edge.relation.id}`"
                    :x1="edge.x1"
                    :y1="edge.y1"
                    :x2="edge.x2"
                    :y2="edge.y2"
                    stroke="var(--ripple-border)"
                    stroke-width="1.5"
                    :stroke-opacity="isEdgeDimmed(edge.relation) ? 0.15 : 0.6"
                    class="cursor-pointer"
                    @click="openEdit(edge.relation)"
                  />
                  <g v-for="edge in edgeViews" :key="`label-${edge.relation.id}`">
                    <g
                      v-if="edge.relation.fromLabel"
                      :opacity="isEdgeDimmed(edge.relation) ? 0.25 : 1"
                      class="cursor-pointer"
                      @click="openEdit(edge.relation)"
                    >
                      <title>
                        {{ edge.relation.fromName }} 称 {{ edge.relation.toName }} 为「{{ edge.relation.fromLabel }}」
                      </title>
                      <rect
                        :x="edge.fromLabelAnchor.x - labelWidth(edge.relation.fromLabel) / 2"
                        :y="edge.fromLabelAnchor.y - 9"
                        :width="labelWidth(edge.relation.fromLabel)"
                        height="18"
                        rx="9"
                        fill="var(--ripple-surface)"
                        stroke="var(--ripple-border)"
                      />
                      <text
                        :x="edge.fromLabelAnchor.x"
                        :y="edge.fromLabelAnchor.y + 4"
                        text-anchor="middle"
                        font-size="11"
                        fill="var(--ripple-text-muted)"
                      >
                        {{ edge.relation.fromLabel }}
                      </text>
                    </g>

                    <g
                      v-if="edge.relation.toLabel"
                      :opacity="isEdgeDimmed(edge.relation) ? 0.25 : 1"
                      class="cursor-pointer"
                      @click="openEdit(edge.relation)"
                    >
                      <title>
                        {{ edge.relation.toName }} 称 {{ edge.relation.fromName }} 为「{{ edge.relation.toLabel }}」
                      </title>
                      <rect
                        :x="edge.toLabelAnchor.x - labelWidth(edge.relation.toLabel) / 2"
                        :y="edge.toLabelAnchor.y - 9"
                        :width="labelWidth(edge.relation.toLabel)"
                        height="18"
                        rx="9"
                        fill="var(--ripple-surface)"
                        stroke="var(--ripple-border)"
                      />
                      <text
                        :x="edge.toLabelAnchor.x"
                        :y="edge.toLabelAnchor.y + 4"
                        text-anchor="middle"
                        font-size="11"
                        fill="var(--ripple-text-muted)"
                      >
                        {{ edge.relation.toLabel }}
                      </text>
                    </g>
                  </g>
                </g>

                <g
                  v-for="node in nodes"
                  :key="node.character.id"
                  class="cursor-grab active:cursor-grabbing"
                  :opacity="isNodeDimmed(node.character.id) ? 0.25 : 1"
                  @pointerdown="onNodePointerDown($event, node.character.id)"
                >
                  <circle
                    :cx="node.position.x"
                    :cy="node.position.y"
                    r="26"
                    :fill="nodeColor(node.character)"
                    fill-opacity="0.85"
                    :stroke="selectedId === node.character.id ? 'var(--ripple-text)' : 'var(--ripple-surface)'"
                    :stroke-width="selectedId === node.character.id ? 3 : 2"
                  />
                  <text
                    :x="node.position.x"
                    :y="node.position.y + 4"
                    text-anchor="middle"
                    font-size="12"
                    fill="var(--ripple-on-accent)"
                  >
                    {{ node.character.name.slice(0, 2) }}
                  </text>
                  <text
                    :x="node.position.x"
                    :y="node.position.y + 42"
                    text-anchor="middle"
                    font-size="12"
                    fill="var(--ripple-text)"
                  >
                    {{ node.character.name }}
                  </text>
                </g>
              </g>
            </svg>

            <div
              v-if="pageRelations.length === 0 && pageCharacters.length > 0"
              class="pointer-events-none absolute inset-x-0 top-[38%] text-center"
            >
              <p class="text-xs text-ink/30">尚未建立角色关系</p>
              <p class="mt-1 text-[11px] text-ink/25">可通过上方入口查找角色，再新增关系</p>
            </div>

            <div class="absolute bottom-2 right-2 flex items-center overflow-hidden rounded border border-line bg-surface text-xs text-ink/60">
              <button
                type="button"
                class="px-2 py-1 transition hover:bg-surface-muted"
                aria-label="缩小"
                @click="setScale(scale - 0.1)"
              >
                −
              </button>
              <span class="min-w-10 border-x border-line px-1.5 py-1 text-center text-[11px]">
                {{ Math.round(scale * 100) }}%
              </span>
              <button
                type="button"
                class="px-2 py-1 transition hover:bg-surface-muted"
                aria-label="放大"
                @click="setScale(scale + 0.1)"
              >
                ＋
              </button>
            </div>
          </div>

          <div class="flex flex-wrap items-center justify-between gap-2 border-t border-line px-3 py-2 text-[11px] text-ink/40">
            <span>
              角色 {{ pageCharacters.length }}/{{ characters.length }} · 关系
              {{ pageRelations.length }}/{{ relations.length }}
            </span>
            <div class="flex items-center gap-2">
              <button
                type="button"
                class="rounded px-1.5 py-0.5 transition hover:bg-surface-muted disabled:opacity-30"
                :disabled="page === 0"
                @click="changePage(-1)"
              >
                上一批
              </button>
              <span>{{ page + 1 }}/{{ totalPages }}</span>
              <button
                type="button"
                class="rounded px-1.5 py-0.5 transition hover:bg-surface-muted disabled:opacity-30"
                :disabled="page >= totalPages - 1"
                @click="changePage(1)"
              >
                下一批
              </button>
            </div>
            <span class="w-full text-[10px] text-ink/25 sm:w-auto">
              拖动、缩放查看；点击角色聚焦，点击连线或关系列表编辑。
            </span>
          </div>
        </div>

        <aside
          v-if="!expanded"
          class="ml-2 flex w-64 shrink-0 flex-col overflow-hidden rounded-lg border border-line bg-surface"
        >
          <div class="flex items-center justify-between border-b border-line px-3 py-2">
            <span class="text-[11px] font-medium text-ink/55">
              {{ panelMode === 'unconnected' ? '未建立关系的角色' : '查找角色' }}
            </span>
            <button
              type="button"
              class="text-[11px] text-accent transition hover:underline"
              @click="panelMode = 'search'"
            >
              返回
            </button>
          </div>

          <div class="px-3 py-2">
            <input
              v-model="query"
              type="search"
              class="w-full rounded border border-line bg-canvas px-2 py-1.5 text-xs text-ink outline-none placeholder:text-ink/30 focus:border-accent"
              placeholder="搜索角色、别名、标签或简介"
            />
          </div>

          <div class="min-h-0 flex-1 overflow-y-auto px-2 pb-2">
            <div v-if="loading" class="py-4 text-center text-[11px] text-ink/35">正在加载…</div>
            <div
              v-else-if="panelCharacters.length === 0"
              class="px-2 py-6 text-center text-[11px] text-ink/30"
            >
              {{ panelMode === 'unconnected' ? '所有角色都已建立关系。' : '没有匹配的角色。' }}
            </div>
            <ul v-else class="space-y-0.5">
              <li
                v-for="character in panelCharacters"
                :key="character.id"
                class="flex items-center gap-2 rounded px-1.5 py-1.5 transition hover:bg-surface-muted"
              >
                <span
                  class="h-2.5 w-2.5 shrink-0 rounded-full"
                  :style="{ backgroundColor: nodeColor(character) }"
                />
                <button
                  type="button"
                  class="min-w-0 flex-1 truncate text-left text-xs text-ink/70"
                  @click="focusCharacter(character.id)"
                >
                  {{ character.name }}
                </button>
                <button
                  v-if="panelMode === 'unconnected' && selectedId"
                  type="button"
                  class="shrink-0 text-[10px] text-accent transition hover:underline"
                  @click="openCreate(selectedId)"
                >
                  连接
                </button>
              </li>
            </ul>

            <div v-if="selectedId" class="mt-3 border-t border-line pt-2">
              <div class="mb-1 flex items-center justify-between px-1">
                <span class="text-[11px] font-medium text-ink/50">
                  角色关系（{{ selectedRelations.length }}）
                </span>
                <button
                  type="button"
                  class="text-[11px] text-accent transition hover:underline disabled:cursor-not-allowed disabled:opacity-40"
                  :disabled="!hasEnoughCharacters"
                  :title="hasEnoughCharacters ? '新建关系' : '至少需要两个角色才能建立关系'"
                  @click="openCreate(selectedId)"
                >
                  ＋ 新增关系
                </button>
              </div>
              <div
                v-if="pagedRelations.length === 0"
                class="px-1 py-2 text-[11px] text-ink/30"
              >
                暂无关系
              </div>
              <ul v-else class="space-y-1">
                <li
                  v-for="relation in pagedRelations"
                  :key="relation.id"
                  class="rounded border border-line bg-canvas px-2 py-1.5"
                >
                  <button type="button" class="block w-full text-left" @click="openEdit(relation)">
                    <div class="truncate text-[11px] font-medium text-ink">
                      {{ relation.fromName }} ↔ {{ relation.toName }}
                    </div>
                    <div class="mt-1 space-y-0.5 text-[10px] text-ink/50">
                      <div class="truncate">
                        {{ relation.fromName }} → {{ relation.toName }}：{{
                          relation.fromLabel || '未填写称谓'
                        }}
                      </div>
                      <div class="truncate">
                        {{ relation.toName }} → {{ relation.fromName }}：{{
                          relation.toLabel || '未填写称谓'
                        }}
                      </div>
                    </div>
                    <p
                      v-if="relation.description"
                      class="mt-1 line-clamp-2 text-[10px] text-ink/40"
                    >
                      {{ relation.description }}
                    </p>
                  </button>
                  <div class="mt-1.5 flex items-center gap-2 text-[10px]">
                    <button
                      type="button"
                      class="text-accent/80 transition hover:text-accent"
                      @click="openEdit(relation)"
                    >
                      编辑
                    </button>
                    <button
                      type="button"
                      class="text-danger/70 transition hover:text-danger"
                      @click="removeRelation(relation)"
                    >
                      删除
                    </button>
                  </div>
                </li>
              </ul>
              <div v-if="relationPageCount > 1" class="mt-1 flex items-center justify-between px-1 text-[10px] text-ink/40">
                <button
                  type="button"
                  class="rounded px-1 py-0.5 transition hover:bg-surface-muted disabled:opacity-30"
                  :disabled="relationPage === 0"
                  @click="changeRelationPage(-1)"
                >
                  上一页
                </button>
                <span>{{ relationPage + 1 }} / {{ relationPageCount }}</span>
                <button
                  type="button"
                  class="rounded px-1 py-0.5 transition hover:bg-surface-muted disabled:opacity-30"
                  :disabled="relationPage >= relationPageCount - 1"
                  @click="changeRelationPage(1)"
                >
                  下一页
                </button>
              </div>
            </div>
          </div>
        </aside>
      </div>

      <div
        v-if="form"
        class="absolute inset-0 z-10 flex items-center justify-center bg-canvas/60 px-4"
        @click.self="closeForm"
      >
        <section class="w-full max-w-md rounded-xl border border-line bg-surface p-4 shadow-xl">
          <h3 class="text-sm font-medium text-ink">
            {{ form.id ? '编辑关系' : '新建关系' }}
          </h3>

          <div class="mt-3 grid grid-cols-2 gap-2">
            <label class="block">
              <span class="mb-1 block text-[11px] text-ink/50">角色 A</span>
              <select
                v-model="form.from"
                class="w-full rounded border border-line bg-canvas px-2 py-1.5 text-xs text-ink outline-none focus:border-accent disabled:opacity-60"
                :disabled="Boolean(form.id)"
              >
                <option v-for="character in characters" :key="character.id" :value="character.id">
                  {{ character.name }}
                </option>
              </select>
            </label>
            <label class="block">
              <span class="mb-1 block text-[11px] text-ink/50">角色 B</span>
              <select
                v-model="form.to"
                class="w-full rounded border border-line bg-canvas px-2 py-1.5 text-xs text-ink outline-none focus:border-accent disabled:opacity-60"
                :disabled="Boolean(form.id)"
              >
                <option v-for="character in characters" :key="character.id" :value="character.id">
                  {{ character.name }}
                </option>
              </select>
            </label>
          </div>

          <div class="mt-2 grid grid-cols-2 gap-2">
            <label class="block">
              <span class="mb-1 block text-[11px] text-ink/50">
                {{ formCharacterName.from }} 对 {{ formCharacterName.to }} 的称谓
              </span>
              <input
                v-model="form.fromLabel"
                type="text"
                maxlength="40"
                class="w-full rounded border border-line bg-canvas px-2 py-1.5 text-xs text-ink outline-none placeholder:text-ink/30 focus:border-accent"
                placeholder="例如：师傅"
                @keydown.enter.prevent="submitForm"
              />
            </label>
            <label class="block">
              <span class="mb-1 block text-[11px] text-ink/50">
                {{ formCharacterName.to }} 对 {{ formCharacterName.from }} 的称谓
              </span>
              <input
                v-model="form.toLabel"
                type="text"
                maxlength="40"
                class="w-full rounded border border-line bg-canvas px-2 py-1.5 text-xs text-ink outline-none placeholder:text-ink/30 focus:border-accent"
                placeholder="例如：徒弟"
                @keydown.enter.prevent="submitForm"
              />
            </label>
          </div>
          <p class="mt-1 text-[10px] text-ink/35">
            按「谁称呼谁」填写，至少填一侧；例如「{{ formCharacterName.from }} 对
            {{ formCharacterName.to }}：师傅」。
          </p>

          <label class="mt-2 block">
            <span class="mb-1 block text-[11px] text-ink/50">关系描述</span>
            <textarea
              v-model="form.description"
              rows="3"
              maxlength="2000"
              class="w-full resize-none rounded border border-line bg-canvas px-2 py-1.5 text-xs text-ink outline-none placeholder:text-ink/30 focus:border-accent"
              placeholder="补充关系背景（可选）"
            />
          </label>

          <p v-if="formError" class="mt-2 text-[11px] text-danger">{{ formError }}</p>

          <div class="mt-3 flex justify-end gap-2">
            <button
              type="button"
              class="rounded px-3 py-1.5 text-xs text-ink/55 transition hover:bg-surface-muted disabled:opacity-40"
              :disabled="saving"
              @click="closeForm"
            >
              取消
            </button>
            <button
              type="button"
              class="rounded bg-accent px-4 py-1.5 text-xs font-medium text-on-accent transition hover:opacity-90 disabled:cursor-not-allowed disabled:opacity-50"
              :disabled="saving || !canSubmitForm"
              :title="canSubmitForm ? '' : '选择两个不同角色，并至少填写一个称谓'"
              @click="submitForm"
            >
              {{ saving ? '保存中…' : form.id ? '保存' : '保存关系' }}
            </button>
          </div>
        </section>
      </div>
    </section>
  </div>
</template>
