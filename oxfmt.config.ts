import { defineConfig } from "oxfmt"

// @see https://oxc.rs/docs/guide/usage/formatter/config-file-reference
export default defineConfig({
  printWidth: 100,
  trailingComma: "none",
  singleQuote: false,
  semi: false,
  sortImports: {
    customGroups: [
      { groupName: "stores", elementNamePattern: ["@/stores/**"] },
      { groupName: "composables", elementNamePattern: ["@/composables/**"] },
      { groupName: "components", elementNamePattern: ["@/components/**"] }
    ],
    groups: [
      ["builtin", "external"],
      "stores",
      "composables",
      "components",
      "internal",
      ["parent", "sibling", "index"],
      "unknown"
    ]
  }
})
