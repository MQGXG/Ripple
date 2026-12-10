<script setup lang="ts">
import { computed, onBeforeUnmount, onMounted, ref, watch } from 'vue'

import { listOutlineDocuments } from '@/features/writer/services/documents'
import { defaultWriterCharacterColor } from '@/theme/writerColors'
import type {
  CharacterAppearanceOverview,
  CharacterDetail,
  CharacterGroup,
  OutlineDocument,
} from '@/types/app'

const props = defineProps<{
  open: boolean
  workId: string
  character: CharacterDetail | null
  groups: CharacterGroup[]
  loading: boolean
  error: string | null
  appearance: CharacterAppearanceOverview | null
}>()

const emit = defineEmits<{
  close: []
  edit: []
  openProfileDocument: [documentId: string]
  openAppearances: []
  openRelations: []
}>()

const profileTitle = ref('')
const profileLoading = ref(false)

/** 分组名随 props 派生，避免分组加载晚于详情打开时显示为空。 */
const groupName = computed(
  () =>
    props.groups.find((group) => group.id === props.character?.groupId)?.name ?? '',
)

/** Esc 关闭只读详情；编辑弹窗打开时由它自己接管键盘，这里不再响应。 */
function onKeydown(event: KeyboardEvent) {
  if (!props.open || event.key !== 'Escape') return
  event.preventDefault()
  emit('close')
}

onMounted(() => window.addEventListener('keydown', onKeydown))
onBeforeUnmount(() => window.removeEventListener('keydown', onKeydown))

/**
 * 设定大纲只拿到 ID，打开详情时再解析标题。
 * 标题仅用于展示，读取失败时回退「已绑定」，不影响打开入口。
 */
watch(
  () => [props.open, props.character?.id, props.character?.profileDocumentId] as const,
  async () => {
    profileTitle.value = ''
    profileLoading.value = false

    const character = props.character
    if (!props.open || !character) return

    if (!character.profileDocumentId) return

    profileLoading.value = true
    try {
      const documents: OutlineDocument[] = await listOutlineDocuments(props.workId)
      profileTitle.value =
        documents.find((item) => item.id === character.profileDocumentId)?.title ?? ''
    } catch {
      // 标题读取失败不影响详情其他内容。
      profileTitle.value = ''
    } finally {
      profileLoading.value = false
    }
  },
  { immediate: true },
)

function openProfile() {
  const id = props.character?.profileDocumentId
  if (id) emit('openProfileDocument', id)
}

function initial(name: string): string {
  return Array.from(name)[0] ?? '角'
}
</script>

