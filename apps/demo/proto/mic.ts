// Entendre et parler. Deux voies pour entendre : le modèle de reconnaissance choisi par l'administrateur (Whisper en local, par exemple),
// sinon la dictée du navigateur. La voix de réponse est celle du système, sur l'ordinateur.
import { LOCALE } from "./lang";
import { ref } from "vue";

type Status = { configured: boolean; local: boolean; model: string | null; host: string | null; wav?: boolean; offer?: boolean; state?: string; percent?: number; error?: string };
const NONE: Status = { configured: false, local: false, model: null, host: null };
let known: Promise<Status> | null = null;
export const voiceStatus = () => (known ??= $fetch<Status>("/api/ui/voice").catch(() => NONE));
/** L'installation de la dictée locale, en mots ; vide quand il n'y a rien à dire. */
export const voiceNews = ref("");

/** À la première parole, installe la dictée sur l'ordinateur ; rend vrai quand elle est prête. */
let setup: Promise<boolean> | null = null;
export const prepareVoice = () => (setup ??= (async () => {
  let s = await voiceStatus();
  if (s.configured) return true;
  if (!s.offer) return false;
  try {
    s = await $fetch<Status>("/api/ui/voice/install", { method: "POST" });
    while (s.state === "installe") { voiceNews.value = `J'installe la dictée sur ton ordinateur (200 Mo) : ${s.percent} %`; await new Promise((r) => setTimeout(r, 700)); s = await $fetch<Status>("/api/ui/voice"); }
  } catch { s = { ...NONE, error: "L'installation de la dictée n'a pas répondu." }; }
  voiceNews.value = s.configured ? "" : s.error ?? "";
  known = s.configured ? Promise.resolve(s) : null;
  return s.configured;
})().finally(() => (setup = null)));

const recognizer = () => (window as any).SpeechRecognition || (window as any).webkitSpeechRecognition;
export const canHear = async () => (await voiceStatus()).configured ? !!navigator.mediaDevices?.getUserMedia && "MediaRecorder" in window : !!recognizer();

