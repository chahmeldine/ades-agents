// Parler aux agents : le bouton micro de la maquette dicte le message puis l'envoie ; la réponse de l'agent est alors lue à voix haute.
// Le son est transcrit par le modèle que l'administrateur a choisi (Whisper en local, par exemple), sinon par le navigateur (proto/mic.ts).
import { reactive, watch } from "vue";
import { hear, hush, say, type Hearing } from "./mic";

export function useVoice(logic: any, ws: any) {
  const state = reactive({ on: false });
  let current: Hearing | null = null, answer = false;

  // Après un message dicté, la prochaine réponse d'agent est lue.
  watch(() => ws.messages.length, () => {
    const last = ws.messages.at(-1);
    if (answer && last && last.role !== "Toi" && last.kind !== "event" && !ws.busy) { answer = false; say(last.text); }
  });
  watch(() => logic.state.draft?.msgs?.length, () => {
    const last = logic.state.draft?.msgs?.at(-1);
    if (answer && last?.one) { answer = false; say(last.text); }
  });

  async function listen(send: () => void) {
    if (state.on) { current?.stop(); return; }
    hush();
    const np = logic.state.page === "newproject" ? (document.getElementById("np-in") as HTMLTextAreaElement | null) : null;
    const before = np ? np.value : ws.draft;
    const put = (heard: string) => { const text = `${before ? before + " " : ""}${heard}`.trim(); if (np) np.value = text; else ws.draft = text; };
    state.on = true;
    try {
      current = await hear({ partial: put });
      const heard = await current.text;
      if (heard.trim()) { put(heard); answer = true; send(); }
    } catch (e: any) { logic.setState({ toast: e.message }); }
    finally { state.on = false; current = null; }
  }

  function patch(out: any) {
    const send = logic.state.page === "newproject" ? out.npSend : out.chSend;
    out.voice = () => listen(() => send?.());
    out.micBg = state.on ? "#7B6EF6" : "#1C1A2E";
    out.micFg = state.on ? "#0B0A12" : "#E8E6F5";
    return out;
  }
  return { patch };
}
