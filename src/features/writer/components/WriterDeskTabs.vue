<script setup lang="ts">
import { useRouter } from 'vue-router'

defineProps<{
  active: 'desk' | 'memos'
}>()

const router = useRouter()

function go(target: 'desk' | 'memos') {
  void router.push(target === 'desk' ? '/writer' : '/writer/memos')
}
</script>

<template>
  <div class="flex items-baseline gap-6">
    <button
      type="button"
      class="text-xl font-semibold transition"
      :class="active === 'desk' ? 'text-ink' : 'text-ink/40 hover:text-ink'"
      @click="go('desk')"
    >
      码字台
    </button>
    <button
      type="button"
      class="text-xl font-semibold transition"
      :class="active === 'memos' ? 'text-ink' : 'text-ink/40 hover:text-ink'"
      @click="go('memos')"
    >
      备忘录
    </button>
  </div>
</template>
