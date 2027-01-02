export default defineNuxtConfig({
  compatibilityDate: "2025-01-01",
  devtools: { enabled: false },
  css: ["@fontsource/dm-sans/400.css", "@fontsource/dm-sans/500.css", "@fontsource/dm-sans/600.css", "@fontsource/dm-sans/700.css", "@fontsource/dm-mono/400.css", "@fontsource/dm-mono/500.css", "@fontsource/syne/600.css", "@fontsource/syne/700.css"],
  vite: { server: { fs: { allow: ["../../../.."] } }, optimizeDeps: { include: ["htmlparser2", "konva", "monaco-editor/editor/editor.api.js", "monaco-editor/basic-languages/monaco.contribution.js", "@tiptap/vue-3", "@tiptap/starter-kit", "tiptap-markdown", "@tiptap/extension-image", "@tiptap/extension-table", "fflate"] } },
  routeRules: { "/app": { ssr: false } },
  app: { head: { title: "ADES SYSTEM", htmlAttrs: { lang: "fr" }, link: [{ rel: "icon", type: "image/svg+xml", href: "/favicon.svg" }] } },
});
