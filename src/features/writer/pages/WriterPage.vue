<script setup lang="ts">
import { RouterLink } from 'vue-router'
import EmptyState from '@/components/ui/EmptyState.vue'
import PageHeader from '@/components/ui/PageHeader.vue'
import { buttonVariants } from '@/components/ui/buttonStyles'
</script>

<template>
  <section class="px-10 py-8">
    <PageHeader
      eyebrow="WRITING"
      title="写作 · 游艺"
      description="低干扰写作与心流状态。写作系统将在 M4 接入。"
    />

    <div class="rounded-lg border border-dashed border-line bg-surface/40">
      <EmptyState
        title="空白也是一种开始。"
        description="文档、自动保存、版本历史与 Markdown 导出会在写作里程碑中接入。现在可以先在「阅读」里积累素材与摘录。"
      >
        <RouterLink
          :to="{ name: 'library' }"
          :class="buttonVariants('secondary', 'md')"
          class="mt-6"
        >
          回到书库
        </RouterLink>
      </EmptyState>
    </div>
  </section>
</template>
