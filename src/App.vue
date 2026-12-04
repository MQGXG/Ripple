<script setup lang="ts">
import { RouterLink, RouterView } from 'vue-router'

const navigation = [{ to: '/', label: '观澜' }]
</script>

<template>
  <div class="flex min-h-screen bg-ivory text-ink">
    <aside class="w-56 shrink-0 border-r border-stone/60 bg-[#F0EDE4] px-3 py-4">
      <div class="mb-6 px-2">
        <div class="text-lg font-semibold tracking-wide">Ripple 观澜</div>
        <div class="mt-1 text-xs text-ink/50">观其澜，起于微</div>
      </div>

      <nav class="space-y-1">
        <RouterLink
          v-for="item in navigation"
          :key="item.to"
          :to="item.to"
          class="block rounded-md px-3 py-2 text-sm text-ink/70 hover:bg-mist hover:text-ink"
          active-class="bg-mist text-ink"
        >
          {{ item.label }}
        </RouterLink>
      </nav>

      <p class="mt-8 px-2 text-xs leading-relaxed text-ink/40">
        无邪、知微、游艺将在后续里程碑接入。
      </p>
    </aside>

    <main class="min-w-0 flex-1">
      <RouterView />
    </main>
  </div>
</template>
