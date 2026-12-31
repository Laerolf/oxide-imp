<script setup lang="ts">
import { computed } from "vue"

import OInput from "@/components/global/input/OInput.vue"

type Props = {
  /**
   * The name of the input field.
   */
  name: string
  readonly?: boolean
  error?: string
}

const props = defineProps<Props>()

const value = defineModel<string>()

const classes = computed(() => ({ error: !!props.error }))
</script>

<template>
  <o-input :name="name" :error="error">
    <input
      v-if="!readonly"
      v-bind="$attrs"
      class="o-input-field"
      :class="classes"
      :autocomplete="name"
      :name="name"
      v-model="value"
    />
    <p v-else>{{ value }}</p>
  </o-input>
</template>

<style scoped>
.o-input-field {
  width: var(--spacing-all);
  border: var(--border-default);

  &.error {
    border-color: var(--color-error);
  }
}
</style>
