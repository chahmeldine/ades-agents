/**
 * secrets.ts — MCP figma
 * Charge le token Figma depuis l'environnement (injecté par secrets-sync).
 */

export interface FigmaCredentials {
  /** Token d'accès personnel Figma. */
  accessToken: string;
  /** ID du fichier Figma cible. */
  fileKey: string;
}

export function loadFigmaCredentials(): FigmaCredentials {
  const accessToken = process.env.FIGMA_ACCESS_TOKEN;
  const fileKey = process.env.FIGMA_FILE_KEY;

  if (!accessToken) {
    throw new Error("FIGMA_ACCESS_TOKEN manquant. Exécuter secrets-sync d'abord.");
  }
  if (!fileKey) {
    throw new Error("FIGMA_FILE_KEY manquant. Définir l'ID du fichier Figma cible.");
  }

  return { accessToken, fileKey };
}
