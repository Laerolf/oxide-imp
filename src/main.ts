import { createApp } from "vue";
import App from "./App.vue";
import { createChannels } from "./utils/pushNotificationChannels";

await createChannels()

createApp(App).mount("#app");
