import { Plugin } from "vue";
import { createRouter, createWebHistory, RouteRecordRaw } from "vue-router";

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
        component: async () => await import("../pages/SettingsPage.vue"),
      },
      {
        path: "assigned-reviews",
        name: "assigned-reviews",
        meta: {
          localeKey: "assignedReviews",
          showInNav: true
        },
        component: async () => await import("../pages/AssignedReviewsPage.vue")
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
