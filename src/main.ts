import { createApp } from "vue";
import App from "./App.vue";
import i18n from "./i18n.ts";
import { attachConsole } from "@tauri-apps/plugin-log";
import { info } from "@utils/logger";

// Styles
import "@fontsource-variable/inter";
import "@fontsource-variable/geist-mono";
import '@unocss/reset/eric-meyer.css'
import "@/styles/main.scss";
import 'virtual:uno.css'
import router from "./router/index.ts";

await attachConsole();

createApp(App).use(i18n).use(router).mount("#app");
info("The app is mounted.")

// For debugging in DevTools:
// @ts-ignore
// Example: window.__router.push('/about')
window.__router = router