// Web Audio : lire, mesurer et mélanger des pistes de son. Le rendu final est fait par le moteur (studio.rs), avec les mêmes réglages.
import { audible, end, lasting, span, type Sound, type SoundTrack } from "./timeline";

/** WAV PCM 16 bits. */
export function wav(channels: Float32Array[], rate: number): ArrayBuffer {
  const n = channels[0]!.length, ch = channels.length, buf = new ArrayBuffer(44 + n * ch * 2), v = new DataView(buf);
  const tag = (o: number, s: string) => [...s].forEach((c, i) => v.setUint8(o + i, c.charCodeAt(0)));
  tag(0, "RIFF"); v.setUint32(4, 36 + n * ch * 2, true); tag(8, "WAVE"); tag(12, "fmt ");
  v.setUint32(16, 16, true); v.setUint16(20, 1, true); v.setUint16(22, ch, true); v.setUint32(24, rate, true);
  v.setUint32(28, rate * ch * 2, true); v.setUint16(32, ch * 2, true); v.setUint16(34, 16, true); tag(36, "data"); v.setUint32(40, n * ch * 2, true);
  let o = 44;
  for (let i = 0; i < n; i++) for (let c = 0; c < ch; c++, o += 2) { const s = Math.max(-1, Math.min(1, channels[c]![i]!)); v.setInt16(o, s < 0 ? s * 0x8000 : s * 0x7fff, true); }
  return buf;
}

/** Plus bas et plus haut de chaque paquet de 256 échantillons : de quoi dessiner l'onde sans tout relire. */
export const PACK = 256;
export function peaks(data: Float32Array): Float32Array {
  const n = Math.ceil(data.length / PACK), out = new Float32Array(n * 2);
  for (let i = 0; i < n; i++) {
    let lo = 0, hi = 0;
    for (let k = i * PACK, e = Math.min(data.length, k + PACK); k < e; k++) { const v = data[k]!; if (v < lo) lo = v; else if (v > hi) hi = v; }
    out[i * 2] = lo; out[i * 2 + 1] = hi;
  }
  return out;
}
/** Plus bas et plus haut entre deux échantillons. */
export function reach(data: Float32Array, packs: Float32Array, a: number, b: number): [number, number] {
  let lo = 0, hi = 0;
  if (b - a > PACK * 2) for (let i = Math.floor(a / PACK), e = Math.min(packs.length / 2, Math.ceil(b / PACK)); i < e; i++) { lo = Math.min(lo, packs[i * 2]!); hi = Math.max(hi, packs[i * 2 + 1]!); }
  else for (let i = Math.max(0, Math.floor(a)), e = Math.min(data.length, Math.ceil(b)); i < e; i++) { const v = data[i]!; if (v < lo) lo = v; else if (v > hi) hi = v; }
  return [lo, hi];
}
/** Volume d'un morceau à x secondes de son début, fondus compris. */
export const level = (c: Sound, x: number) => (c.volume ?? 1) * Math.min(1, c.fadeIn ? x / c.fadeIn : 1, c.fadeOut ? (span(c) - x) / c.fadeOut : 1);

