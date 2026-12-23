/**
 * client.ts — MCP github
 * Client Octokit centralisé. Les tools ne créent jamais leur propre instance.
 */

import { Octokit } from "@octokit/rest";
import { loadGitHubCredentials } from "./secrets.js";

let cached: Octokit | null = null;

export function getOctokit(): Octokit {
  if (cached) return cached;
  const { token } = loadGitHubCredentials();
  cached = new Octokit({ auth: token });
  return cached;
}

export function getRepo() {
  return loadGitHubCredentials();
}
