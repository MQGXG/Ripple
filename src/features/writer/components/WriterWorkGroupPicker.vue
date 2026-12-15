<script setup lang="ts">
import { computed, ref, watch } from 'vue'

import type { WriterWorkGroup } from '@/types/app'

const props = defineProps<{
  open: boolean
  groups: WriterWorkGroup[]
  counts?: Record<string, number>
  ungroupedCount?: number
  currentGroupId?: string | null
  saving?: boolean
  error?: string | null
}>()

const emit = defineEmits<{
  close: []
  pick: [groupId: string | null]
  create: [name: string]
}>()

const newName = ref('')
const groupQuery = ref('')

watch(
  () => props.open,
  (open) => {
    if (open) {
      newName.value = ''
      groupQuery.value = ''
    }
  },
  { immediate: true },
)

const filteredGroups = computed(() => {
  const query = groupQuery.value.trim().toLowerCase()
  if (!query) return props.groups
  return props.groups.filter((group) => group.name.toLowerCase().includes(query))
})

const trimmedName = computed(() => newName.value.trim())
const canCreate = computed(
  () =>
    trimmedName.value.length > 0 &&
    trimmedName.value.length <= 40 &&
    !props.saving,
)

function create() {
  if (!canCreate.value) return
  emit('create', trimmedName.value)
}
</script>

<template>
  <div
    v-if="open"
    class="fixed inset-0 z-50 flex items-center justify-center bg-canvas/70 px-6 backdrop-blur-sm"
    @click.self="emit('close')"
  >
    <section
      class="w-full max-w-sm rounded-lg border border-line bg-surface p-6 shadow-xl"
      role="dialog"
      aria-modal="true"
      aria-label="移动到分组"
    >
      <header class="flex items-center justify-between">
        <h2 class="text-base font-semibold text-ink">移动到分组</h2>
        <button
          type="button"
          class="rounded px-1.5 text-xl leading-none text-ink/40 transition hover:bg-surface-muted hover:text-ink"
          title="关闭"
          @click="emit('close')"
        >
          ×
        </button>
      </header>

      <label v-if="groups.length > 0" class="mt-4 block">
        <input
          v-model="groupQuery"
          type="search"
          class="h-8 w-full rounded border border-line bg-surface/70 px-2.5 text-sm text-ink outline-none placeholder:text-ink/30 focus:border-accent"
          placeholder="搜索分组"
          aria-label="搜索分组"
          :disabled="saving"
        />
      </label>

      <div class="mt-3 max-h-72 space-y-1 overflow-y-auto">
        <button
          type="button"
          class="flex w-full items-center justify-between rounded px-3 py-2 text-left text-sm transition"
          :class="
            currentGroupId == null
              ? 'bg-surface-muted text-ink'
              : 'text-ink/65 hover:bg-surface-muted hover:text-ink'
          "
          :disabled="saving"
          @click="emit('pick', null)"
        >
          <span>未分组</span>
          <span class="flex shrink-0 items-center gap-2 text-[11px] text-ink/35">
            {{ ungroupedCount ?? 0 }} 部
            <span v-if="currentGroupId == null" class="text-accent">当前</span>
          </span>
        </button>

        <button
          v-for="group in filteredGroups"
          :key="group.id"
          type="button"
          class="flex w-full items-center justify-between rounded px-3 py-2 text-left text-sm transition"
          :class="
            currentGroupId === group.id
              ? 'bg-surface-muted text-ink'
              : 'text-ink/65 hover:bg-surface-muted hover:text-ink'
          "
          :disabled="saving"
          @click="emit('pick', group.id)"
        >
          <span class="truncate">{{ group.name }}</span>
          <span class="flex shrink-0 items-center gap-2 text-[11px] text-ink/35">
            {{ counts?.[group.id] ?? 0 }} 部
            <span v-if="currentGroupId === group.id" class="text-accent">当前</span>
          </span>
        </button>
      </div>

      <p v-if="groups.length === 0" class="mt-3 text-xs text-ink/40">还没有分组。</p>
      <p v-else-if="filteredGroups.length === 0" class="mt-3 text-xs text-ink/40">
        没有匹配的分组。
      </p>

      <div class="mt-4 border-t border-line pt-3">
        <label class="block text-xs">
          <span class="flex items-center justify-between text-ink/45">
            <span>新建分组</span>
            <span class="text-[10px] text-ink/35">{{ newName.length }}/40</span>
          </span>
          <div class="mt-1 flex items-center gap-2">
            <input
              v-model="newName"
              type="text"
              maxlength="40"
              class="h-8 min-w-0 flex-1 rounded border border-line bg-surface/70 px-2.5 text-sm text-ink outline-none focus:border-accent"
              placeholder="请输入新分组名称"
              :disabled="saving"
              @keydown.enter.prevent="create"
            />
            <button
              type="button"
              class="h-8 shrink-0 rounded px-2.5 text-xs text-accent transition hover:bg-surface-muted disabled:cursor-not-allowed disabled:opacity-40"
              :disabled="!canCreate"
              @click="create"
            >
              创建
            </button>
          </div>
        </label>
      </div>

      <p v-if="error" class="mt-3 text-xs text-danger">{{ error }}</p>

      <footer class="mt-5 flex justify-end border-t border-line pt-4">
        <button
          type="button"
          class="rounded border border-line px-3 py-1.5 text-xs text-ink/60 transition hover:bg-surface-muted hover:text-ink"
          @click="emit('close')"
        >
          取消
        </button>
      </footer>
    </section>
  </div>
</template>
