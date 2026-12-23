# drive-mcp

Serveur MCP pour distribuer des **APK Android** via Google Drive.
Deux tools : `uploadAPK` et `getLatestLink`.

## 1. Installer

```bash
cd mcp-servers/drive
npm install
npm run build
```

## 2. Prérequis Google Drive (une fois)

1. Crée un **compte de service** (service account) dans Google Cloud Console.
2. Active l'**API Google Drive** pour le projet.
3. Télécharge la clé JSON du compte de service.
4. Crée un dossier Drive pour les APK, puis **partage ce dossier** avec
   l'email du compte de service (droit Éditeur).
5. Récupère l'**ID du dossier** (dans l'URL Drive : `.../folders/<ID>`).

## 3. Secrets (via le coffre-fort)

Le serveur lit deux variables d'environnement, injectées par `secrets-sync` :

| Variable | Contenu |
|----------|---------|
| `GOOGLE_DRIVE_SA_JSON` | le JSON du compte de service (en une ligne) |
| `GOOGLE_DRIVE_APK_FOLDER_ID` | l'ID du dossier Drive cible |

Ces valeurs ne sont jamais codées en dur ni exposées à l'IA.

## 4. Déclarer dans ton outil

Même serveur pour Claude Code / Codex / Antigravity. Exemple :

```json
{
  "mcpServers": {
    "drive": {
      "command": "node",
      "args": ["./mcp-servers/drive/build/index.js"],
      "env": {
        "GOOGLE_DRIVE_SA_JSON": "...",
        "GOOGLE_DRIVE_APK_FOLDER_ID": "..."
      }
    }
  }
}
```

En production, laisse le coffre-fort injecter `env` plutôt que de l'écrire ici.

## 5. Utilisation

- `uploadAPK({ apkPath: "./build/app-release.apk", version: "1.4.2" })`
  → upload + renvoie le lien de partage.
- `getLatestLink()` → renvoie le lien de la dernière APK.

## Étendre plus tard

Pour la MAJ auto dans l'app : ajouter un tool `setLatest` + un fichier
`version.json` lu par l'app Flutter au démarrage.
