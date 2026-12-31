import { listen } from "@tauri-apps/api/event"
import type { Plugin } from "vue"

import { usePullRequestStore } from "@/stores/pullRequest"

import type { PullRequestDto } from "@/types"

export default {
  install() {
    listen<PullRequestDto[]>("new-pull-request-reviews", (event) => {
      usePullRequestStore().setAssignedPullRequestReviews(event.payload)

      console.log("Received newly assigned pull-request reviews!")
    })

    listen<PullRequestDto[]>("new-pull-requests", (event) => {
      usePullRequestStore().setOwnPullRequests(event.payload)

      console.log("Received new pull-requests!")
    })
  }
} satisfies Plugin
