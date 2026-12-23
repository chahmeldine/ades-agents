// Entendre et parler. Deux voies pour entendre : le modèle de reconnaissance choisi par l'administrateur (Whisper en local, par exemple),
// sinon la dictée du navigateur. La voix de réponse est celle du système, sur l'ordinateur.
let known: Promise<{ configured: boolean; local: boolean; model: string | null; host: string | null }> | null = null;
export const voiceStatus = () => (known ??= $fetch<any>("/api/ui/voice").catch(() => ({ configured: false, local: false, model: null, host: null })));

const recognizer = () => (window as any).SpeechRecognition || (window as any).webkitSpeechRecognition;
export const canHear = async () => (await voiceStatus()).configured ? !!navigator.mediaDevices?.getUserMedia && "MediaRecorder" in window : !!recognizer();

/** Ce qui se lit mal à voix haute : adresses, code, signes de mise en forme. */
export const spoken = (t: string) => t.replace(/https?:\/\/\S+/g, "le lien").replace(/`[^`]*`/g, "").replace(/[*#_>✓✗•]/g, "").replace(/\s+/g, " ").trim().slice(0, 700);

export function say(text: string) {
  if (!("speechSynthesis" in window) || !text) return;
  speechSynthesis.cancel();
  const u = new SpeechSynthesisUtterance(spoken(text));
  u.lang = "fr-FR";
  u.voice = speechSynthesis.getVoices().find((v) => v.lang.startsWith("fr")) ?? null;
  speechSynthesis.speak(u);
}
export const hush = () => { if ("speechSynthesis" in window) speechSynthesis.cancel(); };

export type Hearing = { stop: () => void; text: Promise<string> };

/** Écoute une phrase : s'arrête au silence ou quand on appelle stop(). Rend le texte entendu (vide si rien). */
export async function hear(partial: (t: string) => void = () => {}): Promise<Hearing> {
  hush();
  const status = await voiceStatus();
  return status.configured ? hearWithModel() : hearWithBrowser(partial);
}

async function hearWithModel(): Promise<Hearing> {
  const stream = await navigator.mediaDevices.getUserMedia({ audio: true });
  const rec = new MediaRecorder(stream), chunks: Blob[] = [];
  const ctx = new AudioContext(), node = ctx.createAnalyser();
  node.fftSize = 1024;
  ctx.createMediaStreamSource(stream).connect(node);
  const buf = new Uint8Array(node.fftSize);
  let spoke = false, quiet = 0, done = false;
  const level = () => { node.getByteTimeDomainData(buf); return Math.max(...buf.map((v) => Math.abs(v - 128))) / 128; };
  const timer = setInterval(() => {
    const loud = level() > 0.06;
    if (loud) { spoke = true; quiet = 0; } else quiet += 100;
    if (spoke && quiet >= 1400) stop();   // une pause franche après avoir parlé
    if (!spoke && quiet >= 8000) stop();  // personne n'a parlé
  }, 100);
  const stop = () => { if (!done) { done = true; clearInterval(timer); if (rec.state !== "inactive") rec.stop(); } };
  rec.ondataavailable = (e) => chunks.push(e.data);
  const text = new Promise<string>((resolve, reject) => {
    rec.onstop = async () => {
      stream.getTracks().forEach((t) => t.stop()); void ctx.close();
      if (!spoke) return resolve("");
      try {
        const r = await $fetch<{ text: string }>("/api/ui/voice/transcribe", { method: "POST", body: new Blob(chunks, { type: rec.mimeType }), headers: { "content-type": rec.mimeType || "audio/webm" } });
        resolve(r.text);
      } catch (e: any) { reject(new Error(e?.data?.message ?? "La reconnaissance vocale a échoué")); }
    };
  });
  rec.start();
  setTimeout(stop, 60_000);
  return { stop, text };
}

function hearWithBrowser(partial: (t: string) => void): Hearing {
  const Recognition = recognizer();
  if (!Recognition) return { stop() {}, text: Promise.reject(new Error("Ce navigateur ne reconnaît pas la voix : utilisez Chrome ou Edge, ou demandez à l'administrateur de brancher un modèle.")) };
  const rec = new Recognition();
  rec.lang = "fr-FR"; rec.interimResults = true; rec.continuous = false;
  let heard = "";
  const text = new Promise<string>((resolve, reject) => {
    rec.onresult = (e: any) => { heard = [...e.results].map((r: any) => r[0].transcript).join(" "); partial(heard); };
    rec.onerror = (e: any) => { if (e.error === "not-allowed") reject(new Error("Autorisez le micro pour cette page.")); else if (e.error !== "no-speech" && e.error !== "aborted") reject(new Error(`Micro : ${e.error}`)); };
    rec.onend = () => resolve(heard.trim());
  });
  rec.start();
  return { stop: () => rec.stop(), text };
}
