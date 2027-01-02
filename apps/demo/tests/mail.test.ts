import { expect, test } from "vitest";
import { everyone, quoted, signed } from "../proto/mail";

const d = { from: "Léa <lea@exemple.fr>", to: "moi@exemple.fr, Max <max@exemple.fr>", cc: "zoe@exemple.fr, MAX@exemple.fr", date: "2026-12-29T10:00:00", subject: "Devis", body: "Bonjour.\nÀ bientôt." };

test("la signature se place avant ce qui est cité, et se remplace", () => {
  const once = signed(`\n\n${quoted(d)}`, "Alex\n06");
  expect(once).toBe("\n\nAlex\n06\n\nLe 29/12/2026, Léa <lea@exemple.fr> a écrit :\n> Bonjour.\n> À bientôt.");
  expect(signed(`Merci.${once}`, "L'équipe", "Alex\n06")).toMatch(/^Merci\.\n\nL'équipe\n\nLe 29/);
  expect(signed("Merci.\n\nAlex", "", "Alex")).toBe("Merci.");
});
test("répondre à tous n'oublie personne, et ne t'écrit pas", () => {
  expect(everyone(d, "moi@exemple.fr")).toEqual({ to: "lea@exemple.fr", cc: "max@exemple.fr, zoe@exemple.fr" });
});
