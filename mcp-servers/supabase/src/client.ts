/**
 * client.ts — MCP supabase
 * Couche d'accès à l'API Management Supabase v1.
 */

import { loadSupabaseCredentials } from "./secrets.js";

const SUPABASE_MGMT_API = "https://api.supabase.com/v1";

export async function supabaseRequest<T>(
  path: string,
  options: RequestInit = {}
): Promise<T> {
  const { managementApiKey } = loadSupabaseCredentials();

  const res = await fetch(`${SUPABASE_MGMT_API}${path}`, {
    ...options,
    headers: {
      Authorization: `Bearer ${managementApiKey}`,
      "Content-Type": "application/json",
      ...(options.headers ?? {}),
    },
  });

  if (!res.ok) {
    const body = await res.text();
    throw new Error(`Supabase API ${res.status}: ${body}`);
  }
  return res.json() as Promise<T>;
}
