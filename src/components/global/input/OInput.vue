<script setup lang="ts">
import OGrid from "@/components/global/structure/OGrid.vue"

type Props = {
  /**
   * The name of the input.
   */
  name: string
  error?: string
}

const props = defineProps<Props>()
</script>

<template>
  <o-grid rows class="o-input">
    <o-grid rows class="o-input-content">
      <label class="o-input-label" v-if="$slots.label" :for="name">
        <slot name="label" />
      </label>

      <o-grid class="o-input-fields">
        <slot />
        <slot name="append" />
      </o-grid>
    </o-grid>

    <p class="o-input-error" v-if="error">
      {{ error }}
    </p>
  </o-grid>
</template>

<style scoped>
.o-input {
  gap: var(--spacing-none);

  .o-input-content {
    gap: var(--spacing-1);
  }

  .o-input-label {
    font-size: var(--font-size-3);
    font-weight: var(--font-weight-2);
    color: var(--text-muted);
    text-transform: uppercase;
    letter-spacing: var(--letter-spacing-2);
  }

  .o-input-fields {
    column-gap: var(--spacing-4);
    grid-template-columns: auto max-content;

    &:has(> *:only-child) {
      grid-template-columns: auto;
    }
  }

  .o-input-error {
    width: var(--spacing-all);
    color: var(--color-error);
    min-height: 1lh;
  }
}
</style>
