<script setup lang="ts">
import { ref } from 'vue'
import {
  createBookGroup,
  deleteBookGroup,
  renameBookGroup,
} from '@/features/library/services/bookGroups'
import { toIpcError } from '@/services/ipc/invoke'
import type { BookGroup } from '@/types/app'

defineProps<{
  groups: BookGroup[]
}>()

const emit = defineEmits<{
  close: []
  changed: []
}>()

const newName = ref('')
const editingId = ref<string | null>(null)
const editingName = ref('')
const busy = ref(false)
const error = ref<string | null>(null)

async function run(action: () => Promise<void>) {
  if (busy.value) return

  busy.value = true
  error.value = null

  try {
    await action()
    emit('changed')
  } catch (cause) {
    error.value = toIpcError(cause).message
  } finally {
    busy.value = false
  }
}

function create() {
  void run(async () => {
    await createBookGroup(newName.value)
    newName.value = ''
  })
}

function startRename(group: BookGroup) {
  editingId.value = group.id
  editingName.value = group.name
}

function saveRename() {
  const id = editingId.value

  if (!id) return

  void run(async () => {
    await renameBookGroup(id, editingName.value)
    editingId.value = null
    editingName.value = ''
  })
}

function remove(group: BookGroup) {
  if (!window.confirm(`删除分组「${group.name}」？书籍会回到未分组。`)) return

  void run(async () => {
    await deleteBookGroup(group.id)
  })
}
</script>

<template>
  <div
    class="fixed inset-0 z-50 flex items-center justify-center bg-canvas/80 p-4 backdrop-blur-sm"
    role="dialog"
    aria-modal="true"
    aria-label="管理分组"
    @click.self="emit('close')"
  >
    <section
      class="flex max-h-[80vh] w-full max-w-xl flex-col overflow-hidden rounded-2xl border border-line bg-canvas shadow-2xl"
    >
      <header class="flex items-center justify-between gap-3 border-b border-line px-5 py-3">
        <h2 class="text-sm font-medium">管理分组</h2>
        <button
          type="button"
          class="flex h-8 w-8 items-center justify-center rounded-full text-ink/45 transition hover:bg-surface-muted hover:text-ink"
          aria-label="关闭管理分组"
          @click="emit('close')"
        >
          <svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.8" class="h-4 w-4">
            <path d="M6 6l12 12M18 6 6 18" />
          </svg>
        </button>
      </header>

      <div class="min-h-0 flex-1 overflow-y-auto p-5">
        <p v-if="error" class="mb-3 rounded-md border border-danger-border bg-danger-soft px-3 py-2 text-xs text-danger">
          {{ error }}
        </p>

        <p v-if="groups.length === 0" class="py-10 text-center text-sm text-ink/40">
          暂无自定义分组
        </p>

        <ul v-else class="space-y-2">
          <li
            v-for="group in groups"
            :key="group.id"
            class="flex items-center gap-2 rounded-lg border border-line px-3 py-2"
          >
            <template v-if="editingId === group.id">
              <input
                v-model="editingName"
                class="min-w-0 flex-1 rounded-md border border-line bg-canvas px-2 py-1 text-sm outline-none focus:border-accent"
                maxlength="40"
                @keydown.enter.prevent="saveRename"
              />
              <button
                type="button"
                class="rounded-md bg-accent px-2 py-1 text-xs text-on-accent"
                :disabled="busy"
                @click="saveRename"
              >
                保存
              </button>
              <button
                type="button"
                class="rounded-md border border-line px-2 py-1 text-xs text-ink/55"
                :disabled="busy"
                @click="editingId = null"
              >
                取消
              </button>
            </template>
            <template v-else>
              <span class="min-w-0 flex-1 truncate text-sm text-ink/80">{{ group.name }}</span>
              <span class="shrink-0 text-xs text-ink/35">{{ group.bookCount }} 本</span>
              <button
                type="button"
                class="rounded-md px-2 py-1 text-xs text-ink/50 transition hover:bg-surface-muted hover:text-ink"
                :disabled="busy"
                @click="startRename(group)"
              >
                重命名
              </button>
              <button
                type="button"
                class="rounded-md px-2 py-1 text-xs text-danger transition hover:bg-danger-soft"
                :disabled="busy"
                @click="remove(group)"
              >
                删除
              </button>
            </template>
          </li>
        </ul>
      </div>

      <footer class="flex items-center gap-2 border-t border-line px-5 py-3">
        <input
          v-model="newName"
          class="min-w-0 flex-1 rounded-md border border-line bg-canvas px-3 py-1.5 text-sm outline-none focus:border-accent"
          placeholder="新分组名称"
          maxlength="40"
          @keydown.enter.prevent="create"
        />
        <button
          type="button"
          class="rounded-md bg-accent px-3 py-1.5 text-xs font-medium text-on-accent disabled:opacity-50"
          :disabled="busy || newName.trim().length === 0"
          @click="create"
        >
          新建分组
        </button>
        <button
          type="button"
          class="rounded-md border border-line px-3 py-1.5 text-xs text-ink/60"
          @click="emit('close')"
        >
          关闭
        </button>
      </footer>
    </section>
  </div>
</template>
