import { describe, expect, it } from "vitest";
import { asked, BLOCKS, linkTo, matching } from "../components/editors/menu";

describe("menus d'une note", () => {
  it("« / » ouvre les blocs, pas une adresse ni une fraction", () => {
    expect(asked("/")).toEqual({ kind: "bloc", query: "", length: 1 });
    expect(asked("Voir /tab")).toEqual({ kind: "bloc", query: "tab", length: 4 });
    expect([asked("https:/"), asked("1/2"), asked("et/ou"), asked("/ou alors")]).toEqual([null, null, null, null]);
  });
  it("« [[ » ouvre les pages jusqu'à la fermeture du lien", () => {
    expect(asked("Voir [[fleur d")).toEqual({ kind: "page", query: "fleur d", length: 9 });
    expect([asked("[[Accueil]]"), asked("[[Accueil|ici"), asked("[un lien")]).toEqual([null, null, null]);
  });
  it("« {{ » ouvre les fichiers des Spaces", () => {
    expect(asked("Le logo {{lo")).toEqual({ kind: "fichier", query: "lo", length: 4 });
    expect(asked("{{graphic:logo.svg}}")).toBeNull();
  });
  it("cherche sans accent ni majuscule, les débuts d'abord", () => {
    expect(matching(BLOCKS, "TITRE", (b) => [b.name, ...b.words]).map((b) => b.name)).toEqual(["Titre", "Sous-titre", "Petit titre"]);
    expect(matching(BLOCKS, "separ", (b) => [b.name]).length).toBe(1);
  });
  it("écrit le lien comme Obsidian", () => {
    expect(linkTo({ path: "Design/Charte.md", title: "Charte | de marque" })).toBe("[[Design/Charte|Charte   de marque]]");
    expect(linkTo({ path: "COMMANDE.md", title: "COMMANDE" })).toBe("[[COMMANDE]]");
  });
});
