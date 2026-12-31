<script setup lang="ts">
import { openUrl } from "@tauri-apps/plugin-opener"
import { storeToRefs } from "pinia"

import { usePullRequestStore } from "@/stores/pullRequest"

import OGrid from "@/components/global/structure/OGrid.vue"
import OList from "@/components/global/structure/OList.vue"
import OPage from "@/components/global/structure/OPage.vue"

import { PullRequestDto } from "@/types"

const pullRequestStore = usePullRequestStore()
const { assignedPullRequestReviews, repositories } = storeToRefs(pullRequestStore)

async function openRepositoryUrl(repoFullName: string): Promise<void> {
  let repository = repositories.value.find(({ full_name }) => full_name === repoFullName)

  if (repository) {
    await openUrl(repository.url)
  }
}

async function openPullRequestUrl(pr: PullRequestDto): Promise<void> {
  await openUrl(pr.url)
}
</script>

<template>
  <o-page>
    <o-grid rows>
      <o-list
        :items="assignedPullRequestReviews"
        :groupBy="(pr) => pr.repository.full_name"
        placeholder="No assigned pull-request reviews found."
        @group-header-click="openRepositoryUrl"
        @item-click="openPullRequestUrl"
      >
        <template #group-header="{ name, items }">
          <p>{{ name }} ({{ items.length }})</p>
        </template>

        <template #item="{ item }">
          <p>{{ item.title }} #{{ item.id }}</p>
        </template>
      </o-list>
    </o-grid>
  </o-page>
</template>
