// La visite ne doit viser que des boutons qui existent : un menu renommé casserait le curseur sans bruit.
import { readFileSync } from "node:fs";
import { describe, expect, it } from "vitest";
import { appTour, projectTour, spaceTour } from "../proto/tour";

const ui = readFileSync(new URL("../../../design/Acrom.dc.html", import.meta.url), "utf8");

describe("visite guidée", () => {
  it("vise des menus qui existent", () => {
    const rail = appTour().steps.map((s) => /aria-label="Sections"\] button\[aria-label="([^"]+)"/.exec(s.sel ?? "")?.[1]).filter(Boolean);
    expect(rail.length).toBeGreaterThan(6);
    for (const label of rail) expect(ui).toContain(`'${label}'`);
    const inProject = projectTour("p", "P").steps.map((s) => s.label).filter(Boolean);
    for (const label of inProject) expect(ui).toContain(`'${label!.replace(/'/g, "\\'")}'`);
  });
  it("ne se répète pas d'un lieu à l'autre", () => {
    expect(new Set([appTour().id, projectTour("p", "P").id, spaceTour("p|coding", "Site", "Coding").id]).size).toBe(3);
    expect(spaceTour("p|x", "X", "Inconnu").steps[0]!.text).toContain("sur mesure");
  });
});
