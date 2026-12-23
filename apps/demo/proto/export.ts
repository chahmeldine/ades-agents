// Export d'une planche en SVG (vectoriel) et en PDF (image de la planche sur une page à sa taille).
interface Area { x: number; y: number; w: number; h: number }
interface Helpers { paint: (n: any, fallback?: string) => string; lines: (n: any) => string[]; href: (src: string) => string }

const esc = (s: unknown) => String(s ?? "").replace(/&/g, "&amp;").replace(/</g, "&lt;").replace(/>/g, "&gt;").replace(/"/g, "&quot;");
const num = (v: number) => Math.round(v * 100) / 100;

export function toSvg(nodes: any[], area: Area, h: Helpers, scale = 1): string {
  const defs: string[] = [];
  const body = nodes.map((n, i) => {
    const fill = h.paint(n, n.type === "frame" ? "#ffffff" : n.type === "text" ? "#1A1830" : undefined);
    const attrs: string[] = [`transform="translate(${num(n.x)} ${num(n.y)})${n.rotation ? ` rotate(${n.rotation})` : ""}"`];
    if ((n.opacity ?? 1) < 1) attrs.push(`opacity="${n.opacity}"`);
    if (n.blend && n.blend !== "source-over") attrs.push(`style="mix-blend-mode:${esc(n.blend)}"`);
    if (n.shadow || n.blur) {
      const s = n.shadow;
      defs.push(`<filter id="f${i}" x="-50%" y="-50%" width="200%" height="200%">${s ? `<feDropShadow dx="${s.x}" dy="${s.y}" stdDeviation="${s.blur / 2}" flood-color="${esc(s.color)}" flood-opacity="${s.opacity}"/>` : ""}${n.blur ? `<feGaussianBlur stdDeviation="${n.blur / 2}"/>` : ""}</filter>`);
      attrs.push(`filter="url(#f${i})"`);
    }
    const stroke = n.stroke ? ` stroke="${esc(n.stroke)}" stroke-width="${n.strokeWidth ?? 1}"` : "";
    let shape = "";
    if (n.type === "ellipse") shape = `<ellipse cx="${num(n.w / 2)}" cy="${num(n.h / 2)}" rx="${num(n.w / 2)}" ry="${num(n.h / 2)}" fill="${fill}"${stroke}/>`;
    else if (n.type === "path") shape = `<g transform="scale(${n.w / n.view[2]} ${n.h / n.view[3]}) translate(${-n.view[0]} ${-n.view[1]})"><path d="${esc(n.d)}" fill="${fill}"${stroke} vector-effect="non-scaling-stroke"/></g>`;
    else if (n.type === "line") {
      const p: number[] = n.points ?? [0, 0, n.w, n.h];
      const pts = Array.from({ length: p.length / 2 }, (_, k) => `${num(p[2 * k]!)},${num(p[2 * k + 1]!)}`).join(" ");
      shape = `<polyline points="${pts}" fill="none" stroke="${esc(n.stroke ?? "#1A1830")}" stroke-width="${n.strokeWidth ?? 2}" stroke-linecap="round" stroke-linejoin="round"/>`;
    } else if (n.type === "image") {
      if (n.radius) defs.push(`<clipPath id="c${i}"><rect width="${n.w}" height="${n.h}" rx="${n.radius}"/></clipPath>`);
      shape = `<image width="${num(n.w)}" height="${num(n.h)}" preserveAspectRatio="none" href="${h.href(n.src)}"${n.radius ? ` clip-path="url(#c${i})"` : ""}/>`;
    } else if (n.type === "text") {
      // Mêmes retours à la ligne que dans le canevas.
      const size = n.fontSize ?? 14, step = size * (n.lineHeight ?? 1.2);
      const anchor = n.align === "center" ? "middle" : n.align === "right" ? "end" : "start", x = n.align === "center" ? n.w / 2 : n.align === "right" ? n.w : 0;
      shape = `<text font-family="${esc(n.font ?? "DM Sans")}, serif" font-size="${size}" font-weight="${n.weight ?? 400}" letter-spacing="${n.letterSpacing ?? 0}" text-anchor="${anchor}" fill="${fill}"${stroke} xml:space="preserve">${h.lines(n).map((t, k) => `<tspan x="${num(x)}" y="${num(step * k + step / 2)}" dominant-baseline="central">${esc(t)}</tspan>`).join("")}</text>`;
    } else shape = `<rect width="${num(n.w)}" height="${num(n.h)}" rx="${n.radius ?? 0}" fill="${fill}"${stroke}/>`;
    return `<g ${attrs.join(" ")}>${shape}</g>`;
  });
  return `<?xml version="1.0" encoding="UTF-8"?>\n<svg xmlns="http://www.w3.org/2000/svg" width="${num(area.w * scale)}" height="${num(area.h * scale)}" viewBox="${num(area.x)} ${num(area.y)} ${num(area.w)} ${num(area.h)}">${defs.length ? `<defs>${defs.join("")}</defs>` : ""}${body.join("")}</svg>\n`;
}

/** PDF d'une page contenant le JPEG de la planche (`px` : sa taille en pixels, `pt` : celle de la page). */
export function toPdf(jpeg: Uint8Array, px: { w: number; h: number }, pt: { w: number; h: number }): Uint8Array {
  const enc = new TextEncoder(), parts: Uint8Array[] = [], offsets: number[] = [];
  let size = 0;
  const push = (v: string | Uint8Array) => { const b = typeof v === "string" ? enc.encode(v) : v; parts.push(b); size += b.length; };
  const obj = (n: number, dict: string, stream?: Uint8Array) => {
    offsets[n] = size;
    push(`${n} 0 obj\n${dict}\n`);
    if (stream) { push("stream\n"); push(stream); push("\nendstream\n"); }
    push("endobj\n");
  };
  const content = enc.encode(`q ${pt.w} 0 0 ${pt.h} 0 0 cm /I Do Q`);
  push("%PDF-1.4\n");
  obj(1, "<< /Type /Catalog /Pages 2 0 R >>");
  obj(2, "<< /Type /Pages /Kids [3 0 R] /Count 1 >>");
  obj(3, `<< /Type /Page /Parent 2 0 R /MediaBox [0 0 ${pt.w} ${pt.h}] /Resources << /XObject << /I 4 0 R >> >> /Contents 5 0 R >>`);
  obj(4, `<< /Type /XObject /Subtype /Image /Width ${px.w} /Height ${px.h} /ColorSpace /DeviceRGB /BitsPerComponent 8 /Filter /DCTDecode /Length ${jpeg.length} >>`, jpeg);
  obj(5, `<< /Length ${content.length} >>`, content);
  const xref = size;
  push(`xref\n0 6\n0000000000 65535 f \n${[1, 2, 3, 4, 5].map((n) => `${String(offsets[n]).padStart(10, "0")} 00000 n \n`).join("")}trailer\n<< /Size 6 /Root 1 0 R >>\nstartxref\n${xref}\n%%EOF\n`);
  const out = new Uint8Array(size);
  let at = 0;
  for (const p of parts) { out.set(p, at); at += p.length; }
  return out;
}

export const toBase64 = (b: Uint8Array) => { let s = ""; for (let i = 0; i < b.length; i += 32768) s += String.fromCharCode(...b.subarray(i, i + 32768)); return btoa(s); };
