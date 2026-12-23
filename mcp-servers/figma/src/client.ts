/**
 * client.ts — MCP figma
 * Couche d'accès à l'API REST Figma (v1).
 * Tous les tools passent par ici — jamais d'appel fetch direct dans les tools.
 */

import { loadFigmaCredentials } from "./secrets.js";

const FIGMA_API = "https://api.figma.com/v1";

export async function figmaRequest<T>(
  path: string,
  options: RequestInit = {}
): Promise<T> {
  const { accessToken } = loadFigmaCredentials();
  const res = await fetch(`${FIGMA_API}${path}`, {
    ...options,
    headers: {
      "X-Figma-Token": accessToken,
      "Content-Type": "application/json",
      ...(options.headers ?? {}),
    },
  });

  if (!res.ok) {
    const body = await res.text();
    throw new Error(`Figma API ${res.status}: ${body}`);
  }
  return res.json() as Promise<T>;
}
