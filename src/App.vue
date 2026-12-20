<script setup lang="ts">
import { onBeforeMount, onMounted, ref } from "vue";
import { invoke } from "@tauri-apps/api/core";
import { getCurrentWindow } from "@tauri-apps/api/window";

const requestOutput = ref<unknown | null>(null)

const githubPat = ref("");
const githubPatError = ref("");

async function getUser(): Promise<void> {
    try {
        requestOutput.value = (await invoke("user")) as string
    } catch (error) {
        console.error("Failed to get current session's user :(", { error })
        throw new Error("Failed to get current session's user :(")
    }
}

async function revealWindow(): Promise<void> {
    await invoke("show_window", { label: getCurrentWindow().label })
}

async function authenticate() {
    try {
        requestOutput.value = null
        githubPatError.value = ""

        if (!githubPat.value) {
            githubPatError.value = "Please provide GitHub user PAT :)"
            return
        }

        await invoke("login_with_pat", { pat: githubPat.value });
        requestOutput.value = await getUser()
    } catch (error) {
        console.error("Failed to authenticate with a GitHub user PAT :(", { error })
        requestOutput.value = error as string
    } finally {
        githubPat.value = ""
    }
}

onBeforeMount(async () => { await getUser() })

onMounted(async () => {
    await Promise.all([revealWindow(), invoke("notify")])
})
</script>

<template>
    <main>
        <o-grid rows>
            <h1>oxide-imp</h1>

            <pre v-if="requestOutput">{{ requestOutput }}</pre>

            <form @submit.prevent="authenticate">
                <o-grid>
                    <o-input-field type="password" v-model="githubPat" placeholder="Enter a GitHub user PAT..."
                        :error="githubPatError" />

                    <button type="submit">Authenticate</button>
                </o-grid>
            </form>
        </o-grid>
    </main>
</template>

<style scoped>
.logo.vite:hover {
    filter: drop-shadow(0 0 2em #747bff);
}

.logo.vue:hover {
    filter: drop-shadow(0 0 2em #249b73);
}
</style>

<style>
:root {
    font-family: Inter, Avenir, Helvetica, Arial, sans-serif;
    font-size: 16px;
    line-height: 24px;
    font-weight: 400;

    color: #0f0f0f;
    background-color: #f6f6f6;

    font-synthesis: none;
    text-rendering: optimizeLegibility;
    -webkit-font-smoothing: antialiased;
    -moz-osx-font-smoothing: grayscale;
    -webkit-text-size-adjust: 100%;
}

.logo {
    height: 6em;
    padding: 1.5em;
    will-change: filter;
    transition: 0.75s;
}

.logo.tauri:hover {
    filter: drop-shadow(0 0 2em #24c8db);
}

a {
    font-weight: 500;
    color: #646cff;
    text-decoration: inherit;
}

a:hover {
    color: #535bf2;
}

h1 {
    text-align: center;
}

button {
    border-radius: 8px;
    border: 1px solid transparent;
    padding: 0.6em 1.2em;
    font-size: 1em;
    font-weight: 500;
    font-family: inherit;
    color: #0f0f0f;
    background-color: #ffffff;
    transition: border-color 0.25s;
    box-shadow: 0 2px 2px rgba(0, 0, 0, 0.2);
}

button {
    cursor: pointer;
}

button:hover {
    border-color: #396cd8;
}

button:active {
    border-color: #396cd8;
    background-color: #e8e8e8;
}

button {
    outline: none;
}

@media (prefers-color-scheme: dark) {
    :root {
        color: #f6f6f6;
        background-color: #2f2f2f;
    }

    a:hover {
        color: #24c8db;
    }

    button {
        color: #ffffff;
        background-color: #0f0f0f98;
    }

    button:active {
        background-color: #0f0f0f69;
    }
}
</style>
