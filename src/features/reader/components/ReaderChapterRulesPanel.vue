<script setup lang="ts">
import { computed, ref } from 'vue'
import Button from '@/components/ui/Button.vue'
import {
  cloneChapterRules,
  defaultChapterRules,
  previewChapterRule,
  useReaderChapterRules,
  type ChapterMatchRule,
} from '@/features/reader/services/chapterRules'

const emit = defineEmits<{ close: [] }>()
const { chapterRules, updateRules } = useReaderChapterRules()

const draft = ref(cloneChapterRules(chapterRules.value))
const editingId = ref<string | null>(null)
const formName = ref('')
const formPattern = ref('')
const formExamples = ref('')
const formError = ref<string | null>(null)

const isNewRule = computed(() => editingId.value === '__new__')

const formPreview = computed(() =>
  previewChapterRule(
    formPattern.value,
    formExamples.value
      .split('\n')
      .map((line) => line.trim())
      .filter(Boolean),
  ),
)

function rulePreviewItems(rule: ChapterMatchRule) {
  const preview = previewChapterRule(rule.pattern, rule.examples)
  return preview.kind === 'items' ? preview.items : []
}

function openAdd() {
  editingId.value = '__new__'
  formName.value = ''
  formPattern.value = ''
  formExamples.value = ''
  formError.value = null
}

function openEdit(rule: ChapterMatchRule) {
  editingId.value = rule.id
  formName.value = rule.name
  formPattern.value = rule.pattern
  formExamples.value = rule.examples.join('\n')
  formError.value = null
}

function cancelEdit() {
  editingId.value = null
  formError.value = null
}

function saveForm() {
  const name = formName.value.trim()
  const pattern = formPattern.value.replace(/\r?\n/g, ' ').trim()

  if (!name || !pattern) {
    formError.value = '名称和正则不能为空。'
    return
  }

  try {
    new RegExp(pattern)
  } catch {
    formError.value = '正则表达式无效。'
    return
  }

  const examples = formExamples.value
    .split('\n')
    .map((line) => line.trim())
    .filter(Boolean)

  if (editingId.value === '__new__') {
    draft.value.push({
      id: `custom-${Date.now().toString(36)}`,
      name,
      pattern,
      enabled: true,
      builtIn: false,
      examples,
    })
  } else {
    const index = draft.value.findIndex((rule) => rule.id === editingId.value)

    if (index >= 0) {
      draft.value[index] = {
        ...draft.value[index],
        name,
        pattern,
        examples,
      }
    }
  }

  cancelEdit()
}

function toggleRule(rule: ChapterMatchRule, event: Event) {
  rule.enabled = (event.target as HTMLInputElement).checked
}

function removeRule(rule: ChapterMatchRule) {
  if (rule.builtIn) return
  draft.value = draft.value.filter((entry) => entry.id !== rule.id)
}

function moveRule(index: number, direction: -1 | 1) {
  const target = index + direction

  if (target < 0 || target >= draft.value.length) return

  const next = [...draft.value]
  const [rule] = next.splice(index, 1)

  if (!rule) return

  next.splice(target, 0, rule)
  draft.value = next
}

function restoreDefaults() {
  draft.value = cloneChapterRules(defaultChapterRules)
  cancelEdit()
}

function saveAll() {
  updateRules(draft.value)
  emit('close')
}
</script>

