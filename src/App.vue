<script setup lang="ts">
import { computed, onMounted, onUnmounted, ref, watch } from 'vue'
import { RouterLink, RouterView, useRoute, useRouter } from 'vue-router'
import AppNavIcon from '@/components/ui/AppNavIcon.vue'
import logoUrl from '@/assets/logo.svg'
import { useAppearance } from '@/theme/useAppearance'
import { useCompanionWindow } from '@/app/composables/useCompanionWindow'
import { useGlobalHotkeys } from '@/app/composables/useGlobalHotkeys'
import { useAutoBackup } from '@/app/composables/useAutoBackup'
import WindowTitleBar from '@/app/components/WindowTitleBar.vue'
import NoticeHost from '@/components/ui/NoticeHost.vue'
import { isTauriRuntime } from '@/features/reader/services/readerWindows'

const { backgroundStyle, sidebarStyle } = useAppearance()
const router = useRouter()
const route = useRoute()
const writerSectionActive = computed(() => route.path.startsWith('/writer'))
const writerEditorActive = computed(
  () => route.name === 'writer-work' || route.name === 'writer-sort',
)
// 主窗提示条落在自绘标题栏下方；阅读页顶部有自己的工具栏，再往下让一点。
const noticeTopOffset = computed(() => (route.name === 'reader' ? 56 : 44))
const {
  companion,
  detached,
  toggle: toggleCompanion,
  start: startCompanionWindow,
  cleanup: cleanupCompanionWindow,
} = useCompanionWindow({ router })

// 只有主窗口使用自绘标题栏；独立阅读窗和伴读窗由 Rust 侧创建，保留各自边框。
const showTitleBar = !detached && isTauriRuntime()

const { registerHotkey, unregisterHotkey } = useGlobalHotkeys({
  enabled: !companion && !detached,
  onTrigger: () => {
    void toggleCompanion()
  },
})

useAutoBackup()

onMounted(async () => {
  await startCompanionWindow()
  await registerHotkey()
})

onUnmounted(() => {
  cleanupCompanionWindow()
  unregisterHotkey()
})

type SidebarState = 'expanded' | 'collapsed' | 'hidden'

const STORAGE_KEY = 'ripple.shell.sidebar'

function loadSidebarState(): SidebarState {
  try {
    const raw = localStorage.getItem(STORAGE_KEY)
    if (raw === 'expanded' || raw === 'collapsed' || raw === 'hidden') return raw
  } catch {
    // 读取失败时使用默认值。
  }

  return 'expanded'
}

const sidebarState = ref<SidebarState>(loadSidebarState())
const collapsed = computed(() => sidebarState.value === 'collapsed')
const hidden = computed(() => sidebarState.value === 'hidden')

watch(sidebarState, (value) => {
  try {
    localStorage.setItem(STORAGE_KEY, value)
  } catch {
    // 持久化失败不影响布局。
  }
})

const navigation = [
  { to: '/', label: '观澜', icon: 'home' as const },
  { to: '/library', label: '阅读', icon: 'read' as const },
  { to: '/writer', label: '写作', icon: 'write' as const },
]

const utilities = [
  { to: '/search', label: '搜索', icon: 'search' as const },
  { to: '/stats', label: '统计', icon: 'stats' as const },
  { to: '/tasks', label: '任务', icon: 'tasks' as const },
  { to: '/settings', label: '设置', icon: 'settings' as const },
]
</script>

