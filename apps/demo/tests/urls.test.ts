import { describe, expect, it } from "vitest";
import { parseModelUrl } from "../server/lib/modelcard";
import { parseRepoUrl } from "../server/lib/skills";

describe("adresses collées par l'utilisateur", () => {
  it("lit les dépôts GitHub et GitLab", () => {
    expect(parseRepoUrl("https://github.com/o/r/tree/main/skills/x")).toEqual({ host: "github.com", project: "o/r", ref: "main", path: "skills/x" });
    expect(parseRepoUrl("https://gitlab.com/g/s/r/-/blob/dev/SKILL.md")).toEqual({ host: "gitlab.com", project: "g/s/r", ref: "dev", path: "SKILL.md" });
  });
  it("refuse tout autre hôte", () => {
    for (const u of ["http://github.com/o/r", "https://127.0.0.1/o/r", "https://github.com.evil.test/o/r"]) expect(() => parseRepoUrl(u)).toThrow();
    expect(() => parseModelUrl("https://evil.test/o/m")).toThrow();
    expect(parseModelUrl("https://huggingface.co/Qwen/Qwen3-8B/tree/main")).toBe("Qwen/Qwen3-8B");
  });
});
