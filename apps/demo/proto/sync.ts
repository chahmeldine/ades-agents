// En équipe : envoie mes changements, reçoit ceux des autres. Actif seulement derrière la porte (auto-hébergé).
import { merge } from "./merge";

const KEYS = ["pNew", "pGone", "spNames", "spSpec", "brTxt", "brUpd", "brAuto", "brSig", "logos", "onExtra", "onGone", "pEdit", "lnkExtra", "added", "inst"];

export function useSync(logic: any) {
  if (!(window as any).__acromPorte) return;
  const read = () => JSON.parse(JSON.stringify(Object.fromEntries(KEYS.map((k) => [k, logic.state[k]]))));
  let base: any = null, busy = false;
  async function tick() {
    if (busy || document.hidden) return;
    busy = true;
    try {
      if (!base) {
        // Premier passage : ce que le serveur connaît fait foi.
        const server: any = await $fetch("/api/ui/sync");
        logic.setState(server);
        base = read();
      } else {
        const sent = read();
        const merged: any = await $fetch("/api/ui/sync", { method: "POST", body: { base, mine: sent } });
        const now = read(), next = merge(sent, now, merged);
        if (JSON.stringify(next) !== JSON.stringify(now)) logic.setState(next);
        base = merged;
      }
    } catch (e) { console.error("[équipe]", e); }
    busy = false;
  }
  tick();
  setInterval(tick, 2500);
}
