<script setup lang="ts">
import { invoke } from "@tauri-apps/api/core"
import { getCurrentWindow } from "@tauri-apps/api/window"
import { onBeforeMount, onMounted } from "vue"

import { useAuthStore } from "@/stores/auth"
import { usePullRequestStore } from "@/stores/pullRequest"

import OGrid from "@/components/global/structure/OGrid.vue"
import TheHeader from "@/components/TheHeader.vue"

const authStore = useAuthStore()
const pullRequestStore = usePullRequestStore()

async function getUser(): Promise<void> {
  try {
    authStore.loadUser()
  } catch (error) {
    console.error("Failed to load current session's user :(", { error })
  }
}

async function revealWindow(): Promise<void> {
  await invoke("show_window", { label: getCurrentWindow().label })
}

onBeforeMount(async () => {
  await Promise.all([
    getUser(),
    pullRequestStore.loadAssignedPullRequestReviews(),
    pullRequestStore.loadOwnPullRequests()
  ])
})

onMounted(async () => {
  await Promise.all([revealWindow(), invoke("notify")])
})
</script>

<template>
  <the-header />

  <main>
    <o-grid rows>
      <router-view />
    </o-grid>
  </main>
</template>
