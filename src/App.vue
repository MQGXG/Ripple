<script setup lang="ts">
import { computed, onMounted, onUnmounted, ref, watch } from 'vue'
import { RouterLink, RouterView, useRouter } from 'vue-router'
import { listen, type UnlistenFn } from '@tauri-apps/api/event'
import { getCurrentWindow } from '@tauri-apps/api/window'
import { WebviewWindow } from '@tauri-apps/api/webviewWindow'
import { isRegistered, register, unregister } from '@tauri-apps/plugin-global-shortcut'
import AppNavIcon from '@/components/ui/AppNavIcon.vue'
import logoUrl from '@/assets/logo.svg'
import { useAppearance } from '@/theme/useAppearance'
import {
  COMPANION_WINDOW_LABEL,
  isCompanionWindow,
  isDetachedReaderWindow,
  isTauriRuntime,
  openCompanionWindow,
} from '@/features/reader/services/readerWindows'
import { getRecentBooks } from '@/features/reader/services/readingProgress'

const { backgroundStyle, sidebarStyle } = useAppearance()
const router = useRouter()
const detached = isDetachedReaderWindow()
const companion = isCompanionWindow()

let unlistenDocked: UnlistenFn | null = null
let unlistenCompanion: UnlistenFn | null = null
let hotkeyRegistered = false

const COMPANION_HOTKEY = 'CommandOrControl+Alt+R'

async function toggleCompanionFromHotkey() {
  try {
    const companionWindow = await WebviewWindow.getByLabel(COMPANION_WINDOW_LABEL)

    if (companionWindow) {
      const visible = await companionWindow.isVisible()

      if (visible) {
        await companionWindow.hide()
      } else {
        await companionWindow.show()
        await companionWindow.setFocus()
      }

      return
    }

    const route = router.currentRoute.value
    let bookId = route.name === 'reader' ? String(route.params.id ?? '') : ''

    if (!bookId) {
      const recent = await getRecentBooks(1)
      bookId = recent[0]?.bookId ?? ''
    }

    if (bookId) await openCompanionWindow(bookId)
  } catch {
    // 全局快捷键失败不阻断应用。
  }
}

onMounted(async () => {
  if (!isTauriRuntime()) return

  if (companion) {
    unlistenCompanion = await listen<{ bookId?: string; locatorJson?: string | null }>(
      'reader-companion-navigate',
      async (event) => {
        const bookId = event.payload?.bookId

        if (!bookId) return

        const query = {
          detached: '1',
          companion: '1',
          ...(event.payload?.locatorJson ? { locator: event.payload.locatorJson } : {}),
        }
        await router.push({ name: 'reader', params: { id: bookId }, query })
      },
    )
    return
  }

  if (detached) return

  try {
    if (await isRegistered(COMPANION_HOTKEY)) {
      await unregister(COMPANION_HOTKEY)
    }

    await register(COMPANION_HOTKEY, (event) => {
      if (event.state === 'Pressed') void toggleCompanionFromHotkey()
    })
    hotkeyRegistered = true
  } catch {
    // 注册失败时不影响应用其余功能。
  }

  unlistenDocked = await listen<{ bookId?: string; locatorJson?: string | null }>(
    'reader-window-docked',
    async (event) => {
      const bookId = event.payload?.bookId

      if (!bookId) return

      const current = getCurrentWindow()
      await current.unminimize().catch(() => {})
      await current.show().catch(() => {})
      await current.setFocus().catch(() => {})

      const query = event.payload?.locatorJson ? { locator: event.payload.locatorJson } : {}
      await router.push({ name: 'reader', params: { id: bookId }, query })
    },
  )
})

onUnmounted(() => {
  unlistenDocked?.()
  unlistenDocked = null
  unlistenCompanion?.()
  unlistenCompanion = null

  if (hotkeyRegistered) {
    void unregister(COMPANION_HOTKEY).catch(() => {})
    hotkeyRegistered = false
  }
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
  { to: '/stats', label: '统计', icon: 'stats' as const },
  { to: '/tasks', label: '任务', icon: 'tasks' as const },
  { to: '/settings', label: '设置', icon: 'settings' as const },
]
</script>

<template>
  <div class="flex h-screen overflow-hidden bg-canvas text-ink" :style="backgroundStyle">
    <button
      v-if="!detached && hidden"
      type="button"
      class="fixed left-0 top-1/2 z-40 -translate-y-1/2 rounded-r-md border border-l-0 border-line bg-canvas px-1.5 py-3 text-ink/45 shadow-sm transition hover:bg-surface-muted hover:text-ink"
      title="显示侧栏"
      aria-label="显示侧栏"
      @click="sidebarState = 'expanded'"
    >
      <AppNavIcon name="show" />
    </button>

    <aside
      v-if="!detached && !hidden"
      class="flex h-full shrink-0 flex-col overflow-y-auto border-r border-line bg-sidebar py-4 transition-[width] duration-200"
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
            <div class="text-lg font-semibold tracking-wide">Ripple 观澜</div>
            <div class="mt-1 text-xs text-ink/50">观其澜，起于微</div>
          </div>
        </div>
      </RouterLink>

      <nav class="space-y-1">
        <RouterLink
          v-for="item in navigation"
          :key="item.to"
          :to="item.to"
          :title="item.label"
          class="flex items-center rounded-md text-sm text-ink/70 hover:bg-surface-muted hover:text-ink"
          :class="collapsed ? 'justify-center py-2.5' : 'gap-2.5 px-3 py-2'"
          exact-active-class="bg-surface-muted text-ink"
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
            class="flex items-center rounded-md text-sm text-ink/70 hover:bg-surface-muted hover:text-ink"
            :class="collapsed ? 'justify-center py-2.5' : 'gap-2.5 px-3 py-2'"
            exact-active-class="bg-surface-muted text-ink"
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
        :class="collapsed ? 'mx-auto flex h-9 w-9 items-center justify-center' : 'block px-2 py-2'"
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

    <main class="min-w-0 flex-1 overflow-y-auto">
      <RouterView />
    </main>
  </div>
</template>
