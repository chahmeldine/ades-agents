// La chaîne THREE → FOURTH → vérification, avec un faux modèle.
import { mkdtempSync, readFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { describe, expect, it, vi } from "vitest";

const dir = mkdtempSync(join(tmpdir(), "acrom-chat-"));
process.env.ACROM_DATA = join(dir, "data");
process.env.ACROM_WORKSPACE = join(dir, "projets");
let reply: (prompt: string) => object;
vi.mock("../server/lib/codex", async (load) => ({
  ...(await load<any>()),
  codexAsk: () => async (prompt: string) => ({ text: JSON.stringify(reply(prompt)), tokens: 1 }),
}));
vi.mock("../server/lib/skills", () => ({ skills: async () => [] }));
vi.stubGlobal("defineEventHandler", (f: any) => f);
const chat = await import("../server/lib/chat");
const files = await import("../server/lib/files");
const A = await import("../server/lib/artefacts");
const db = await import("../server/lib/db");

const spaces = [{ key: "write", name: "Docs", type: "Administratif", specs: "" }];
const w = { project: "p1", space: "write" };
async function ask(text: string) {
  await chat.start({ project: "p1", projectName: "Orbite", space: "write", spaces, text, files: [] });
  await vi.waitFor(() => expect(chat.busy.size).toBe(0), { timeout: 20000, interval: 20 });
  return db.one("select * from missions order by rowid desc limit 1")!;
}
const script = (file: string | null, verdicts: boolean[]) => (prompt: string) => {
  if (prompt.includes("Tu VÉRIFIES")) return { final: JSON.stringify({ ok: verdicts.shift() ?? false, reason: "il manque le prix" }) };
  if (prompt.includes("Tu es FOURTH-Producteur")) return !file || /Résultat :\nÉcrit/.test(prompt) ? { final: "fait" } : { tool: "write_file", args: { path: file, content: "# Offre" } };
  return prompt.includes("Ton action") ? { final: "compte rendu" } : { tool: "delegate_fourth", args: { task: "rédige l'offre", expected: [file ?? "offre.md"] } };
};

describe("mission d'un Space", () => {
  it("vérifiée : le fichier est en-cours et la mission attend la personne", async () => {
    reply = script("offre.md", [true]);
    const m = await ask("rédige l'offre");
    expect(m.status).toBe("waiting");
    const a = A.find(w, "offre.md")!;
    expect(a.stable_version).toBeNull();
    expect(a.mission_id).toBe(m.id);
    A.promote(a.id);
    expect(db.one("select status from missions where id=?", m.id)!.status).toBe("done");
  });
  it("refusée trois fois : deux reprises, puis bloquée", async () => {
    reply = script("tarifs.md", [false, false, false]);
    const m = await ask("rédige les tarifs");
    expect(m.status).toBe("blocked");
    expect(db.all("select 1 from mission_events where mission_id=? and event='retry'", m.id)).toHaveLength(2);
  });
  it("rien produit : bloquée, sans même appeler le vérificateur", async () => {
    let checked = 0;
    const base = script(null, []);
    reply = (p) => { if (p.includes("Tu VÉRIFIES")) checked++; return base(p); };
    const m = await ask("rédige la fiche");
    expect(m.status).toBe("blocked");
    expect(checked).toBe(0);
  });
  it("le résultat attendu est enregistré sur la mission", () => {
    expect(db.all<any>("select reason from mission_events where event='output_schema'")[0].reason).toContain("offre.md");
    expect(readFileSync(join(files.spaceDir("p1", "write"), "offre.md"), "utf8")).toBe("# Offre");
  });
});
