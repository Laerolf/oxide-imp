import { invoke } from "@tauri-apps/api/core"
import { defineStore } from "pinia"
import { computed, ref } from "vue"

import type { PullRequestDto, RepositoryDto } from "@/types"

export const usePullRequestStore = defineStore("pullRequestStore", () => {
  const assignedPullRequestReviews = ref<PullRequestDto[]>([])
  const ownPullRequests = ref<PullRequestDto[]>([])

  const repositories = computed<RepositoryDto[]>(() =>
    [...assignedPullRequestReviews.value, ...ownPullRequests.value].reduce<RepositoryDto[]>(
      (repos, pr) => {
        if (!repos.some((repo) => repo.full_name === pr.repository.full_name)) {
          repos.push(pr.repository)
        }

        return repos
      },
      []
    )
  )

  function setAssignedPullRequestReviews(reviews: PullRequestDto[]): void {
    assignedPullRequestReviews.value = reviews
  }

  function setOwnPullRequests(pullRequests: PullRequestDto[]): void {
    ownPullRequests.value = pullRequests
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

  /**
   * Loads the current own pull-requests.
   */
  async function loadOwnPullRequests(): Promise<void> {
    try {
      ownPullRequests.value = await invoke("own_pull_requests")
    } catch (error) {
      throw new Error("Failed to get the current pull-requests :(", {
        cause: error
      })
    }
  }

  return {
    assignedPullRequestReviews: computed<typeof assignedPullRequestReviews.value>(
      () => assignedPullRequestReviews.value
    ),
    ownPullRequests: computed<typeof ownPullRequests.value>(() => ownPullRequests.value),
    repositories,
    setAssignedPullRequestReviews,
    setOwnPullRequests,
    loadAssignedPullRequestReviews,
    loadOwnPullRequests
  }
})