<template>
  <div
    class="fixed inset-0 z-50 flex items-center justify-center bg-ink/25 p-6"
    @click.self="emit('close')"
  >
    <section
      data-reader-chapter-rules
      class="flex max-h-[86vh] w-full max-w-3xl flex-col overflow-hidden rounded-xl border border-line bg-canvas shadow-xl"
    >
      <header class="flex items-center justify-between border-b border-line px-5 py-3">
        <div>
          <h2 class="text-sm font-medium">章节规则</h2>
          <p class="mt-1 text-[11px] text-ink/40">按顺序匹配，启用后命中短行即视为章节标题。</p>
        </div>
        <button
          type="button"
          class="rounded px-2 py-1 text-xs text-ink/45 transition hover:bg-surface-muted hover:text-ink"
          @click="emit('close')"
        >
          关闭
        </button>
      </header>

      <div class="min-h-0 flex-1 space-y-3 overflow-y-auto p-5">
        <div v-if="editingId" class="rounded-lg border border-accent/30 bg-accent/5 p-4">
          <p class="text-xs font-medium">{{ isNewRule ? '新增规则' : '编辑规则' }}</p>
          <div class="mt-3 grid gap-3 sm:grid-cols-2">
            <label class="text-xs text-ink/55">
              名称
              <input
                v-model="formName"
                class="mt-1 w-full rounded border border-line bg-surface/70 px-2 py-1.5 text-sm outline-none focus:border-accent"
                aria-label="规则名称"
                placeholder="例如：中文章节"
              />
            </label>
            <label class="text-xs text-ink/55">
              示例（每行一条）
              <textarea
                v-model="formExamples"
                rows="3"
                class="mt-1 w-full rounded border border-line bg-surface/70 px-2 py-1.5 font-mono text-xs outline-none focus:border-accent"
                aria-label="规则示例"
                placeholder="第1章 开始&#10;第十二回 风起"
              ></textarea>
            </label>
          </div>
          <label class="mt-3 block text-xs text-ink/55">
            正则
            <textarea
              v-model="formPattern"
              rows="2"
              class="mt-1 w-full rounded border border-line bg-surface/70 px-2 py-1.5 font-mono text-xs outline-none focus:border-accent"
              aria-label="规则正则"
              placeholder="^\s*第[0-9一二三四五六七八九十]+章\s*(.{0,60})$"
            ></textarea>
          </label>
          <div class="mt-3 text-xs">
            <p v-if="formPreview.kind === 'empty'" class="text-ink/35">填写示例后可预览。</p>
            <p v-else-if="formPreview.kind === 'error'" class="text-danger">
              {{ formPreview.message }}
            </p>
            <div v-else class="flex flex-wrap gap-1.5">
              <span
                v-for="(item, index) in formPreview.items"
                :key="index"
                class="rounded px-1.5 py-0.5"
                :class="item.hit ? 'bg-accent/15 text-accent' : 'bg-surface-muted text-ink/45'"
              >
                {{ item.text }}
              </span>
            </div>
          </div>
          <p v-if="formError" class="mt-2 text-xs text-danger">{{ formError }}</p>
          <div class="mt-3 flex justify-end gap-2">
            <Button variant="ghost" size="sm" @click="cancelEdit">取消</Button>
            <Button size="sm" @click="saveForm">保存规则</Button>
          </div>
        </div>

        <article
          v-for="(rule, index) in draft"
          :key="rule.id"
          class="rounded-lg border border-line p-3"
          :class="rule.enabled ? '' : 'opacity-55'"
        >
          <div class="flex items-start gap-3">
            <input
              type="checkbox"
              class="mt-1 accent-accent"
              :checked="rule.enabled"
              :aria-label="`启用 ${rule.name}`"
              @change="toggleRule(rule, $event)"
            />
            <div class="min-w-0 flex-1">
              <div class="flex items-center gap-2">
                <span class="text-sm font-medium">{{ rule.name }}</span>
                <span
                  v-if="rule.builtIn"
                  class="rounded bg-surface-muted px-1.5 py-0.5 text-[10px] text-ink/40"
                >
                  内置
                </span>
              </div>
              <code class="mt-1 block break-all text-[11px] leading-5 text-ink/45">
                {{ rule.pattern }}
              </code>
              <div class="mt-2 flex flex-wrap gap-1.5 text-[11px]">
                <span
                  v-for="(item, exampleIndex) in rulePreviewItems(rule)"
                  :key="exampleIndex"
                  class="rounded px-1.5 py-0.5"
                  :class="item.hit ? 'bg-accent/15 text-accent' : 'bg-surface-muted text-ink/45'"
                >
                  {{ item.text }}
                </span>
              </div>
            </div>
            <div class="flex shrink-0 flex-wrap justify-end gap-1">
              <Button
                variant="ghost"
                size="xs"
                :disabled="index === 0"
                aria-label="上移规则"
                @click="moveRule(index, -1)"
              >
                上移
              </Button>
              <Button
                variant="ghost"
                size="xs"
                :disabled="index === draft.length - 1"
                aria-label="下移规则"
                @click="moveRule(index, 1)"
              >
                下移
              </Button>
              <Button variant="ghost" size="xs" @click="openEdit(rule)">编辑</Button>
              <Button
                v-if="!rule.builtIn"
                variant="ghost"
                size="xs"
                class="text-danger hover:text-danger"
                @click="removeRule(rule)"
              >
                删除
              </Button>
            </div>
          </div>
        </article>
      </div>

      <footer
        class="flex flex-wrap items-center justify-between gap-2 border-t border-line px-5 py-3"
      >
        <div class="flex gap-2">
          <Button variant="secondary" size="sm" @click="openAdd">新增规则</Button>
          <Button variant="ghost" size="sm" @click="restoreDefaults">恢复默认</Button>
        </div>
        <div class="flex gap-2">
          <Button variant="ghost" size="sm" @click="emit('close')">取消</Button>
          <Button size="sm" @click="saveAll">保存并重新分章</Button>
        </div>
      </footer>
    </section>
  </div>
</template>