<template>
  <div
    v-if="open"
    class="fixed inset-0 z-50 flex items-center justify-center bg-canvas/70 px-4 py-6 backdrop-blur-sm"
    @click.self="emit('close')"
  >
    <section
      class="flex max-h-full w-full max-w-[560px] flex-col overflow-hidden rounded-xl border border-line bg-surface shadow-xl"
      role="dialog"
      aria-modal="true"
      aria-labelledby="character-detail-title"
    >
      <header class="flex items-start justify-between gap-3 border-b border-line px-5 py-4">
        <div class="flex min-w-0 items-center gap-3">
          <span
            class="flex h-10 w-10 shrink-0 items-center justify-center rounded-full text-sm font-medium"
            :class="character?.color ? '' : 'bg-surface-muted text-ink/60'"
            :style="character?.color ? { backgroundColor: `${character.color}22`, color: character.color } : undefined"
            aria-hidden="true"
          >
            {{ initial(character?.name ?? '') }}
          </span>
          <div class="min-w-0">
            <h2 id="character-detail-title" class="truncate text-base font-medium text-ink">
              {{ character?.name || '角色详情' }}
            </h2>
            <p class="mt-0.5 text-[11px] text-ink/40">
              出场 {{ appearance?.totalCount ?? 0 }} 次 · 涉及
              {{ appearance?.documentCount ?? 0 }} 章
            </p>
          </div>
        </div>
        <button
          type="button"
          class="shrink-0 rounded px-2 py-1 text-base text-ink/45 transition hover:bg-surface-muted hover:text-ink"
          aria-label="关闭"
          @click="emit('close')"
        >
          ×
        </button>
      </header>

      <div class="min-h-0 flex-1 overflow-y-auto px-5 py-4">
        <div v-if="loading" class="py-16 text-center text-xs text-ink/40">正在加载…</div>
        <p
          v-else-if="error"
          class="rounded border border-danger/30 bg-danger-soft px-3 py-2 text-xs text-danger"
        >
          {{ error }}
        </p>

        <template v-else-if="character">
          <div>
            <div class="text-[11px] text-ink/40">一句话简介</div>
            <p class="mt-1 text-xs text-ink/70">
              {{ character.tagline || '暂无一句话简介' }}
            </p>
          </div>

          <div class="mt-4">
            <div class="text-[11px] text-ink/40">角色分组</div>
            <p class="mt-1 text-xs text-ink/70">{{ groupName || '未分组' }}</p>
          </div>

          <div class="mt-4">
            <div class="text-[11px] text-ink/40">别名</div>
            <ul v-if="character.aliases.length > 0" class="mt-1 space-y-1">
              <li
                v-for="alias in character.aliases"
                :key="alias.name"
                class="flex items-center justify-between gap-2 text-xs"
              >
                <span class="min-w-0 truncate text-ink/70">{{ alias.name }}</span>
                <span class="shrink-0 text-[11px] text-ink/40">
                  {{ alias.recognize ? '参与正文识别' : '不参与正文识别' }}
                </span>
              </li>
            </ul>
            <p v-else class="mt-1 text-xs text-ink/30">暂无别名</p>
          </div>

          <div class="mt-4">
            <div class="text-[11px] text-ink/40">自定义标签</div>
            <div v-if="character.tags.length > 0" class="mt-1.5 flex flex-wrap gap-1.5">
              <span
                v-for="tag in character.tags"
                :key="tag.id"
                class="rounded bg-surface-muted px-1.5 py-0.5 text-[11px] text-ink/60"
              >
                {{ tag.name }}
              </span>
            </div>
            <p v-else class="mt-1 text-xs text-ink/30">暂无标签</p>
          </div>

          <div class="mt-4">
            <div class="text-[11px] text-ink/40">自定义属性</div>
            <div v-if="character.attributes.length > 0" class="mt-1 space-y-0.5">
              <div
                v-for="(attribute, index) in character.attributes"
                :key="`${attribute.key}-${index}`"
                class="flex gap-3 text-xs"
              >
                <span class="w-[72px] shrink-0 truncate text-ink/45">{{ attribute.key }}</span>
                <span class="min-w-0 flex-1 break-words text-ink/70">{{ attribute.value }}</span>
              </div>
            </div>
            <p v-else class="mt-1 text-xs text-ink/30">暂无自定义属性</p>
          </div>

          <div class="mt-4">
            <div class="text-[11px] text-ink/40">角色设定大纲</div>
            <button
              v-if="character.profileDocumentId"
              type="button"
              class="mt-1 flex w-full items-center justify-between gap-2 rounded text-left text-xs text-ink/70 transition hover:text-accent"
              @click="openProfile"
            >
              <span class="min-w-0 truncate">
                {{ profileTitle || (profileLoading ? '正在加载…' : '已绑定') }}
              </span>
              <span class="shrink-0 text-ink/30">›</span>
            </button>
            <p v-else class="mt-1 text-xs text-ink/40">未绑定</p>
          </div>

          <div class="mt-4">
            <div class="text-[11px] text-ink/40">正文高亮颜色</div>
            <span
              class="mt-1.5 block h-3.5 w-3.5 rounded-full"
              :style="{ backgroundColor: character.color || defaultWriterCharacterColor }"
              :title="character.color || '默认高亮色'"
            />
          </div>

          <!-- 角色联动：出场记录与关系图也收在这里，列表单击只进详情 -->
          <div class="mt-5 border-t border-line">
            <button
              type="button"
              class="flex w-full items-center justify-between gap-3 border-b border-line py-3 text-left transition hover:text-accent"
              @click="emit('openAppearances')"
            >
              <span class="text-xs font-medium text-ink">出场记录</span>
              <span class="flex shrink-0 items-center gap-1 text-[11px] text-ink/40">
                出场 {{ appearance?.totalCount ?? 0 }} 次 · 涉及
                {{ appearance?.documentCount ?? 0 }} 章
                <span class="text-ink/30">›</span>
              </span>
            </button>
            <button
              type="button"
              class="flex w-full items-center justify-between gap-3 border-b border-line py-3 text-left transition hover:text-accent"
              @click="emit('openRelations')"
            >
              <span class="text-xs font-medium text-ink">角色关系</span>
              <span class="flex shrink-0 items-center gap-1 text-[11px] text-ink/40">
                查看与编辑角色关系
                <span class="text-ink/30">›</span>
              </span>
            </button>
          </div>
        </template>
      </div>

      <footer class="flex items-center justify-end gap-2 border-t border-line px-5 py-3">
        <button
          type="button"
          class="rounded border border-line px-4 py-1.5 text-xs text-ink/60 transition hover:bg-surface-muted"
          @click="emit('close')"
        >
          关闭
        </button>
        <button
          type="button"
          class="rounded bg-accent px-4 py-1.5 text-xs font-medium text-on-accent transition hover:opacity-90 disabled:opacity-50"
          :disabled="!character"
          @click="emit('edit')"
        >
          编辑角色
        </button>
      </footer>
    </section>
  </div>
</template>
