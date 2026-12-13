<script setup lang="ts">
import { computed, onBeforeUnmount, onMounted, ref } from 'vue'
import { RouterLink } from 'vue-router'
import { notify } from '@/composables/useNotice'
import { toIpcError } from '@/services/ipc/invoke'
import {
  getAppInfo,
  getStorageInfo,
  migrateLibrary,
  migrateSystem,
  openStorageLocation,
  type StorageLocationKind,
} from '@/features/settings/services/system'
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
import {
  BACKGROUND_STRENGTH_RANGE,
  useAppearance,
  type ThemeMode,
} from '@/theme/useAppearance'
import { CUSTOM_SKIN_ID, type Skin } from '@/theme/skins'
import type { AppInfo, StorageInfo, TaskSnapshot } from '@/types/app'

const {
  theme,
  skinId,
  skins,
  backgroundStrength,
  customBackgroundPath,
  customBackgroundUrl,
  setTheme,
  setSkin,
  setBackgroundStrength,
  chooseCustomBackground,
  clearCustomBackground,
  resetAppearance,
} = useAppearance()

const themeOptions: Array<{ value: ThemeMode; label: string }> = [
  { value: 'light', label: '浅色' },
  { value: 'dark', label: '深色' },
  { value: 'auto', label: '跟随系统' },
]

type SettingsTab = 'appearance' | 'data' | 'backup' | 'about'

const tabs: Array<{ value: SettingsTab; label: string; description: string }> = [
  { value: 'appearance', label: '外观', description: '主题、皮肤与整体背景。' },
  { value: 'backup', label: '备份与恢复', description: '整包备份、自动备份与章节快照。' },
  { value: 'data', label: '数据与存储', description: '数据库、资料库目录与占用。' },
  { value: 'about', label: '关于本机', description: '版本、任务与本地数据说明。' },
]

const tab = ref<SettingsTab>('appearance')

function skinThumbStyle(skin: Skin) {
  return skin.image ? { backgroundImage: `url("${skin.image}")` } : {}
}

function backgroundThumbStyle() {
  return customBackgroundUrl.value
    ? { backgroundImage: `url("${customBackgroundUrl.value}")` }
    : {}
}

const appearanceBusy = ref(false)
const appearanceError = ref<string | null>(null)

function runAppearance(action: () => Promise<unknown>) {
  appearanceError.value = null
  appearanceBusy.value = true
  void action()
    .catch((cause) => {
      appearanceError.value = toIpcError(cause).message
    })
    .finally(() => {
      appearanceBusy.value = false
    })
}

function selectSkin(skin: Skin) {
  if (skin.id === CUSTOM_SKIN_ID && !customBackgroundPath.value) {
    chooseBackground()
    return
  }

  setSkin(skin.id)
}

function chooseBackground() {
  runAppearance(chooseCustomBackground)
}

function removeBackground() {
  runAppearance(clearCustomBackground)
}

function resetAllAppearance() {
  runAppearance(resetAppearance)
}

const appInfo = ref<AppInfo | null>(null)
const storage = ref<StorageInfo | null>(null)
const tasks = ref<TaskSnapshot[]>([])

interface StoragePathEntry {
  kind: StorageLocationKind
  label: string
  description: string
  path: string
  sizeBytes?: number
}

const librarySizeBytes = computed(() => {
  const value = storage.value

  if (!value) return 0

  return (
    value.booksSizeBytes +
    value.attachmentsSizeBytes +
    value.coversSizeBytes +
    value.backgroundsSizeBytes +
    value.fontsSizeBytes +
    value.soundsSizeBytes +
    value.exportsSizeBytes
  )
})

