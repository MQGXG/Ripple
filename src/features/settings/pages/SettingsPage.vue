<script setup lang="ts">
import { onMounted, ref } from 'vue'
import { RouterLink } from 'vue-router'
import { Commands } from '@/services/ipc/commands'
import { invokeCommand, toIpcError } from '@/services/ipc/invoke'
import { AppInfoSchema, StorageInfoSchema, TaskSnapshotListSchema } from '@/services/ipc/schemas'
import { formatBytes } from '@/utils/format'
import type { AppInfo, StorageInfo, TaskSnapshot } from '@/types/app'

const appInfo = ref<AppInfo | null>(null)
const storage = ref<StorageInfo | null>(null)
const tasks = ref<TaskSnapshot[]>([])
const loading = ref(false)
const error = ref<string | null>(null)

async function load() {
  loading.value = true
  error.value = null

  try {
    const [rawAppInfo, rawStorage, rawTasks] = await Promise.all([
      invokeCommand<unknown>(Commands.systemGetAppInfo),
      invokeCommand<unknown>(Commands.systemGetStorageInfo),
      invokeCommand<unknown>(Commands.tasksList),
    ])

    appInfo.value = AppInfoSchema.parse(rawAppInfo)
    storage.value = StorageInfoSchema.parse(rawStorage)
    tasks.value = TaskSnapshotListSchema.parse(rawTasks)
  } catch (cause) {
    error.value = toIpcError(cause).message
  } finally {
    loading.value = false
  }
}

onMounted(load)
</script>

<template>
  <section class="px-10 py-8">
    <header class="mb-8">
      <p class="text-xs tracking-[0.2em] text-teal/80">SETTINGS</p>
      <h1 class="mt-2 text-3xl font-semibold">设置</h1>
      <p class="mt-2 max-w-xl text-sm text-ink/60">应用信息、资料库位置与本地存储状态。</p>
    </header>

    <p
      v-if="error"
      class="mb-4 rounded-md border border-red-200 bg-red-50 px-4 py-3 text-sm text-red-700"
    >
      {{ error }}
    </p>

    <p v-if="loading" class="py-10 text-center text-sm text-ink/45">读取中…</p>

    <div v-else class="space-y-4">
      <div class="grid gap-4 lg:grid-cols-2">
        <div class="rounded-lg border border-stone/60 bg-white/60 p-5">
          <h2 class="text-sm font-medium">应用</h2>
          <dl v-if="appInfo" class="mt-3 grid grid-cols-[auto_1fr] gap-x-4 gap-y-2 text-sm">
            <dt class="text-ink/50">名称</dt>
            <dd>{{ appInfo.name }}</dd>
            <dt class="text-ink/50">版本</dt>
            <dd>{{ appInfo.version }}</dd>
            <dt class="text-ink/50">任务</dt>
            <dd>
              {{ tasks.length }} 个
              <RouterLink to="/tasks" class="ml-2 text-teal underline">任务中心</RouterLink>
            </dd>
          </dl>
        </div>

        <div class="rounded-lg border border-stone/60 bg-white/60 p-5">
          <h2 class="text-sm font-medium">资料库</h2>
          <dl v-if="storage" class="mt-3 grid grid-cols-[auto_1fr] gap-x-4 gap-y-2 text-sm">
            <dt class="text-ink/50">根目录</dt>
            <dd class="break-all">{{ storage.libraryRoot }}</dd>
            <dt class="text-ink/50">数据库</dt>
            <dd class="break-all">{{ storage.databasePath }}</dd>
            <dt class="text-ink/50">大小</dt>
            <dd>{{ formatBytes(storage.databaseSizeBytes) }}</dd>
            <dt class="text-ink/50">书籍</dt>
            <dd>{{ storage.bookCount }} 本</dd>
          </dl>
        </div>
      </div>

      <div class="rounded-lg border border-stone/60 bg-white/60 p-5">
        <h2 class="text-sm font-medium">目录结构</h2>
        <dl v-if="storage" class="mt-3 grid grid-cols-[auto_1fr] gap-x-4 gap-y-2 text-sm">
          <dt class="text-ink/50">书籍</dt>
          <dd class="break-all">{{ storage.booksDir }}</dd>
          <dt class="text-ink/50">附件</dt>
          <dd class="break-all">{{ storage.attachmentsDir }}</dd>
          <dt class="text-ink/50">封面</dt>
          <dd class="break-all">{{ storage.coversDir }}</dd>
          <dt class="text-ink/50">缓存</dt>
          <dd class="break-all">{{ storage.cacheDir }}</dd>
          <dt class="text-ink/50">备份</dt>
          <dd class="break-all">{{ storage.backupsDir }}</dd>
        </dl>
      </div>

      <p class="px-1 text-xs leading-relaxed text-ink/35">
        V1 为纯本地应用，书籍与文档保存在本机资料库中。云同步、AI 与插件市场仅预留接口。
      </p>
    </div>
  </section>
</template>
