/**
 * Frontières Clean Architecture du front (voir docs/CLEAN-ARCHITECTURE.md).
 * `npm run check:arch` doit rester vert.
 */
const FEATURE = "^src/features/([^/]+)";
const UI_FRAMEWORKS = "node_modules/(vue|vue-router|nuxt|@nuxt|@vue|pinia)/";

module.exports = {
  forbidden: [
    {
      name: "domain-pure",
      comment: "domain/ ne dépend d'aucune couche ni d'aucun framework UI.",
      severity: "error",
      from: { path: `${FEATURE}/domain` },
      to: { path: [`${FEATURE}/(application|infrastructure|presentation)`, "^src/app", UI_FRAMEWORKS] },
    },
    {
      name: "application-no-outer-layers",
      comment: "application/ dépend du domaine et de ses ports, jamais de l'infrastructure, de la présentation ni de Vue/Nuxt.",
      severity: "error",
      from: { path: `${FEATURE}/application` },
      to: { path: [`${FEATURE}/(infrastructure|presentation)`, "^src/app", UI_FRAMEWORKS] },
    },
    {
      name: "infrastructure-no-presentation",
      comment: "infrastructure/ implémente les ports ; ne connaît ni la présentation ni Vue/Nuxt.",
      severity: "error",
      from: { path: `${FEATURE}/infrastructure` },
      to: { path: [`${FEATURE}/presentation`, "^src/app", UI_FRAMEWORKS] },
    },
    {
      name: "presentation-no-infrastructure",
      comment: "presentation/ appelle des cas d'utilisation ; jamais une implémentation concrète.",
      severity: "error",
      from: { path: `${FEATURE}/presentation` },
      to: { path: [`${FEATURE}/infrastructure`, "^src/app"] },
    },
    {
      name: "no-cross-feature",
      comment: "Une feature n'importe pas les entrailles d'une autre.",
      severity: "error",
      from: { path: `${FEATURE}/` },
      to: { path: "^src/features/", pathNot: ["^src/features/$1/"] },
    },
    {
      name: "shared-is-leaf",
      comment: "shared/ ne dépend ni des features ni de app/.",
      severity: "error",
      from: { path: "^src/shared" },
      to: { path: ["^src/features", "^src/app"] },
    },
    { name: "no-circular", severity: "error", from: {}, to: { circular: true } },
  ],
  options: {
    doNotFollow: { path: "node_modules" },
    exclude: { path: "\\.test\\.ts$" },
    enhancedResolveOptions: { extensions: [".ts", ".vue", ".js", ".json"] },
  },
};
