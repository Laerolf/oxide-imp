import { defineConfig } from "oxlint"

export default defineConfig({
  ignorePatterns: ["**/target/**", "**/src-tauri/**", "**/*.toml/**"],
  rules: {
    "eslint/no-unused-vars": "error",
    "typescript/consistent-type-imports": [
      "error",
      { prefer: "type-imports", fixStyle: "separate-type-imports" }
    ],
    "import/consistent-type-specifier-style": ["error", "prefer-top-level"]
  }
})
