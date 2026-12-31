import { describe, expect, it } from "vitest";
import { shown } from "../proto/formula";

const rows = [["2", "3", "=SOMME(A1:B1)", "=C1*2,5", "=SI(C1>4;\"oui\";\"non\")"], ["=A2", "=1/0", "=INCONNU(1)", "=MOYENNE(A1:B1)", "=(A1+B1)^2"]];

describe("formules du tableur", () => {
  it("calcule les fonctions courantes, en français comme en anglais", () => {
    expect(shown(rows, 0, 2)).toBe("5");
    expect(shown(rows, 0, 4)).toBe("oui");
    expect(shown(rows, 1, 3)).toBe("2,5");
    expect(shown(rows, 1, 4)).toBe("25");
    expect(shown([["=ROUND(10/3;2)", "=SUM(A1,1)"]], 0, 1)).toBe("4,33");
  });
  it("dit l'erreur sans planter", () => {
    expect(shown(rows, 1, 0)).toBe("#BOUCLE");
    expect(shown(rows, 1, 1)).toBe("#DIV/0");
    expect(shown(rows, 1, 2)).toBe("#NOM");
  });
});
