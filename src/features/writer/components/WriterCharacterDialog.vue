<script setup lang="ts">
import { computed, nextTick, onBeforeUnmount, onMounted, ref, watch } from 'vue'

import TextPromptDialog from '@/components/ui/TextPromptDialog.vue'
import WriterEditor from '@/features/writer/components/WriterEditor.vue'
import WriterToolbar from '@/features/writer/components/WriterToolbar.vue'
import type { EditorAdapter } from '@/features/writer/services/editor/editorAdapter'
import { createCharacterGroup } from '@/features/writer/services/characters'
import { createDocument, listOutlineDocuments } from '@/features/writer/services/documents'
import { toIpcError } from '@/services/ipc/invoke'
import WriterColorPicker from '@/features/writer/components/WriterColorPicker.vue'
import { defaultWriterCharacterColor, writerCharacterPalette } from '@/theme/writerColors'
import type {
  CharacterAlias,
  CharacterAttribute,
  CharacterDetail,
  CharacterGroup,
  OutlineCategory,
  OutlineDocument,
} from '@/types/app'

export interface CharacterFormValue {
  name: string
  groupId: string | null
  tagline: string
  aliases: CharacterAlias[]
  attributes: CharacterAttribute[]
  profileDocumentId: string | null
  color: string
  tags: string[]
  introJson: Record<string, unknown>
}

const props = defineProps<{
  open: boolean
  workId: string
  groups: CharacterGroup[]
  character: CharacterDetail | null
  defaultGroupId: string | null
  saving: boolean
  error: string | null
}>()

const emit = defineEmits<{
  close: []
  save: [value: CharacterFormValue]
  delete: []
  openAppearances: [character: CharacterDetail]
  openRelations: [characterId: string]
  openProfileDocument: [documentId: string]
  /** 分组选择器内新建分组后通知外层刷新分组列表。 */
  groupsChanged: []
}>()

const name = ref('')
const groupId = ref<string | null>(null)
const groupPickerOpen = ref(false)
const groupPromptOpen = ref(false)
const groupError = ref<string | null>(null)
const creatingGroup = ref(false)
/** 新建分组后 props.groups 尚未刷新时，用本地名称兜底显示。 */
const createdGroupName = ref('')
const tagline = ref('')
const color = ref('')
const aliases = ref<CharacterAlias[]>([])
const aliasDraft = ref('')
const aliasAdding = ref(false)
const attributes = ref<CharacterAttribute[]>([])
const profileDocumentId = ref<string | null>(null)
const tags = ref<string[]>([])
const tagDraft = ref('')
const tagAdding = ref(false)
const documents = ref<OutlineDocument[]>([])
const documentsLoading = ref(false)
/** 大纲列表是否成功加载过；用于区分“没有绑定”和“旧绑定指向章节”。 */
const documentsLoaded = ref(false)
const pickerOpen = ref(false)
const creatingDocument = ref(false)
const structureNotice = ref('')
const editor = ref<EditorAdapter | null>(null)
const editorKey = ref(0)
const tick = ref(0)
const nameInput = ref<HTMLInputElement | null>(null)
const aliasInput = ref<HTMLInputElement | null>(null)
const tagInput = ref<HTMLInputElement | null>(null)
const introJson = ref<Record<string, unknown>>({ type: 'doc', content: [] })

const colors = writerCharacterPalette
/** 是否选了调色板之外的自定义颜色，用于高亮取色器的选中态。 */
const customColor = computed(
  () => color.value !== '' && !(colors as readonly string[]).includes(color.value),
)
const title = computed(() => (props.character ? '编辑角色' : '新建角色'))

/** 分组选择器当前显示名：优先匹配 props.groups，新建后短暂用本地名称兜底。 */
const groupLabel = computed(() => {
  if (!groupId.value) return '未分组'
  const group = props.groups.find((item) => item.id === groupId.value)
  return group?.name ?? createdGroupName.value ?? '未分组'
})
const emptyIntro = computed(
  () => !props.character || props.character.introText.trim().length === 0,
)
const selectedDocumentTitle = computed(() => {
  if (!profileDocumentId.value) return '未绑定'

  const document = documents.value.find((item) => item.id === profileDocumentId.value)

  if (document) return document.title
  return documentsLoading.value ? '正在加载…' : '已绑定'
})

const documentQuery = ref('')

const filteredDocuments = computed(() => {
  const keyword = documentQuery.value.trim().toLowerCase()

  if (!keyword) return documents.value

  return documents.value.filter((document) => document.title.toLowerCase().includes(keyword))
})

