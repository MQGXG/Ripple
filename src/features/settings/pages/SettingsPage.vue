<script setup lang="ts">
import { onMounted, ref } from 'vue'
import { RouterLink } from 'vue-router'
import { Commands } from '@/services/ipc/commands'
import { invokeCommand, toIpcError } from '@/services/ipc/invoke'
import { AppInfoSchema, StorageInfoSchema, TaskSnapshotListSchema } from '@/services/ipc/schemas'
import { formatBytes } from '@/utils/format'
import Card from '@/components/ui/Card.vue'
import ErrorBanner from '@/components/ui/ErrorBanner.vue'
import PageHeader from '@/components/ui/PageHeader.vue'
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
    <PageHeader
      eyebrow="SETTINGS"
      title="设置"
      description="应用信息、资料库位置与本地存储状态。"
    />

    <ErrorBanner :message="error" />

    <p v-if="loading" class="py-10 text-center text-sm text-ink/45">读取中…</p>

    <div v-else class="space-y-4">
      <div class="grid gap-4 lg:grid-cols-2">
        <Card>
          <h2 class="text-sm font-medium">应用</h2>
          <dl v-if="appInfo" class="mt-3 grid grid-cols-[auto_1fr] gap-x-4 gap-y-2 text-sm">
            <dt class="text-ink/50">名称</dt>
            <dd>{{ appInfo.name }}</dd>
            <dt class="text-ink/50">版本</dt>
            <dd>{{ appInfo.version }}</dd>
            <dt class="text-ink/50">任务</dt>
            <dd>
              {{ tasks.length }} 个
              <RouterLink to="/tasks" class="ml-2 text-accent underline">任务中心</RouterLink>
            </dd>
          </dl>
        </Card>

        <Card>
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
        </Card>
      </div>

      <Card>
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
      </Card>

      <p class="px-1 text-xs leading-relaxed text-ink/35">
        V1 为纯本地应用，书籍与文档保存在本机资料库中。云同步、AI 与插件市场仅预留接口。
      </p>
    </div>
  </section>
</template>
