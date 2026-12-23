// Un zip déposé dans une discussion est déplié dans « imports/ » : secrets, dépendances et trop gros sont laissés de côté.
import { unzipSync } from "fflate";
import { freePath, IGNORED, save } from "./files";

const SECRET = /(^|\/)(\.mcp\.json|id_rsa|id_ed25519|secrets?\.(json|ya?ml)|[^/]*\.(pem|key|p12|pfx|age))$/i;
const MAX_FILES = 600, MAX_FILE = 25_000_000, MAX_TOTAL = 200_000_000;

export function unzipInto(dir: string, zipName: string, data: Uint8Array) {
  const root = freePath(dir, `imports/${zipName.replace(/\.zip$/i, "").replace(/[:*?"<>|\\/]/g, "_") || "import"}`);
  let skipped = 0, files = 0, total = 0;
  const clean = (n: string) => n.split(/[\\/]/).filter((s) => s && s !== "." && s !== "..").map((s) => s.replace(/[:*?"<>|]/g, "_")).join("/");
  const entries = unzipSync(data, { filter: (f) => {
    if (f.name.endsWith("/")) return false;
    const name = clean(f.name);
    // Les tailles annoncées bornent la décompression (archive piégée).
    if (!name || IGNORED.test(name) || SECRET.test(name) || /(^|\/)(__MACOSX|\.DS_Store)/.test(name) || f.originalSize > MAX_FILE || files >= MAX_FILES || total + f.originalSize > MAX_TOTAL) { skipped++; return false; }
    files++; total += f.originalSize;
    return true;
  } });
  for (const [name, bytes] of Object.entries(entries)) save(dir, `${root}/${clean(name)}`, Buffer.from(bytes));
  return { root, files, skipped };
}
