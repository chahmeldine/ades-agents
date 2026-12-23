/**
 * secrets.ts — MCP github
 */

export interface GitHubCredentials {
  token: string;
  owner: string;
  repo: string;
}

export function loadGitHubCredentials(): GitHubCredentials {
  const token = process.env.GITHUB_TOKEN;
  const owner = process.env.GITHUB_OWNER;
  const repo = process.env.GITHUB_REPO;

  if (!token) throw new Error("GITHUB_TOKEN manquant.");
  if (!owner) throw new Error("GITHUB_OWNER manquant.");
  if (!repo) throw new Error("GITHUB_REPO manquant.");

  return { token, owner, repo };
}
