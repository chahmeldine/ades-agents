import { expect, test } from "vitest";
import { engages, masked } from "../proto/pilot";

test("ce qui part ou s'efface attend la personne", () => {
  for (const l of ["Envoyer", "Publier sur Vercel", "Supprimer", "Valider", "Mettre en ligne", "Oui", "Déployer"]) expect(engages(l), l).toBe(true);
  for (const l of ["Envoyés 3", "Nouveau message", "Brouillons", "Explorateur de fichiers", "Validé", "Cadrage"]) expect(engages(l), l).toBe(false);
});
test("une clé affichée n'est pas lue", () => {
  expect(masked("clé sk-proj-abcdefghijklmnop fin")).toBe("clé ••• fin");
  expect(masked("Mot de passe : azerty12 puis")).toBe("Mot de passe : ••• puis");
  expect(masked("Bonjour Léa, le devis est prêt.")).toBe("Bonjour Léa, le devis est prêt.");
});
