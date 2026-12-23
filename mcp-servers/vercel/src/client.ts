/**
 * client.ts — MCP vercel
 * Couche d'accès à l'API REST Vercel v9.
 */

import { loadVercelCredentials } from "./secrets.js";

const VERCEL_API = "https://api.vercel.com";

export async function vercelRequest<T>(
  path: string,
  options: RequestInit = {}
): Promise<T> {
  const { token, teamId } = loadVercelCredentials();
  const url = new URL(`${VERCEL_API}${path}`);
  if (teamId) url.searchParams.set("teamId", teamId);

  const res = await fetch(url.toString(), {
    ...options,
    headers: {
      Authorization: `Bearer ${token}`,
      "Content-Type": "application/json",
      ...(options.headers ?? {}),
    },
  });

  if (!res.ok) {
    const body = await res.text();
    throw new Error(`Vercel API ${res.status}: ${body}`);
  }
  return res.json() as Promise<T>;
}
