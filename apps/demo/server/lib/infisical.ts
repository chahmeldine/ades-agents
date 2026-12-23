// Infisical reste le coffre ; Acrom n'en est que l'interface. Les identifiants de la machine sont lus
// dans le fichier désigné par ACROM_MCP_CONFIG, jamais copiés ni placés dans l'environnement.
import { readFileSync } from "node:fs";

export interface InfisicalConfig { site: string; clientId: string; clientSecret: string; projectId: string; env: string }
export function infisicalConfig(): InfisicalConfig | null {
  // Auto-hébergé : le lanceur donne à chaque conteneur une identité qui ne voit que son propre coffre.
  const p = process.env;
  if (p.ACROM_INFISICAL_URL && p.ACROM_INFISICAL_CLIENT_ID && p.ACROM_INFISICAL_CLIENT_SECRET && p.ACROM_INFISICAL_PROJECT_ID)
  {
    const c = { site: p.ACROM_INFISICAL_URL, clientId: p.ACROM_INFISICAL_CLIENT_ID, clientSecret: p.ACROM_INFISICAL_CLIENT_SECRET, projectId: p.ACROM_INFISICAL_PROJECT_ID, env: "prod" };
    // Les programmes lancés ensuite (agents, terminal) n'en héritent pas.
    Reflect.deleteProperty(p, "ACROM_INFISICAL_CLIENT_SECRET");
    return c;
  }
  const file = process.env.ACROM_MCP_CONFIG;
  if (!file) return null;
  const e = JSON.parse(readFileSync(file, "utf8")).mcpServers["secrets-sync"].env;
  return { site: e.INFISICAL_SITE_URL, clientId: e.INFISICAL_CLIENT_ID, clientSecret: e.INFISICAL_CLIENT_SECRET, projectId: e.INFISICAL_PROJECT_ID, env: e.INFISICAL_ENV || "prod" };
}

export class InfisicalClient {
  private token = ""; private expires = 0;
  constructor(private readonly c: InfisicalConfig) {}
  private async call(path: string, init: RequestInit = {}) {
    if (Date.now() > this.expires) {
      const l = await fetch(`${this.c.site}/api/v1/auth/universal-auth/login`, { method: "POST", headers: { "content-type": "application/json" }, body: JSON.stringify({ clientId: this.c.clientId, clientSecret: this.c.clientSecret }) });
      if (!l.ok) throw new Error(`Infisical : connexion refusée (${l.status})`);
      const j: any = await l.json();
      this.token = j.accessToken; this.expires = Date.now() + (j.expiresIn - 60) * 1000;
    }
    return fetch(this.c.site + path, { ...init, headers: { authorization: `Bearer ${this.token}`, "content-type": "application/json" } });
  }
  /** Secrets d'un dossier. Un dossier absent est vide. */
  async read(folder: string): Promise<Record<string, string>> {
    const q = new URLSearchParams({ workspaceId: this.c.projectId, environment: this.c.env, secretPath: folder });
    const r = await this.call(`/api/v3/secrets/raw?${q}`);
    if (r.status === 404) return {};
    if (!r.ok) throw new Error(`Infisical : lecture impossible (${r.status})`);
    return Object.fromEntries(((await r.json()) as any).secrets.map((s: any) => [s.secretKey, s.secretValue]));
  }
  async write(folder: string, key: string, value: string) {
    // Crée les dossiers parents (une réponse « existe déjà » est sans effet).
    let parent = "/";
    for (const name of folder.split("/").filter(Boolean)) {
      await this.call("/api/v1/folders", { method: "POST", body: JSON.stringify({ workspaceId: this.c.projectId, environment: this.c.env, name, path: parent }) });
      parent = parent === "/" ? `/${name}` : `${parent}/${name}`;
    }
    const body = JSON.stringify({ workspaceId: this.c.projectId, environment: this.c.env, secretPath: folder, secretValue: value });
    let r = await this.call(`/api/v3/secrets/raw/${key}`, { method: "POST", body });
    if (r.status === 400) r = await this.call(`/api/v3/secrets/raw/${key}`, { method: "PATCH", body });
    if (!r.ok) throw new Error(`Infisical : écriture impossible (${r.status})`);
  }
}
