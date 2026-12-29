import { invoke } from "@tauri-apps/api/core"
import { defineStore } from "pinia"
import { computed, ref } from "vue"

export type PullRequestDto = {
  /// The ID of the [`PullRequestDto`].
  id: number
  /// The title of the [`PullRequestDto`].
  title: string
  /// The URL to the [`PullRequestDto`] GitHub page.
  url: string
}

export const usePullRequestStore = defineStore("pullRequestStore", () => {
  const assignedPullRequestReviews = ref<PullRequestDto[]>([])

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
    loadAssignedPullRequestReviews
  }
})