/** Ce qui se lit mal à voix haute : adresses, code, signes de mise en forme. */
export const spoken = (t: string) => t.replace(/https?:\/\/\S+/g, "le lien").replace(/`[^`]*`/g, "").replace(/[*#_>✓✗•]/g, "").replace(/\s+/g, " ").trim().slice(0, 700);

/** Lit un texte ; rend la main quand la voix s'est tue, pour que le micro ne l'entende pas. */
export function say(text: string): Promise<void> {
  if (!("speechSynthesis" in window) || !spoken(text)) return Promise.resolve();
  speechSynthesis.cancel();
  const u = new SpeechSynthesisUtterance(spoken(text));
  u.lang = LOCALE;
  u.voice = speechSynthesis.getVoices().find((v) => v.lang.startsWith("fr")) ?? null;
  return new Promise((done) => {
    // Certains navigateurs n'annoncent pas la fin : une limite selon la longueur du texte.
    const limit = setTimeout(done, 2500 + u.text.length * 90);
    u.onend = u.onerror = () => { clearTimeout(limit); done(); };
    speechSynthesis.speak(u);
  });
}
export const hush = () => { if ("speechSynthesis" in window) speechSynthesis.cancel(); };

/** `cancel` jette ce qui a été dit : rien n'est transcrit. */
export type Hearing = { stop: () => void; cancel: () => void; text: Promise<string> };

/** `level` reçoit la force de la voix (0 à 1) ; `pause`, le silence en millisecondes qui termine l'écoute. */
export type Ear = { partial?: (t: string) => void; level?: (v: number) => void; pause?: number };

/** Écoute une phrase : s'arrête au silence ou quand on appelle stop(). Rend le texte entendu (vide si rien). */
export async function hear(ear: Ear = {}): Promise<Hearing> {
  hush();
  const status = await voiceStatus();
  if (status.configured) return hearWithModel(ear, !!status.wav);
  void prepareVoice();
  return hearWithBrowser(ear);
}

/** La force de la voix, de 0 à 1, à chaque lecture. */
function meter(stream: MediaStream) {
  const ctx = new AudioContext(), node = ctx.createAnalyser();
  node.fftSize = 1024;
  ctx.createMediaStreamSource(stream).connect(node);
  const buf = new Uint8Array(node.fftSize);
  return { read: () => { node.getByteTimeDomainData(buf); return Math.max(...buf.map((v) => Math.abs(v - 128))) / 128; }, close() { stream.getTracks().forEach((t) => t.stop()); void ctx.close(); } };
}

/** La dictée locale lit du WAV 16 kHz, une seule voie. */
async function toWav(sound: Blob): Promise<Blob> {
  const ctx = new AudioContext(), raw = await ctx.decodeAudioData(await sound.arrayBuffer());
  void ctx.close();
  const off = new OfflineAudioContext(1, Math.max(1, Math.ceil(raw.duration * 16000)), 16000), src = off.createBufferSource();
  src.buffer = raw; src.connect(off.destination); src.start();
  return wav((await off.startRendering()).getChannelData(0));
}
export function wav(samples: Float32Array): Blob {
  const view = new DataView(new ArrayBuffer(44 + samples.length * 2)), put = (at: number, t: string) => [...t].forEach((c, i) => view.setUint8(at + i, c.charCodeAt(0)));
  put(0, "RIFF"); view.setUint32(4, 36 + samples.length * 2, true); put(8, "WAVEfmt "); view.setUint32(16, 16, true); view.setUint16(20, 1, true); view.setUint16(22, 1, true);
  view.setUint32(24, 16000, true); view.setUint32(28, 32000, true); view.setUint16(32, 2, true); view.setUint16(34, 16, true); put(36, "data"); view.setUint32(40, samples.length * 2, true);
  samples.forEach((v, i) => view.setInt16(44 + i * 2, Math.max(-1, Math.min(1, v)) * 0x7fff, true));
  return new Blob([view.buffer], { type: "audio/wav" });
}

async function hearWithModel(ear: Ear, local: boolean): Promise<Hearing> {
  const stream = await navigator.mediaDevices.getUserMedia({ audio: true }).catch((e) => { throw new Error(e?.name === "NotFoundError" ? "Aucun micro n'est branché." : "Autorise le micro pour cette page."); });
  const rec = new MediaRecorder(stream), chunks: Blob[] = [], voice = meter(stream);
  let spoke = false, quiet = 0, done = false;
  const timer = setInterval(() => {
    const now = voice.read(), loud = now > 0.06;
    ear.level?.(Math.min(1, now * 2.2));
    if (loud) { spoke = true; quiet = 0; } else quiet += 50;
    if (spoke && quiet >= (ear.pause ?? 1400)) stop();   // une pause franche après avoir parlé
    if (!spoke && quiet >= 8000) stop();  // personne n'a parlé
  }, 50);
  const stop = () => { if (!done) { done = true; clearInterval(timer); if (rec.state !== "inactive") rec.stop(); } };
  rec.ondataavailable = (e) => chunks.push(e.data);
  const text = new Promise<string>((resolve, reject) => {
    rec.onstop = async () => {
      voice.close(); clearTimeout(limit);
      if (!spoke) return resolve("");
      try {
        const sound = new Blob(chunks, { type: rec.mimeType }), sent = local ? await toWav(sound) : sound;
        const r = await $fetch<{ text: string }>("/api/ui/voice/transcribe", { method: "POST", body: sent, headers: { "content-type": sent.type || "audio/webm" } });
        resolve(r.text);
      } catch (e: any) { reject(new Error(e?.data?.message ?? "La reconnaissance vocale a échoué")); }
    };
  });
  rec.start();
  const limit = setTimeout(stop, ear.pause ? 600_000 : 60_000);
  return { stop, cancel() { spoke = false; stop(); }, text };
}

function hearWithBrowser(ear: Ear): Hearing {
  const Recognition = recognizer();
  if (!Recognition) return { stop() {}, cancel() {}, text: Promise.reject(new Error("Ce navigateur ne reconnaît pas la voix : utilisez Chrome ou Edge, ou demandez à l'administrateur de brancher un modèle.")) };
  const rec = new Recognition();
  rec.lang = LOCALE; rec.interimResults = true; rec.continuous = !!ear.pause;
  let heard = "", over = false, waves = () => {};
  // Les ondes suivent la vraie voix ; sans accès au son, la dictée marche quand même.
  if (ear.level) void navigator.mediaDevices?.getUserMedia({ audio: true }).then((stream) => {
    const voice = meter(stream), timer = setInterval(() => ear.level!(Math.min(1, voice.read() * 2.2)), 50);
    waves = () => { clearInterval(timer); voice.close(); };
    if (over) waves();
  }).catch(() => {});
  const text = new Promise<string>((resolve, reject) => {
    rec.onresult = (e: any) => { heard = [...e.results].map((r: any) => r[0].transcript).join(" "); ear.partial?.(heard); };
    rec.onerror = (e: any) => { if (e.error === "not-allowed") reject(new Error("Autorise le micro pour cette page.")); else if (e.error !== "no-speech" && e.error !== "aborted") reject(new Error(`Micro : ${e.error}`)); };
    rec.onend = () => { over = true; waves(); resolve(heard.trim()); };
  });
  rec.start();
  return { stop: () => rec.stop(), cancel() { heard = ""; rec.onresult = null; rec.abort(); }, text };
}
