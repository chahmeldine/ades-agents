import { betterAuth } from "better-auth";
import { getMigrations } from "better-auth/db/migration";
import Database from "better-sqlite3";
import { mkdirSync } from "node:fs";
import { dirname, resolve } from "node:path";
import { randomBytes } from "node:crypto";

const file = resolve(process.env.ACROM_ONLINE_DB || ".data/auth.db");
mkdirSync(dirname(file), { recursive: true });
if (!process.env.BETTER_AUTH_SECRET && process.env.NODE_ENV === "production") throw new Error("BETTER_AUTH_SECRET manquant");

const options = {
  database: new Database(file),
  secret: process.env.BETTER_AUTH_SECRET || randomBytes(32).toString("hex"),
  baseURL: process.env.BETTER_AUTH_URL,
  emailAndPassword: { enabled: true },
  advanced: { ipAddress: { ipAddressHeaders: ["x-forwarded-for"] } },
};
export const auth = betterAuth(options);
let ready: Promise<void> | undefined;
export const authReady = () => (ready ??= getMigrations(options).then((m) => m.runMigrations()));
