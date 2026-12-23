// Vault d'une personne ou d'une équipe, créé ici par le lanceur à la création du compte : personne ne touche à un tableau de bord.
// Trois façons : OpenBao (ACROM_OPENBAO=1, tout par API, y compris le compte de la personne), Infisical auto-hébergé,
// ou Infisical Cloud (une identité admin de ton organisation, dans .env).
import { randomBytes } from "node:crypto";
import { existsSync, readFileSync, writeFileSync } from "node:fs";

const e = process.env;
const self = e.ACROM_INFISICAL_SELF === "1";
const bao = e.ACROM_OPENBAO === "1";
const BAO = (e.ACROM_OPENBAO_URL || "http://openbao:8200").replace(/\/+$/, "");
const MOUNT = "acrom";
const cloud = !self && !bao && Boolean(e.ACROM_INFISICAL_ADMIN_CLIENT_ID && e.ACROM_INFISICAL_ADMIN_CLIENT_SECRET && e.ACROM_INFISICAL_ORG_ID);
const SITE = self ? "http://infisical:8080" : (e.ACROM_INFISICAL_URL || "https://app.infisical.com").replace(/\/+$/, "");
const ADMIN = "/admin/infisical.json";
const call = async (path, method, token, body) => {
  const r = await fetch(SITE + path, { method, headers: { "content-type": "application/json", ...(token ? { authorization: `Bearer ${token}` } : {}) }, body: body && JSON.stringify(body), signal: AbortSignal.timeout(15000) });
  const json = await r.json().catch(() => null);
  if (!r.ok) throw new Error(`Infisical ${method} ${path} → ${r.status} ${json?.message ?? ""}`);
  return json;
};

let booting;
async function admin() {
  if (cloud) {
    const r = await call("/api/v1/auth/universal-auth/login", "POST", null, { clientId: e.ACROM_INFISICAL_ADMIN_CLIENT_ID, clientSecret: e.ACROM_INFISICAL_ADMIN_CLIENT_SECRET });
    return { token: r.accessToken, org: e.ACROM_INFISICAL_ORG_ID };
  }
  if (existsSync(ADMIN)) return JSON.parse(readFileSync(ADMIN, "utf8"));
  booting ??= (async () => {
    const r = await call("/api/v1/admin/bootstrap", "POST", null, { email: "lanceur@acrom.local", password: randomBytes(32).toString("base64url"), organization: "Acrom" });
    const out = { token: r.identity.credentials.token, org: r.organization.id };
    writeFileSync(ADMIN, JSON.stringify(out), { mode: 0o600 });
    return out;
  })().finally(() => (booting = undefined));
  return booting;
}

async function create(id, file) {
  const { token, org } = await admin();
  const name = `acrom-${id}`.toLowerCase();
  const created = await call("/api/v2/workspace", "POST", token, { projectName: name, slug: name.slice(0, 36), shouldCreateDefaultEnvs: true });
  const project = (created.project ?? created.workspace).id;
  const { identity } = await call("/api/v1/identities", "POST", token, { name, organizationId: org, role: "no-access" });
  const { identityUniversalAuth } = await call(`/api/v1/auth/universal-auth/identities/${identity.id}`, "POST", token, {});
  const { clientSecret } = await call(`/api/v1/auth/universal-auth/identities/${identity.id}/client-secrets`, "POST", token, {});
  await call(`/api/v2/workspace/${project}/identity-memberships/${identity.id}`, "POST", token, { role: "member" });
  const env = [`ACROM_INFISICAL_URL=${SITE}`, `ACROM_INFISICAL_CLIENT_ID=${identityUniversalAuth.clientId}`, `ACROM_INFISICAL_CLIENT_SECRET=${clientSecret}`, `ACROM_INFISICAL_PROJECT_ID=${project}`];
  writeFileSync(file, JSON.stringify(env), { mode: 0o600 });
  console.log(`Vault Infisical créé pour ${id}`);
  return env;
}

