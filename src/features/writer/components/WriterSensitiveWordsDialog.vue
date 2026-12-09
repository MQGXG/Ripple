<script setup lang="ts">
import { computed, ref } from 'vue'

import {
  BUILTIN_SENSITIVE_WORDS,
  SENSITIVE_CATEGORIES,
  type SensitiveCategory,
} from '@/features/writer/data/sensitiveWords'
import type { useWriterSensitiveWords } from '@/features/writer/composables/useWriterSensitiveWords'
import WriterSensitiveImportDialog from '@/features/writer/components/WriterSensitiveImportDialog.vue'
import { writerSensitivePalette } from '@/theme/writerColors'

type Controller = ReturnType<typeof useWriterSensitiveWords>

const props = defineProps<{
  open: boolean
  controller: Controller
}>()

const emit = defineEmits<{
  close: []
}>()

const customInput = ref('')
const customCategory = ref<SensitiveCategory>('other')
const importOpen = ref(false)
const search = ref('')
const error = ref('')
const notice = ref('')

const settings = computed(() => props.controller.settings.value)
const activeCount = computed(() => props.controller.activeWords.value.length)
const customWords = computed(() => settings.value.customWords)
const enabledBuiltinCount = computed(
  () => BUILTIN_SENSITIVE_WORDS.length - props.controller.disabledBuiltinCount.value,
)

const builtinCategories = computed(() =>
  SENSITIVE_CATEGORIES.filter((category) => category.id !== 'other'),
)

const filteredBuiltin = computed(() => {
  const keyword = search.value.trim().toLowerCase()
  if (!keyword) return BUILTIN_SENSITIVE_WORDS

  return BUILTIN_SENSITIVE_WORDS.filter((item) => item.word.toLowerCase().includes(keyword))
})

function addWord() {
  notice.value = ''
  const message = props.controller.addCustomWord(customInput.value, customCategory.value)

  if (message) {
    error.value = message
    return
  }

  error.value = ''
  customInput.value = ''
}

function onBuiltinToggle(event: Event) {
  const target = event.target as HTMLInputElement
  props.controller.setBuiltinEnabled(target.checked)
}

function onCustomToggle(event: Event) {
  const target = event.target as HTMLInputElement
  props.controller.setCustomEnabled(target.checked)
}

function onColorInput(event: Event) {
  const target = event.target as HTMLInputElement
  props.controller.setHighlightColor(target.value)
}

function onImport(words: string[]) {
  const added = props.controller.addCustomWords(words, 'other')
  error.value = ''
  notice.value = added > 0 ? `已导入 ${added} 条自定义词` : '没有可导入的新词'
}

function close() {
  error.value = ''
  notice.value = ''
  importOpen.value = false
  emit('close')
}
</script>

