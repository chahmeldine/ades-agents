// L'app exécute le script de la maquette au démarrage : une faute de syntaxe y donne une erreur 500.
import { readFileSync } from "node:fs";
import { resolve } from "node:path";
import { test } from "vitest";

test("le script de la maquette se compile", () => {
  const source = readFileSync(resolve(__dirname, "../../../design/Acrom.dc.html"), "utf8");
  const logic = /<script[^>]*data-dc-script[^>]*>([\s\S]*?)<\/script>/.exec(source)![1]!;
  new Function("DCLogic", `${logic}\nreturn Component;`);
});