// ---- OpenBao ----
const baoCall = async (path, method, token, body, ...fine) => {
  const r = await fetch(`${BAO}/v1/${path}`, { method, headers: { "content-type": "application/json", ...(token ? { "x-vault-token": token } : {}) }, body: body && JSON.stringify(body), signal: AbortSignal.timeout(15000) });
  const json = await r.json().catch(() => null);
  if (!r.ok && !fine.includes(r.status)) throw new Error(`OpenBao ${method} ${path} → ${r.status} ${(json?.errors ?? []).join(" ")}`);
  return json;
};
const BAO_FILE = "/admin/openbao.json";
let baoBooting;
/** Initialise (une seule fois), ouvre et prépare OpenBao. Les clés d'ouverture restent dans le volume que seul le lanceur voit. */
function baoRoot() {
  baoBooting ??= (async () => {
    let st;
    for (let i = 0; i < 60; i++) { try { st = await baoCall("sys/seal-status", "GET"); break; } catch { await new Promise((r) => setTimeout(r, 1000)); } }
    if (!st) throw new Error("OpenBao ne répond pas");
    let keys = existsSync(BAO_FILE) ? JSON.parse(readFileSync(BAO_FILE, "utf8")) : null;
    if (!st.initialized) {
      const r = await baoCall("sys/init", "PUT", null, { secret_shares: 1, secret_threshold: 1 });
      keys = { unseal: r.keys[0], root: r.root_token };
      writeFileSync(BAO_FILE, JSON.stringify(keys), { mode: 0o600 });
    }
    if (!keys) throw new Error("OpenBao est initialisé mais ses clés ne sont pas dans /admin : restaure le volume coffre-admin.");
    if ((await baoCall("sys/seal-status", "GET")).sealed) await baoCall("sys/unseal", "PUT", null, { key: keys.unseal });
    // Après l'ouverture, le nœud met un instant à devenir actif : on attend avant d'écrire.
    for (let i = 0; i < 30; i++) { try { const h = await fetch(`${BAO}/v1/sys/health`, { signal: AbortSignal.timeout(3000) }); if (h.status === 200) break; } catch {} await new Promise((r) => setTimeout(r, 1000)); }
    await baoCall(`sys/mounts/${MOUNT}`, "POST", keys.root, { type: "kv", options: { version: "2" } }, 400);
    await baoCall("sys/auth/userpass", "POST", keys.root, { type: "userpass" }, 400);
    return keys.root;
  })().catch((err) => { baoBooting = undefined; throw err; });
  return baoBooting;
}
const cap = (id, caps, meta) => `path "${MOUNT}/data/${id}/*" { capabilities = ${JSON.stringify(caps)} }\npath "${MOUNT}/metadata/${id}/*" { capabilities = ${JSON.stringify(meta)} }\npath "${MOUNT}/metadata/${id}" { capabilities = ["list"] }\n`;
const FULL = ["create", "read", "update", "patch", "delete", "list"];
async function createBao(id, file) {
  const root = await baoRoot();
  // Trois droits sur l'espace : tout (le conteneur), modifier et lire (les membres d'une équipe, depuis l'interface d'OpenBao).
  await baoCall(`sys/policies/acl/acrom-${id}`, "PUT", root, { policy: cap(id, FULL, ["read", "list", "delete"]) });
  await baoCall(`sys/policies/acl/acrom-${id}-modifier`, "PUT", root, { policy: cap(id, FULL, ["read", "list"]) });
  await baoCall(`sys/policies/acl/acrom-${id}-lire`, "PUT", root, { policy: cap(id, ["read", "list"], ["read", "list"]) });
  const t = await baoCall("auth/token/create", "POST", root, { policies: [`acrom-${id}`], period: "8760h", renewable: true, no_parent: true, display_name: `acrom-${id}` });
  const env = [`ACROM_OPENBAO_URL=${BAO}`, `ACROM_OPENBAO_TOKEN=${t.auth.client_token}`, `ACROM_OPENBAO_MOUNT=${MOUNT}`, `ACROM_OPENBAO_SPACE=${id}`];
  writeFileSync(file, JSON.stringify(env), { mode: 0o600 });
  console.log(`Vault OpenBao créé pour ${id}`);
  return env;
}
// Identifiant OpenBao : l'email, avec « _at_ » à la place de l'arobase (OpenBao refuse ce caractère dans un identifiant).
const login = (email) => `u-${String(email).toLowerCase().replace("@", "_at_").replace(/[^a-z0-9_.-]/g, "-").slice(0, 120)}`;
/** Le compte OpenBao de la personne : même email et même mot de passe qu'Acrom, avec ses droits sur son espace et ceux de ses équipes. */
export async function compte({ id, email, password, equipes = [] }) {
  if (!bao) return;
  await coffre(id);
  const root = await baoRoot();
  const policies = [`acrom-${id}`, ...equipes.filter((t) => /^[a-f0-9]{32}$/.test(t.id)).map((t) => `acrom-${t.id}-${t.droit === "lire" ? "lire" : "modifier"}`)];
  const user = `auth/userpass/users/${login(email)}`;
  const exists = (await baoCall(user, "GET", root, null, 404))?.data;
  if (password) await baoCall(exists ? `${user}/password` : user, "POST", root, exists ? { password } : { password, token_policies: policies });
  if (exists || !password) await baoCall(user, "POST", root, { token_policies: policies });
}

const running = new Map();
/** Variables d'environnement du Vault pour le conteneur `id`, créé la première fois. Sans Infisical configuré : [] (coffre chiffré local). */
export async function coffre(id) {
  if (!self && !cloud && !bao) return [];
  const file = `/admin/coffre-${id}.json`;
  if (existsSync(file)) return JSON.parse(readFileSync(file, "utf8"));
  if (!running.has(id)) running.set(id, (bao ? createBao : create)(id, file).finally(() => running.delete(id)));
  // Infisical demandé mais en échec : on ne range pas les secrets ailleurs sans le dire.
  return running.get(id);
}