const OUTLINE_LABELS: Record<OutlineCategory, string> = {
  work: '作品大纲',
  volume: '分卷大纲',
  chapter: '章节大纲',
  idea: '灵感记录',
  character: '角色设定',
  other: '其他大纲',
}

function outlineLabel(category: OutlineCategory): string {
  return OUTLINE_LABELS[category]
}

/** 旧数据：绑定的文档不在大纲列表里，说明它仍是章节，需要重新选择大纲文档。 */
const legacyProfileBinding = computed(
  () =>
    Boolean(profileDocumentId.value) &&
    documentsLoaded.value &&
    !documents.value.some((item) => item.id === profileDocumentId.value),
)

/**
 * 只有当前选择与已保存的绑定一致时才允许直接打开大纲。
 * 新建角色或刚改了绑定但未保存时，打开文档会关闭弹窗并丢失表单内容。
 */
const canOpenProfileDocument = computed(
  () =>
    Boolean(props.character) &&
    profileDocumentId.value !== null &&
    profileDocumentId.value === props.character?.profileDocumentId,
)

const profileDocumentDirty = computed(
  () => Boolean(props.character) && profileDocumentId.value !== props.character?.profileDocumentId,
)

watch(
  () => props.open,
  async (open) => {
    if (!open) {
      editor.value = null
      pickerOpen.value = false
      groupPickerOpen.value = false
      groupPromptOpen.value = false
      return
    }

    resetForm()
    await nextTick()
    nameInput.value?.focus()
    void loadDocuments()
  },
)

watch(
  () => props.character,
  () => {
    if (props.open) resetForm()
  },
)

onMounted(() => {
  document.addEventListener('keydown', onKeydown)
})

onBeforeUnmount(() => {
  document.removeEventListener('keydown', onKeydown)
})

async function loadDocuments() {
  if (documents.value.length > 0) return
  documentsLoading.value = true

  try {
    documents.value = await listOutlineDocuments(props.workId)
    documentsLoaded.value = true
  } catch {
    // 设定大纲是可选绑定，加载失败不阻塞角色编辑。
    documents.value = []
    documentsLoaded.value = false
  } finally {
    documentsLoading.value = false
  }
}

function resetForm() {
  const character = props.character
  name.value = character?.name ?? ''
  groupId.value = character?.groupId ?? props.defaultGroupId
  tagline.value = character?.tagline ?? ''
  color.value = character?.color ?? ''
  aliases.value = character?.aliases.map((alias) => ({ ...alias })) ?? []
  aliasDraft.value = ''
  aliasAdding.value = false
  attributes.value = character?.attributes.map((attribute) => ({ ...attribute })) ?? []
  profileDocumentId.value = character?.profileDocumentId ?? null
  tags.value = character?.tags.map((tag) => tag.name) ?? []
  tagDraft.value = ''
  tagAdding.value = false
  structureNotice.value = ''
  pickerOpen.value = false
  groupPickerOpen.value = false
  groupPromptOpen.value = false
  groupError.value = null
  createdGroupName.value = ''
  introJson.value = character?.introJson ?? { type: 'doc', content: [] }
  editor.value = null
  editorKey.value += 1
}

function openGroupPicker() {
  // 两个浮层互斥，避免重叠。
  pickerOpen.value = false
  groupError.value = null
  groupPickerOpen.value = true
}

function selectGroup(id: string | null) {
  groupId.value = id
  createdGroupName.value = ''
  groupPickerOpen.value = false
}

function openGroupCreate() {
  groupError.value = null
  groupPromptOpen.value = true
}

function closeGroupCreate() {
  if (creatingGroup.value) return
  groupPromptOpen.value = false
}

/** 在分组选择器内直接新建分组，创建后选中并通知外层刷新。 */
async function submitGroupCreate(value: string) {
  if (creatingGroup.value) return

  creatingGroup.value = true
  groupError.value = null

  try {
    const group = await createCharacterGroup(props.workId, value)
    groupId.value = group.id
    createdGroupName.value = group.name
    groupPromptOpen.value = false
    groupPickerOpen.value = false
    emit('groupsChanged')
  } catch (cause) {
    groupPromptOpen.value = false
    groupError.value = toIpcError(cause).message
  } finally {
    creatingGroup.value = false
  }
}

function onEditorReady(adapter: EditorAdapter) {
  editor.value = adapter
}

function splitList(value: string): string[] {
  return value
    .split(/[,，]/)
    .map((item) => item.trim())
    .filter(Boolean)
}

async function startAddAlias() {
  aliasAdding.value = true
  await nextTick()
  aliasInput.value?.focus()
}

