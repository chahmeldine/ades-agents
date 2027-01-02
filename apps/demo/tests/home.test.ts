// L'accueil d'un Space : des comptes justes, tirés des fichiers, et les applications d'un Space de code.
import { expect, test } from "vitest";
import { ago, apps, folders, label, piles, within } from "../proto/home";
const files = (...paths: string[]) => paths.map((path, at) => ({ path, at, folder: false }));
const counts = (type: string, ...paths: string[]) => Object.fromEntries(piles(type, files(...paths)).map((p) => [p.id, p.files.length]));

test("range les fichiers par sorte, selon le Space", () => {
  expect(counts("Design", "SPACE.md", "maquettes.acrom", "essais/plan.acrom", "logo/logo-luciole.svg", "icones/panier.svg", "icones/bougie.svg", "essais/Essai.png", "design-system.json")).toEqual({ plan: 2, logo: 1, icone: 2, image: 1, autre: 1 });
  expect(counts("3D", "a.sculta", "a.glb", "a.3mf", "b.stl", "w.flow.json")).toEqual({ modele: 1, objet: 1, impression: 2, flow: 1 });
  expect(counts("Image", "Logo Luciole.png", "Affiche.psd", "Bougie.PNG")).toEqual({ logo: 1, image: 1, calques: 1 });
  expect(counts("Movie", "film.montage.json", "v.mp4", "m.mp3", "i.jpg")).toEqual({ montage: 1, video: 1, son: 1, image: 1 });
  expect(counts("Office", "CGV.docx", "prix.xlsx", "clients.csv", "facture.pdf", "Catalogue.pptx")).toEqual({ document: 1, tableur: 2, pdf: 1, presentation: 1 });
  expect(counts("Audio", "SPACE.md", ".gitignore")).toEqual({});
});
test("le plus récent d'abord", () => expect(piles("Audio", files("vieux.mp3", "neuf.mp3"))[0]!.files.map((e) => e.path)).toEqual(["neuf.mp3", "vieux.mp3"]));
test("trouve les applications d'un dépôt", () => {
  const names = (...p: string[]) => apps(files(...p), "La vitrine").map((a) => `${a.name}:${a.kind}:${a.files}`);
  expect(names("index.html", "src/Carte.vue", "README.md")).toEqual(["La vitrine:Site web:3"]);
  // La racine d'un dépôt à plusieurs applications n'en est pas une ; le index.html d'une application non plus.
  expect(names("package.json", "apps/web/package.json", "apps/web/nuxt.config.ts", "apps/web/public/index.html", "apps/api/pyproject.toml", "mobile/pubspec.yaml", "mobile/lib/main.dart")).toEqual(["api:Python:1", "web:Nuxt:3", "mobile:Flutter:2"]);
  expect(names("package.json", "src/main.ts", "docs/index.html", "api/Cargo.toml")).toEqual(["La vitrine:JavaScript:3", "api:Rust:1"]);
  expect(names("README.md")).toEqual([]);
  expect(apps(files("web/package.json", "web/app.vue"), "x")[0]!.main).toBe("web/app.vue");
});
test("des noms et des dates qui se lisent", () => {
  const now = new Date(2027, 0, 2, 9).getTime(), day = 86400000;
  expect([ago(now, now), ago(now - day, now), ago(now - 4 * day, now), ago(now - 40 * day, now)]).toEqual(["aujourd'hui", "hier", "il y a 4 jours", "23 nov. 2026"]);
  expect([label("a/Annonce.montage.json"), label("Bougie Cèdre.glb")]).toEqual(["Annonce", "Bougie Cèdre"]);
});

test("parcourt un Space Office par dossiers", () => {
  const all = files("SPACE.md", "Note.docx", "Finance/Budget.xlsx", "Finance/2027/Aides.pdf", "Clients/Devis.docx");
  expect(folders(all).map((f) => [f.name, f.files])).toEqual([["Clients", 1], ["Finance", 2]]);
  expect(folders(all, "Finance").map((f) => f.path)).toEqual(["Finance/2027"]);
  expect(within(all).map((e) => e.path)).toEqual(["Note.docx"]);
  expect(within(all, "Finance").map((e) => e.path)).toEqual(["Finance/Budget.xlsx"]);
});
