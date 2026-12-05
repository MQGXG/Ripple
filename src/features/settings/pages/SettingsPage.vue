<script setup lang="ts">
import { onMounted, ref } from 'vue'
import { RouterLink } from 'vue-router'
import { Commands } from '@/services/ipc/commands'
import { invokeCommand, toIpcError } from '@/services/ipc/invoke'
import { AppInfoSchema, StorageInfoSchema, TaskSnapshotListSchema } from '@/services/ipc/schemas'
import { formatBytes } from '@/utils/format'
import Card from '@/components/ui/Card.vue'
import Button from '@/components/ui/Button.vue'
import ErrorBanner from '@/components/ui/ErrorBanner.vue'
import PageHeader from '@/components/ui/PageHeader.vue'
import { useAppearance, type ThemeMode } from '@/theme/useAppearance'
import type { Skin } from '@/theme/skins'
import type { AppInfo, StorageInfo, TaskSnapshot } from '@/types/app'

const { theme, skinId, skins, setTheme, setSkin, resetAppearance } = useAppearance()

const themeOptions: Array<{ value: ThemeMode; label: string }> = [
  { value: 'light', label: '浅色' },
  { value: 'dark', label: '深色' },
  { value: 'auto', label: '跟随系统' },
]

function skinThumbStyle(skin: Skin) {
  return skin.image ? { backgroundImage: `url("${skin.image}")` } : {}
}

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
      description="外观、应用信息、资料库位置与本地存储状态。"
    />

    <Card class="mb-4">
      <div class="flex items-center justify-between">
        <h2 class="text-sm font-medium">外观</h2>
        <Button variant="ghost" size="sm" @click="resetAppearance">恢复默认</Button>
      </div>

      <div class="mt-4">
        <p class="text-xs text-ink/50">主题</p>
        <div class="mt-2 inline-flex rounded-md border border-line p-1">
          <button
            v-for="option in themeOptions"
            :key="option.value"
            type="button"
            class="rounded px-3 py-1.5 text-xs transition"
            :class="
              theme === option.value
                ? 'bg-accent text-on-accent'
                : 'text-ink/60 hover:bg-surface-muted'
            "
            @click="setTheme(option.value)"
          >
            {{ option.label }}
          </button>
        </div>
      </div>

      <div class="mt-5">
        <p class="text-xs text-ink/50">皮肤</p>
        <div class="mt-2 grid grid-cols-2 gap-3 sm:grid-cols-4">
          <button
            v-for="skin in skins"
            :key="skin.id"
            type="button"
            class="text-left"
            @click="setSkin(skin.id)"
          >
            <div
              class="relative h-24 overflow-hidden rounded-md border bg-surface-muted bg-cover bg-center transition"
              :class="
                skinId === skin.id
                  ? 'border-accent ring-1 ring-accent'
                  : 'border-line hover:border-accent/50'
              "
              :style="skinThumbStyle(skin)"
            >
              <span
                v-if="skinId === skin.id"
                class="absolute right-2 top-2 flex h-5 w-5 items-center justify-center rounded-full bg-accent text-[11px] text-on-accent"
              >
                ✓
              </span>
            </div>
            <p class="mt-2 text-xs font-medium text-ink/70">{{ skin.name }}</p>
            <p class="mt-0.5 text-[11px] leading-4 text-ink/40">{{ skin.description }}</p>
          </button>
        </div>
      </div>

      <p class="mt-4 text-[11px] text-ink/35">自定义背景图将在后续接入；当前提供原创水墨底纹。</p>
    </Card>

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
