# Penpot — configuration (design system, gratuit/self-hostable)

Alternative recommandée à Figma pour pousser `app-manifest/design-tokens.json`
vers un outil de design visuel. On n'écrit pas de code maison ici : Penpot
fournit son propre MCP officiel.

## Méthode recommandée — MCP hébergé (Penpot Cloud)

Le plus simple : Penpot Cloud expose un serveur MCP **hébergé** directement
(bêta), pas besoin de rien lancer en local.

1. Sur [design.penpot.app](https://design.penpot.app), va dans **Account
   Settings → Integrations → MCP Server**.
2. Active-le (**Status: Enabled**) si ce n'est pas déjà fait.
3. Clique **"Regenerate MCP Key"** pour obtenir une clé fraîche (par
   précaution si l'ancienne a pu être vue par quelqu'un d'autre).
4. Copie l'URL affichée (`https://design.penpot.app/mcp/stream?userToken=...`)
   — **c'est un vrai secret**, à traiter comme un mot de passe : jamais dans
   un chat, jamais commité.
5. Dans `.mcp.json` (gitignored, à la racine du repo), remplace le
   placeholder de l'entrée `penpot` par cette URL complète :
   ```json
   "penpot": {
     "command": "npx",
     "args": ["-y", "mcp-remote", "https://design.penpot.app/mcp/stream?userToken=TON_VRAI_TOKEN"]
   }
   ```
6. Redémarre Claude Code.

Pas de plugin à charger dans le navigateur, pas de process local à garder
ouvert — le MCP parle directement au compte Penpot Cloud.

## Alternative — self-hosted / MCP local (si tu self-host Penpot plus tard)

Si un jour tu auto-héberges Penpot (VPS), le MCP hébergé ci-dessus ne
s'applique plus — il faut alors le serveur MCP en local, connecté via un
plugin chargé dans le navigateur :

1. Lancer le serveur (première fois plus lent, il se build) :
   ```bash
   npx -y @penpot/mcp@latest
   ```
   Sert en local : HTTP/MCP sur `http://localhost:4401/mcp`, WebSocket
   (pont plugin) sur le port `4402`, plugin dev server sur `4400`.
2. Dans Penpot (ton instance self-hosted), sur le fichier design : menu
   **Plugins** → charger via l'URL `http://localhost:4400/manifest.json` →
   **"Connect to MCP server"** dans l'UI du plugin.
3. Garder l'onglet Penpot et le process local actifs pendant la session.
4. `.mcp.json` :
   ```json
   "penpot": {
     "command": "npx",
     "args": ["-y", "mcp-remote", "http://localhost:4401/mcp", "--allow-http"]
   }
   ```

## Utilisation (les deux méthodes)

Une fois connecté, demande simplement à Claude de pousser les tokens (ex:
*"pousse `app-manifest/design-tokens.json` vers Penpot"*) — l'agent utilise
les tools exposés par le MCP (création/synchro de tokens couleur, typo,
espacement...), sans plan payant requis contrairement à Figma Variables.
