// Terminal d'un Space de code : les commandes tapées PAR L'HUMAIN, dans le dossier du Space. Aucun agent n'y a accès.
import { spawn, type ChildProcess } from "node:child_process";
import { existsSync, statSync } from "node:fs";
import { relative, resolve } from "node:path";

interface Term { cwd: string; output: string; proc?: ChildProcess }
const terms = new Map<string, Term>();
// Le serveur peut avoir des secrets dans son environnement : le terminal ne reçoit que le nécessaire.
const env = () => Object.fromEntries(["PATH", "Path", "PATHEXT", "SystemRoot", "SystemDrive", "ComSpec", "TEMP", "TMP", "APPDATA", "LOCALAPPDATA", "USERPROFILE", "HOME", "ProgramFiles", "ProgramData", "LANG"].flatMap((k) => (process.env[k] ? [[k, process.env[k]!]] : [])));

function term(key: string, root: string) {
  let t = terms.get(key);
  if (!t || relative(root, t.cwd).startsWith("..")) terms.set(key, (t = { cwd: root, output: "" }));
  return t;
}
const add = (t: Term, text: string) => (t.output = (t.output + text.replace(/\x1b\[[0-9;?]*[A-Za-z]/g, "")).slice(-100000));
export function state(key: string, root: string) {
  const t = term(key, root);
  return { output: t.output, running: !!t.proc, cwd: relative(root, t.cwd).replace(/\\/g, "/") };
}
export function exec(key: string, root: string, command: string) {
  const t = term(key, root);
  if (t.proc) throw new Error("Une commande tourne déjà : arrête-la d'abord");
  add(t, `\n> ${command}\n`);
  if (command === "clear" || command === "cls") return void (t.output = "");
  const cd = /^cd(?:\s+(.*))?$/.exec(command.trim());
  if (cd) {
    const target = resolve(t.cwd, (cd[1] ?? "").replace(/^["']|["']$/g, "") || root);
    if (relative(root, target).startsWith("..") || !existsSync(target) || !statSync(target).isDirectory()) return void add(t, "Dossier introuvable dans ce Space\n");
    return void (t.cwd = target);
  }
  const win = process.platform === "win32";
  const p = spawn(win ? "powershell.exe" : "/bin/sh", win ? ["-NoProfile", "-NonInteractive", "-Command", `[Console]::OutputEncoding=[Text.Encoding]::UTF8; ${command}`] : ["-c", command], { cwd: t.cwd, env: env(), stdio: ["ignore", "pipe", "pipe"] });
  t.proc = p;
  p.stdout!.on("data", (d) => add(t, String(d)));
  p.stderr!.on("data", (d) => add(t, String(d)));
  p.on("error", (e) => { add(t, `${e.message}\n`); t.proc = undefined; });
  p.on("close", (code) => { if (code) add(t, `(code ${code})\n`); t.proc = undefined; });
}
export function stop(key: string) {
  const p = terms.get(key)?.proc;
  if (!p?.pid) return;
  if (process.platform === "win32") spawn("taskkill", ["/pid", String(p.pid), "/T", "/F"]);
  else p.kill();
}
