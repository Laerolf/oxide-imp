<script setup lang="ts">
import { computed } from 'vue';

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
    <o-input :name="name">
        <input v-if="!readonly" v-bind="$attrs" class="o-input-field" :class="classes" :autocomplete="name" :name="name"
            v-model="value" />
        <p v-else>{{ value }}</p>

        <p class="o-input-error" v-if="error">{{ error }}</p>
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
