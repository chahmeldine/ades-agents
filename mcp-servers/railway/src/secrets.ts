/**
 * secrets.ts — MCP railway
 */

export interface RailwayCredentials {
  /** Token API Railway. */
  apiToken: string;
  /** ID du projet Railway. */
  projectId: string;
}

export function loadRailwayCredentials(): RailwayCredentials {
  const apiToken = process.env.RAILWAY_API_TOKEN;
  const projectId = process.env.RAILWAY_PROJECT_ID;

  if (!apiToken) throw new Error("RAILWAY_API_TOKEN manquant.");
  if (!projectId) throw new Error("RAILWAY_PROJECT_ID manquant.");

  return { apiToken, projectId };
}