const libraryPaths = computed<StoragePathEntry[]>(() => {
  const value = storage.value

  if (!value) return []

  return [
    {
      kind: 'books',
      label: '书籍原文',
      description: 'EPUB / PDF / TXT / Markdown 托管文件',
      path: value.booksDir,
      sizeBytes: value.booksSizeBytes,
    },
    {
      kind: 'attachments',
      label: '附件与正文图片',
      description: '文档图片、导入图片与通用附件',
      path: value.attachmentsDir,
      sizeBytes: value.attachmentsSizeBytes,
    },
    {
      kind: 'covers',
      label: '封面',
      description: '书籍封面与作品封面',
      path: value.coversDir,
      sizeBytes: value.coversSizeBytes,
    },
    {
      kind: 'backgrounds',
      label: '背景图',
      description: '阅读背景与应用整体背景',
      path: value.backgroundsDir,
      sizeBytes: value.backgroundsSizeBytes,
    },
    {
      kind: 'fonts',
      label: '导入字体',
      description: '写作设置中导入的 TTF / OTF 字体',
      path: value.fontsDir,
      sizeBytes: value.fontsSizeBytes,
    },
    {
      kind: 'sounds',
      label: '导入音效',
      description: '码字音效与本地音频',
      path: value.soundsDir,
      sizeBytes: value.soundsSizeBytes,
    },
    {
      kind: 'exports',
      label: '导出中间文件',
      description: '导出过程产生的临时文件',
      path: value.exportsDir,
      sizeBytes: value.exportsSizeBytes,
    },
  ]
})

const systemPaths = computed<StoragePathEntry[]>(() => {
  const value = storage.value

  if (!value) return []

  return [
    {
      kind: 'system-root',
      label: '系统数据根目录',
      description: '数据库、缓存、备份与日志的父目录',
      path: value.systemRoot,
    },
    {
      kind: 'data-root',
      label: '应用数据根目录',
      description: '启动指针与资料库默认位置所在目录',
      path: value.dataRoot,
    },
    {
      kind: 'database',
      label: '数据库',
      description: 'SQLite 主数据库文件',
      path: value.databasePath,
      sizeBytes: value.databaseSizeBytes,
    },
    {
      kind: 'cache',
      label: '缓存',
      description: '缩略图与阅读缓存，可安全重建',
      path: value.cacheDir,
      sizeBytes: value.cacheSizeBytes,
    },
    {
      kind: 'backups',
      label: '备份',
      description: '完整备份、自动备份与章节快照',
      path: value.backupsDir,
      sizeBytes: value.backupsSizeBytes,
    },
    {
      kind: 'logs',
      label: '日志',
      description: '运行日志与错误诊断',
      path: value.logsDir,
      sizeBytes: value.logsSizeBytes,
    },
    {
      kind: 'import-sessions',
      label: '导入临时文件',
      description: '写作导入会话，启动时会清理过期目录',
      path: value.importSessionsDir,
      sizeBytes: value.importSessionsSizeBytes,
    },
  ]
})

const storageBusyKind = ref<StorageLocationKind | null>(null)
const storageError = ref<string | null>(null)
const copiedPath = ref<string | null>(null)
const migrationBusy = ref(false)
const migrationError = ref<string | null>(null)
const LOW_DISK_BYTES = 2 * 1024 * 1024 * 1024

const lowDiskWarning = computed(() => {
  const value = storage.value

  if (!value) return null

  const warnings: string[] = []

  if (value.systemDiskFreeBytes !== null && value.systemDiskFreeBytes < LOW_DISK_BYTES) {
    warnings.push(
      `系统数据盘仅剩 ${formatBytes(value.systemDiskFreeBytes)}，建议迁移系统数据位置或清理缓存、日志。`,
    )
  }

  if (value.libraryDiskFreeBytes !== null && value.libraryDiskFreeBytes < LOW_DISK_BYTES) {
    warnings.push(
      `资料库盘仅剩 ${formatBytes(value.libraryDiskFreeBytes)}，建议迁移资料库或清理导出文件。`,
    )
  }

  return warnings.length > 0 ? warnings.join(' ') : null
})

