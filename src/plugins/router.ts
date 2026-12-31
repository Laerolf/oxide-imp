import type { Plugin } from "vue"
import type { RouteRecordRaw } from "vue-router"
import { createRouter, createWebHistory } from "vue-router"

const routes: RouteRecordRaw[] = [
  {
    path: "",
    redirect: { name: "assigned-reviews" },
    children: [
      {
        path: "settings",
        name: "settings",
        meta: {
          localeKey: "settings"
        },
        component: async () => await import("@/pages/SettingsPage.vue")
      },
      {
        path: "assigned-reviews",
        name: "assigned-reviews",
        meta: {
          localeKey: "assignedReviews",
          showInNav: true
        },
        component: async () => await import("@/pages/AssignedReviewsPage.vue")
      },
      {
        path: "own-pull-requests",
        name: "own-pull-requests",
        meta: {
          localeKey: "ownPullRequests",
          showInNav: true
        },
        component: async () => await import("@/pages/OwnPullRequestsPage.vue")
      }
    ]
  }
]

export default {
  install(app) {
    const router = createRouter({ history: createWebHistory(), routes })

    app.use(router)
  }
} satisfies Plugin
