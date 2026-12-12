<script setup lang="ts">
import { onBeforeUnmount, onMounted, ref } from 'vue'
import { RouterLink } from 'vue-router'
import { toIpcError } from '@/services/ipc/invoke'
import { getAppInfo, getStorageInfo } from '@/features/settings/services/system'
import {
  createBackup,
  inspectBackup,
  prepareRestore,
  restartApp,
} from '@/features/settings/services/backup'
import {
  loadBackupPreferences,
  saveBackupPreferences,
  type BackupPreferences,
} from '@/features/settings/services/backupPreferences'
import { open, save } from '@/platform/dialog'
import { listTasks } from '@/features/tasks/services/tasks'
import { formatBytes } from '@/utils/format'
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
const backupBusy = ref(false)
const backupNotice = ref<string | null>(null)
const backupError = ref<string | null>(null)
const backupPreferences = ref<BackupPreferences | null>(null)
const backupIntervals = [
  { value: 5, label: '每 5 分钟' },
  { value: 10, label: '每 10 分钟' },
  { value: 30, label: '每 30 分钟' },
  { value: 60, label: '每小时' },
  { value: 1440, label: '每天' },
]

function backupTimestamp(): string {
  const date = new Date()
  const pad = (value: number) => String(value).padStart(2, '0')
  return `${date.getFullYear()}${pad(date.getMonth() + 1)}${pad(date.getDate())}-${pad(date.getHours())}${pad(date.getMinutes())}${pad(date.getSeconds())}`
}

function backupPath(filename: string): string {
  const directory =
    backupPreferences.value?.directory ?? storage.value?.backupsDir ?? ''
  return `${directory.replace(/[\\/]+$/, '')}/${filename}`
}

function formatBackupTime(value: string | null | undefined): string {
  if (!value) return '尚未备份'
  const date = new Date(value)
  return Number.isNaN(date.getTime()) ? value : date.toLocaleString('zh-CN', { hour12: false })
}

function saveBackupSettings() {
  if (backupPreferences.value) {
    saveBackupPreferences(backupPreferences.value)
  }
}

async function chooseBackupDirectory() {
  if (!backupPreferences.value) return

  const directory = await open({
    directory: true,
    multiple: false,
    title: '选择自动备份目录',
  })

  if (!directory || Array.isArray(directory)) return

  backupPreferences.value.directory = directory
  saveBackupSettings()
  backupNotice.value = `自动备份目录已改为：${directory}`
}

function markBackupCreated(at: string) {
  if (!backupPreferences.value) return
  backupPreferences.value.lastBackupAt = at
  saveBackupSettings()
}

function onBackupUpdated(event: Event) {
  const detail = (event as CustomEvent<{ lastBackupAt?: string }>).detail

  if (backupPreferences.value && detail?.lastBackupAt) {
    backupPreferences.value.lastBackupAt = detail.lastBackupAt
  }
}

async function createFullBackup() {
  if (backupBusy.value || !storage.value) return

  const path = await save({
    defaultPath: backupPath(`ripple-backup-${backupTimestamp()}.zip`),
    filters: [{ name: 'Ripple 备份', extensions: ['zip'] }],
  })

  if (!path) return

  backupBusy.value = true
  backupError.value = null
  backupNotice.value = null

  try {
    const result = await createBackup(path)
    markBackupCreated(new Date().toISOString())
    backupNotice.value = `已创建备份：${result.path}（${formatBytes(result.bytes)}，${result.files} 个文件）`
  } catch (cause) {
    backupError.value = toIpcError(cause).message
  } finally {
    backupBusy.value = false
  }
}

async function restoreFromBackup() {
  if (backupBusy.value) return

  const path = await open({
    multiple: false,
    filters: [{ name: 'Ripple 备份', extensions: ['zip'] }],
  })

  if (!path || Array.isArray(path)) return

  backupBusy.value = true
  backupError.value = null
  backupNotice.value = null

  try {
    const inspection = await inspectBackup(path)
    const confirmed = window.confirm(
      `将恢复备份：\n\n创建时间：${inspection.createdAt}\n应用版本：${inspection.appVersion}\n文件：${inspection.files} 个（${formatBytes(inspection.bytes)}）\n\n当前数据会先创建安全副本，随后应用重启。继续？`,
    )
    if (!confirmed) return

    const preparation = await prepareRestore(path)
    backupNotice.value = `备份已校验（${preparation.files} 个文件），应用即将重启完成恢复。`
    await restartApp()
  } catch (cause) {
    backupError.value = toIpcError(cause).message
  } finally {
    backupBusy.value = false
  }
}

