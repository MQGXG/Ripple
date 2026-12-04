<script setup lang="ts">
import { onMounted, ref } from 'vue'
import { Commands } from '@/services/ipc/commands'
import { invokeCommand } from '@/services/ipc/invoke'
import type { AppInfo } from '@/types/app'

const info = ref<AppInfo | null>(null)
const error = ref<string | null>(null)
const loading = ref(false)

async function loadAppInfo() {
  loading.value = true
  error.value = null

  try {
    info.value = await invokeCommand<AppInfo>(Commands.systemGetAppInfo)
  } catch (cause) {
    error.value = cause instanceof Error ? cause.message : String(cause)
  } finally {
    loading.value = false
  }
}

onMounted(loadAppInfo)
</script>

<template>
  <section class="px-10 py-8">
    <header class="mb-8">
      <p class="text-xs tracking-[0.2em] text-teal/80">OVERVIEW</p>
      <h1 class="mt-2 text-3xl font-semibold">观澜</h1>
      <p class="mt-2 max-w-xl text-sm text-ink/60">
        书库总览。这里还很空，导入第一本书，澜自会起。
      </p>
    </header>

    <div class="max-w-xl rounded-lg border border-stone/60 bg-white/60 p-5">
      <h2 class="text-sm font-medium">运行环境</h2>

      <p v-if="loading" class="mt-3 text-sm text-ink/50">读取中…</p>
      <p v-else-if="error" class="mt-3 text-sm text-red-700">IPC 未连接：{{ error }}</p>
      <dl v-else-if="info" class="mt-3 grid grid-cols-2 gap-2 text-sm">
        <dt class="text-ink/50">应用</dt>
        <dd>{{ info.name }}</dd>
        <dt class="text-ink/50">版本</dt>
        <dd>{{ info.version }}</dd>
      </dl>
    </div>
  </section>
</template>
