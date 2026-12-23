/**
 * secrets.ts — MCP vercel
 */

export interface VercelCredentials {
  token: string;
  teamId?: string;
  projectId: string;
}

export function loadVercelCredentials(): VercelCredentials {
  const token = process.env.VERCEL_TOKEN;
  const projectId = process.env.VERCEL_PROJECT_ID;

  if (!token) throw new Error("VERCEL_TOKEN manquant.");
  if (!projectId) throw new Error("VERCEL_PROJECT_ID manquant.");

  return { token, teamId: process.env.VERCEL_TEAM_ID, projectId };
}
