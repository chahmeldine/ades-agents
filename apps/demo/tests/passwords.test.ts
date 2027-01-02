import { describe, expect, it } from "vitest";
import { loginKey, parsePasswords, siteOf } from "../proto/passwords";

describe("import des mots de passe du navigateur", () => {
  it("lit un export Chrome, guillemets et virgules compris", () => {
    const got = parsePasswords('name,url,username,password,note\n"OVH",https://www.ovh.com/auth,moi@x.fr,"a,b""c",\nsans mot de passe,https://y.fr,moi,,\n,https://www.ovh.com/,autre,secret,');
    expect(got).toEqual([
      { key: "LOGIN_OVH_COM", value: 'a,b"c', label: "OVH", url: "https://www.ovh.com/auth", username: "moi@x.fr" },
      { key: "LOGIN_OVH_COM_2", value: "secret", label: "ovh.com", url: "https://www.ovh.com/", username: "autre" },
    ]);
  });
  it("laisse un fichier .env tranquille", () => {
    expect(parsePasswords("TOKEN=abc\nAUTRE=def")).toBeNull();
  });
});

describe("identifiant ajouté à la main", () => {
  it("prend son nom dans le lien", () => {
    expect(["http://127.0.0.1:3002", "https://www.ovh.com/auth?x=1", "ovh.com", ""].map(siteOf)).toEqual(["127.0.0.1:3002", "ovh.com", "ovh.com", ""]);
  });
  it("un second compte du même site n'écrase pas le premier", () => {
    const known = [{ name: "LOGIN_OVH_COM", label: "ovh.com", user: "moi" }];
    expect(loginKey("ovh.com", "moi", known)).toBe("LOGIN_OVH_COM");
    expect(loginKey("ovh.com", "autre", known)).toBe("LOGIN_OVH_COM_2");
  });
});
