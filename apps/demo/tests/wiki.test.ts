import { describe, expect, it } from "vitest";
import { fileOf, fileTrail, filesIn, fromEditor, onlyFiles, peekOf, refKey, refsIn, toEditor, trail } from "../components/editors/wiki";

describe("notes du Knowledge", () => {
  it("donne le chemin d'une page, avec les pages de chaque étage", () => {
    const files = ["SPACE.md", "Accueil.md", "STACK.md", "Design/Images.md", "Design/Brand/Logo.md", "Design/plan.acrom"];
    const t = trail("Design/Brand/Logo.md", files);
    expect(t.map((s) => s.name)).toEqual(["Accueil", "Design", "Brand", "Logo"]);
    expect(t[1]!.pages.map((p) => p.name)).toEqual(["Brand / Logo", "Images"]);
    expect(t[2]!.pages).toEqual([{ name: "Logo", path: "Design/Brand/Logo.md" }]);
    expect(trail("STACK.md", files).map((s) => s.name)).toEqual(["Accueil", "STACK"]);
    expect(trail("STACK.md", files)[1]!.pages.map((p) => p.path)).toEqual(["Accueil.md", "STACK.md"]);
    expect([trail("Accueil.md", files).length, trail("", files), trail("a.png", files)]).toEqual([1, [], []]);
  });
  it("donne le chemin d'un fichier de bureau depuis son Space", () => {
    const t = fileTrail("Finance/2027/Budget.xlsx", ["SPACE.md", "Note.md", "Finance/Aides.pdf", "Finance/2027/Budget.xlsx", "Finance/2027/.cache"], "Documents");
    expect(t.map((s) => s.name)).toEqual(["Documents", "Finance", "2027", "Budget.xlsx"]);
    expect(t[1]!.pages.map((p) => p.name)).toEqual(["2027 / Budget.xlsx", "Aides.pdf"]);
    expect(t[0]!.pages).toHaveLength(3);
    expect(fileTrail("", [], "Documents")).toEqual([]);
  });
  it("montre sur place une image, une vidéo ou un son, pas le reste", () => {
    expect(["a/b.SVG", "a.mp4", "a.mp3", "a.glb", "a.md"].map(peekOf)).toEqual(["image", "video", "audio", "", ""]);
  });
  it("une retouche rend les liens et les renvois intacts", () => {
    const saved = String.raw`- \[\[FICHE\_PROJET|Fiche du projet\]\]` + "\n" + String.raw`{{graphic:DESIGN\_SYSTEM.md#couleur\_principale}}`;
    expect(fromEditor(saved)).toBe("- [[FICHE_PROJET|Fiche du projet]]\n{{graphic:DESIGN_SYSTEM.md#couleur_principale}}");
  });
  it("les repères automatiques reviennent", () => {
    const note = "# Accueil\n\n<!-- auto:start -->\n- [[Historique]]\n<!-- auto:end -->\n";
    const shown = toEditor(note);
    expect(shown).toContain("⟦auto:start⟧");
    expect(fromEditor(shown)).toContain("<!-- auto:start -->");
    expect(fromEditor(shown)).toContain("<!-- auto:end -->");
  });
  it("reconnaît les renvois vers une valeur", () => {
    const refs = refsIn("Figuier : {{COMMANDE.md#prix_figuier}}, teinte {{ graphic:DESIGN SYSTEM.md # couleur }} et {{COMMANDE.md}}");
    expect(refs.map(refKey)).toEqual([":COMMANDE.md#prix_figuier", "graphic:DESIGN SYSTEM.md#couleur"]);
    expect(refs[0]).toMatchObject({ from: 10, to: 38 });
  });
  it("resserre les cases à cocher, rien d'autre", () => {
    expect(fromEditor("- [ ] un\n\n- [x] deux\n\n  - [ ] trois\n\nFin\n\n- a\n\n- b")).toBe("- [ ] un\n- [x] deux\n  - [ ] trois\n\nFin\n\n- a\n\n- b");
  });
  it("reconnaît un fichier d'un autre Space, montré ou relié", () => {
    const t = "{{graphic:Logo Orbite.svg}} {{image~1:Personnages/Lina/fleur d'oranger.png}}";
    expect(filesIn(t).map((f) => [f.space, f.path])).toEqual([["graphic", "Logo Orbite.svg"], ["image~1", "Personnages/Lina/fleur d'oranger.png"]]);
    expect([onlyFiles(t), onlyFiles(`Voir ${t}`), onlyFiles("")]).toEqual([true, false, false]);
    expect(filesIn("{{COMMANDE.md#prix}} {{graphic:a.md#teinte}}")).toEqual([]);
    expect([fileOf("image~1:a/b.png"), fileOf("Design/Logo"), fileOf("Note : à revoir")]).toEqual([{ space: "image~1", path: "a/b.png" }, null, null]);
    expect(fromEditor(String.raw`{{image\~1:a\_b.svg}}`)).toBe("{{image~1:a_b.svg}}");
  });
  it("laisse le reste tranquille", () => expect(fromEditor(String.raw`2 \* 3 et [un lien](a.md)`)).toBe(String.raw`2 \* 3 et [un lien](a.md)`));
});
