import { mkdtempSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { afterEach, describe, expect, it, vi } from "vitest";

const dir = mkdtempSync(join(tmpdir(), "acrom-rag-"));
process.env.ACROM_DATA = join(dir, "data");
process.env.ACROM_WORKSPACE = join(dir, "projets");
Object.assign(process.env, { ACROM_AGENTS_URL: "http://agents", ACROM_MEILI_URL: "http://meili", ACROM_QDRANT_URL: "http://qdrant" });
const files = await import("../server/lib/files");
const rag = await import("../server/lib/rag");
afterEach(() => vi.unstubAllGlobals());

describe("RAG", () => {
  it("découpe sans rien perdre", () => {
    const text = Array.from({ length: 40 }, (_, i) => `Paragraphe ${i} ${"mot ".repeat(30)}`).join("\n\n");
    const parts = rag.chunks(text);
    expect(parts.length).toBeGreaterThan(1);
    for (let i = 0; i < 40; i++) expect(parts.join(" ")).toContain(`Paragraphe ${i} `);
  });
  it("fusionne les listes et fait remonter le contenu stable", () => {
    const a = { space: "w", path: "brouillon.md", text: "a" }, b = { space: "w", path: "valide.md", text: "b" };
    expect(rag.fuse([[a, b]], (_, p) => p === "valide.md")[0]!.path).toBe("valide.md");
    expect(rag.fuse([[a, b], [b]], () => false)[0]!.path).toBe("valide.md");
  });
  it("ne cherche que dans le périmètre, et jette ce qui en sortirait", async () => {
    const d = files.ensureSpace({ project: "p1", projectName: "Orbite", space: "write", spaceName: "Docs", type: "Administratif", specs: "" });
    files.save(d, "offre.md", "Notre offre");
    const asked: { url: string; body: any }[] = [];
    vi.stubGlobal("fetch", async (url: string, init: any) => {
      const body = init.body ? JSON.parse(init.body) : undefined;
      asked.push({ url, body });
      const leak = { scope: "p1/legal", space: "legal", path: "secret.md", text: "confidentiel" }, ok = { scope: "p1/write", space: "write", path: "offre.md", text: "Notre offre" };
      const json = url.includes("/embed") ? { vectors: body.inputs.map(() => [0, 1]) } : url.includes("/search") ? (url.startsWith("http://meili") ? { hits: [ok, leak] } : { result: [{ payload: ok }, { payload: leak }] }) : {};
      return new Response(JSON.stringify(json));
    });
    const hits = await rag.search("p1", ["write"], "offre");
    expect(hits.map((h) => h.path)).toEqual(["offre.md"]);
    const searches = asked.filter((x) => x.url.includes("/search"));
    expect(searches).toHaveLength(3);
    for (const s of searches) expect(JSON.stringify(s.body.filter)).toContain("p1/write");
  });
});
