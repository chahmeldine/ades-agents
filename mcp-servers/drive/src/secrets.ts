/**
 * secrets.ts
 * Récupère les identifiants Google Drive SANS jamais les coder en dur.
 *
 * Ordre de résolution :
 *  1. Variable d'environnement injectée par le coffre-fort (secrets-sync)
 *  2. (option future) appel direct au MCP secrets-sync
 *
 * Le token ne transite jamais par le contexte de l'IA : il est lu ici,
 * côté serveur, au moment de l'appel API uniquement.
 */

export interface DriveCredentials {
  /** Contenu JSON d'un compte de service Google (service account key). */
  serviceAccountJson: string;
  /** ID du dossier Drive où sont stockées les APK. */
  apkFolderId: string;
}

export function loadDriveCredentials(): DriveCredentials {
  const serviceAccountJson = process.env.GOOGLE_DRIVE_SA_JSON;
  const apkFolderId = process.env.GOOGLE_DRIVE_APK_FOLDER_ID;

  if (!serviceAccountJson) {
    throw new Error(
      "GOOGLE_DRIVE_SA_JSON manquant. Le coffre-fort (secrets-sync) doit l'injecter."
    );
  }
  if (!apkFolderId) {
    throw new Error(
      "GOOGLE_DRIVE_APK_FOLDER_ID manquant. Définis le dossier Drive cible."
    );
  }

  return { serviceAccountJson, apkFolderId };
}
