<script setup lang="ts">
import { RouterLink } from 'vue-router'
</script>

<template>
  <section class="px-10 py-8">
    <header class="mb-8">
      <p class="text-xs tracking-[0.2em] text-teal/80">WRITING</p>
      <h1 class="mt-2 text-3xl font-semibold">写作 · 游艺</h1>
      <p class="mt-2 max-w-xl text-sm text-ink/60">低干扰写作与心流状态。写作系统将在 M4 接入。</p>
    </header>

    <div
      class="flex min-h-72 flex-col items-center justify-center rounded-lg border border-dashed border-stone/70 bg-white/40 px-6 text-center"
    >
      <p class="text-xl font-medium text-ink/60">空白也是一种开始。</p>
      <p class="mt-3 max-w-md text-sm leading-relaxed text-ink/45">
        文档、自动保存、版本历史与 Markdown 导出会在写作里程碑中接入。
        现在可以先在「阅读」里积累素材与摘录。
      </p>
      <RouterLink
        to="/library"
        class="mt-6 rounded-md border border-stone/60 px-4 py-2 text-sm text-ink/60 transition hover:bg-mist"
      >
        回到书库
      </RouterLink>
    </div>
  </section>
</template>
