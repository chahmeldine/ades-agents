import { isAbsolute, relative, resolve } from "node:path";

export function allowedPath(cwd: string, p: string) {
  const rel = relative(cwd, resolve(cwd, p));
  if (rel.startsWith("..") || isAbsolute(rel)) return false;
  return !/(^|[\\/])(\.env[^\\/]*|\.git|\.ssh|\.aws|\.vercel|env_variables\.json)([\\/]|$)/i.test(rel);
}
