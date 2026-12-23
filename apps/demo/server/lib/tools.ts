// Un outil agit : service connecté, commande, navigateur ou script. Les deux derniers n'ont pas d'accès à fournir.
// Connexion : MCP, clé API ou jeton. La valeur va au Vault, jamais dans la base.
import { all, now, run } from "./db";
import { vault } from "./vault";

export type ToolMethod = "mcp" | "api" | "token" | "none";
const SUFFIX = { mcp: "MCP_TOKEN", api: "API_KEY", token: "ACCESS_TOKEN" };
export const connections = () => all<{ tool: string; method: ToolMethod; url: string; secret_key: string }>("select * from connections");
export async function connect(tool: string, method: ToolMethod, url: string, value: string) {
  if (method === "none") {
    run("insert or replace into connections values(?,?,?,?,?)", tool, method, "", "", now());
    return `${tool} ajouté à Mes outils.`;
  }
  if (method === "mcp" && !/^https:\/\/\S+$/.test(url)) throw new Error("Colle l'adresse du serveur MCP (https://…)");
  const key = `${tool.normalize("NFD").replace(/[\u0300-\u036f]/g, "").toUpperCase().replace(/[^A-Z0-9]+/g, "_").replace(/^_|_$/g, "")}_${SUFFIX[method]}`;
  const known = (await vault.listKeys({ kind: "global" })).includes(key);
  if (method !== "mcp" && !value && !known) throw new Error("Colle la clé ou le jeton");
  if (value) await vault.put({ kind: "global" }, key, value);
  run("insert or replace into connections values(?,?,?,?,?)", tool, method, method === "mcp" ? url : "", value || known ? key : "", now());
  return `${tool} connecté. La connexion n'a pas encore été testée auprès du service.`;
}
