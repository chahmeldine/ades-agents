// Le lanceur : seul service à parler à Docker. Il ne sait faire que deux choses, sur une configuration figée :
// démarrer le conteneur d'une personne, et le retirer. Il n'est joignable que par la porte d'entrée.
import http from "node:http";
import { randomBytes } from "node:crypto";
import { memoire } from "./memoire.mjs";
import { coffre, compte } from "./coffre.mjs";

const IMAGE = process.env.ACROM_IMAGE || "acrom:local";
const NETWORK = "acrom-agents";
const docker = (method, path, body) => new Promise((ok, fail) => {
  const req = http.request({ socketPath: "/var/run/docker.sock", method, path: `/v1.41${path}`, headers: { "content-type": "application/json" } }, (res) => {
    let s = "";
    res.on("data", (d) => (s += d));
    res.on("end", () => { let json = null; try { json = s ? JSON.parse(s) : null; } catch {} ok({ status: res.statusCode, json }); });
  });
  req.on("error", fail);
  req.end(body ? JSON.stringify(body) : undefined);
});
const must = (r, ...fine) => { if (![200, 201, 204, ...fine].includes(r.status)) throw new Error(`Docker ${r.status} : ${r.json?.message ?? ""}`); return r; };
const nameOf = (id) => `acrom-user-${id}`;
const drop = (name) => docker("DELETE", `/containers/${name}?force=true`).then((r) => must(r, 404));

function spec(id, isAdmin, token, extra) {
  const env = [`ACROM_GATE=${token}`, "HOME=/data/home", ...extra];
  if (process.env.ACROM_INFISICAL_SITES) env.push(`ACROM_INFISICAL_SITES=${process.env.ACROM_INFISICAL_SITES}`);
  if (process.env.ACROM_VALIDATION) env.push(`ACROM_VALIDATION=${process.env.ACROM_VALIDATION}`);
  if (process.env.ACROM_OLLAMA_URL) env.push(`ACROM_OLLAMA_URL=${process.env.ACROM_OLLAMA_URL}`);
  // La clé du fichier .env est celle de l'administrateur. Les autres mettent la leur dans leur Vault.
  if (isAdmin && process.env.ANTHROPIC_API_KEY) env.push(`ANTHROPIC_API_KEY=${process.env.ANTHROPIC_API_KEY}`);
  // Infisical Cloud renseigné dans .env : c’est le Vault de l’administrateur. Les autres gardent leur coffre chiffré local.
  if (isAdmin && process.env.ACROM_INFISICAL_CLIENT_ID && !extra.some((e) => e.startsWith("ACROM_INFISICAL_")))
    for (const k of ["URL", "CLIENT_ID", "CLIENT_SECRET", "PROJECT_ID", "ENV"]) if (process.env["ACROM_INFISICAL_" + k]) env.push("ACROM_INFISICAL_" + k + "=" + process.env["ACROM_INFISICAL_" + k]);
  return {
    Image: IMAGE, User: "node", Env: env, Cmd: ["uvicorn", "acrom.main:app", "--host", "0.0.0.0", "--port", "3000"],
    Labels: { "acrom.user": id },
    Healthcheck: { Test: ["NONE"] },
    HostConfig: {
      NetworkMode: NETWORK, Init: true, ReadonlyRootfs: true, Tmpfs: { "/tmp": "rw,nosuid,size=512m" },
      CapDrop: ["ALL"], SecurityOpt: ["no-new-privileges"],
      Memory: Number(process.env.ACROM_USER_MEMORY_MB || 2048) * 1024 * 1024, PidsLimit: 512,
      ExtraHosts: ["host.docker.internal:host-gateway"],
      Mounts: [{ Type: "volume", Source: nameOf(id), Target: "/data" }],
    },
  };
}

async function ensure(id, isAdmin) {
  const name = nameOf(id);
  const image = must(await docker("GET", `/images/${IMAGE}/json`)).json.Id;
  let found = await docker("GET", `/containers/${name}/json`);
  if (found.status === 200 && found.json.Image !== image) { await drop(name); found = { status: 404 }; }
  let token;
  if (found.status === 200) token = found.json.Config.Env.find((e) => e.startsWith("ACROM_GATE=")).slice(11);
  else {
    token = randomBytes(32).toString("hex");
    must(await docker("POST", `/containers/create?name=${name}`, spec(id, isAdmin, token, (await Promise.all([memoire(id), coffre(id)])).flat())));
  }
  must(await docker("POST", `/containers/${name}/start`), 304);
  return { host: name, token };
}

const ID = /^[A-Za-z0-9]{8,64}$/;
const queue = new Map();
http.createServer((req, res) => {
  let s = "";
  req.on("data", (d) => { s += d; if (s.length > 20000) req.destroy(); });
  req.on("end", async () => {
    try {
      const { id, admin, email, password, equipes } = JSON.parse(s);
      if (req.method !== "POST" || !ID.test(id)) throw new Error("demande invalide");
      let out = {};
      if (req.url === "/ensure") {
        if (!queue.has(id)) queue.set(id, ensure(id, admin === true).finally(() => queue.delete(id)));
        out = await queue.get(id);
      } else if (req.url === "/coffre") { const env = await coffre(id); out = { infisical: env.some((v) => v.startsWith("ACROM_INFISICAL_")), openbao: env.some((v) => v.startsWith("ACROM_OPENBAO_")) }; }
      else if (req.url === "/compte") await compte({ id, email, password, equipes: Array.isArray(equipes) ? equipes : [] });
      else if (req.url === "/stop") must(await docker("POST", `/containers/${nameOf(id)}/stop?t=10`), 304, 404);
      else if (req.url === "/remove") await drop(nameOf(id));
      else throw new Error("route inconnue");
      res.writeHead(200, { "content-type": "application/json" }).end(JSON.stringify(out));
    } catch (e) { console.error(e.message); res.writeHead(500).end(e.message); }
  });
}).listen(4000, () => console.log("lanceur prêt"));

// « docker compose down » arrête aussi les espaces des personnes. Leurs données restent dans leurs volumes.
process.on("SIGTERM", async () => {
  try {
    const list = must(await docker("GET", `/containers/json?all=true&filters=${encodeURIComponent(JSON.stringify({ label: ["acrom.user"] }))}`)).json;
    await Promise.all(list.map((c) => drop(c.Id)));
  } finally { process.exit(0); }
});
