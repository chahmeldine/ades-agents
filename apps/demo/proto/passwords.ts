// Le fichier de mots de passe que Chrome, Edge, Firefox, Bitwarden… savent exporter (CSV).
// ADÈS ne lit jamais le navigateur lui-même : la personne exporte, puis choisit le fichier.
export interface Login { key: string; value: string; label: string; url: string; username: string }

function rows(text: string): string[][] {
  const out: string[][] = [[""]];
  let quoted = false;
  for (let i = 0; i < text.length; i++) {
    const c = text[i]!, row = out[out.length - 1]!;
    if (quoted) {
      if (c === '"' && text[i + 1] === '"') { row[row.length - 1] += '"'; i++; }
      else if (c === '"') quoted = false;
      else row[row.length - 1] += c;
    } else if (c === '"') quoted = true;
    else if (c === ",") row.push("");
    else if (c === "\n") out.push([""]);
    else if (c !== "\r") row[row.length - 1] += c;
  }
  return out.filter((r) => r.some(Boolean));
}

/** Les identifiants du fichier, ou null si ce n'est pas un export de mots de passe. */
export function parsePasswords(text: string): Login[] | null {
  const [head, ...body] = rows(text.replace(/^﻿/, ""));
  if (!head) return null;
  const names = head.map((h) => h.trim().toLowerCase());
  const column = (...wanted: string[]) => names.findIndex((n) => wanted.includes(n));
  const url = column("url", "login_uri", "website", "origin"), user = column("username", "login_username", "user"), pass = column("password", "login_password"), name = column("name", "title");
  if (url < 0 || user < 0 || pass < 0) return null;
  const used = new Set<string>();
  return body.flatMap((r) => {
    const address = (r[url] ?? "").trim(), username = (r[user] ?? "").trim(), value = r[pass] ?? "";
    if (!address || !username || !value) return [];
    let host = address;
    try { host = new URL(address.includes("://") ? address : `https://${address}`).hostname.replace(/^www\./, ""); } catch { /* adresse laissée telle quelle */ }
    const label = ((name < 0 ? "" : r[name]?.trim()) || host).slice(0, 60);
    const base = `LOGIN_${host}`.toUpperCase().normalize("NFD").replace(/[^A-Z0-9]+/g, "_").replace(/_+$/, "").slice(0, 56);
    let key = base;
    for (let n = 2; used.has(key); n++) key = `${base}_${n}`;
    used.add(key);
    return [{ key, value, label, url: address.slice(0, 300), username: username.slice(0, 200) }];
  });
}
