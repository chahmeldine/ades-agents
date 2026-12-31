import { describe, expect, it } from "vitest";
import { parsePasswords } from "../proto/passwords";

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