<template>
  <Teleport to="body">
    <div
      v-if="open"
      class="fixed inset-0 z-[70] flex items-center justify-center bg-canvas/70 px-6 backdrop-blur-sm"
      data-writer-sensitive-dialog
      @click.self="close"
    >
      <section
        class="flex max-h-[86vh] w-[min(880px,calc(100vw-48px))] flex-col overflow-hidden rounded-xl border border-line bg-surface shadow-xl"
        role="dialog"
        aria-modal="true"
        aria-label="敏感词库"
        @keydown.esc.prevent="close"
      >
        <header class="flex items-center justify-between border-b border-line px-5 py-3">
          <div>
            <h2 class="text-sm font-semibold text-ink">敏感词检测</h2>
            <p class="mt-0.5 text-[11px] text-ink/45">
              仅本地检测与高亮，不上传正文；词表是通用示例，请按目标平台调整。
            </p>
          </div>
          <button
            type="button"
            class="rounded px-1.5 py-0.5 text-lg leading-none text-ink/40 transition hover:bg-surface-muted hover:text-ink"
            title="关闭"
            aria-label="关闭敏感词库"
            @click="close"
          >
            ×
          </button>
        </header>

        <div class="flex min-h-0 flex-1">
          <aside class="w-56 shrink-0 border-r border-line px-4 py-4 text-xs">
            <div class="flex items-center justify-between gap-2">
              <div>
                <p class="font-medium text-ink">实时检测</p>
                <p class="mt-0.5 text-[11px] text-ink/40">仅高亮显示</p>
              </div>
              <button
                type="button"
                role="switch"
                :aria-checked="settings.enabled"
                aria-label="实时检测"
                class="relative h-5 w-9 shrink-0 rounded-full transition"
                :class="settings.enabled ? 'bg-accent' : 'bg-line'"
                @click="controller.setEnabled(!settings.enabled)"
              >
                <span
                  class="absolute top-0.5 h-4 w-4 rounded-full bg-canvas transition-[left]"
                  :class="settings.enabled ? 'left-[1.125rem]' : 'left-0.5'"
                />
              </button>
            </div>

            <div class="mt-5 space-y-2.5">
              <label class="flex items-center gap-2 text-ink/70">
                <input
                  type="checkbox"
                  class="accent-accent"
                  :checked="settings.builtinEnabled"
                  @change="onBuiltinToggle"
                />
                内置默认词库
              </label>
              <label class="flex items-center gap-2 text-ink/70">
                <input
                  type="checkbox"
                  class="accent-accent"
                  :checked="settings.customEnabled"
                  @change="onCustomToggle"
                />
                本地自定义词库
              </label>
              <label class="flex items-center gap-2 text-ink/30" title="V1 纯本地，未接入平台词库">
                <input type="checkbox" class="accent-accent" disabled />
                网络小说平台违禁词
                <span class="rounded bg-surface-muted px-1 py-0.5 text-[10px]">未接入</span>
              </label>
              <label class="flex items-center gap-2 text-ink/30" title="V1 纯本地，未接入云端词库">
                <input type="checkbox" class="accent-accent" disabled />
                云端自定义词库
                <span class="rounded bg-surface-muted px-1 py-0.5 text-[10px]">未接入</span>
              </label>
            </div>

            <div class="mt-5">
              <p class="text-[11px] font-medium text-ink/50">标记颜色</p>
              <div class="mt-2 flex flex-wrap items-center gap-1.5">
                <button
                  v-for="color in writerSensitivePalette"
                  :key="color"
                  type="button"
                  class="h-5 w-5 rounded-full border transition"
                  :class="
                    settings.highlightColor.toLowerCase() === color
                      ? 'border-ink ring-2 ring-accent/40'
                      : 'border-line'
                  "
                  :style="{ backgroundColor: color }"
                  :title="color"
                  :aria-label="`标记颜色 ${color}`"
                  @click="controller.setHighlightColor(color)"
                />
                <label
                  class="relative inline-flex h-5 w-5 cursor-pointer items-center justify-center overflow-hidden rounded-full border border-line"
                  title="自定义颜色"
                >
                  <span class="pointer-events-none text-[10px] text-ink/50">+</span>
                  <input
                    type="color"
                    class="absolute inset-0 h-full w-full cursor-pointer opacity-0"
                    :value="settings.highlightColor"
                    @input="onColorInput"
                  />
                </label>
              </div>
            </div>

            <p class="mt-6 text-[11px] leading-relaxed text-ink/35">
              所有检测都在本机完成。可逐词停用误报，或添加自己目标平台的词条。
            </p>
          </aside>

          <div class="min-w-0 flex-1 space-y-3 overflow-y-auto px-5 py-4 text-xs">
            <p
              v-if="error"
              class="rounded border border-danger-border bg-danger-soft px-3 py-2 text-danger"
            >
              {{ error }}
            </p>
            <p v-if="notice" class="text-accent">{{ notice }}</p>

            <section class="rounded-lg border border-line">
              <header class="flex flex-wrap items-center justify-between gap-2 border-b border-line px-3 py-2">
                <h3 class="font-medium text-ink">
                  本地自定义词库
                  <span class="font-normal text-ink/40">（{{ customWords.length }} / 500）</span>
                </h3>
                <div class="flex items-center gap-1">
                  <button
                    type="button"
                    class="rounded px-2 py-1 text-ink/50 transition hover:bg-surface-muted hover:text-ink"
                    :disabled="customWords.length === 0"
                    @click="controller.clearCustomWords()"
                  >
                    清空
                  </button>
                  <button
                    type="button"
                    class="rounded px-2 py-1 text-accent transition hover:bg-accent/10"
                    @click="importOpen = true"
                  >
                    批量导入
                  </button>
                </div>
              </header>

              <div class="space-y-2 px-3 py-3">
                <div class="flex gap-2">
                  <input
                    v-model="customInput"
                    type="text"
                    maxlength="128"
                    class="min-w-0 flex-1 rounded border border-line bg-canvas px-2 py-1.5 text-xs text-ink outline-none focus:border-accent"
                    placeholder="输入单个敏感词，回车添加"
                    @keydown.enter.prevent="addWord"
                  />
                  <select
                    v-model="customCategory"
                    class="rounded border border-line bg-canvas px-2 py-1.5 text-xs text-ink outline-none focus:border-accent"
                    aria-label="自定义词分类"
                  >
                    <option v-for="item in SENSITIVE_CATEGORIES" :key="item.id" :value="item.id">
                      {{ item.label }}
                    </option>
                  </select>
                  <button
                    type="button"
                    class="rounded bg-accent px-3 py-1 font-medium text-on-accent transition hover:opacity-90 disabled:opacity-50"
                    :disabled="!customInput.trim()"
                    @click="addWord"
                  >
                    添加
                  </button>
                </div>

                <div
                  v-if="customWords.length > 0"
                  class="flex min-h-[120px] flex-wrap content-start gap-1.5 rounded border border-line/60 bg-canvas/60 p-2"
                >
                  <span
                    v-for="item in customWords"
                    :key="item.word"
                    class="inline-flex items-center gap-1 rounded-full border border-line bg-surface-muted px-2 py-0.5 text-ink/70"
                  >
                    {{ item.word }}
                    <button
                      type="button"
                      class="rounded-full px-0.5 text-ink/35 transition hover:text-danger"
                      :aria-label="`移除 ${item.word}`"
                      @click="controller.removeCustomWord(item.word)"
                    >
                      ×
                    </button>
                  </span>
                </div>
                <div
                  v-else
                  class="flex min-h-[120px] items-center justify-center rounded border border-line/60 bg-canvas/40 text-ink/30"
                >
                  暂无敏感词
                </div>
              </div>
            </section>

            <section class="rounded-lg border border-line">
              <header class="flex flex-wrap items-center justify-between gap-2 border-b border-line px-3 py-2">
                <h3 class="font-medium text-ink">
                  内置默认词库
                  <span class="font-normal text-ink/40">
                    （启用 {{ enabledBuiltinCount }} / 停用
                    {{ controller.disabledBuiltinCount.value }}）
                  </span>
                </h3>
                <div class="flex items-center gap-1">
                  <button
                    type="button"
                    class="rounded px-2 py-1 text-accent transition hover:bg-accent/10"
                    @click="controller.setAllBuiltinDisabled(false)"
                  >
                    全部启用
                  </button>
                  <button
                    type="button"
                    class="rounded px-2 py-1 text-ink/50 transition hover:bg-surface-muted hover:text-ink"
                    @click="controller.setAllBuiltinDisabled(true)"
                  >
                    全部停用
                  </button>
                </div>
              </header>

              <div class="space-y-3 px-3 py-3">
                <div class="flex items-center justify-between gap-2">
                  <p class="text-[11px] text-ink/40">点击词条可停用 / 恢复；停用项随时可恢复。</p>
                  <input
                    v-model="search"
                    type="search"
                    class="w-40 rounded border border-line bg-canvas px-2 py-1 text-xs text-ink outline-none focus:border-accent"
                    placeholder="搜索内置词"
                  />
                </div>

                <div v-for="category in builtinCategories" :key="category.id" class="space-y-1.5">
                  <h4 class="text-[11px] font-medium text-ink/50">{{ category.label }}</h4>
                  <div class="flex flex-wrap gap-1.5">
                    <button
                      v-for="item in filteredBuiltin.filter((word) => word.category === category.id)"
                      :key="item.id"
                      type="button"
                      class="rounded-full border px-2 py-0.5 transition"
                      :class="
                        controller.isBuiltinDisabled(item.id)
                          ? 'border-line text-ink/30 line-through'
                          : settings.builtinEnabled
                            ? 'border-danger-border bg-danger-soft text-danger/80 hover:border-danger'
                            : 'border-line text-ink/30'
                      "
                      :title="
                        controller.isBuiltinDisabled(item.id)
                          ? `点击启用「${item.word}」`
                          : `点击停用「${item.word}」`
                      "
                      @click="controller.toggleBuiltin(item.id)"
                    >
                      {{ item.word }}
                    </button>
                  </div>
                </div>
              </div>
            </section>
          </div>
        </div>

        <footer
          class="flex items-center justify-between border-t border-line px-5 py-3 text-[11px] text-ink/45"
        >
          <span>当前参与检测的词条：{{ activeCount }} 条</span>
          <button
            type="button"
            class="rounded border border-line px-3 py-1.5 text-xs text-ink/70 transition hover:bg-surface-muted hover:text-ink"
            @click="close"
          >
            关闭
          </button>
        </footer>

        <WriterSensitiveImportDialog
          :open="importOpen"
          @import="onImport"
          @close="importOpen = false"
        />
      </section>
    </div>
  </Teleport>
</template>
