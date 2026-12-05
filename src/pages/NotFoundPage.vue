<script setup lang="ts">
import { RouterLink } from 'vue-router'
</script>

<template>
  <section class="flex min-h-full items-center justify-center px-10 py-16">
    <div class="text-center">
      <p class="text-xs tracking-[0.2em] text-accent/80">404</p>
      <h1 class="mt-2 text-2xl font-semibold">未见其澜</h1>
      <p class="mt-2 text-sm text-ink/60">这个页面不存在，或者还没有被写出来。</p>
      <RouterLink to="/" class="mt-6 inline-block text-sm text-accent hover:underline">
        回到观澜
      </RouterLink>
    </div>
  </section>
</template>
