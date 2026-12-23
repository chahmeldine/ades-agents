// lib.mjs — CLI DNS : règles de garde-fou + provider cPanel (o2switch).
// Aucune dépendance. `fetch` est injectable pour les tests.
// Le jeton ne passe que dans l'en-tête Authorization, jamais dans l'URL, les logs ou les erreurs.

export const ALLOWED_TYPES = ["A", "AAAA", "CNAME", "TXT"];

// Noms qui portent déjà le mail / l'hébergement WordPress : jamais touchés.
const PROTECTED_NAMES = new Set([
  "www", "mail", "smtp", "imap", "pop", "pop3", "webmail", "cpanel", "whm",
  "webdisk", "cpcalendars", "cpcontacts", "ftp", "autodiscover", "autoconfig",
  "ns1", "ns2", "_dmarc",
]);

/** Normalise `--name` : relatif à la zone, sans point final. Refuse la racine, `*`, les noms protégés. */
export function validateName(domain, rawName) {
  let name = String(rawName ?? "").trim().toLowerCase().replace(/\.$/, "");
  if (name.endsWith(`.${domain}`)) name = name.slice(0, -(domain.length + 1));
  if (!name || name === "@" || name === domain) {
    throw new Error("Refusé : la racine du domaine (WordPress, mail) n'est jamais modifiée.");
  }
  if (name.includes("*")) throw new Error("Refusé : pas d'enregistrement wildcard.");
  if (!/^[a-z0-9_]([a-z0-9_.-]*[a-z0-9_])?$/.test(name)) throw new Error(`Nom invalide : ${name}`);
  const first = name.split(".").pop(); // label le plus proche de la racine
  if (PROTECTED_NAMES.has(name) || PROTECTED_NAMES.has(first) || name.includes("_domainkey")) {
    throw new Error(`Refusé : « ${name} » est protégé (mail / WordPress).`);
  }
  return name;
}

export function validateRecord({ domain, type, name, value, ttl }) {
  if (!/^[a-z0-9.-]+\.[a-z]{2,}$/i.test(domain ?? "")) throw new Error("--domain invalide.");
  const t = String(type ?? "").toUpperCase();
  if (!ALLOWED_TYPES.includes(t)) throw new Error(`Type non autorisé : ${type} (${ALLOWED_TYPES.join(", ")}).`);
  if (!value) throw new Error("--value requis.");
  const n = validateName(domain.toLowerCase(), name);
  const ttlNum = ttl === undefined ? 300 : Number(ttl);
  if (!Number.isInteger(ttlNum) || ttlNum < 60 || ttlNum > 86400) throw new Error("--ttl entre 60 et 86400.");
  return { domain: domain.toLowerCase(), type: t, name: n, value: String(value), ttl: ttlNum };
}

// ── Provider cPanel (o2switch) ───────────────────────────────────────

function valueOf(r) {
  return r.cname ?? r.address ?? r.txtdata ?? r.record ?? "";
}
const stripDot = (s) => String(s ?? "").replace(/\.$/, "");

