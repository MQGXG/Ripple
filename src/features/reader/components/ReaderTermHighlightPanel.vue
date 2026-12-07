<script setup lang="ts">
import { computed, onMounted, reactive, ref } from 'vue'
import ColorPalette from '@/features/reader/components/ColorPalette.vue'
import {
  createTermHighlight,
  deleteTermHighlight,
  listTermHighlights,
  saveContentColorSettings,
  updateTermHighlight,
} from '@/features/reader/services/termHighlights'
import { termColors, termColorVar, isTermColor } from '@/theme/termColors'
import { toIpcError } from '@/services/ipc/invoke'
import { useReaderStore } from '@/features/reader/stores/readerStore'
import type { ContentColorSettings, TermHighlight } from '@/types/app'

const props = defineProps<{
  initialTerms?: string
  settings: ContentColorSettings
}>()

const readerStore = useReaderStore()

const emit = defineEmits<{
  close: []
  change: [groups: TermHighlight[]]
  settingsChange: [settings: ContentColorSettings]
}>()

const settingsSaving = ref(false)

const groups = ref<TermHighlight[]>([])
const loading = ref(true)
const error = ref<string | null>(null)
const saving = ref(false)
const deletingId = ref<string | null>(null)

const form = reactive({
  id: null as string | null,
  terms: props.initialTerms?.trim() ?? '',
  color: termColors[0]?.key ?? 'cinnabar',
  scope: 'book' as 'book' | 'global',
})

const editing = computed(() => Boolean(form.id))
const globalGroups = computed(() => groups.value.filter((group) => !group.bookId))
const bookGroups = computed(() => groups.value.filter((group) => group.bookId))

const categoryOptions = computed(() => [
  { key: 'quote' as const, label: '引号内文字', color: props.settings.quoteColor },
  { key: 'bracket' as const, label: '括号内文字', color: props.settings.bracketColor },
  { key: 'punctuation' as const, label: '标点', color: props.settings.punctuationColor },
  { key: 'number' as const, label: '数字', color: props.settings.numberColor },
  { key: 'english' as const, label: '字母', color: props.settings.englishColor },
  { key: 'marker' as const, label: '特殊标记', color: props.settings.markerColor },
])

const categoryColorOptions = computed(() => [
  { key: 'quoteColor' as const, label: '引号' },
  { key: 'bracketColor' as const, label: '括号' },
  { key: 'punctuationColor' as const, label: '标点' },
  { key: 'numberColor' as const, label: '数字' },
  { key: 'englishColor' as const, label: '字母' },
  { key: 'markerColor' as const, label: '标记' },
])

const colorEditingKey = ref<keyof ContentColorSettings | null>(null)
const editingColorValue = computed(() =>
  colorEditingKey.value ? String(props.settings[colorEditingKey.value]) : '',
)

function applyCategoryColor(color: string) {
  if (!colorEditingKey.value) return
  void updateCategoryColor(colorEditingKey.value, color)
}

async function updateCategoryColor(
  key: keyof ContentColorSettings,
  color: string,
) {
  if (settingsSaving.value) return

  settingsSaving.value = true
  error.value = null

  try {
    const saved = await saveContentColorSettings({
      ...props.settings,
      [key]: color,
    })
    emit('settingsChange', saved)
  } catch (cause) {
    error.value = toIpcError(cause).message
  } finally {
    settingsSaving.value = false
  }
}

async function toggleSetting(key: keyof ContentColorSettings) {
  if (settingsSaving.value) return

  settingsSaving.value = true
  error.value = null

  try {
    const saved = await saveContentColorSettings({
      ...props.settings,
      [key]: !props.settings[key],
    })
    emit('settingsChange', saved)
  } catch (cause) {
    error.value = toIpcError(cause).message
  } finally {
    settingsSaving.value = false
  }
}

async function load() {
  loading.value = true
  error.value = null

  try {
    groups.value = await listTermHighlights(readerStore.bookId)
    emit('change', groups.value)
  } catch (cause) {
    error.value = toIpcError(cause).message
  } finally {
    loading.value = false
  }
}