function addAliases() {
  for (const value of splitList(aliasDraft.value)) {
    if (value.length > 40) continue
    if (aliases.value.some((alias) => alias.name.toLowerCase() === value.toLowerCase())) continue
    if (aliases.value.length >= 20) break
    aliases.value.push({ name: value, recognize: true })
  }
  aliasDraft.value = ''
  aliasAdding.value = false
}

function removeAlias(index: number) {
  aliases.value.splice(index, 1)
}

async function startAddTag() {
  tagAdding.value = true
  await nextTick()
  tagInput.value?.focus()
}

function addTags() {
  for (const value of splitList(tagDraft.value)) {
    if (value.length > 24) continue
    if (tags.value.includes(value)) continue
    if (tags.value.length >= 8) break
    tags.value.push(value)
  }
  tagDraft.value = ''
  tagAdding.value = false
}

function removeTag(index: number) {
  tags.value.splice(index, 1)
}

function addAttribute() {
  if (attributes.value.length >= 30) return
  attributes.value.push({ key: '', value: '' })
}

function removeAttribute(index: number) {
  attributes.value.splice(index, 1)
}

async function copyStructure() {
  const payload = JSON.stringify(attributes.value.map((attribute) => attribute.key))

  try {
    await navigator.clipboard.writeText(payload)
    structureNotice.value = '属性结构已复制'
  } catch {
    structureNotice.value = '复制失败，请检查剪贴板权限'
  }

  window.setTimeout(() => (structureNotice.value = ''), 2400)
}

async function applyStructure() {
  let raw: string

  try {
    raw = await navigator.clipboard.readText()
  } catch {
    raw = ''
  }

  if (!raw) {
    raw = window.prompt('粘贴属性结构（JSON 数组，如 ["年龄","阵营"]）', '') ?? ''
  }

  if (!raw.trim()) return

  try {
    const parsed: unknown = JSON.parse(raw)
    if (!Array.isArray(parsed)) throw new Error('invalid')

    const keys = parsed
      .filter((item): item is string => typeof item === 'string')
      .map((item) => item.trim())
      .filter(Boolean)

    if (keys.length === 0) throw new Error('empty')

    attributes.value = keys.map((key) => ({ key, value: '' }))
    structureNotice.value = `已应用 ${keys.length} 个属性`
  } catch {
    structureNotice.value = '结构格式不正确'
  }

  window.setTimeout(() => (structureNotice.value = ''), 2400)
}

async function createProfileDocument() {
  if (creatingDocument.value) return
  creatingDocument.value = true

  try {
    const created = await createDocument({
      workId: props.workId,
      title: `${name.value.trim() || '角色'}设定`,
      // 角色设定属于大纲文档；先用 other 承载，绑定后在大纲里显示为「角色设定」。
      outlineKind: 'other',
    })
    documents.value = [
      ...documents.value,
      {
        id: created.id,
        workId: created.workId ?? props.workId,
        title: created.title,
        category: 'other',
        sortOrder: created.sortOrder,
        wordCount: created.wordCount,
        createdAt: created.createdAt,
        updatedAt: created.updatedAt,
      },
    ]
    profileDocumentId.value = created.id
    pickerOpen.value = false
    documentQuery.value = ''
  } catch (cause) {
    structureNotice.value = toIpcError(cause).message
  } finally {
    creatingDocument.value = false
  }
}

function openPicker() {
  documentQuery.value = ''
  pickerOpen.value = true
}

function selectDocument(documentId: string | null) {
  profileDocumentId.value = documentId
  pickerOpen.value = false
  documentQuery.value = ''
}

/**
 * 打开已保存角色的设定大纲。
 * 只有选择与已保存绑定一致时才可用，避免打开文档导致表单内容丢失。
 */
function openProfileDocument() {
  if (!canOpenProfileDocument.value || !profileDocumentId.value) return
  emit('openProfileDocument', profileDocumentId.value)
}

function submit() {
  if (props.saving) return

  const content =
    (editor.value?.getJSON() as unknown as Record<string, unknown> | undefined) ??
    introJson.value

  emit('save', {
    name: name.value.trim(),
    groupId: groupId.value,
    tagline: tagline.value.trim(),
    aliases: aliases.value.map((alias) => ({ name: alias.name, recognize: alias.recognize })),
    attributes: attributes.value
      .map((attribute) => ({ key: attribute.key.trim(), value: attribute.value.trim() }))
      .filter((attribute) => attribute.key.length > 0),
    profileDocumentId: profileDocumentId.value,
    color: color.value,
    tags: tags.value,
    introJson: content,
  })
}

function confirmDelete() {
  if (!props.character) return
  if (!window.confirm(`将「${props.character.name}」移入回收站？`)) return
  emit('delete')
}

