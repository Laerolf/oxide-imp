<script setup lang="ts">
type Props = {
    /**
     * An error regarding this input.
     */
    error?: string
}

defineProps<Props>()

const value = defineModel<string>()
</script>

<template>
    <o-grid rows>
        <input v-bind="$attrs" v-model="value" class="o-input-field" />
        <p class="o-error" v-if="error">{{ error }}</p>
    </o-grid>
</template>

<style scoped>
.o-input-field {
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
    outline: none;
}
</style>
