import { expect, test } from "vitest";
import { wav } from "../proto/mic";
import { siteNeedsYes, siteText, withSite, type Spot } from "../proto/pilot";
import { combo, target } from "../proto/site";

const spot = (o: Partial<Spot>): Spot => ({ id: 0, kind: "bouton", label: "", value: "", x: 0, y: 0, sends: false, free: true, ...o });
test("sur un site, chercher est libre, envoyer attend la personne", () => {
  expect(siteNeedsYes({ do: "click" }, spot({ label: "Rechercher" }))).toBe("");
  expect(siteNeedsYes({ do: "key", key: "enter" }, spot({ kind: "champ" }))).toBe("");
  expect(siteNeedsYes({ do: "type", text: "Zoé" }, spot({ kind: "champ", free: false }))).toBe("");
  expect(siteNeedsYes({ do: "click" }, spot({ label: "Go", sends: true }))).toContain("Go");
  expect(siteNeedsYes({ do: "click" }, spot({ label: "Buy now" }))).toContain("Buy now");
  expect(siteNeedsYes({ do: "key", key: "enter" }, spot({ kind: "champ", free: false }))).toBe("valider ce formulaire");
});
test("les éléments du site suivent ceux d'ADES SYSTEM", () => {
  const screen = [{ n: 1, kind: "bouton", label: "Recharger", value: "" }], spots = withSite(screen, [spot({ id: 7, label: "Accueil", kind: "lien" })]);
  expect(spots.get(2)?.id).toBe(7);
  expect(screen[1]).toEqual({ n: 2, kind: "site, lien", label: "Accueil", value: "" });
});
test("l'adresse secrète d'une page du Space n'est pas donnée au modèle", () => {
  expect(siteText({ url: "http://127.0.0.1:1/apercu/abc123/index.html", title: "T", text: "x" })).not.toContain("abc123");
});
test("la barre d'adresse comprend un site, un fichier et un serveur local", () => {
  expect(target("wikipedia.org", [])).toBe("https://wikipedia.org");
  expect(target("localhost:5173/a", [])).toBe("http://localhost:5173/a");
  expect(target("pages/index.html", [])).toBe("pages/index.html");
  expect(target("notes.fr", ["notes.fr"])).toBe("notes.fr");
});
test("une touche devient celle d'un vrai clavier", () => {
  expect(combo("enter")).toMatchObject({ key: "Enter", vk: 13, text: "\r", mods: 0 });
  expect(combo("ctrl+a")).toMatchObject({ key: "a", code: "KeyA", vk: 65, text: "", mods: 2 });
});
test("le son part en WAV 16 kHz", async () => {
  const b = new DataView(await wav(new Float32Array([0, 1, -1])).arrayBuffer());
  expect([b.byteLength, b.getUint32(24, true), b.getInt16(46, true)]).toEqual([50, 16000, 32767]);
});
