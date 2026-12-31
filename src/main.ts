import { createPinia } from "pinia"
import { createApp } from "vue"

import App from "@/App.vue"
import errorHandling from "@/plugins/errorHandling"
import listeners from "@/plugins/listeners"
import router from "@/plugins/router"
import "@/assets/styling/main.css"

createApp(App).use(errorHandling).use(router).use(createPinia()).use(listeners).mount("#app")
