// L'anglais de l'interface : rien d'inventé, rien de perdu, et le garde-fou du pilote tient dans les deux langues.
import { readFileSync } from "node:fs";
import { expect, test } from "vitest";
import { named, reader, translate } from "../proto/lang";
import { engages } from "../proto/pilot";

const lines = readFileSync(new URL("../proto/en.txt", import.meta.url), "utf8").split(/\r?\n/).filter((l) => l.trim());

test("chaque ligne a un français et un anglais, avec les mêmes parties variables", () => {
  for (const l of lines) {
    const [fr, en, more] = l.split(" = ");
    expect([l, !!fr && !!en && more === undefined]).toEqual([l, true]);
    expect([l, en!.split("§").length]).toEqual([l, fr!.split("§").length]);
  }
});
test("ne traduit que ce qu'il connaît, et garde les espaces", () => {
  expect(translate(" Enregistrer ")).toBe(" Save ");
  expect(translate("Rien n’attend.")).toBe("Nothing is waiting.");
  expect(translate("12 fichiers · il y a 3 jours")).toBe("12 files · 3 days ago");
  expect(translate("Ma bougie préférée")).toBeNull();
  expect(reader("Supprimer § = Delete §")("Supprimer Enregistrer")).toBe("Delete Enregistrer");
});
test("un bouton qui engage la personne en français l'engage aussi en anglais", () => {
  const lost = lines.map((l) => l.split(" = ") as [string, string]).filter(([fr, en]) => fr.length < 60 && engages(fr) && !engages(en));
  expect(lost).toEqual([]);
});
test("un sélecteur écrit en français trouve l'élément traduit", () => {
  expect(named("aside[aria-label^='Chat'] b")).toBe("aside:is([aria-label^='Chat'], [data-fr^='Chat']) b");
});
