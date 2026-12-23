// https://nuxt.com/docs/api/configuration/nuxt-config

// Origine de l'API (backend/) : seule autorisée en plus de 'self' pour les appels navigateur.
const apiUrl = process.env.NUXT_PUBLIC_API_URL ?? "";
const apiOrigin = (() => {
  try {
    return apiUrl ? new URL(apiUrl).origin : "";
  } catch {
    return "";
  }
})();

export default defineNuxtConfig({
  compatibilityDate: "2024-11-01",

  // Code applicatif sous src/ : app/ (composition), features/ (par fonctionnalité),
  // shared/. Les dossiers imposés par Nuxt (pages/, layouts/) y restent minces.
  srcDir: "src",
  devtools: { enabled: process.env.NODE_ENV !== "production" },

  // Stack par défaut = Neon (app-manifest/stack.json) : la base est
  // accédée via l'API du backend/, pas de module DB côté frontend.
  // Basculer sur Supabase : voir skills/stack-init/SKILL.md (ajoute
  // "@nuxtjs/supabase" ici + les clés runtimeConfig correspondantes).
  modules: ["nuxt-security"],

  runtimeConfig: {
    // Clés PRIVÉES (serveur Nuxt uniquement) : à déclarer ici, jamais dans `public`.
    // Surchargées par NUXT_<NOM> au runtime (injectées par le coffre-fort).
    public: {
      // `public` est envoyé au navigateur : aucune clé secrète ici, jamais.
      apiUrl,
    },
  },

  // Sécurité HTTP (en-têtes, CSP avec nonce, limitation de débit, taille des
  // requêtes). Les valeurs par défaut de nuxt-security sont strictes ; on ne
  // les assouplit que pour ce dont l'app a besoin, et on le documente ici.
  security: {
    headers: {
      contentSecurityPolicy: {
        "connect-src": ["'self'", ...(apiOrigin ? [apiOrigin] : [])],
      },
      // `require-corp` (défaut) casse les images/polices tierces non CORP : à
      // resserrer quand la liste des ressources externes est connue.
      crossOriginEmbedderPolicy: process.env.NODE_ENV === "production" ? "unsafe-none" : false,
    },
    // Le serveur Nuxt ne sert pas d'API à d'autres sites : pas d'en-têtes CORS
    // (le défaut du module est `*`). Le CORS de l'API se règle côté backend/.
    corsHandler: false,
    rateLimiter: {
      tokensPerInterval: 150,
      interval: 300_000,
    },
    requestSizeLimiter: {
      maxRequestSizeInBytes: 2_000_000,
      maxUploadFileRequestInBytes: 8_000_000,
    },
  },

  // Composition des dépendances (use cases ↔ adaptateurs) : voir src/app/bootstrap/.
  plugins: ["~/app/bootstrap/plugin"],

  // tokens.css est GÉNÉRÉ à la racine de web/ par scripts/build-tokens.sh (`~~` = racine).
  css: ["~/assets/acrom.css"],
});
