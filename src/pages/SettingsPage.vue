<script setup lang="ts">
import { ref } from "vue";
import { useAuthStore } from "../stores/auth";

const requestOutput = ref<unknown | null>(null)

const githubPat = ref("");
const githubPatError = ref("");

const authStore = useAuthStore()

async function authenticate() {
    try {
        requestOutput.value = null
        githubPatError.value = ""

        await authStore.authenticate_with_pat(githubPat.value)
    } catch (error) {
        console.error("Failed to authenticate with a GitHub user PAT :(", { error })
        requestOutput.value = error as string
    } finally {
        githubPat.value = ""
    }
}
</script>

<template>
    <o-page>
        <pre v-if="requestOutput">{{ requestOutput }}</pre>

        <o-form @submit.prevent="authenticate">
            <o-input-field type="password" v-model="githubPat" placeholder="Enter a GitHub user PAT..."
                :error="githubPatError" />

            <button type="submit">Authenticate</button>
        </o-form>
    </o-page>
</template>
