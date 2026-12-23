import { z } from "zod";
import { figmaRequest } from "../client.js";
import { loadFigmaCredentials } from "../secrets.js";

export const getFileInfoSchema = z.object({});

export async function runGetFileInfo(): Promise<{ name: string; lastModified: string; version: string }> {
  const { fileKey } = loadFigmaCredentials();
  const data = await figmaRequest<{ name: string; lastModified: string; version: string }>(
    `/files/${fileKey}?depth=1`
  );
  return { name: data.name, lastModified: data.lastModified, version: data.version };
}
