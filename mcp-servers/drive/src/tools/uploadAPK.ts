/**
 * tools/uploadAPK.ts
 * Envoie un fichier .apk dans le dossier Drive dédié.
 *
 * Entrée :
 *  - apkPath : chemin local du fichier .apk (produit par la CI)
 *  - version : ex "1.4.2" (sert à nommer le fichier sur Drive)
 *
 * Sortie : id du fichier Drive + lien de partage.
 */

import { promises as fs } from "node:fs";
import path from "node:path";
import { z } from "zod";
import { getDriveClient, bufferToStream } from "../client.js";

export const uploadAPKSchema = {
  apkPath: z.string().describe("Chemin local du fichier .apk à uploader"),
  version: z.string().describe('Version, ex "1.4.2"'),
};

export async function uploadAPK(args: {
  apkPath: string;
  version: string;
}): Promise<{ fileId: string; name: string; link: string }> {
  const { apkPath, version } = args;

  // Vérifie que le fichier existe et que c'est bien un .apk
  if (path.extname(apkPath).toLowerCase() !== ".apk") {
    throw new Error(`Le fichier n'est pas un .apk : ${apkPath}`);
  }
  const buffer = await fs.readFile(apkPath); // lève une erreur claire si absent

  const { drive, folderId } = getDriveClient();
  const fileName = `app-${version}.apk`;

  const res = await drive.files.create({
    requestBody: {
      name: fileName,
      parents: [folderId],
      // propriété custom pour retrouver "la dernière" plus tard
      appProperties: { version, kind: "apk" },
    },
    media: {
      mimeType: "application/vnd.android.package-archive",
      body: bufferToStream(buffer),
    },
    fields: "id, name, webViewLink",
  });

  const fileId = res.data.id!;
  const name = res.data.name ?? fileName;

  // Rend le fichier accessible via lien (lecture seule)
  await drive.permissions.create({
    fileId,
    requestBody: { role: "reader", type: "anyone" },
  });

  const link =
    res.data.webViewLink ?? `https://drive.google.com/file/d/${fileId}/view`;

  return { fileId, name, link };
}
