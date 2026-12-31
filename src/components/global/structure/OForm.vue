<script setup lang="ts">
import OGrid from "@/components/global/structure/OGrid.vue"
</script>

<template>
  <form class="o-form">
    <o-grid class="content" rows>
      <o-grid class="fields" rows>
        <slot />
      </o-grid>

      <o-grid v-if="$slots.actions" class="actions">
        <slot name="actions" />
      </o-grid>
    </o-grid>
  </form>
</template>

<style scoped>
.o-form {
  width: var(--spacing-all);

  .content {
    row-gap: var(--spacing-4);

    .fields {
      row-gap: var(--spacing-2);
    }

    .actions {
      grid-auto-columns: max-content;
      align-items: center;
      column-gap: var(--spacing-2);
    }
  }
}
</style>
