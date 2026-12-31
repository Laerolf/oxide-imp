<script setup lang="ts">
import { ref } from "vue"

import { useAuthStore } from "@/stores/auth"

import OInputField from "@/components/global/input/OInputField.vue"
import OForm from "@/components/global/structure/OForm.vue"
import OPage from "@/components/global/structure/OPage.vue"

const requestOutput = ref<string>("")

const githubPat = ref("")

const authStore = useAuthStore()

async function authenticate() {
  try {
    requestOutput.value = ""

    await authStore.authenticate_with_pat(githubPat.value)
  } catch (error) {
    console.error("Failed to authenticate with a GitHub user PAT :(", { error })
    requestOutput.value = (error as Error).message
  } finally {
    githubPat.value = ""
  }
}
</script>

<template>
  <o-page>
    <o-form @submit.prevent="authenticate">
      <o-input-field
        name="pat"
        type="password"
        v-model="githubPat"
        placeholder="Enter a GitHub user PAT..."
        :error="requestOutput"
      />

      <button type="submit">Authenticate</button>
    </o-form>
  </o-page>
</template>
