<script setup lang="ts">
import { ref, watch } from 'vue'
import { useRoute, useRouter } from 'vue-router'
import ExcerptsPanel from '@/features/zhiwei/components/ExcerptsPanel.vue'
import NotesPanel from '@/features/zhiwei/components/NotesPanel.vue'

type ZhiweiTab = 'excerpts' | 'notes'

const route = useRoute()
const router = useRouter()
const tab = ref<ZhiweiTab>(route.query.tab === 'notes' ? 'notes' : 'excerpts')

const tabs: Array<{ value: ZhiweiTab; label: string }> = [
  { value: 'excerpts', label: '摘录' },
  { value: 'notes', label: '笔记' },
]

watch(tab, (value) => {
  void router.replace({
    query: { ...route.query, tab: value === 'notes' ? 'notes' : undefined },
  })
})
</script>

<template>
  <section class="mx-auto flex h-full max-w-3xl flex-col gap-5 overflow-y-auto px-6 py-8">
    <header class="space-y-4">
      <div>
        <p class="text-xs uppercase tracking-widest text-ink/35">知微</p>
        <h1 class="mt-1 text-2xl font-semibold">精读与笔记</h1>
        <p class="mt-2 text-sm text-ink/50">把读到的细节留下来，写成自己的理解。</p>
      </div>

      <div
        role="tablist"
        aria-label="知微视图"
        class="flex items-center gap-1 border-b border-line"
      >
        <button
          v-for="item in tabs"
          :key="item.value"
          type="button"
          role="tab"
          :aria-selected="tab === item.value"
          class="relative -mb-px border-b-2 px-3 py-2 text-sm transition"
          :class="
            tab === item.value
              ? 'border-accent text-ink'
              : 'border-transparent text-ink/45 hover:text-ink'
          "
          @click="tab = item.value"
        >
          {{ item.label }}
        </button>
      </div>
    </header>

    <ExcerptsPanel v-if="tab === 'excerpts'" />
    <NotesPanel v-else />
  </section>
</template>