async function openPath(kind: StorageLocationKind) {
  storageError.value = null
  storageBusyKind.value = kind

  try {
    await openStorageLocation(kind)
  } catch (cause) {
    storageError.value = toIpcError(cause).message
  } finally {
    storageBusyKind.value = null
  }
}

async function copyPath(path: string) {
  try {
    await navigator.clipboard.writeText(path)
    copiedPath.value = path
    window.setTimeout(() => {
      if (copiedPath.value === path) copiedPath.value = null
    }, 1500)
  } catch {
    storageError.value = '复制失败，请手动选择路径文本。'
  }
}

async function migrateStorage() {
  if (!storage.value || migrationBusy.value) return

  const target = await open({
    directory: true,
    multiple: false,
    title: '选择新的资料库目录',
  })

  if (!target || Array.isArray(target)) return

  const confirmed = window.confirm(
    `将把当前资料库复制到：\n\n${target}\n\n` +
      '目标目录必须为空。\n' +
      '数据库、缓存、备份、日志与导入临时文件不会移动。\n' +
      '迁移期间请避免导入、删除书籍或写入图片；资料库变化会导致迁移失败并要求重试。\n' +
      '迁移完成后应用会重启。\n\n继续？',
  )

  if (!confirmed) return

  const removeSource = window.confirm(
    '迁移成功后是否删除原资料库？\n\n' +
      '确定：应用重启后自动删除旧资料库，原路径不再保留副本。\n' +
      '取消：保留旧资料库作为安全副本。',
  )

  migrationBusy.value = true
  notify.dismissByKey('settings-migration')
  migrationError.value = null

  try {
    const result = await migrateLibrary(target, removeSource)
    const cleanupText = result.sourceRemovalScheduled
      ? '原资料库将在重启后删除。'
      : '原资料库已保留。'
    notify.success(
      `资料库已复制到 ${result.targetPath}（${result.files} 个文件，${formatBytes(result.bytes)}），${cleanupText}正在重启…`,
      { duration: 0, key: 'settings-migration' },
    )

    try {
      await restartApp()
    } catch {
      migrationError.value = '资料库已复制完成，请手动重启应用以使用新位置。'
    }
  } catch (cause) {
    migrationError.value = toIpcError(cause).message
  } finally {
    migrationBusy.value = false
  }
}

async function migrateSystemStorage() {
  if (!storage.value || migrationBusy.value) return

  const target = await open({
    directory: true,
    multiple: false,
    title: '选择新的系统数据目录',
  })

  if (!target || Array.isArray(target)) return

  const confirmed = window.confirm(
    `将把 SQLite 数据库与备份迁移到：\n\n${target}\n\n` +
      '目标目录必须为空。\n' +
      '缓存、日志与导入临时文件不会复制，会在新位置重新创建。\n' +
      '资料库位置不会改变。\n' +
      '迁移期间请避免继续写作或导入；数据库快照之后的写入不会进入新库。\n' +
      '迁移完成后应用会重启。\n\n继续？',
  )

  if (!confirmed) return

  const removeSource = window.confirm(
    '迁移成功后是否删除旧的系统数据？\n\n' +
      '确定：应用重启后自动删除旧数据库、缓存、备份与日志，旧资料库不会删除。\n' +
      '取消：保留旧系统数据作为安全副本。',
  )

  migrationBusy.value = true
  notify.dismissByKey('settings-migration')
  migrationError.value = null

  try {
    const result = await migrateSystem(target, removeSource)
    const cleanupText = result.sourceRemovalScheduled
      ? '旧系统数据将在重启后删除。'
      : '旧系统数据已保留。'
    notify.success(
      `数据库与备份已迁移到 ${result.targetPath}` +
        `（数据库 ${formatBytes(result.databaseBytes)}，备份 ${result.backupFiles} 个文件 / ${formatBytes(result.backupBytes)}），` +
        `${cleanupText}正在重启…`,
      { duration: 0, key: 'settings-migration' },
    )

    try {
      await restartApp()
    } catch {
      migrationError.value = '系统数据已迁移完成，请手动重启应用以使用新位置。'
    }
  } catch (cause) {
    migrationError.value = toIpcError(cause).message
  } finally {
    migrationBusy.value = false
  }
}

