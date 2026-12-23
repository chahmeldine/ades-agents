// Abonnement ChatGPT en auto-hébergé : connexion par lien + code (`codex login --device-auth`),
// sans navigateur dans le conteneur. La session reste dans le volume de l'espace.
import { spawn, spawnSync, type ChildProcess } from "node:child_process";
import { existsSync } from "node:fs";
import { homedir } from "node:os";
import { join } from "node:path";

const bin = () => join(process.cwd(), "node_modules", "@openai", "codex", "bin", "codex.js");
const env = () => ({ PATH: process.env.PATH, HOME: process.env.HOME });
let pending: { proc: ChildProcess; output: string } | undefined;

export const connected = () => existsSync(join(homedir(), ".codex", "auth.json"));
/** Les agents utilisent l'abonnement dès qu'il est connecté, et arrêtent dès qu'il ne l'est plus. */
export function applyProvider() {
  if (connected()) process.env.ACROM_PROVIDER = "codex";
  else if (process.env.ACROM_PROVIDER === "codex") delete process.env.ACROM_PROVIDER;
}
const read = () => {
  const text = (pending?.output ?? "").replace(/\x1b\[[0-9;?]*[A-Za-z]/g, "");
  return { connected: connected(), pending: !!pending, url: /https:\/\/\S+/.exec(text)?.[0] ?? "", code: /\b[A-Z0-9]{4,6}-[A-Z0-9]{4,6}\b/.exec(text)?.[0] ?? "" };
};
export const status = () => read();
export async function start() {
  if (connected() || pending) return read();
  const proc = spawn(process.execPath, [bin(), "login", "--device-auth"], { env: env(), stdio: ["ignore", "pipe", "pipe"] });
  const mine = (pending = { proc, output: "" });
  const add = (d: Buffer) => (mine.output = (mine.output + d).slice(-5000));
  proc.stdout!.on("data", add);
  proc.stderr!.on("data", add);
  const timer = setTimeout(() => proc.kill(), 16 * 60000);
  const end = () => { clearTimeout(timer); if (pending === mine) pending = undefined; };
  proc.on("error", end);
  proc.on("close", end);
  for (let i = 0; i < 30 && pending === mine && !read().code; i++) await new Promise((r) => setTimeout(r, 500));
  return read();
}
export function logout() {
  pending?.proc.kill();
  pending = undefined;
  spawnSync(process.execPath, [bin(), "logout"], { env: env(), timeout: 20000 });
  return read();
}
