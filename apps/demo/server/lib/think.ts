// Un appel au modèle de ONE (par défaut : l'abonnement ChatGPT), sans aucun outil.
import { codexAsk } from "./codex";
import { levelChoice } from "./db";
import { askFor } from "./llm";

export async function think(prompt: string): Promise<string> {
  const choice = levelChoice("one");
  return (await (choice ? askFor(choice) : codexAsk())(prompt)).text;
}