async function load() {
  loading.value = true
  error.value = null

  try {
    const [info, storageInfo, loadedTasks] = await Promise.all([
      getAppInfo(),
      getStorageInfo(),
      listTasks(),
    ])

    appInfo.value = info
    storage.value = storageInfo
    backupPreferences.value = loadBackupPreferences(storageInfo.backupsDir)
    tasks.value = loadedTasks
  } catch (cause) {
    error.value = toIpcError(cause).message
  } finally {
    loading.value = false
  }
}

onMounted(() => {
  window.addEventListener('ripple:backup-updated', onBackupUpdated)
  void load()
})

onBeforeUnmount(() => {
  window.removeEventListener('ripple:backup-updated', onBackupUpdated)
})
</script>

<template>
  <section class="px-6 py-6 lg:px-10 lg:py-8">
    <PageHeader title="设置" description="外观、备份，以及这台设备上的资料库。" />

    <ErrorBanner :message="error" />
    <p v-if="loading" class="py-10 text-center text-sm text-ink/55">读取中…</p>

    <div v-else class="max-w-5xl space-y-10">
      <section>
        <div class="flex flex-wrap items-end justify-between gap-3 border-b border-line pb-3">
          <div>
            <h2 class="text-base font-medium">外观</h2>
            <p class="mt-1 text-xs text-ink/55">选一套顺眼的纸色，读起来更安静。</p>
          </div>
          <Button variant="ghost" size="sm" @click="resetAppearance">恢复默认</Button>
        </div>

        <div class="mt-5 grid gap-6 lg:grid-cols-[minmax(0,200px)_minmax(0,1fr)]">
          <div>
            <p class="text-xs text-ink/55">主题</p>
            <div class="mt-2 inline-flex flex-wrap rounded-md border border-line p-1">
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

          <div class="min-w-0">
            <p class="text-xs text-ink/55">皮肤</p>
            <div class="mt-2 grid grid-cols-2 gap-3 md:grid-cols-4">
              <button
                v-for="skin in skins"
                :key="skin.id"
                type="button"
                class="min-w-0 text-left"
                @click="setSkin(skin.id)"
              >
                <div
                  class="relative aspect-[4/3] overflow-hidden rounded-md border bg-surface-muted bg-cover bg-center transition"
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
                <p class="mt-2 truncate text-xs font-medium text-ink/70">{{ skin.name }}</p>
                <p class="mt-0.5 line-clamp-2 text-[11px] leading-4 text-ink/55">
                  {{ skin.description }}
                </p>
              </button>
            </div>
          </div>
        </div>
      </section>

      <section>
        <div class="flex flex-wrap items-end justify-between gap-3 border-b border-line pb-3">
          <div class="min-w-0">
            <h2 class="text-base font-medium">备份与恢复</h2>
            <p class="mt-1 text-xs leading-relaxed text-ink/55">
              完整备份包含数据库与资料库文件，恢复前会为当前数据留一份副本。
            </p>
          </div>
          <div class="flex flex-wrap gap-2">
            <Button :disabled="backupBusy || !storage" @click="createFullBackup">
              {{ backupBusy ? '处理中…' : '立即备份' }}
            </Button>
            <Button variant="ghost" :disabled="backupBusy" @click="restoreFromBackup">
              从备份恢复
            </Button>
          </div>
        </div>

        <div v-if="backupPreferences" class="mt-5 grid gap-x-10 gap-y-5 md:grid-cols-2">
          <div class="space-y-4">
            <p class="text-xs text-ink/55">自动备份</p>
            <label class="flex items-center gap-2 text-sm text-ink/70">
              <input
                v-model="backupPreferences.enabled"
                type="checkbox"
                class="accent-[var(--ripple-accent)]"
                @change="saveBackupSettings"
              />
              开启自动备份
            </label>
            <label class="block">
              <span class="text-xs text-ink/55">备份频率</span>
              <select
                v-model.number="backupPreferences.intervalMinutes"
                class="ui-field mt-1 w-full border border-line bg-canvas px-2 py-1.5 text-sm text-ink outline-none"
                @change="saveBackupSettings"
              >
                <option v-for="item in backupIntervals" :key="item.value" :value="item.value">
                  {{ item.label }}
                </option>
              </select>
            </label>
            <label class="block">
              <span class="text-xs text-ink/55">保留份数</span>
              <input
                v-model.number="backupPreferences.retention"
                type="number"
                min="1"
                max="100"
                class="ui-field mt-1 w-full border border-line bg-canvas px-2 py-1.5 text-sm text-ink outline-none"
                @change="saveBackupSettings"
              />
            </label>
          </div>

          <div class="space-y-4">
            <p class="text-xs text-ink/55">章节快照</p>
            <label class="flex items-center gap-2 text-sm text-ink/70">
              <input
                v-model="backupPreferences.chapterSnapshotsEnabled"
                type="checkbox"
                class="accent-[var(--ripple-accent)]"
                @change="saveBackupSettings"
              />
              开启章节快照
            </label>
            <label class="block">
              <span class="text-xs text-ink/55">快照频率</span>
              <select
                v-model.number="backupPreferences.chapterSnapshotIntervalMinutes"
                class="ui-field mt-1 w-full border border-line bg-canvas px-2 py-1.5 text-sm text-ink outline-none"
                @change="saveBackupSettings"
              >
                <option v-for="item in backupIntervals" :key="item.value" :value="item.value">
                  {{ item.label }}
                </option>
              </select>
            </label>
            <label class="block">
              <span class="text-xs text-ink/55">快照保留</span>
              <input
                v-model.number="backupPreferences.chapterSnapshotRetention"
                type="number"
                min="1"
                max="100"
                class="ui-field mt-1 w-full border border-line bg-canvas px-2 py-1.5 text-sm text-ink outline-none"
                @change="saveBackupSettings"
              />
            </label>
          </div>

          <div class="space-y-3 border-t border-line pt-4 md:col-span-2">
            <div class="flex flex-wrap items-center justify-between gap-3">
              <div class="min-w-0">
                <p class="text-xs text-ink/55">备份目录</p>
                <p class="mt-1 break-all text-sm text-ink/75">
                  {{ backupPreferences.directory || '未设置' }}
                </p>
              </div>
              <Button variant="ghost" size="sm" :disabled="backupBusy" @click="chooseBackupDirectory">
                修改目录
              </Button>
            </div>
            <p class="text-xs text-ink/55">
              最近备份：{{ formatBackupTime(backupPreferences.lastBackupAt) }}
            </p>
            <p class="text-xs leading-relaxed text-ink/55">
              自动备份只在应用打开时运行，关闭期间错过的会在下次打开后补跑；章节快照用于找回单章，不替代完整备份。
            </p>
          </div>
        </div>

        <p
          v-if="backupNotice"
          class="mt-4 break-all rounded border border-accent/30 bg-surface-muted px-3 py-2 text-xs text-accent"
        >
          {{ backupNotice }}
        </p>
        <div v-if="backupError" class="mt-3">
          <ErrorBanner :message="backupError" />
        </div>
      </section>

      <section>
        <div class="border-b border-line pb-3">
          <h2 class="text-base font-medium">这台设备</h2>
          <p class="mt-1 text-xs text-ink/55">应用与资料库都保存在本机。</p>
        </div>

        <div class="mt-5 grid gap-x-10 gap-y-6 lg:grid-cols-2">
          <dl v-if="appInfo" class="grid grid-cols-[auto_1fr] gap-x-4 gap-y-2 text-sm">
            <dt class="text-ink/55">名称</dt>
            <dd>{{ appInfo.name }}</dd>
            <dt class="text-ink/55">版本</dt>
            <dd>{{ appInfo.version }}</dd>
            <dt class="text-ink/55">任务</dt>
            <dd>
              {{ tasks.length }} 个
              <RouterLink to="/tasks" class="ml-2 text-accent underline">任务中心</RouterLink>
            </dd>
            <dt class="text-ink/55">书籍</dt>
            <dd v-if="storage">{{ storage.bookCount }} 本</dd>
            <dt class="text-ink/55">数据库</dt>
            <dd v-if="storage">{{ formatBytes(storage.databaseSizeBytes) }}</dd>
          </dl>

          <dl v-if="storage" class="grid grid-cols-[auto_1fr] gap-x-4 gap-y-2 text-sm">
            <dt class="text-ink/55">根目录</dt>
            <dd class="break-all">{{ storage.libraryRoot }}</dd>
            <dt class="text-ink/55">书籍</dt>
            <dd class="break-all">{{ storage.booksDir }}</dd>
            <dt class="text-ink/55">附件</dt>
            <dd class="break-all">{{ storage.attachmentsDir }}</dd>
            <dt class="text-ink/55">封面</dt>
            <dd class="break-all">{{ storage.coversDir }}</dd>
            <dt class="text-ink/55">缓存</dt>
            <dd class="break-all">{{ storage.cacheDir }}</dd>
            <dt class="text-ink/55">备份</dt>
            <dd class="break-all">{{ storage.backupsDir }}</dd>
          </dl>
        </div>
      </section>

      <p class="text-xs leading-relaxed text-ink/55">
        云同步、AI 与插件市场尚未接入，当前版本只在本机保存书籍与文档。
      </p>
    </div>
  </section>
</template>
