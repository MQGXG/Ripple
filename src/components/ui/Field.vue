<script setup lang="ts">
withDefaults(
  defineProps<{
    label: string
    textarea?: boolean
    rows?: number
    type?: string
    placeholder?: string
  }>(),
  {
    textarea: false,
    rows: 4,
    type: 'text',
    placeholder: '',
  },
)

const model = defineModel<string>({ required: true })
</script>

<template>
  <label class="block text-sm">
    <span class="text-ink/50">{{ label }}</span>
    <textarea
      v-if="textarea"
      v-model="model"
      :rows="rows"
      :placeholder="placeholder"
      class="mt-1 w-full rounded border border-line bg-surface/70 px-3 py-2 outline-none focus:border-accent"
    ></textarea>
    <input
      v-else
      v-model="model"
      :type="type"
      :placeholder="placeholder"
      class="mt-1 w-full rounded border border-line bg-surface/70 px-3 py-2 outline-none focus:border-accent"
    />
  </label>
</template>
