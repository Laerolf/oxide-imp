/// <reference types="vite/client" />

export { }

declare module "*.vue" {
  import type { DefineComponent } from "vue";
  const component: DefineComponent<{}, {}, any>;
  export default component;
}

declare module 'vue-router' {
  interface RouteMeta {
    /**
     * The locale key for the title of this route, used in internationalization.
     */
    localeKey: string
    /**
     * Show this route in navigation elements.
     */
    showInNav?: boolean
  }
}