function parseTerms(raw: string): string[] {
  const terms: string[] = []

  for (const part of raw.split(/[,，、;；\n]/)) {
    const term = part.trim()

    if (!term) continue

    if (!terms.some((existing) => existing.toLowerCase() === term.toLowerCase())) {
      terms.push(term)
    }
  }

  return terms
}

function resetForm() {
  form.id = null
  form.terms = ''
  form.color = termColors[0]?.key ?? 'cinnabar'
  form.scope = 'book'
}

function openEdit(group: TermHighlight) {
  form.id = group.id
  form.terms = group.terms.join(', ')
  form.color = isTermColor(group.color) ? group.color : 'cinnabar'
  form.scope = group.bookId ? 'book' : 'global'
}

async function save() {
  if (saving.value) return

  const terms = parseTerms(form.terms)

  if (terms.length === 0) {
    error.value = '至少输入一个术语。'
    return
  }

  saving.value = true
  error.value = null

  try {
    const draft = {
      bookId: form.scope === 'book' ? readerStore.bookId : null,
      color: form.color,
      terms,
    }

    if (form.id) await updateTermHighlight(form.id, draft)
    else await createTermHighlight(draft)

    resetForm()
    groups.value = await listTermHighlights(readerStore.bookId)
    emit('change', groups.value)
  } catch (cause) {
    error.value = toIpcError(cause).message
  } finally {
    saving.value = false
  }
}

async function remove(group: TermHighlight) {
  if (deletingId.value) return

  if (!window.confirm(`删除上色分组「${group.terms.join('、')}」？`)) return

  deletingId.value = group.id
  error.value = null

  try {
    await deleteTermHighlight(group.id)
    groups.value = await listTermHighlights(readerStore.bookId)
    emit('change', groups.value)

    if (form.id === group.id) resetForm()
  } catch (cause) {
    error.value = toIpcError(cause).message
  } finally {
    deletingId.value = null
  }
}

function scopeLabel(group: TermHighlight): string {
  return group.bookId ? '本书' : '全局'
}

function colorLabel(color: string): string {
  return termColors.find((item) => item.key === color)?.label ?? color
}

onMounted(() => {
  void load()
})
</script>

