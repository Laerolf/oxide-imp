import type { Plugin } from "vue"

export default {
  install(app) {
    app.config.errorHandler = (error, instance, info) =>
      console.error(`Error caught globally!`, { error, instance, info })
  }
} satisfies Plugin
