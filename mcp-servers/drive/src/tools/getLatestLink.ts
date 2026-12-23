/**
 * tools/getLatestLink.ts
 * Renvoie le lien de la dernière APK uploadée dans le dossier Drive.
 * "Dernière" = fichier .apk le plus récemment créé dans le dossier.
 */

import { getDriveClient } from "../client.js";

export const getLatestLinkSchema = {}; // aucun paramètre

export async function getLatestLink(): Promise<{
  version: string | null;
  name: string;
  link: string;
} | null> {
  const { drive, folderId } = getDriveClient();

  const res = await drive.files.list({
    q: `'${folderId}' in parents and mimeType='application/vnd.android.package-archive' and trashed=false`,
    orderBy: "createdTime desc",
    pageSize: 1,
    fields: "files(id, name, webViewLink, appProperties)",
  });

  const file = res.data.files?.[0];
  if (!file || !file.id) return null;

  const link =
    file.webViewLink ?? `https://drive.google.com/file/d/${file.id}/view`;

  return {
    version: file.appProperties?.version ?? null,
    name: file.name ?? "unknown.apk",
    link,
  };
}
