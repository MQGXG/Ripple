<script setup lang="ts">
import { onBeforeUnmount, onMounted, ref } from 'vue'

import logoUrl from '@/assets/logo.svg'
import { useAppTitle } from '@/app/composables/useAppTitle'
import { isTauriRuntime } from '@/features/reader/services/readerWindows'
import { getCurrentWindow } from '@/platform/window'
import WindowControlIcon from './WindowControlIcon.vue'

/**
 * 主窗口自绘标题栏。
 * 只接管外观：拖动、双击最大化、最小化 / 最大化 / 关闭仍走 Tauri 窗口 API。
 * 独立阅读窗与伴读窗由 Rust 侧创建且保留各自标题栏，不渲染这里。
 */
const runtime = isTauriRuntime()
const appWindow = runtime ? getCurrentWindow() : null
const maximized = ref(false)
const appTitle = useAppTitle()

let unlistenResized: (() => void) | null = null

async function syncMaximized(): Promise<void> {
  if (!appWindow) return

  try {
    maximized.value = await appWindow.isMaximized()
  } catch {
    // 读取失败时保留当前图标，不影响窗口操作。
  }
}

onMounted(async () => {
  if (!appWindow) return

  await syncMaximized()

  try {
    unlistenResized = await appWindow.onResized(() => {
      void syncMaximized()
    })
  } catch {
    // 监听失败时不阻断窗口控件。
  }
})

onBeforeUnmount(() => {
  unlistenResized?.()
  unlistenResized = null
})

function minimize(): void {
  void appWindow?.minimize().catch(() => {})
}

function toggleMaximize(): void {
  void appWindow?.toggleMaximize().catch(() => {})
}

function close(): void {
  void appWindow?.close().catch(() => {})
}
</script>

<template>
  <header
    class="app-titlebar relative z-[60] flex h-8 shrink-0 select-none items-center gap-2 border-b border-line bg-canvas/60 pl-3 text-ink"
    data-tauri-drag-region="deep"
  >
    <img :src="logoUrl" alt="" class="h-4 w-4 shrink-0 rounded-sm" draggable="false" />
    <span class="truncate text-[11px] font-medium tracking-wide text-ink/60">Ripple 观澜</span>

    <!-- 当前页面标题（如写作页作品名）居中显示，空值时只保留左侧品牌。 -->
    <div class="pointer-events-none absolute inset-0 flex items-center justify-center">
      <span class="max-w-[40%] truncate text-[12px] font-medium tracking-wide text-ink/70">
        {{ appTitle }}
      </span>
    </div>

    <div class="ml-auto flex h-full items-stretch">
      <button
        type="button"
        class="inline-flex w-11 items-center justify-center text-ink/60 transition hover:bg-surface-muted hover:text-ink"
        title="最小化"
        aria-label="最小化"
        @click="minimize"
      >
        <WindowControlIcon name="minimize" />
      </button>
      <button
        type="button"
        class="inline-flex w-11 items-center justify-center text-ink/60 transition hover:bg-surface-muted hover:text-ink"
        :title="maximized ? '还原' : '最大化'"
        :aria-label="maximized ? '还原' : '最大化'"
        @click="toggleMaximize"
      >
        <WindowControlIcon :name="maximized ? 'restore' : 'maximize'" />
      </button>
      <button
        type="button"
        class="inline-flex w-11 items-center justify-center text-ink/60 transition hover:bg-danger hover:text-on-accent"
        title="关闭"
        aria-label="关闭"
        @click="close"
      >
        <WindowControlIcon name="close" />
      </button>
    </div>
  </header>
</template>
