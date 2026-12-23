import { mkdtempSync, readFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { describe, expect, it } from "vitest";

const dir = mkdtempSync(join(tmpdir(), "acrom-art-"));
process.env.ACROM_DATA = join(dir, "data");
process.env.ACROM_WORKSPACE = join(dir, "projets");
const files = await import("../server/lib/files");
const A = await import("../server/lib/artefacts");
const db = await import("../server/lib/db");

const space = (key: string, name: string, type: string) => ({ w: { project: "p1", space: key }, dir: files.ensureSpace({ project: "p1", projectName: "Orbite", space: key, spaceName: name, type, specs: "" }) });
const write = space("write", "Docs", "Administratif");
const agent = (f: () => void, mission?: string) => A.as({ author: "FOURTH-Producteur", mission }, f);

describe("artefacts", () => {
  it("un fichier a un ID stable et une version par écriture d'agent", () => {
    agent(() => files.save(write.dir, "cgv.md", "v1"));
    agent(() => files.save(write.dir, "cgv.md", "v2"));
    const a = A.find(write.w, "cgv.md")!;
    expect(a.id).toMatch(/^art_/);
    expect(a.type).toBe("document");
    expect(a.version).toBe(2);
    expect(String(A.contentOf(a.id, 1))).toBe("v1");
  });
  it("ce qu'un agent écrase reste récupérable", () => {
    const a = A.find(write.w, "cgv.md")!;
    files.save(write.dir, "cgv.md", A.contentOf(a.id, 1));
    expect(readFileSync(join(write.dir, "cgv.md"), "utf8")).toBe("v1");
    expect(String(A.contentOf(a.id, 2))).toBe("v2");
  });
  it("les frappes d'une personne font une seule version, sans écraser la version validée", () => {
    files.save(write.dir, "note.md", "a");
    files.save(write.dir, "note.md", "ab");
    files.save(write.dir, "note.md", "abc");
    const a = A.find(write.w, "note.md")!;
    expect(a.version).toBe(2);
    A.promote(a.id);
    files.save(write.dir, "note.md", "abcd");
    expect(String(A.contentOf(a.id, 2))).toBe("abc");
    expect(A.find(write.w, "note.md")!.version).toBe(3);
  });
  it("renommer garde l'ID, mettre à la corbeille retire l'artefact", () => {
    const id = A.find(write.w, "cgv.md")!.id;
    files.move(write.dir, "cgv.md", "conditions.md");
    expect(A.find(write.w, "conditions.md")!.id).toBe(id);
    files.trash(write.dir, "conditions.md");
    expect(A.byId(id)).toBeUndefined();
  });
  it("une mission n'est terminée que lorsque tous ses artefacts sont validés", () => {
    const m = db.createMission({ projectId: "p1", level: "three", agent: "THREE-Docs", requester: "Toi", task: "deux docs" });
    agent(() => { files.save(write.dir, "a.md", "a"); files.save(write.dir, "b.md", "b"); }, m);
    db.setMission(m, { status: "waiting" });
    A.promote(A.find(write.w, "a.md")!.id);
    expect(db.one("select status from missions where id=?", m)!.status).toBe("waiting");
    A.promote(A.find(write.w, "b.md")!.id);
    expect(db.one("select status from missions where id=?", m)!.status).toBe("done");
  });
});

describe("facts", () => {
  it("un agent ne change pas une valeur fixée à la main", () => {
    files.save(write.dir, "fiche.md", "fiche");
    const id = A.find(write.w, "fiche.md")!.id;
    agent(() => A.setFact(id, "couleur_principale", "#7B6EF6"));
    A.setFact(id, "couleur_principale", "#00AA55");
    expect(() => agent(() => A.setFact(id, "couleur_principale", "#FF0000"))).toThrow(/fixé à la main/);
    expect(A.facts(id)).toMatchObject([{ name: "couleur_principale", value: "#00AA55", human: 1 }]);
  });
});

describe("liens", () => {
  it("vivant suit la source, figé garde la version du jour", () => {
    const design = space("graphic", "Design", "Graphic");
    agent(() => files.save(design.dir, "logo.svg", "<svg>1</svg>"));
    const id = A.find(design.w, "logo.svg")!.id;
    A.promote(id);
    A.link(write.w, id, "figé");
    agent(() => files.save(design.dir, "logo.svg", "<svg>2</svg>"));
    expect(A.published(A.byId(id)!)).toEqual({ version: 1, stable: true });
    A.promote(id);
    expect(A.published(A.byId(id)!)).toEqual({ version: 2, stable: true });
    expect(A.linksFrom(write.w)).toMatchObject([{ target: id, mode: "figé", version: 1 }]);
    A.link(write.w, id, "vivant");
    expect(A.linksFrom(write.w)).toMatchObject([{ mode: "vivant", version: null }]);
    expect(A.usedBy(id)).toHaveLength(1);
  });
  it("refuse un lien vers un autre projet", () => {
    const id = A.find({ project: "p1", space: "graphic" }, "logo.svg")!.id;
    expect(() => A.link({ project: "p2", space: "write" }, id, "vivant")).toThrow(/projet/);
  });
});
