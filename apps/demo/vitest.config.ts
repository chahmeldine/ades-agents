import { defineConfig } from "vitest/config";

// Les tests lisent l'interface en français, quelle que soit la langue de l'ordinateur qui les lance.
export default defineConfig({ test: { setupFiles: ["./tests/francais.ts"] } });
