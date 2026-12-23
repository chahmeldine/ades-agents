// Accès à la mémoire (Qdrant, Meilisearch) d'une personne ou d'une équipe : une clé qui n'ouvre que ses propres index.
import { createHash, createHmac } from "node:crypto";
import { readFileSync } from "node:fs";

const read = (name) => { try { return readFileSync(`/keys/${name}`, "utf8").trim(); } catch { return ""; } };
const MEILI = "http://meilisearch:7700", QDRANT = "http://qdrant:6333";
const call = async (url, method, headers, body) => {
  const r = await fetch(url, { method, headers: { "content-type": "application/json", ...headers }, body: body && JSON.stringify(body), signal: AbortSignal.timeout(10000) });
  return { status: r.status, json: await r.json().catch(() => null) };
};
const b64 = (v) => Buffer.from(JSON.stringify(v)).toString("base64url");

async function meiliKey(master, index, uid) {
  const auth = { authorization: `Bearer ${master}` };
  let r = await call(`${MEILI}/keys/${uid}`, "GET", auth);
  if (r.status === 404) r = await call(`${MEILI}/keys`, "POST", auth, { uid, indexes: [index], expiresAt: null, description: index,
    actions: ["search", "documents.add", "documents.delete", "settings.update", "indexes.create", "tasks.get"] });
  if (!r.json?.key) throw new Error(`Meilisearch ${r.status}`);
  return r.json.key;
}
async function qdrantToken(master, index) {
  const sizes = { text: 384, image: 512 };
  for (const [kind, size] of Object.entries(sizes)) {
    const url = `${QDRANT}/collections/${index}-${kind}`, auth = { "api-key": master };
    if ((await call(url, "GET", auth)).status !== 404) continue;
    const r = await call(url, "PUT", auth, { vectors: { size, distance: "Cosine" } });
    if (r.status !== 200 && r.status !== 409) throw new Error(`Qdrant ${r.status}`);
  }
  // JWT HS256 signé avec la clé de Qdrant : lecture et écriture sur ces deux collections seulement.
  const body = `${b64({ alg: "HS256", typ: "JWT" })}.${b64({ access: Object.keys(sizes).map((k) => ({ collection: `${index}-${k}`, access: "rw" })) })}`;
  return `${body}.${createHmac("sha256", master).update(body).digest("base64url")}`;
}

/** Variables d'environnement de la mémoire pour le conteneur `id`. Sans mémoire joignable, Acrom marche sans recherche. */
export async function memoire(id) {
  const meili = read("meili"), qdrant = read("qdrant");
  if (!meili || !qdrant) return [];
  const index = `acrom-${id}`, h = createHash("sha256").update(`acrom:${id}`).digest("hex");
  const uid = `${h.slice(0, 8)}-${h.slice(8, 12)}-4${h.slice(13, 16)}-8${h.slice(17, 20)}-${h.slice(20, 32)}`;
  try {
    const [mk, qk] = await Promise.all([meiliKey(meili, index, uid), qdrantToken(qdrant, index)]);
    return ["ACROM_AGENTS_URL=http://agents:8000", `ACROM_MEILI_URL=${MEILI}`, `ACROM_MEILI_KEY=${mk}`, `ACROM_QDRANT_URL=${QDRANT}`, `ACROM_QDRANT_KEY=${qk}`, `ACROM_RAG_INDEX=${index}`];
  } catch (e) { console.error("mémoire indisponible :", e.message); return []; }
}
