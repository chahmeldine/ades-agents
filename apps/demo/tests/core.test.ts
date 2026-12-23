import { mkdtempSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { execFileSync } from "node:child_process";
import { describe, expect, it } from "vitest";

const dir = mkdtempSync(join(tmpdir(), "acrom-"));
process.env.ACROM_DATA = join(dir, "data");
process.env.ACROM_HARNESS = "fake";
delete process.env.ACROM_MCP_CONFIG;
const { LocalVault } = await import("../server/lib/vault");
const { scan } = await import("../server/lib/scanner");
const { allowedPath } = await import("../server/lib/harness");
const db = await import("../server/lib/db");
const { runTwo } = await import("../server/lib/agents");

describe("sécurité", () => {
  it("le Vault ne rend jamais la valeur, ni en liste ni en sortie", async () => {
    const v = new LocalVault(join(dir, "v"));
    await v.put({ kind: "global" }, "T", "super-secret-123");
    expect(await v.listKeys({ kind: "global" })).toEqual(["T"]);
    const r = await v.runWith([{ kind: "global" }], ["T"], "node", ["-e", process.platform === "win32" ? '"console.log(process.env.T)"' : "console.log(process.env.T)"], dir);
    expect(r.output).toContain("***T***");
    expect(r.output).not.toContain("super-secret-123");
  });
  it("le scan ne sort que les noms des clés", () => {
    writeFileSync(join(dir, ".env"), "API_KEY=abcdef123\n");
    const s = scan(dir);
    expect(s.envKeys[0]!.keys).toEqual(["API_KEY"]);
    expect(JSON.stringify(s)).not.toContain("abcdef123");
  });
  it("refuse .env et la sortie du dossier", () => {
    expect(allowedPath(dir, "pages/a.vue")).toBe(true);
    for (const p of [".env", "../x", ".git/config", "a/env_variables.json"]) expect(allowedPath(dir, p)).toBe(false);
  });
});

describe("outils de fichiers (abonnement ChatGPT)", () => {
  it("restent dans le dossier et refusent les fichiers sensibles", async () => {
    const { fileTools } = await import("../server/lib/codex");
    const [list, read, write] = fileTools(dir);
    expect(await list!.run({})).not.toContain(".env");
    await expect(read!.run({ path: ".env" })).rejects.toThrow("refusé");
    await expect(write!.run({ path: "../x", content: "x" })).rejects.toThrow("refusé");
  });
});

describe("scénario simulé", () => {
  it("TWO → Légal → validation → Coding sur une branche, dépôt principal intact", async () => {
    const repo = join(dir, "repo");
    execFileSync("git", ["init", "-q", repo]);
    writeFileSync(join(repo, "README.md"), "x");
    for (const a of [["add", "-A"], ["-c", "user.name=t", "-c", "user.email=t@t", "commit", "-qm", "init"]]) execFileSync("git", ["-C", repo, ...a]);
    db.run("insert into projects values('p','Orbite',?,'brief','now')", repo);
    db.run("insert into agents values('a','p',null,'two','TWO-Orbite')");
    db.run("insert into spaces values('l','p','legal','Légal',?)", repo);
    db.run("insert into spaces values('c','p','coding','Coding',?)", repo);
    await runTwo("p", "bilan du jour");
    const doc = db.one("select * from artifacts where kind='doc'")!;
    expect(doc.status).toBe("to_validate");
    db.run("update artifacts set status='validated' where id=?", doc.id);
    await runTwo("p", `[VALIDÉ] L'humain a validé l'artefact ${doc.id}`);
    expect(db.one("select * from artifacts where kind='code'")!.content).toContain("cgv.vue");
    expect(execFileSync("git", ["-C", repo, "status", "--porcelain"], { encoding: "utf8" })).toBe("");
  });
});