export type Heard = { buffer: AudioBuffer; packs: Float32Array[] };
export class Mixer {
  ctx = new AudioContext();
  master = this.ctx.createGain();
  meters = [this.ctx.createAnalyser(), this.ctx.createAnalyser()];
  private live: AudioScheduledSourceNode[] = [];
  private outs: AudioNode[] = [];
  private files = new Map<string, Promise<Heard | null>>();
  private back = new WeakMap<AudioBuffer, AudioBuffer>();
  private origin = 0;
  playing = false;
  constructor() {
    const cut = this.ctx.createChannelSplitter(2);
    this.master.channelCount = 2;
    this.master.channelCountMode = "explicit";
    this.master.connect(this.ctx.destination);
    this.master.connect(cut);
    this.meters.forEach((m, i) => { m.fftSize = 1024; cut.connect(m, i); });
  }
  /** Le son d'un fichier, ou rien s'il n'en a pas. */
  load(url: string): Promise<Heard | null> {
    let p = this.files.get(url);
    if (!p) this.files.set(url, (p = (async () => {
      try {
        const buffer = await this.ctx.decodeAudioData(await (await fetch(url)).arrayBuffer());
        return { buffer, packs: Array.from({ length: buffer.numberOfChannels }, (_, i) => peaks(buffer.getChannelData(i))) };
      } catch { return null; }
    })()));
    return p;
  }
  private reversed(b: AudioBuffer) {
    let r = this.back.get(b);
    if (!r) {
      r = new AudioBuffer({ length: b.length, sampleRate: b.sampleRate, numberOfChannels: b.numberOfChannels });
      for (let i = 0; i < b.numberOfChannels; i++) r.copyToChannel(b.getChannelData(i).slice().reverse(), i);
      this.back.set(b, r);
    }
    return r;
  }
  get time() { return this.ctx.currentTime - this.origin; }
  /** Lit les pistes à partir de « from ». */
  async play(tracks: SoundTrack[], sounds: Map<string, Heard>, from: number) {
    this.stop();
    this.playing = true;
    await this.ctx.resume();
    if (!this.playing) return;
    const start = this.ctx.currentTime + 0.05;
    this.origin = start - from;
    for (const t of audible(tracks)) {
      const gain = this.ctx.createGain(), pan = this.ctx.createStereoPanner();
      gain.gain.value = t.volume ?? 1;
      pan.pan.value = t.pan ?? 0;
      gain.connect(pan).connect(this.master);
      this.outs.push(pan);
      for (const c of t.clips) {
        const heard = sounds.get(c.file), skip = Math.max(0, from - c.at), n = span(c);
        if (!heard || end(c) <= from || n <= 0) continue;
        const node = this.ctx.createBufferSource(), vol = this.ctx.createGain(), when = start + c.at + skip - from;
        node.buffer = c.reverse ? this.reversed(heard.buffer) : heard.buffer;
        vol.gain.setValueAtTime(level(c, skip), when);
        for (const x of [c.fadeIn ?? 0, n - (c.fadeOut ?? 0), n]) if (x > skip && (c.fadeIn || c.fadeOut)) vol.gain.linearRampToValueAtTime(Math.max(0, level(c, x)), when + x - skip);
        node.connect(vol).connect(gain);
        node.start(when, (c.reverse ? heard.buffer.duration - c.to : c.from) + skip, n - skip);
        this.live.push(node);
      }
    }
  }
  stop() {
    this.playing = false;
    for (const n of this.live) { try { n.stop(); } catch { /* déjà fini */ } n.disconnect(); }
    this.outs.forEach((n) => n.disconnect());
    this.live = []; this.outs = [];
  }
  /** Le niveau entendu, de 0 à 1, à gauche et à droite. */
  levels() {
    return this.meters.map((m) => { const d = new Float32Array(m.fftSize); m.getFloatTimeDomainData(d); let top = 0; for (const v of d) top = Math.max(top, Math.abs(v)); return Math.min(1, top); });
  }
  close() { this.stop(); void this.ctx.close(); }
}
/** Le plus haut niveau d'un morceau, pour le normaliser. */
export function loudest(c: Sound, heard: Heard) {
  const r = heard.buffer.sampleRate;
  return Math.max(...heard.packs.map((p, i) => { const [lo, hi] = reach(heard.buffer.getChannelData(i), p, c.from * r, c.to * r); return Math.max(-lo, hi); }));
}
/** Enregistre le micro ; « stop » rend un fichier WAV. */
export async function record(ctx: AudioContext) {
  const stream = await navigator.mediaDevices.getUserMedia({ audio: true });
  const rec = new MediaRecorder(stream), parts: Blob[] = [];
  rec.ondataavailable = (e) => parts.push(e.data);
  rec.start();
  return () => new Promise<File>((done, fail) => {
    rec.onstop = async () => {
      stream.getTracks().forEach((t) => t.stop());
      try {
        const b = await ctx.decodeAudioData(await new Blob(parts).arrayBuffer());
        done(new File([wav(Array.from({ length: b.numberOfChannels }, (_, i) => b.getChannelData(i)), b.sampleRate)], "Enregistrement.wav", { type: "audio/wav" }));
      } catch (e) { fail(e); }
    };
    rec.stop();
  });
}
export { lasting };
