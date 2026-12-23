# figma-mcp

Serveur MCP qui lit `app-manifest/design-tokens.json` et pousse les tokens
comme **Variables Figma** via `POST /v1/files/:file_key/variables`.

## ⚠️ Nécessite un plan Figma Enterprise

Cette API précise (Variables via REST) est **réservée au plan Enterprise**
de Figma — non disponible en Free, Professional, ni Organization (vérifié
dans la doc développeur Figma). Un token d'accès personnel valide ne suffit
pas : sans Enterprise, chaque appel de ce MCP échouera, quel que soit le
token utilisé.

**Si tu n'as pas Figma Enterprise, utilise Penpot à la place** (gratuit,
auto-hébergeable, tokens W3C DTCG natifs, MCP officiel maintenu par Penpot
lui-même) — voir `docs/penpot-setup.md`. C'est l'option recommandée par
défaut pour ce template.

## Installer (si tu as bien Figma Enterprise)

```bash
cd mcp-servers/figma
npm install
npm run build
```

## Secrets (via le coffre-fort)

| Variable | Contenu |
|---|---|
| `FIGMA_ACCESS_TOKEN` | token d'accès personnel Figma (compte avec accès Enterprise au fichier) |
| `FIGMA_FILE_KEY` | clé du fichier Figma cible (dans l'URL : `figma.com/file/<FILE_KEY>/...`) |

## Utilisation

- `pushTokens()` → lit `app-manifest/design-tokens.json`, crée/met à jour les
  Variables Figma correspondantes (collections par niveau : primitif →
  sémantique → composant).
