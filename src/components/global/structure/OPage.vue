<script setup lang="ts">
import OGrid from "@/components/global/structure/OGrid.vue"
</script>

<template>
  <o-grid class="o-page" rows>
    <o-grid class="o-page-header">
      <h2>{{ $route.meta.localeKey }}</h2>
    </o-grid>

    <slot />
  </o-grid>
</template>

<style scoped>
.o-page {
  grid-template-rows: repeat(2, max-content);
  padding: var(--spacing-none) var(--spacing-4);
  row-gap: var(--spacing-8);
  margin-bottom: var(--spacing-4);

  .o-page-header {
    row-gap: var(--spacing-4);
  }
}
</style>
