import { describe, expect, it } from "vitest";
import { HttpProjectGateway } from "../infrastructure/HttpProjectGateway";

const fake = (body: unknown, status = 200, seen: string[] = []) =>
  (async (url: string, init?: RequestInit) => { seen.push(`${init?.method ?? "GET"} ${url}`); return new Response(JSON.stringify(body), { status }); }) as unknown as typeof fetch;

describe("HttpProjectGateway", () => {
  it("liste, crée et ajoute un Space via l'API", async () => {
    const seen: string[] = [];
    const g = new HttpProjectGateway("http://api/api/", fake([], 200, seen));
    await g.list(); await g.create("A"); await g.addSpace("1", "Doc", "write");
    expect(seen).toEqual(["GET http://api/api/projects", "POST http://api/api/projects", "POST http://api/api/projects/1/spaces"]);
  });
  it("échoue sur HTTP 404 et sans URL", async () => {
    await expect(new HttpProjectGateway("http://a", fake({}, 404)).get("x")).rejects.toThrow(/404/);
    await expect(new HttpProjectGateway("").list()).rejects.toThrow(/NUXT_PUBLIC_API_URL/);
  });
});
