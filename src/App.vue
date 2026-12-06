<script setup lang="ts">
import { RouterLink, RouterView } from 'vue-router'
import { useAppearance } from '@/theme/useAppearance'

const { backgroundStyle, sidebarStyle } = useAppearance()

const navigation = [
  { to: '/', label: '观澜' },
  { to: '/library', label: '阅读' },
  { to: '/writer', label: '写作' },
]

const utilities = [
  { to: '/stats', label: '统计' },
  { to: '/tasks', label: '任务' },
  { to: '/settings', label: '设置' },
]
</script>

<template>
  <div class="flex h-screen overflow-hidden bg-canvas text-ink" :style="backgroundStyle">
    <aside
      class="h-full w-56 shrink-0 overflow-y-auto border-r border-line bg-sidebar px-3 py-4"
      :style="sidebarStyle"
    >
      <div class="mb-6 px-2">
        <div class="text-lg font-semibold tracking-wide">Ripple 观澜</div>
        <div class="mt-1 text-xs text-ink/50">观其澜，起于微</div>
      </div>

      <nav class="space-y-1">
        <RouterLink
          v-for="item in navigation"
          :key="item.to"
          :to="item.to"
          class="block rounded-md px-3 py-2 text-sm text-ink/70 hover:bg-surface-muted hover:text-ink"
          exact-active-class="bg-surface-muted text-ink"
        >
          {{ item.label }}
        </RouterLink>
      </nav>

      <div class="mt-6 border-t border-line pt-4">
        <nav class="space-y-1">
          <RouterLink
            v-for="item in utilities"
            :key="item.to"
            :to="item.to"
            class="block rounded-md px-3 py-2 text-sm text-ink/70 hover:bg-surface-muted hover:text-ink"
            exact-active-class="bg-surface-muted text-ink"
          >
            {{ item.label }}
          </RouterLink>
        </nav>
      </div>

      <RouterLink
        to="/zhiwei"
        class="mt-8 block rounded-md px-2 py-2 text-xs leading-relaxed text-ink/40 transition hover:bg-surface-muted hover:text-ink"
      >
        知微 · 精读与笔记 →
      </RouterLink>
    </aside>

    <main class="min-w-0 flex-1 overflow-y-auto">
      <RouterView />
    </main>
  </div>
</template>
