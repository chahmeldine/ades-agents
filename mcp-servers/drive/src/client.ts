/**
 * client.ts
 * Construit un client Google Drive authentifié à partir des credentials
 * fournis par le coffre-fort. Centralise tout l'accès à l'API : les tools
 * ne parlent jamais directement à googleapis.
 */

import { google, drive_v3 } from "googleapis";
import { Readable } from "node:stream";
import { loadDriveCredentials } from "./secrets.js";

let cachedClient: drive_v3.Drive | null = null;
let cachedFolderId: string | null = null;

/** Renvoie un client Drive authentifié (mis en cache après le 1er appel). */
export function getDriveClient(): { drive: drive_v3.Drive; folderId: string } {
  if (cachedClient && cachedFolderId) {
    return { drive: cachedClient, folderId: cachedFolderId };
  }

  const { serviceAccountJson, apkFolderId } = loadDriveCredentials();
  const credentials = JSON.parse(serviceAccountJson);

  const auth = new google.auth.GoogleAuth({
    credentials,
    scopes: ["https://www.googleapis.com/auth/drive"],
  });

  cachedClient = google.drive({ version: "v3", auth });
  cachedFolderId = apkFolderId;
  return { drive: cachedClient, folderId: cachedFolderId };
}

/** Convertit un Buffer en flux lisible pour l'upload. */
export function bufferToStream(buffer: Buffer): Readable {
  return Readable.from(buffer);
}