const loading = ref(false)
const error = ref<string | null>(null)
const backupBusy = ref(false)
const backupError = ref<string | null>(null)
const backupPreferences = ref<BackupPreferences | null>(null)
const lastBackupLabel = computed(() =>
  formatBackupTime(backupPreferences.value?.lastBackupAt),
)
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
  notify.success(`自动备份目录已改为：${directory}`, {
    duration: 4000,
    key: 'settings-backup',
  })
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
  notify.dismissByKey('settings-backup')

  try {
    const result = await createBackup(path)
    markBackupCreated(new Date().toISOString())
    notify.success(
      `已创建备份：${result.path}（${formatBytes(result.bytes)}，${result.files} 个文件）`,
      { duration: 6000, key: 'settings-backup' },
    )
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
  notify.dismissByKey('settings-backup')

  try {
    const inspection = await inspectBackup(path)
    const confirmed = window.confirm(
      `将恢复备份：\n\n创建时间：${inspection.createdAt}\n应用版本：${inspection.appVersion}\n文件：${inspection.files} 个（${formatBytes(inspection.bytes)}）\n\n当前数据会先创建安全副本，随后应用重启。继续？`,
    )
    if (!confirmed) return

    const preparation = await prepareRestore(path)
    notify.success(`备份已校验（${preparation.files} 个文件），应用即将重启完成恢复。`, {
      duration: 0,
      key: 'settings-backup',
    })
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
    <PageHeader title="设置" description="外观、数据、备份，以及这台设备上的资料库。" />

    <nav
      class="flex flex-wrap items-center border-b border-line"
      role="tablist"
      aria-label="设置分类"
    >
      <button
        v-for="item in tabs"
        :id="`settings-tab-${item.value}`"
        :key="item.value"
        type="button"
        role="tab"
        :aria-selected="tab === item.value"
        :aria-controls="`settings-panel-${item.value}`"
        :title="item.description"
        class="relative px-4 py-2.5 text-sm transition"
        :class="tab === item.value ? 'text-ink' : 'text-ink/45 hover:text-ink/75'"
        @click="tab = item.value"
      >
        {{ item.label }}
        <span
          v-if="tab === item.value"
          class="absolute inset-x-3 -bottom-px h-0.5 rounded-full bg-accent"
        />
      </button>
    </nav>

    <ErrorBanner :message="error" />
    <p v-if="loading" class="py-10 text-center text-sm text-ink/55">读取中…</p>

    <div v-else class="max-w-5xl pt-6">
      <section
        v-show="tab === 'appearance'"
        id="settings-panel-appearance"
        role="tabpanel"
        aria-labelledby="settings-tab-appearance"
      >
        <div class="flex flex-wrap items-end justify-between gap-3 border-b border-line pb-3">
          <div>
            <h2 class="text-base font-medium">外观</h2>
            <p class="mt-1 text-xs text-ink/55">选一套顺眼的纸色，读起来更安静。</p>
          </div>
          <Button variant="ghost" size="sm" @click="resetAllAppearance">恢复默认</Button>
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
            <div class="mt-2 grid grid-cols-2 gap-3 md:grid-cols-5">
              <button
                v-for="skin in skins"
                :key="skin.id"
                type="button"
                class="flex min-w-0 flex-col text-left"
                @click="selectSkin(skin)"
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
                    v-if="skin.id === CUSTOM_SKIN_ID && !skin.image"
                    class="absolute inset-0 flex items-center justify-center text-[11px] text-ink/45"
                  >
                    ＋ 选择图片
                  </span>
                  <span
                    v-if="skinId === skin.id"
                    class="absolute right-2 top-2 flex h-5 w-5 items-center justify-center rounded-full bg-accent text-[11px] text-on-accent"
                  >
                    ✓
                  </span>
                </div>
                <p class="mt-2 truncate text-xs font-medium text-ink/70">{{ skin.name }}</p>
                <p class="mt-0.5 line-clamp-2 min-h-8 text-[11px] leading-4 text-ink/55">
                  {{ skin.description }}
                </p>
              </button>
            </div>

            <div
              v-if="customBackgroundPath"
              class="mt-3 flex flex-wrap items-center justify-between gap-2 rounded-md border border-line/70 bg-surface/60 px-3 py-2"
            >
              <div class="flex min-w-0 items-center gap-2">
                <span
                  class="h-9 w-12 shrink-0 rounded border border-line bg-surface-muted bg-cover bg-center"
                  :style="backgroundThumbStyle()"
                ></span>
                <div class="min-w-0">
                  <p class="text-xs text-ink/70">自定义背景</p>
                  <p class="truncate text-[11px] text-ink/45">
                    已应用到整个应用，浓度可在下方调节。
                  </p>
                </div>
              </div>
              <div class="flex shrink-0 items-center gap-1">
                <Button
                  v-if="skinId !== CUSTOM_SKIN_ID"
                  variant="secondary"
                  size="xs"
                  :disabled="appearanceBusy"
                  @click="setSkin(CUSTOM_SKIN_ID)"
                >
                  使用
                </Button>
                <Button
                  variant="ghost"
                  size="xs"
                  :disabled="appearanceBusy"
                  @click="chooseBackground"
                >
                  更换
                </Button>
                <Button
                  variant="ghost"
                  size="xs"
                  :disabled="appearanceBusy"
                  @click="removeBackground"
                >
                  移除
                </Button>
              </div>
            </div>
            <p v-if="appearanceError" class="mt-2 text-[11px] leading-5 text-danger">
              {{ appearanceError }}
            </p>
          </div>
        </div>

        <div v-if="skinId === CUSTOM_SKIN_ID && customBackgroundPath" class="mt-6 max-w-md">
          <div class="mb-1 flex items-center justify-between text-xs">
            <span class="text-ink/60">背景浓度</span>
            <span class="text-ink/45">{{ backgroundStrength }}%</span>
          </div>
          <input
            type="range"
            :min="BACKGROUND_STRENGTH_RANGE.min"
            :max="BACKGROUND_STRENGTH_RANGE.max"
            :step="BACKGROUND_STRENGTH_RANGE.step"
            :value="backgroundStrength"
            class="h-1.5 w-full cursor-pointer appearance-none rounded-full bg-line accent-accent"
            aria-label="自定义背景浓度"
            @input="
              setBackgroundStrength(Number(($event.target as HTMLInputElement).value))
            "
          />
          <p class="mt-2 text-[11px] leading-5 text-ink/45">
            数值越大，背景图越清晰。只作用于自定义背景图；预设皮肤保持原有纸纹浓度。
          </p>
        </div>

        <div class="mt-6 border-t border-line pt-4">
          <p class="text-xs text-ink/55">跟随与独立</p>
          <p class="mt-2 max-w-2xl text-[11px] leading-5 text-ink/50">
            这套主题与背景作用于应用外壳，左侧栏始终跟随它。码字台与阅读器各有自己的外观分类，可在「跟随设置 · 外观」和「独立」之间二选一：跟随时主题色、浮层、侧边栏与背景图四项都取这一套，本页不再单独配色；独立时四项都归本页，可逐项自定义配色、浮层与侧边栏颜色，以及两者的不透明度（0%–100%，0% 时只剩文字与边框）。入口在写作设置「更多 → 外观」与阅读设置「Aa → 配色」。背景图也各自独立：阅读器在「Aa → 背景」选图，码字台在写作设置「更多 → 背景图」按明暗侧选图，都不影响应用外壳；跟随设置 · 外观时两页直接使用应用背景图，遮罩与上方「背景浓度」同源；数值越大图越清晰，正文仍用应用主题色。
          </p>
        </div>
      </section>

      <section
        v-show="tab === 'backup'"
        id="settings-panel-backup"
        role="tabpanel"
        aria-labelledby="settings-tab-backup"
      >
        <div class="flex flex-wrap items-end justify-between gap-3 border-b border-line pb-3">
          <div class="min-w-0">
            <h2 class="text-base font-medium">备份与恢复</h2>
            <p class="mt-1 text-xs leading-relaxed text-ink/55">
              完整备份包含数据库与资料库文件（不含导入字体），恢复前会为当前数据留一份副本。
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

        <div v-if="backupError" class="mt-3">
          <ErrorBanner :message="backupError" />
        </div>
      </section>

      <section
        v-show="tab === 'data'"
        id="settings-panel-data"
        role="tabpanel"
        aria-labelledby="settings-tab-data"
      >
        <div class="border-b border-line pb-3">
          <h2 class="text-base font-medium">数据与存储</h2>
          <p class="mt-1 text-xs text-ink/55">
            数据库与资料库都保存在本机，所有托管路径都限制在资料库根目录内。
          </p>
        </div>

        <div v-if="storage" class="mt-5 space-y-5">
          <div class="grid gap-3 sm:grid-cols-2 xl:grid-cols-4">
            <div class="rounded-xl border border-line/70 bg-surface/60 p-4">
              <p class="text-[11px] tracking-wide text-ink/45">资料库</p>
              <p class="ui-numeric mt-1 text-xl font-medium text-ink/80">
                {{ formatBytes(librarySizeBytes) }}
              </p>
              <p class="mt-1 text-[11px] text-ink/45">
                {{ storage.bookCount }} 本书 · 不含数据库与备份
              </p>
              <div class="mt-3 flex flex-wrap items-center gap-1">
                <Button
                  variant="ghost"
                  size="xs"
                  :disabled="storageBusyKind === 'library'"
                  @click="openPath('library')"
                >
                  打开资料库
                </Button>
                <Button
                  variant="ghost"
                  size="xs"
                  :disabled="migrationBusy"
                  @click="migrateStorage"
                >
                  {{ migrationBusy ? '迁移中…' : '更改位置' }}
                </Button>
              </div>
            </div>

            <div class="rounded-xl border border-line/70 bg-surface/60 p-4">
              <p class="text-[11px] tracking-wide text-ink/45">数据库</p>
              <p class="ui-numeric mt-1 text-xl font-medium text-ink/80">
                {{ formatBytes(storage.databaseSizeBytes) }}
              </p>
              <p class="mt-1 text-[11px] text-ink/45">SQLite 主数据库</p>
              <Button
                class="mt-3"
                variant="ghost"
                size="xs"
                :disabled="storageBusyKind === 'database'"
                @click="openPath('database')"
              >
                打开位置
              </Button>
            </div>

            <div class="rounded-xl border border-line/70 bg-surface/60 p-4">
              <p class="text-[11px] tracking-wide text-ink/45">备份</p>
              <p class="ui-numeric mt-1 text-xl font-medium text-ink/80">
                {{ formatBytes(storage.backupsSizeBytes) }}
              </p>
              <p class="mt-1 text-[11px] text-ink/45">{{ lastBackupLabel }}</p>
              <Button
                class="mt-3"
                variant="ghost"
                size="xs"
                :disabled="storageBusyKind === 'backups'"
                @click="openPath('backups')"
              >
                打开备份目录
              </Button>
            </div>

            <div class="rounded-xl border border-line/70 bg-surface/60 p-4">
              <p class="text-[11px] tracking-wide text-ink/45">磁盘空间</p>
              <div class="mt-1 space-y-1 text-xs">
                <div class="flex items-center justify-between gap-2">
                  <span class="text-ink/45">系统数据盘</span>
                  <span class="ui-numeric text-ink/75">
                    {{
                      storage.systemDiskFreeBytes === null
                        ? '未知'
                        : `${formatBytes(storage.systemDiskFreeBytes)} 可用`
                    }}
                  </span>
                </div>
                <div class="flex items-center justify-between gap-2">
                  <span class="text-ink/45">资料库盘</span>
                  <span class="ui-numeric text-ink/75">
                    {{
                      storage.libraryDiskFreeBytes === null
                        ? '未知'
                        : `${formatBytes(storage.libraryDiskFreeBytes)} 可用`
                    }}
                  </span>
                </div>
              </div>
              <Button
                class="mt-3"
                variant="ghost"
                size="xs"
                :disabled="storageBusyKind === 'system-root'"
                @click="openPath('system-root')"
              >
                打开系统数据
              </Button>
            </div>
          </div>

          <p
            v-if="lowDiskWarning"
            class="rounded-md border border-danger-border bg-danger-soft px-3 py-2 text-xs leading-5 text-danger"
          >
            {{ lowDiskWarning }}
          </p>
          <p v-if="storageError" class="text-xs leading-5 text-danger">{{ storageError }}</p>
          <p v-if="migrationError" class="text-xs leading-5 text-danger">{{ migrationError }}</p>

          <div class="grid gap-5 lg:grid-cols-2">
            <div class="overflow-hidden rounded-xl border border-line/70 bg-surface/60">
              <div class="flex items-start justify-between gap-3 border-b border-line/60 px-4 py-3">
                <div class="min-w-0">
                  <h3 class="text-sm font-medium text-ink/75">资料库内容</h3>
                  <p
                    class="mt-0.5 truncate font-mono text-[10px] text-ink/35"
                    :title="storage.libraryRoot"
                  >
                    {{ storage.libraryRoot }}
                  </p>
                </div>
                <Button
                  variant="ghost"
                  size="xs"
                  :disabled="storageBusyKind === 'library'"
                  @click="openPath('library')"
                >
                  打开根目录
                </Button>
              </div>
              <div class="divide-y divide-line/60">
                <div
                  v-for="entry in libraryPaths"
                  :key="entry.kind"
                  class="flex flex-wrap items-start gap-2 px-4 py-3"
                >
                  <div class="min-w-0 flex-1">
                    <div class="flex flex-wrap items-center gap-2">
                      <span class="text-sm text-ink/75">{{ entry.label }}</span>
                      <span
                        class="rounded-full border border-line/60 bg-surface-muted/60 px-1.5 py-0.5 text-[10px] text-ink/45"
                      >
                        {{ formatBytes(entry.sizeBytes ?? 0) }}
                      </span>
                    </div>
                    <p
                      class="mt-1 truncate font-mono text-[11px] text-ink/45"
                      :title="entry.path"
                    >
                      {{ entry.path }}
                    </p>
                    <p class="mt-0.5 truncate text-[10px] text-ink/35">
                      {{ entry.description }}
                    </p>
                  </div>
                  <div class="flex shrink-0 items-center gap-1">
                    <Button
                      size="xs"
                      variant="ghost"
                      :disabled="storageBusyKind === entry.kind"
                      @click="openPath(entry.kind)"
                    >
                      打开
                    </Button>
                    <Button size="xs" variant="ghost" @click="copyPath(entry.path)">
                      {{ copiedPath === entry.path ? '已复制' : '复制' }}
                    </Button>
                  </div>
                </div>
              </div>
            </div>

            <div class="overflow-hidden rounded-xl border border-line/70 bg-surface/60">
              <div class="flex items-start justify-between gap-3 border-b border-line/60 px-4 py-3">
                <div class="min-w-0">
                  <h3 class="text-sm font-medium text-ink/75">系统与临时</h3>
                  <p
                    class="mt-0.5 truncate font-mono text-[10px] text-ink/35"
                    :title="storage.systemRoot"
                  >
                    {{ storage.systemRoot }}
                  </p>
                </div>
                <div class="flex shrink-0 items-center gap-1">
                  <Button
                    variant="ghost"
                    size="xs"
                    :disabled="storageBusyKind === 'system-root'"
                    @click="openPath('system-root')"
                  >
                    打开
                  </Button>
                  <Button
                    variant="ghost"
                    size="xs"
                    :disabled="migrationBusy"
                    @click="migrateSystemStorage"
                  >
                    {{ migrationBusy ? '迁移中…' : '更改位置' }}
                  </Button>
                </div>
              </div>
              <div class="divide-y divide-line/60">
                <div
                  v-for="entry in systemPaths"
                  :key="entry.kind"
                  class="flex flex-wrap items-start gap-2 px-4 py-3"
                >
                  <div class="min-w-0 flex-1">
                    <div class="flex flex-wrap items-center gap-2">
                      <span class="text-sm text-ink/75">{{ entry.label }}</span>
                      <span
                        v-if="entry.sizeBytes !== undefined"
                        class="rounded-full border border-line/60 bg-surface-muted/60 px-1.5 py-0.5 text-[10px] text-ink/45"
                      >
                        {{ formatBytes(entry.sizeBytes) }}
                      </span>
                    </div>
                    <p
                      class="mt-1 truncate font-mono text-[11px] text-ink/45"
                      :title="entry.path"
                    >
                      {{ entry.path }}
                    </p>
                    <p class="mt-0.5 truncate text-[10px] text-ink/35">
                      {{ entry.description }}
                    </p>
                  </div>
                  <div class="flex shrink-0 items-center gap-1">
                    <Button
                      size="xs"
                      variant="ghost"
                      :disabled="storageBusyKind === entry.kind"
                      @click="openPath(entry.kind)"
                    >
                      打开
                    </Button>
                    <Button size="xs" variant="ghost" @click="copyPath(entry.path)">
                      {{ copiedPath === entry.path ? '已复制' : '复制' }}
                    </Button>
                  </div>
                </div>
              </div>
            </div>
          </div>

          <p class="text-[11px] leading-5 text-ink/40">
            资料库内的目录都位于当前资料库根目录下；缓存与导入临时文件可以安全重建，备份目录由「备份与恢复」管理。
          </p>
        </div>
        <p v-else class="mt-5 text-sm text-ink/45">资料库信息读取中…</p>
      </section>

      <section
        v-show="tab === 'about'"
        id="settings-panel-about"
        role="tabpanel"
        aria-labelledby="settings-tab-about"
      >
        <div class="border-b border-line pb-3">
          <h2 class="text-base font-medium">关于本机</h2>
          <p class="mt-1 text-xs text-ink/55">应用版本与本机运行状态。</p>
        </div>

        <dl v-if="appInfo" class="mt-5 grid grid-cols-[auto_1fr] gap-x-4 gap-y-2 text-sm">
          <dt class="text-ink/55">名称</dt>
          <dd>{{ appInfo.name }}</dd>
          <dt class="text-ink/55">版本</dt>
          <dd>{{ appInfo.version }}</dd>
          <dt class="text-ink/55">任务</dt>
          <dd>
            {{ tasks.length }} 个
            <RouterLink to="/tasks" class="ml-2 text-accent underline">任务中心</RouterLink>
          </dd>
        </dl>

        <p class="mt-6 text-xs leading-relaxed text-ink/55">
          云同步、AI 与插件市场尚未接入，当前版本只在本机保存书籍与文档。
        </p>
      </section>
    </div>
  </section>
</template>
