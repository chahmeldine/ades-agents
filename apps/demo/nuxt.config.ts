export default defineNuxtConfig({
  compatibilityDate: "2025-01-01",
  devtools: { enabled: false },
  // La maquette (design/) est la source de l'interface.
  css: ["@fontsource/dm-sans/400.css", "@fontsource/dm-sans/500.css", "@fontsource/dm-sans/600.css", "@fontsource/dm-sans/700.css", "@fontsource/dm-mono/400.css", "@fontsource/dm-mono/500.css", "@fontsource/syne/600.css", "@fontsource/syne/700.css"],
  // Les éditeurs sont chargés à la demande : on prépare leurs bibliothèques au démarrage pour éviter un rechargement en pleine démo.
  vite: { server: { fs: { allow: ["../.."] } }, optimizeDeps: { include: ["htmlparser2", "konva", "monaco-editor/editor/editor.api.js", "monaco-editor/basic-languages/monaco.contribution.js", "@tiptap/vue-3", "@tiptap/starter-kit", "tiptap-markdown", "@tiptap/extension-image", "@tiptap/extension-table", "fflate"] } },
  // Écoute locale uniquement : l'application peut lire des dossiers et lancer des agents.
  devServer: { host: "127.0.0.1" },
  // Favicon : le logo ADÈS (design/logo/acrom-logo.svg).
  app: { head: { title: "ADES SYSTEM", link: [{ rel: "icon", type: "image/svg+xml", href: "/favicon.svg" }] } },
});
