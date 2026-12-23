/**
 * secrets.ts — MCP supabase
 */

export interface SupabaseCredentials {
  /** Clé d'accès à l'API Management Supabase. */
  managementApiKey: string;
  /** ID du projet Supabase cible. */
  projectRef: string;
}

export function loadSupabaseCredentials(): SupabaseCredentials {
  const managementApiKey = process.env.SUPABASE_MANAGEMENT_API_KEY;
  const projectRef = process.env.SUPABASE_PROJECT_REF;

  if (!managementApiKey) throw new Error("SUPABASE_MANAGEMENT_API_KEY manquant.");
  if (!projectRef) throw new Error("SUPABASE_PROJECT_REF manquant.");

  return { managementApiKey, projectRef };
}
