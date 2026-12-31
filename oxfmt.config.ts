import { defineConfig } from "oxfmt"

// @see https://oxc.rs/docs/guide/usage/formatter/config-file-reference
export default defineConfig({
  printWidth: 100,
  trailingComma: "none",
  singleQuote: false,
  semi: false,
  sortImports: {
    customGroups: [
      { groupName: "stores", elementNamePattern: ["@/stores", "@/stores/**"] },
      { groupName: "composables", elementNamePattern: ["@/composables", "@/composables/**"] },
      { groupName: "components", elementNamePattern: ["@/components", "@/components/**"] },
      { groupName: "types", elementNamePattern: ["@/types", "@/types/**"] }
    ],
    groups: [
      ["builtin", "external"],
      "stores",
      "composables",
      "components",
      "types",
      "internal",
      ["parent", "sibling", "index"],
      "unknown"
    ]
  }
})