function onKeydown(event: KeyboardEvent) {
  if (!props.open || event.key !== 'Escape') return
  if (event.defaultPrevented || event.isComposing) return

  if (pickerOpen.value) {
    event.preventDefault()
    pickerOpen.value = false
    return
  }

  if (groupPromptOpen.value) {
    event.preventDefault()
    closeGroupCreate()
    return
  }

  if (groupPickerOpen.value) {
    event.preventDefault()
    groupPickerOpen.value = false
    return
  }

  if (aliasAdding.value || tagAdding.value) {
    event.preventDefault()
    aliasAdding.value = false
    tagAdding.value = false
    return
  }

  // 链接弹窗、表格选择器先消费 Esc，避免同时关闭角色弹窗。
  if (
    document.querySelector('[data-writer-link-dialog]') ||
    document.querySelector('[data-writer-table-picker]')
  ) {
    return
  }
  event.preventDefault()
  emit('close')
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
      aria-labelledby="character-dialog-title"
    >
      <header class="flex items-center justify-between border-b border-line px-5 py-3.5">
        <h2 id="character-dialog-title" class="text-sm font-medium text-ink">{{ title }}</h2>
        <button
          type="button"
          class="rounded px-2 py-1 text-base text-ink/45 transition hover:bg-surface-muted hover:text-ink"
          aria-label="关闭"
          @click="emit('close')"
        >
          ×
        </button>
      </header>

      <div class="min-h-0 flex-1 overflow-y-auto px-5 py-4">
        <div class="text-[11px] font-medium tracking-wide text-ink/40">基本资料</div>

        <label class="mt-3 block">
          <span class="mb-1.5 block text-xs text-ink/60">
            角色名字 <span class="text-danger">*</span>
          </span>
          <input
            ref="nameInput"
            v-model="name"
            type="text"
            maxlength="80"
            class="w-full rounded-lg border border-line bg-canvas px-3 py-2 text-sm text-ink outline-none placeholder:text-ink/30 focus:border-accent"
            placeholder="角色名字"
            @keydown.enter.prevent="submit"
          />
        </label>

        <label class="mt-3 block">
          <span class="mb-1.5 block text-xs text-ink/60">一句话简介</span>
          <input
            v-model="tagline"
            type="text"
            maxlength="200"
            class="w-full rounded-lg border border-line bg-canvas px-3 py-2 text-sm text-ink outline-none placeholder:text-ink/30 focus:border-accent"
            placeholder="用一句话概括这个角色"
          />
        </label>

        <div class="mt-5 text-[11px] font-medium tracking-wide text-ink/40">角色分组</div>
        <button
          type="button"
          class="mt-2 flex w-full items-center justify-between gap-2 rounded-lg border border-line bg-canvas px-3 py-2 text-left text-sm transition hover:border-accent/50"
          aria-label="选择角色分组"
          @click="openGroupPicker"
        >
          <span class="truncate" :class="groupId ? 'text-ink' : 'text-ink/40'">
            {{ groupLabel }}
          </span>
          <span class="shrink-0 text-ink/30">⌄</span>
        </button>

        <div class="mt-5 flex items-start justify-between gap-2">
          <div>
            <div class="text-[11px] font-medium tracking-wide text-ink/40">别名</div>
            <p class="mt-1 text-[11px] text-ink/35">别名可以单独设置是否参与正文识别。</p>
          </div>
        </div>

        <ul v-if="aliases.length > 0" class="mt-2 space-y-1">
          <li
            v-for="(alias, index) in aliases"
            :key="`${alias.name}-${index}`"
            class="flex items-center gap-2 rounded-lg border border-line/70 bg-canvas px-3 py-2"
          >
            <div class="min-w-0 flex-1">
              <div class="truncate text-[13px] text-ink">{{ alias.name }}</div>
              <div class="text-[10px] text-ink/35">
                {{ alias.recognize ? '参与正文识别' : '不参与正文识别' }}
              </div>
            </div>
            <label class="relative inline-flex shrink-0 cursor-pointer items-center">
              <input v-model="alias.recognize" type="checkbox" class="peer sr-only" />
              <span
                class="h-5 w-9 rounded-full bg-line transition peer-checked:bg-accent"
              />
              <span
                class="absolute left-0.5 h-4 w-4 rounded-full bg-surface shadow transition peer-checked:translate-x-4"
              />
            </label>
            <button
              type="button"
              class="shrink-0 rounded px-1 text-base text-ink/35 transition hover:text-danger"
              aria-label="移除别名"
              @click="removeAlias(index)"
            >
              ×
            </button>
          </li>
        </ul>

        <div v-if="aliasAdding" class="mt-2 flex gap-1.5">
          <input
            ref="aliasInput"
            v-model="aliasDraft"
            type="text"
            maxlength="40"
            class="min-w-0 flex-1 rounded-lg border border-line bg-canvas px-3 py-2 text-sm text-ink outline-none placeholder:text-ink/30 focus:border-accent"
            placeholder="输入别名，回车添加"
            @keydown.enter.prevent="addAliases"
            @keydown.esc.prevent="aliasAdding = false"
          />
          <button
            type="button"
            class="shrink-0 rounded-lg border border-line px-3 text-xs text-ink/60 transition hover:border-accent hover:text-ink"
            @click="addAliases"
          >
            添加
          </button>
        </div>
        <button
          v-else
          type="button"
          class="mt-2 flex items-center gap-1 text-xs text-ink/50 transition hover:text-accent"
          @click="startAddAlias"
        >
          <span class="text-sm">⊕</span> 添加别名
        </button>

        <div class="mt-5 text-[11px] font-medium tracking-wide text-ink/40">自定义标签</div>
        <div v-if="tags.length > 0" class="mt-2 flex flex-wrap gap-1.5">
          <span
            v-for="(tag, index) in tags"
            :key="`${tag}-${index}`"
            class="flex items-center gap-1 rounded-full bg-surface-muted px-2.5 py-1 text-[11px] text-ink/70"
          >
            {{ tag }}
            <button
              type="button"
              class="text-ink/35 transition hover:text-danger"
              aria-label="移除标签"
              @click="removeTag(index)"
            >
              ×
            </button>
          </span>
        </div>
        <div v-if="tagAdding" class="mt-2 flex gap-1.5">
          <input
            ref="tagInput"
            v-model="tagDraft"
            type="text"
            maxlength="24"
            class="min-w-0 flex-1 rounded-lg border border-line bg-canvas px-3 py-2 text-sm text-ink outline-none placeholder:text-ink/30 focus:border-accent"
            placeholder="例如：主角、正派、反派"
            @keydown.enter.prevent="addTags"
            @keydown.esc.prevent="tagAdding = false"
          />
          <button
            type="button"
            class="shrink-0 rounded-lg border border-line px-3 text-xs text-ink/60 transition hover:border-accent hover:text-ink"
            @click="addTags"
          >
            添加
          </button>
        </div>
        <button
          v-else
          type="button"
          class="mt-2 flex items-center gap-1 text-xs text-ink/50 transition hover:text-accent"
          @click="startAddTag"
        >
          <span class="text-sm">⊕</span> 添加标签
        </button>
        <p v-if="tags.length === 0 && !tagAdding" class="mt-1 text-[11px] text-ink/30">
          例如：主角、正派、反派、路人甲
        </p>

        <div class="mt-5 flex items-center justify-between">
          <span class="text-[11px] font-medium tracking-wide text-ink/40">自定义属性</span>
          <div class="flex items-center gap-3 text-[11px]">
            <button
              type="button"
              class="text-ink/40 transition hover:text-accent"
              @click="copyStructure"
            >
              复制结构
            </button>
            <button
              type="button"
              class="text-ink/40 transition hover:text-accent"
              @click="applyStructure"
            >
              应用结构
            </button>
          </div>
        </div>

        <div v-if="attributes.length === 0" class="mt-2 text-[11px] text-ink/30">
          例如：介绍、性别、年龄、身高、体重
        </div>
        <ul v-else class="mt-2 space-y-1.5">
          <li
            v-for="(attribute, index) in attributes"
            :key="index"
            class="flex items-center gap-1.5"
          >
            <input
              v-model="attribute.key"
              type="text"
              maxlength="40"
              class="w-28 shrink-0 rounded-lg border border-line bg-canvas px-2.5 py-1.5 text-xs text-ink outline-none placeholder:text-ink/30 focus:border-accent"
              placeholder="属性名"
            />
            <input
              v-model="attribute.value"
              type="text"
              maxlength="500"
              class="min-w-0 flex-1 rounded-lg border border-line bg-canvas px-2.5 py-1.5 text-xs text-ink outline-none placeholder:text-ink/30 focus:border-accent"
              placeholder="属性值"
            />
            <button
              type="button"
              class="shrink-0 rounded px-1 text-base text-ink/35 transition hover:text-danger"
              aria-label="移除属性"
              @click="removeAttribute(index)"
            >
              ×
            </button>
          </li>
        </ul>
        <button
          type="button"
          class="mt-2 flex items-center gap-1 text-xs text-ink/50 transition hover:text-accent disabled:opacity-40"
          :disabled="attributes.length >= 30"
          @click="addAttribute"
        >
          <span class="text-sm">⊕</span> 添加属性
        </button>
        <p v-if="structureNotice" class="mt-1 text-[11px] text-accent">{{ structureNotice }}</p>

        <div class="mt-5">
          <div class="text-[11px] font-medium tracking-wide text-ink/40">角色设定大纲</div>
          <p class="mt-1 text-[11px] text-ink/35">可选择绑定；仅作为角色长篇描述或笔记。</p>
          <div class="mt-2 flex items-center gap-2">
            <button
              type="button"
              class="flex min-w-0 flex-1 items-center justify-between rounded-lg border border-line bg-canvas px-3 py-2 text-left text-sm transition hover:border-accent"
              @click="openPicker"
            >
              <span class="truncate" :class="profileDocumentId ? 'text-ink' : 'text-ink/40'">
                {{ selectedDocumentTitle }}
              </span>
              <span class="shrink-0 pl-2 text-ink/30">▾</span>
            </button>
            <button
              v-if="canOpenProfileDocument"
              type="button"
              class="shrink-0 rounded-lg border border-line px-3 py-2 text-xs text-accent transition hover:border-accent hover:bg-surface-muted"
              @click="openProfileDocument"
            >
              打开
            </button>
          </div>
          <p v-if="profileDocumentDirty && profileDocumentId" class="mt-1 text-[11px] text-ink/35">
            保存后即可从角色档案直接打开这篇大纲。
          </p>
          <p v-if="legacyProfileBinding" class="mt-1 text-[11px] text-ink/40">
            当前绑定的是章节文档，已不再作为角色设定；请改选或新建一篇大纲文档。
          </p>
        </div>

        <div class="mt-5 text-[11px] font-medium tracking-wide text-ink/40">正文高亮颜色</div>
        <div class="mt-2 flex flex-wrap items-center gap-2">
          <button
            type="button"
            class="h-7 w-7 rounded-full border-2 text-[10px] transition"
            :class="color === '' ? 'border-accent text-ink' : 'border-line text-ink/40'"
            aria-label="默认颜色"
            @click="color = ''"
          >
            默认
          </button>
          <button
            v-for="item in colors"
            :key="item"
            type="button"
            class="h-7 w-7 rounded-full border-2 transition"
            :class="color === item ? 'border-ink ring-2 ring-accent/30' : 'border-transparent'"
            :style="{ backgroundColor: item }"
            :aria-label="`选择颜色 ${item}`"
            @click="color = item"
          />
          <!-- 调色板之外的颜色：复用写作设置里的 HSV 取色器，支持任意 #RRGGBB -->
          <div
            class="flex items-center gap-1.5 rounded-md border px-2 py-1 transition"
            :class="customColor ? 'border-accent/60 bg-surface-muted' : 'border-line'"
          >
            <span class="text-[10px] text-ink/45">自定义</span>
            <WriterColorPicker
              :model-value="color || defaultWriterCharacterColor"
              :presets="colors"
              :selected="customColor"
              label="自定义正文高亮颜色"
              @update:model-value="color = $event"
            />
          </div>
        </div>
        <p class="mt-1 text-[10px] text-ink/35">
          当前颜色：<span class="font-mono">{{ color || '默认' }}</span>
        </p>

        <div class="mt-5 text-[11px] font-medium tracking-wide text-ink/40">角色联动</div>
        <div class="mt-2 divide-y divide-line overflow-hidden rounded-lg border border-line">
          <button
            v-if="character"
            type="button"
            class="flex w-full items-center justify-between px-3 py-2.5 text-left transition hover:bg-surface-muted"
            @click="emit('openAppearances', character)"
          >
            <span class="text-[13px] text-ink">出场记录</span>
            <span class="flex items-center gap-1 text-[11px] text-ink/35">
              查看出场统计 <span class="text-base">›</span>
            </span>
          </button>
          <button
            v-if="character"
            type="button"
            class="flex w-full items-center justify-between px-3 py-2.5 text-left transition hover:bg-surface-muted"
            @click="emit('openRelations', character.id)"
          >
            <span class="text-[13px] text-ink">角色关系</span>
            <span class="flex items-center gap-1 text-[11px] text-ink/35">
              查看与编辑角色关系 <span class="text-base">›</span>
            </span>
          </button>
        </div>

        <div class="mt-5">
          <div class="mb-1 flex items-center justify-between">
            <span class="text-[11px] font-medium tracking-wide text-ink/40">人物简介</span>
            <span class="text-[11px] text-ink/30">支持富文本</span>
          </div>

          <div class="overflow-hidden rounded-lg border border-line bg-canvas">
            <WriterToolbar :editor="editor" :tick="tick" :enable-images="false" />
            <div class="h-48 min-h-0">
              <WriterEditor
                :key="editorKey"
                :content="introJson"
                @ready="onEditorReady"
                @update="tick += 1"
                @selection-change="tick += 1"
              />
            </div>
          </div>
          <p v-if="emptyIntro" class="mt-1 text-[11px] text-ink/30">
            简介可以为空，后续可随时补充。
          </p>
        </div>

        <p v-if="error" class="mt-3 rounded border border-danger/30 bg-danger-soft px-3 py-2 text-xs text-danger">
          {{ error }}
        </p>
      </div>

      <footer class="flex items-center justify-between gap-2 border-t border-line px-5 py-3">
        <button
          v-if="character"
          type="button"
          class="rounded px-2 py-1.5 text-xs text-danger/80 transition hover:bg-danger-soft hover:text-danger disabled:opacity-40"
          :disabled="saving"
          @click="confirmDelete"
        >
          删除角色
        </button>
        <span v-else />

        <div class="flex items-center gap-2">
          <button
            type="button"
            class="rounded-lg px-3 py-1.5 text-xs text-ink/60 transition hover:bg-surface-muted hover:text-ink disabled:opacity-40"
            :disabled="saving"
            @click="emit('close')"
          >
            取消
          </button>
          <button
            type="button"
            class="rounded-lg bg-accent px-4 py-1.5 text-xs font-medium text-on-accent transition hover:opacity-90 disabled:cursor-not-allowed disabled:opacity-50"
            :disabled="saving || !name.trim()"
            @click="submit"
          >
            {{ saving ? '保存中…' : '保存' }}
          </button>
        </div>
      </footer>
    </section>

    <div
      v-if="pickerOpen"
      class="absolute inset-0 z-10 bg-canvas/50"
      @click="pickerOpen = false"
    />

    <section
      v-if="pickerOpen"
      class="absolute left-1/2 top-1/2 z-20 flex max-h-[70%] w-[420px] -translate-x-1/2 -translate-y-1/2 flex-col overflow-hidden rounded-xl border border-line bg-surface shadow-2xl"
      role="dialog"
      aria-modal="true"
      aria-labelledby="character-profile-picker-title"
      @click.stop
    >
      <header class="flex items-center justify-between border-b border-line px-4 py-3">
        <h3 id="character-profile-picker-title" class="text-sm font-medium text-ink">
          绑定角色设定大纲
        </h3>
        <button
          type="button"
          class="rounded px-2 text-base text-ink/45 transition hover:text-ink"
          aria-label="关闭"
          @click="pickerOpen = false"
        >
          ×
        </button>
      </header>

      <div class="min-h-0 flex-1 overflow-y-auto px-3 py-2">
        <input
          v-model="documentQuery"
          type="search"
          class="mb-2 w-full rounded border border-line bg-canvas px-2.5 py-1.5 text-xs text-ink outline-none placeholder:text-ink/30 focus:border-accent"
          placeholder="搜索章节"
        />
        <p class="mb-2 px-1 text-[10px] leading-relaxed text-ink/35">
          角色设定属于大纲文档；绑定后会在大纲里归到「角色设定」，不影响章节目录。
        </p>
        <p
          v-if="legacyProfileBinding"
          class="mb-2 rounded border border-line bg-surface-muted px-2 py-1.5 text-[10px] leading-relaxed text-ink/45"
        >
          当前绑定的是章节文档，已不再是角色设定；请改选或新建一篇大纲文档。
        </p>
        <button
          type="button"
          class="flex w-full items-center justify-between rounded-lg px-3 py-2.5 text-left text-sm transition hover:bg-surface-muted"
          @click="selectDocument(null)"
        >
          <span class="text-ink/60">不绑定</span>
          <span v-if="!profileDocumentId" class="text-accent">✓</span>
        </button>
        <button
          v-for="document in filteredDocuments"
          :key="document.id"
          type="button"
          class="flex w-full items-center justify-between gap-2 rounded-lg px-3 py-2.5 text-left text-sm transition hover:bg-surface-muted"
          @click="selectDocument(document.id)"
        >
          <span class="min-w-0 flex-1 truncate text-ink/70">{{ document.title }}</span>
          <span class="shrink-0 text-[10px] text-ink/35">{{ outlineLabel(document.category) }}</span>
          <span v-if="profileDocumentId === document.id" class="shrink-0 text-accent">✓</span>
        </button>
        <div v-if="documentsLoading" class="px-3 py-3 text-center text-[11px] text-ink/35">
          正在加载大纲…
        </div>
        <div
          v-else-if="documents.length === 0"
          class="px-3 py-3 text-center text-[11px] text-ink/35"
        >
          当前作品还没有大纲文档。
        </div>
        <div
          v-else-if="filteredDocuments.length === 0"
          class="px-3 py-3 text-center text-[11px] text-ink/35"
        >
          没有匹配的大纲。
        </div>
      </div>

      <footer class="flex items-center justify-between gap-2 border-t border-line px-3 py-2.5">
        <button
          type="button"
          class="flex items-center gap-1 rounded px-2 py-1 text-xs text-accent transition hover:bg-surface-muted disabled:opacity-40"
          :disabled="creatingDocument"
          @click="createProfileDocument"
        >
          <span class="text-sm">⊕</span>
          {{ creatingDocument ? '新建中…' : '新建角色设定大纲' }}
        </button>
        <div class="flex items-center gap-2">
          <button
            v-if="canOpenProfileDocument"
            type="button"
            class="rounded px-3 py-1.5 text-xs text-accent transition hover:bg-surface-muted"
            @click="openProfileDocument"
          >
            打开大纲
          </button>
          <button
            type="button"
            class="rounded px-3 py-1.5 text-xs text-ink/55 transition hover:bg-surface-muted"
            @click="pickerOpen = false"
          >
            取消
          </button>
        </div>
      </footer>
    </section>

    <div
      v-if="groupPickerOpen"
      class="absolute inset-0 z-10 bg-canvas/50"
      @click="groupPickerOpen = false"
    />

    <section
      v-if="groupPickerOpen"
      class="absolute left-1/2 top-1/2 z-20 flex max-h-[70%] w-[420px] -translate-x-1/2 -translate-y-1/2 flex-col overflow-hidden rounded-xl border border-line bg-surface shadow-2xl"
      role="dialog"
      aria-modal="true"
      aria-labelledby="character-group-picker-title"
      @click.stop
    >
      <header class="flex items-center justify-between border-b border-line px-4 py-3">
        <h3 id="character-group-picker-title" class="text-sm font-medium text-ink">角色分组</h3>
        <button
          type="button"
          class="rounded px-2 text-base text-ink/45 transition hover:text-ink"
          aria-label="关闭"
          @click="groupPickerOpen = false"
        >
          ×
        </button>
      </header>

      <div class="min-h-0 flex-1 overflow-y-auto bg-canvas/60 px-3 py-3">
        <div class="overflow-hidden rounded-lg border border-line bg-surface">
          <button
            type="button"
            class="flex w-full items-center justify-between gap-2 px-3 py-2.5 text-left text-sm transition hover:bg-surface-muted"
            @click="selectGroup(null)"
          >
            <span class="text-ink/70">未分组</span>
            <span v-if="!groupId" class="shrink-0 text-accent">✓</span>
          </button>
          <button
            v-for="group in groups"
            :key="group.id"
            type="button"
            class="flex w-full items-center justify-between gap-2 border-t border-line/70 px-3 py-2.5 text-left text-sm transition hover:bg-surface-muted"
            @click="selectGroup(group.id)"
          >
            <span class="min-w-0 flex-1 truncate text-ink/70">{{ group.name }}</span>
            <span v-if="groupId === group.id" class="shrink-0 text-accent">✓</span>
          </button>
        </div>

        <p v-if="groups.length === 0" class="mt-2 px-1 text-[11px] text-ink/35">
          还没有分组，可以在下方新建。
        </p>

        <button
          type="button"
          class="mt-2 flex w-full items-center justify-center gap-1 rounded-lg py-2 text-xs text-accent transition hover:bg-surface-muted"
          @click="openGroupCreate"
        >
          <span class="text-sm">⊕</span>
          新建分组
        </button>

        <p
          v-if="groupError"
          class="mt-2 rounded border border-danger/30 bg-danger-soft px-2 py-1.5 text-[11px] text-danger"
        >
          {{ groupError }}
        </p>
      </div>

      <footer class="flex justify-end border-t border-line px-4 py-2.5">
        <button
          type="button"
          class="rounded border border-line px-4 py-1.5 text-xs text-ink/60 transition hover:bg-surface-muted"
          @click="groupPickerOpen = false"
        >
          取消
        </button>
      </footer>
    </section>

    <TextPromptDialog
      :open="groupPromptOpen"
      title="新建分组"
      placeholder="分组名称"
      confirm-text="创建"
      :max-length="40"
      @confirm="submitGroupCreate"
      @close="closeGroupCreate"
    />
  </div>
</template>
