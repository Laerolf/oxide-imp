<script setup lang="ts">
import { computed } from "vue"
import { useRouter } from "vue-router"

import OGrid from "@/components/global/structure/OGrid.vue"

const navigationLinks = computed(() =>
  useRouter()
    .getRoutes()
    .filter((route) => route.meta.showInNav)
)
</script>

<template>
  <header>
    <o-grid rows>
      <o-grid id="the-header-bar">
        <h1>oxide-imp</h1>
        <router-link :to="{ name: 'settings' }">Settings</router-link>
      </o-grid>

      <nav id="the-header-nav">
        <o-grid id="the-header-nav-links">
          <router-link v-for="link in navigationLinks" :to="{ name: link.name }">{{
            link.meta.localeKey
          }}</router-link>
        </o-grid>
      </nav>
    </o-grid>
  </header>
</template>

<style scoped>
#the-header-bar {
  padding: var(--spacing-none) var(--spacing-4);
  grid-template-columns: auto max-content;
  border-bottom: var(--border-default);
  height: var(--spacing-all);
}

#the-header-nav {
  padding: var(--spacing-none) var(--spacing-4);
}

#the-header-nav-links {
  column-gap: var(--spacing-4);
  grid-auto-columns: max-content;
}
</style>
