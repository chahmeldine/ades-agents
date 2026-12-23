// En auto-hébergé, seule la porte d'entrée (docker/gateway) peut parler à l'app. Sans ACROM_GATE, rien ne change.
import { timingSafeEqual } from "node:crypto";
import { applyProvider } from "../lib/chatgpt";

export default defineEventHandler((event) => {
  const expected = process.env.ACROM_GATE;
  if (!expected) return;
  const got = Buffer.from(getHeader(event, "x-acrom-gate") ?? ""), want = Buffer.from(expected);
  if (got.length !== want.length || !timingSafeEqual(got, want)) throw createError({ statusCode: 403 });
  applyProvider();
});
