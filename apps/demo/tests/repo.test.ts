import { describe, expect, it } from "vitest";
import { machine, review, waiting } from "../proto/repo";

describe("où est le code", () => {
  it("dit la machine qui garde les fichiers", () => {
    expect(machine("http://localhost:47300/")).toBe("Sur cet ordinateur");
    expect(machine("https://ades.exemple.fr/")).toBe("Sur le serveur ADES SYSTEM");
  });
  it("dit ce qui n'est pas encore dans le dépôt", () => {
    expect(waiting(1)).toBe("1 fichier modifié ici, pas encore dans le dépôt");
    expect(waiting(3)).toContain("3 fichiers modifiés");
    expect(waiting(0)).toContain("jusqu'à « Envoyer »");
  });
  it("ouvre la demande de fusion sur la bonne branche", () => {
    expect(review({ provider: "github", repo: "a/b", branch: "x/y" })).toBe("https://github.com/a/b/compare/x%2Fy?expand=1");
    expect(review({ provider: "gitlab", repo: "a/b", branch: "x" })).toContain("gitlab.com/a/b/-/merge_requests/new");
  });
});
