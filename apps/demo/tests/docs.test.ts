import { describe, expect, it } from "vitest";
import { behind, onlyHere } from "../proto/docs";

const at = Date.parse("2027-01-01T10:00:00Z");
describe("documentation publiée", () => {
  it("rien en ligne : rien à mettre à jour", () => expect(behind({}, [{ path: "A.md", at }])).toBe(false));
  it("une note modifiée après la mise en ligne la met en retard", () => {
    const site = { token: "t", acromTs: "2027-01-01T10:00:00.000Z" };
    expect(behind(site, [{ path: "A.md", at }])).toBe(false);
    expect(behind(site, [{ path: "A.md", at: at + 1 }])).toBe(true);
    expect(behind(site, [{ path: "Historique.md", at: at + 1 }, { path: "image.png", at: at + 1 }])).toBe(false);
  });
  it("reconnaît une adresse qui reste sur cet ordinateur", () => {
    expect(onlyHere("http://localhost:47300/docs/abc/")).toBe(true);
    expect(onlyHere("https://atelier-docs.vercel.app")).toBe(false);
  });
});
