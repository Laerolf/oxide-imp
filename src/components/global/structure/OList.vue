<script setup lang="ts" generic="T extends object">
import { computed } from "vue"

import OGrid from "@/components/global/structure/OGrid.vue"

type GroupKeyGetter<T> = keyof T | ((item: T) => string | number | null | undefined)

type Props = {
  placeholder: string
  items: T[]
  groupBy?: GroupKeyGetter<T>
}

const props = defineProps<Props>()

const emit = defineEmits<{ groupHeaderClick: [key: string]; itemClick: [item: T] }>()

const groupedItems = computed<Record<string, T[]>>(() => {
  const { groupBy } = props

  if (!groupBy) {
    return {}
  }

  return props.items.reduce<Record<string, T[]>>((groups, item) => {
    const rawValue = (typeof groupBy === "function" ? groupBy(item) : item[groupBy]) ?? "other"

    const key = String(rawValue)
    groups[key] ??= []
    groups[key].push(item)

    return groups
  }, {})
})

function handleGroupHeaderClick(key: string): void {
  emit("groupHeaderClick", key)
}

function handleItemClick(item: T): void {
  emit("itemClick", item)
}
</script>

<template>
  <o-grid class="o-list" rows>
    <o-grid class="o-list-header">
      <span class="o-list-item-count">{{ items.length }}</span>
    </o-grid>

    <o-grid class="o-list-items" role="list" rows>
      <o-grid
        v-if="items.length && !groupBy"
        v-for="(item, index) in items"
        class="o-list-item clickable"
        rows
        :key="`o-list-item-${index}`"
        role="listitem"
        @click="handleItemClick(item)"
      >
        <slot name="item" v-bind="{ item, index }">
          <pre>{{ item }}</pre>
        </slot>
      </o-grid>

      <o-grid
        v-else-if="groupBy"
        v-for="(items, groupName) in groupedItems"
        class="o-list-item-group"
        :key="`o-list-item-group-${groupName}`"
        rows
      >
        <o-grid
          class="o-list-item-group-header clickable"
          :key="`o-list-item-group-header-${groupName}`"
          @click="handleGroupHeaderClick(groupName)"
        >
          <slot name="group-header" v-bind="{ name: groupName, items }">
            <p>{{ groupName }}</p>
          </slot>
        </o-grid>

        <o-grid
          v-for="(item, index) in items"
          class="o-list-group-item clickable"
          rows
          :key="`o-list-group-${groupName}-item-${index}`"
          role="listitem"
          @click="handleItemClick(item)"
        >
          <slot name="item" v-bind="{ item, index }">
            <pre>{{ item }}</pre>
          </slot>
        </o-grid>
      </o-grid>

      <o-grid v-else class="o-list-item" data-state="empty" role="listitem" rows>
        <p role="status">{{ placeholder }}</p>
      </o-grid>
    </o-grid>
  </o-grid>
</template>

<style scoped>
.o-list {
  border: var(--border-subtle);
}

.o-list-header,
.o-list-item-group-header {
  border-bottom: var(--border-subtle);
  padding: var(--spacing-none) var(--spacing-4);
}

.o-list-item-group-header {
  border-top: var(--border-subtle);
  background-color: var(--color-subtle);
}

.o-list-item-group:first-child {
  .o-list-item-group-header {
    border-top: none;
  }
}

.o-list-item,
.o-list-group-item {
  border-bottom: var(--border-subtle);
  padding: var(--spacing-none) var(--spacing-4);

  &:last-child {
    border-bottom: none;
  }

  &[data-state="empty"] {
    text-align: center;
  }
}
</style>
