import { defineConfig } from "vitest/config";

// Tests des cas d'utilisation et adaptateurs : Node pur, sans monter Vue/Nuxt.
export default defineConfig({
  test: {
    environment: "node",
    include: ["src/**/*.test.ts"],
  },
});