export function createCpanelProvider({ host, user, token, fetchImpl = fetch }) {
  const base = host.replace(/\/+$/, "");
  const headers = { Authorization: `cpanel ${user}:${token}` };

  async function call(func, params) {
    const qs = new URLSearchParams({
      cpanel_jsonapi_user: user,
      cpanel_jsonapi_apiversion: "2",
      cpanel_jsonapi_module: "ZoneEdit",
      cpanel_jsonapi_func: func,
      ...params,
    });
    const res = await fetchImpl(`${base}/json-api/cpanel?${qs}`, { headers });
    if (!res.ok) throw new Error(`cPanel ${func} : HTTP ${res.status}`);
    const body = await res.json();
    const result = body?.cpanelresult;
    if (!result || result.error) {
      throw new Error(`cPanel ${func} : ${String(result?.error ?? "réponse inattendue").slice(0, 200)}`);
    }
    return result.data ?? [];
  }

  function checkStatus(func, data) {
    const first = data[0];
    if (first && first.result && Number(first.result.status) === 0) {
      throw new Error(`cPanel ${func} refusé : ${String(first.result.statusmsg ?? "").slice(0, 200)}`);
    }
  }

  const fields = (r) =>
    r.type === "CNAME" ? { cname: r.value } : r.type === "TXT" ? { txtdata: r.value } : { address: r.value };

  return {
    async list(domain) {
      const data = await call("fetchzone_records", { domain });
      return data
        .filter((r) => r.type && r.type !== "SOA" && r.type !== "NS")
        .map((r) => ({
          line: r.Line ?? r.line,
          name: stripDot(r.name),
          type: r.type,
          value: stripDot(valueOf(r)),
          ttl: Number(r.ttl),
        }));
    },
    async add(rec) {
      const data = await call("add_zone_record", {
        domain: rec.domain, name: rec.name, type: rec.type, ttl: String(rec.ttl), ...fields(rec),
      });
      checkStatus("add_zone_record", data);
    },
    async edit(rec, line) {
      const data = await call("edit_zone_record", {
        domain: rec.domain, line: String(line), name: rec.name, type: rec.type,
        ttl: String(rec.ttl), ...fields(rec),
      });
      checkStatus("edit_zone_record", data);
    },
    async remove(domain, line) {
      const data = await call("remove_zone_record", { domain, line: String(line) });
      checkStatus("remove_zone_record", data);
    },
  };
}

// ── Commandes ────────────────────────────────────────────────────────

const fqdn = (rec) => `${rec.name}.${rec.domain}`;

export async function planUpsert(provider, rec) {
  const existing = (await provider.list(rec.domain)).filter((r) => r.name === fqdn(rec));
  const same = existing.find((r) => r.type === rec.type);
  const conflict = existing.find((r) => r.type !== rec.type);
  if (conflict || (rec.type === "CNAME" && existing.length > 0 && !same)) {
    throw new Error(
      `Conflit : ${fqdn(rec)} a déjà un enregistrement ${conflict?.type}. Rien n'est modifié.`
    );
  }
  if (!same) return { action: "create" };
  if (same.value === rec.value && same.ttl === rec.ttl) return { action: "noop" };
  return { action: "update", line: same.line, from: same.value };
}

export async function runUpsert(provider, input, { apply }) {
  const rec = validateRecord(input);
  const plan = await planUpsert(provider, rec);
  const label = `${rec.type} ${fqdn(rec)} → ${rec.value} (ttl ${rec.ttl})`;
  if (plan.action === "noop") return `= Déjà à jour : ${label}`;
  const verb = plan.action === "create" ? "Créer" : `Modifier (avant : ${plan.from})`;
  if (!apply) return `[simulation] ${verb} : ${label}\nAjouter --apply pour appliquer.`;
  if (plan.action === "create") await provider.add(rec);
  else await provider.edit(rec, plan.line);
  return `✅ ${verb} : ${label}`;
}

export async function runDelete(provider, input, { apply }) {
  const rec = validateRecord({ ...input, value: input.value ?? "-" });
  const found = (await provider.list(rec.domain)).find(
    (r) => r.name === fqdn(rec) && r.type === rec.type
  );
  if (!found) return `= Rien à supprimer : ${rec.type} ${fqdn(rec)}`;
  const label = `${found.type} ${fqdn(rec)} → ${found.value}`;
  if (!apply) return `[simulation] Supprimer : ${label}\nAjouter --apply pour appliquer.`;
  await provider.remove(rec.domain, found.line);
  return `✅ Supprimé : ${label}`;
}

export async function runList(provider, domain) {
  const rows = await provider.list(domain);
  return rows.map((r) => `${r.type.padEnd(6)} ${r.name.padEnd(40)} ${r.value}  (ttl ${r.ttl})`).join("\n");
}