<template>
  <div
    class="fixed inset-0 z-50 flex items-center justify-center bg-ink/25 p-6"
    @click.self="emit('close')"
  >
    <section
      data-reader-term-highlights
      class="flex max-h-[88vh] w-full max-w-2xl flex-col overflow-hidden rounded-xl border border-line bg-canvas shadow-xl"
      role="dialog"
      aria-modal="true"
      aria-label="内容上色"
    >
      <header class="flex items-center justify-between border-b border-line px-5 py-3">
        <div>
          <h2 class="text-sm font-medium">内容上色</h2>
          <p class="mt-1 text-[11px] text-ink/40">
            按术语给正文上色。本书分组优先于全局分组，只改变文字颜色，不写入原文。
          </p>
        </div>
        <button
          type="button"
          class="rounded px-2 py-1 text-xs text-ink/45 transition hover:bg-surface-muted hover:text-ink"
          @click="emit('close')"
        >
          关闭
        </button>
      </header>

      <div class="min-h-0 flex-1 space-y-5 overflow-y-auto p-5">
        <section class="rounded-lg border border-line bg-surface/50 p-4">
          <div class="flex items-center justify-between gap-3">
            <div>
              <p class="text-xs font-medium text-ink/70">启用内容上色</p>
              <p class="mt-1 text-[11px] text-ink/40">
                关闭后恢复纯正文；开启后按分类和自定义术语上色。
              </p>
            </div>
            <button
              type="button"
              class="relative h-6 w-11 shrink-0 rounded-full transition"
              :class="settings.enabled ? 'bg-accent' : 'bg-surface-muted'"
              role="switch"
              :aria-checked="settings.enabled"
              aria-label="启用内容上色"
              :disabled="settingsSaving"
              @click="toggleSetting('enabled')"
            >
              <span
                class="absolute left-0.5 top-0.5 h-5 w-5 rounded-full bg-canvas transition-all"
                :class="settings.enabled ? 'translate-x-5' : 'translate-x-0'"
              ></span>
            </button>
          </div>

          <div class="mt-3 grid grid-cols-2 gap-2 sm:grid-cols-3">
            <button
              v-for="option in categoryOptions"
              :key="option.key"
              type="button"
              class="flex items-center gap-2 rounded-md border px-2 py-1.5 text-left text-[11px] transition"
              :class="
                settings[option.key]
                  ? 'border-line bg-canvas/60 text-ink/65'
                  : 'border-line/60 bg-transparent text-ink/30'
              "
              :aria-pressed="settings[option.key]"
              :disabled="!settings.enabled || settingsSaving"
              @click="toggleSetting(option.key)"
            >
              <span
                class="h-2.5 w-2.5 shrink-0 rounded-full"
                :class="settings[option.key] ? '' : 'opacity-30'"
                :style="{ backgroundColor: `var(${termColorVar(option.color)})` }"
              ></span>
              <span class="truncate">{{ option.label }}</span>
            </button>
          </div>

          <div class="mt-3 flex flex-wrap items-center gap-2 border-t border-line/70 pt-3">
            <span class="text-[11px] text-ink/40">分类颜色</span>
            <button
              v-for="option in categoryColorOptions"
              :key="option.key"
              type="button"
              :data-category-color="option.key"
              class="rounded-full border px-2 py-0.5 text-[10px] text-ink/55 transition hover:border-accent/40 hover:text-ink"
              :class="colorEditingKey === option.key ? 'border-accent/50 bg-accent/10' : 'border-line'"
              :disabled="!settings.enabled || settingsSaving"
              @click="colorEditingKey = colorEditingKey === option.key ? null : option.key"
            >
              <span
                class="mr-1 inline-block h-2 w-2 rounded-full align-middle"
                :style="{ backgroundColor: `var(${termColorVar(String(settings[option.key]))})` }"
              ></span>
              {{ option.label }}
            </button>
          </div>
          <div v-if="colorEditingKey" class="mt-2">
            <ColorPalette
              :model-value="editingColorValue"
              @update:model-value="applyCategoryColor"
            />
          </div>
        </section>

        <form class="space-y-3 rounded-lg border border-accent/30 bg-accent/5 p-4" @submit.prevent="save">
          <div class="flex items-center justify-between gap-3">
            <p class="text-xs font-medium text-ink/70">{{ editing ? '编辑分组' : '新建分组' }}</p>
            <span class="text-[11px] text-ink/35">术语用逗号、顿号或换行分隔</span>
          </div>

          <textarea
            v-model="form.terms"
            rows="2"
            placeholder="路明非, 楚子航, 卡塞尔学院"
            aria-label="上色术语"
            class="w-full resize-y rounded-md border border-line bg-surface px-3 py-2 text-sm leading-6 outline-none focus:border-accent"
          ></textarea>

          <div class="flex flex-wrap items-center gap-3">
            <ColorPalette v-model="form.color" />

            <select
              v-model="form.scope"
              aria-label="上色作用范围"
              class="rounded-md border border-line bg-surface px-2 py-1.5 text-xs text-ink/70 outline-none focus:border-accent"
            >
              <option value="book">本书：{{ readerStore.bookTitle }}</option>
              <option value="global">全局：所有书籍</option>
            </select>

            <div class="ml-auto flex items-center gap-2">
              <button
                v-if="editing"
                type="button"
                class="rounded-md border border-line px-2.5 py-1 text-xs text-ink/60 transition hover:bg-surface-muted hover:text-ink"
                @click="resetForm"
              >
                取消编辑
              </button>
              <button
                type="submit"
                class="rounded-md bg-accent px-3 py-1 text-xs font-medium text-on-accent transition hover:opacity-90 disabled:opacity-50"
                :disabled="saving"
              >
                {{ saving ? '保存中…' : editing ? '保存分组' : '添加上色' }}
              </button>
            </div>
          </div>
        </form>

        <p v-if="error" class="text-xs text-danger">{{ error }}</p>
        <p v-if="loading" class="py-8 text-center text-sm text-ink/40">正在读取上色分组…</p>

        <template v-else>
          <section v-if="bookGroups.length > 0" class="space-y-2">
            <h3 class="text-xs font-medium text-ink/55">本书</h3>
            <ul class="space-y-2">
              <li
                v-for="group in bookGroups"
                :key="group.id"
                class="rounded-lg border border-line bg-surface/60 px-3 py-2.5"
              >
                <div class="flex items-start gap-3">
                  <span
                    class="mt-1 h-3 w-3 shrink-0 rounded-full"
                    :style="{ backgroundColor: `var(${termColorVar(group.color)})` }"
                  ></span>
                  <div class="min-w-0 flex-1">
                    <div class="flex flex-wrap items-center gap-1.5">
                      <span
                        v-for="term in group.terms"
                        :key="term"
                        class="rounded-full border border-line bg-surface-muted/60 px-2 py-0.5 text-[11px] text-ink/65"
                      >
                        {{ term }}
                      </span>
                    </div>
                    <p class="mt-1 text-[11px] text-ink/35">{{ scopeLabel(group) }} · {{ colorLabel(group.color) }}</p>
                  </div>
                  <div class="flex shrink-0 items-center gap-1">
                    <button
                      type="button"
                      class="rounded px-2 py-1 text-xs text-ink/50 transition hover:bg-surface-muted hover:text-ink"
                      @click="openEdit(group)"
                    >
                      编辑
                    </button>
                    <button
                      type="button"
                      class="rounded px-2 py-1 text-xs text-ink/45 transition hover:bg-danger-soft hover:text-danger disabled:opacity-40"
                      :disabled="deletingId === group.id"
                      @click="remove(group)"
                    >
                      删除
                    </button>
                  </div>
                </div>
              </li>
            </ul>
          </section>

          <section v-if="globalGroups.length > 0" class="space-y-2">
            <h3 class="text-xs font-medium text-ink/55">全局</h3>
            <ul class="space-y-2">
              <li
                v-for="group in globalGroups"
                :key="group.id"
                class="rounded-lg border border-line bg-surface/60 px-3 py-2.5"
              >
                <div class="flex items-start gap-3">
                  <span
                    class="mt-1 h-3 w-3 shrink-0 rounded-full"
                    :style="{ backgroundColor: `var(${termColorVar(group.color)})` }"
                  ></span>
                  <div class="min-w-0 flex-1">
                    <div class="flex flex-wrap items-center gap-1.5">
                      <span
                        v-for="term in group.terms"
                        :key="term"
                        class="rounded-full border border-line bg-surface-muted/60 px-2 py-0.5 text-[11px] text-ink/65"
                      >
                        {{ term }}
                      </span>
                    </div>
                    <p class="mt-1 text-[11px] text-ink/35">{{ scopeLabel(group) }} · {{ colorLabel(group.color) }}</p>
                  </div>
                  <div class="flex shrink-0 items-center gap-1">
                    <button
                      type="button"
                      class="rounded px-2 py-1 text-xs text-ink/50 transition hover:bg-surface-muted hover:text-ink"
                      @click="openEdit(group)"
                    >
                      编辑
                    </button>
                    <button
                      type="button"
                      class="rounded px-2 py-1 text-xs text-ink/45 transition hover:bg-danger-soft hover:text-danger disabled:opacity-40"
                      :disabled="deletingId === group.id"
                      @click="remove(group)"
                    >
                      删除
                    </button>
                  </div>
                </div>
              </li>
            </ul>
          </section>

          <p
            v-if="groups.length === 0"
            class="rounded-lg border border-dashed border-line bg-surface/40 px-6 py-10 text-center text-sm text-ink/45"
          >
            还没有上色分组。输入术语并选择颜色即可开始。
          </p>
        </template>
      </div>
    </section>
  </div>
</template>
