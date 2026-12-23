// Un dépôt GitHub sert de source à un projet. Le jeton vient du Vault, passe par l'environnement
// du processus git, et n'est écrit ni dans la commande, ni dans le dépôt cloné.
import { execFile } from "node:child_process";
import { existsSync, mkdirSync } from "node:fs";
import { join } from "node:path";
import { promisify } from "node:util";
import { workspaceRoot } from "./files";
import { serverSecret } from "./vault";

export const GITHUB = /^https:\/\/github\.com\/([A-Za-z0-9-]+)\/([A-Za-z0-9_.-]+?)(\.git)?\/?$/;

export async function cloneRepo(url: string) {
  const [, owner, repo] = GITHUB.exec(url)!;
  if (repo!.startsWith(".")) throw new Error("Adresse de dépôt refusée");
  const token = await serverSecret("GITHUB_TOKEN").catch(() => ""); // un dépôt public se lit sans jeton
  const env = { ...process.env, GIT_TERMINAL_PROMPT: "0", ...(token ? { GIT_CONFIG_COUNT: "1", GIT_CONFIG_KEY_0: "http.https://github.com/.extraheader", GIT_CONFIG_VALUE_0: `AUTHORIZATION: basic ${Buffer.from(`x-access-token:${token}`).toString("base64")}` } : {}) };
  const parent = join(workspaceRoot, ".depots", owner!), dir = join(parent, repo!);
  mkdirSync(parent, { recursive: true });
  const args = existsSync(join(dir, ".git")) ? ["-C", dir, "pull", "--ff-only"] : ["clone", "--depth", "1", "--", `https://github.com/${owner}/${repo}.git`, dir];
  try { await promisify(execFile)("git", args, { env, timeout: 180_000, windowsHide: true }); }
  catch { throw new Error("GitHub refuse l'accès à ce dépôt, ou il est introuvable."); }
  return dir;
}
