import { describe, expect, it } from "vitest";
import { fromEditor, toEditor } from "../components/editors/wiki";

describe("notes du Knowledge", () => {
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
  it("laisse le reste tranquille", () => expect(fromEditor(String.raw`2 \* 3 et [un lien](a.md)`)).toBe(String.raw`2 \* 3 et [un lien](a.md)`));
});
