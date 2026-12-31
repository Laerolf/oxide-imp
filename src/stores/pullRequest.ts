import { invoke } from "@tauri-apps/api/core"
import { defineStore } from "pinia"
import { computed, ref } from "vue"

import type { PullRequestDto, RepositoryDto } from "@/types"

export const usePullRequestStore = defineStore("pullRequestStore", () => {
  const assignedPullRequestReviews = ref<PullRequestDto[]>([])

  const repositories = computed<RepositoryDto[]>(() =>
    assignedPullRequestReviews.value.reduce<RepositoryDto[]>((repos, pr) => {
      if (!repos.some((repo) => repo.full_name === pr.repository.full_name)) {
        repos.push(pr.repository)
      }

      return repos
    }, [])
  )

  function setAssignedPullRequestReviews(newAssignedReviews: PullRequestDto[]): void {
    assignedPullRequestReviews.value = newAssignedReviews
  }

  /**
   * Loads the current assigned pull-request reviews.
   */
  async function loadAssignedPullRequestReviews(): Promise<void> {
    try {
      assignedPullRequestReviews.value = await invoke("assigned_pull_request_reviews")
    } catch (error) {
      throw new Error("Failed to get the current assigned pull-request reviews :(", {
        cause: error
      })
    }
  }

  return {
    assignedPullRequestReviews: computed<typeof assignedPullRequestReviews.value>(
      () => assignedPullRequestReviews.value
    ),
    repositories,
    setAssignedPullRequestReviews,
    loadAssignedPullRequestReviews
  }
})