<template>
  <div class="flex h-screen flex-col overflow-hidden bg-canvas text-ink" :style="backgroundStyle">
    <WindowTitleBar v-if="showTitleBar" />

    <div class="flex min-h-0 flex-1 overflow-hidden">
      <button
        v-if="!detached && hidden && !writerEditorActive"
        type="button"
        class="fixed left-0 top-1/2 z-40 -translate-y-1/2 rounded-r-md border border-l-0 border-line bg-canvas px-1.5 py-3 text-ink/45 shadow-sm transition hover:bg-surface-muted hover:text-ink"
        title="显示侧栏"
        aria-label="显示侧栏"
        @click="sidebarState = 'expanded'"
      >
        <AppNavIcon name="show" />
      </button>

      <aside
        v-if="!detached && !hidden && !writerEditorActive"
        class="flex h-full shrink-0 flex-col overflow-y-auto border-r border-line bg-sidebar py-4 transition-[width] duration-[var(--duration-base)] ease-[var(--ease-out)]"
        :class="collapsed ? 'w-16 px-2' : 'w-56 px-3'"
        :style="sidebarStyle"
      >
        <RouterLink
          to="/"
          class="mb-6 block rounded-md transition hover:bg-surface-muted"
          :class="collapsed ? 'mx-auto flex h-9 w-9 items-center justify-center' : 'px-2 py-1'"
          title="Ripple 观澜"
        >
          <img
            v-if="collapsed"
            :src="logoUrl"
            alt="Ripple 观澜"
            class="h-8 w-8 rounded-md object-cover"
          />
          <div v-else class="flex items-center gap-2">
            <img :src="logoUrl" alt="" class="h-8 w-8 shrink-0 rounded-md object-cover" />
            <div class="min-w-0">
              <div class="font-display text-lg font-medium tracking-[0.08em]">Ripple 观澜</div>
              <div class="mt-1 text-xs tracking-[0.12em] text-ink/50">观其澜，起于微</div>
            </div>
          </div>
        </RouterLink>

        <nav class="space-y-1">
          <RouterLink
            v-for="item in navigation"
            :key="item.to"
            :to="item.to"
            :title="item.label"
            class="nav-link flex items-center rounded-md text-sm text-ink/70 hover:bg-surface-muted hover:text-ink"
            :class="[
              collapsed ? 'justify-center py-2.5' : 'gap-2.5 px-3 py-2',
              {
                'is-current bg-surface-muted text-ink':
                  item.to === '/writer' && writerSectionActive,
              },
            ]"
            exact-active-class="is-current bg-surface-muted text-ink"
          >
            <AppNavIcon :name="item.icon" />
            <span v-if="!collapsed">{{ item.label }}</span>
          </RouterLink>
        </nav>

        <div class="mt-6 border-t border-line pt-4">
          <nav class="space-y-1">
            <RouterLink
              v-for="item in utilities"
              :key="item.to"
              :to="item.to"
              :title="item.label"
              class="nav-link flex items-center rounded-md text-sm text-ink/70 hover:bg-surface-muted hover:text-ink"
              :class="collapsed ? 'justify-center py-2.5' : 'gap-2.5 px-3 py-2'"
              exact-active-class="is-current bg-surface-muted text-ink"
            >
              <AppNavIcon :name="item.icon" />
              <span v-if="!collapsed">{{ item.label }}</span>
            </RouterLink>
          </nav>
        </div>

        <RouterLink
          to="/zhiwei"
          :title="collapsed ? '知微' : undefined"
          class="mt-8 rounded-md text-xs leading-relaxed text-ink/40 transition hover:bg-surface-muted hover:text-ink"
          :class="
            collapsed ? 'mx-auto flex h-9 w-9 items-center justify-center' : 'block px-2 py-2'
          "
        >
          <template v-if="collapsed">
            <AppNavIcon name="zhiwei" />
          </template>
          <template v-else>知微 · 精读与笔记 →</template>
        </RouterLink>

        <div
          class="mt-auto flex items-center gap-1 border-t border-line pt-3"
          :class="collapsed ? 'justify-center' : 'justify-end'"
        >
          <button
            v-if="collapsed"
            type="button"
            class="rounded p-1.5 text-ink/40 transition hover:bg-surface-muted hover:text-ink"
            title="展开侧栏"
            aria-label="展开侧栏"
            @click="sidebarState = 'expanded'"
          >
            <AppNavIcon name="expand" />
          </button>
          <button
            v-else
            type="button"
            class="rounded p-1.5 text-ink/40 transition hover:bg-surface-muted hover:text-ink"
            title="收起为图标"
            aria-label="收起为图标"
            @click="sidebarState = 'collapsed'"
          >
            <AppNavIcon name="collapse" />
          </button>
          <button
            type="button"
            class="rounded p-1.5 text-ink/40 transition hover:bg-surface-muted hover:text-ink"
            title="隐藏侧栏"
            aria-label="隐藏侧栏"
            @click="sidebarState = 'hidden'"
          >
            <AppNavIcon name="hide" />
          </button>
        </div>
      </aside>

      <main class="app-main min-w-0 flex-1 overflow-y-auto">
        <RouterView />
      </main>
    </div>

    <NoticeHost :top-offset="noticeTopOffset" />
  </div>
</template>
