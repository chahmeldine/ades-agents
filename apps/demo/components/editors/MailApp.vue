<script setup lang="ts">
// La messagerie d'un Space : recevoir, lire, écrire, répondre, joindre, envoyer. Chaque message reste un
// fichier du Space, que les agents lisent et écrivent comme la personne. Les automatisations se règlent ici.
import { computed, nextTick, ref, watch } from "vue";
import { address, everyone, quoted, signed } from "~/proto/mail";
import ImportFrom from "./ImportFrom.vue";
const props = defineProps<{ ws: any }>();
const ws = props.ws;

type Item = { path: string; folder: string; who: string; subject: string; date: string; preview: string };
const BOXES = [["Reçus", "Reçus"], ["Brouillons", "Brouillons"], ["Envoyés", "Envoyés"]] as const;
const box = ref<string>("Reçus"), items = ref<Item[]>([]), linked = ref(true), search = ref("");
const note = ref(""), busy = ref(false);
const query = () => ({ project: ws.project, space: ws.space });

const list = computed(() => items.value.filter((m) => m.folder === box.value && `${m.who} ${m.subject} ${m.preview}`.toLowerCase().includes(search.value.toLowerCase())));
const count = (folder: string) => items.value.filter((m) => m.folder === folder).length;

async function refresh() {
  const r = await $fetch<any>("/api/ui/mail", { query: query() }).catch(() => null);
  if (r) { items.value = r.messages; linked.value = r.linked; me.value = r.me ?? ""; }
}

// ---- lecture et rédaction ----
type Draft = { from: string; date: string; to: string; cc: string; subject: string; body: string; files: string[]; id: string; reply: string };
const blank = (): Draft => ({ from: "", date: "", to: "", cc: "", subject: "", body: "", files: [], id: "", reply: "" });
const open = ref(""), view = ref<Draft | null>(null), form = ref<Draft | null>(null), draftPath = ref("");

// Les lignes « Clé : valeur » de tête, puis le message ; la même lecture que le moteur.
function parse(text: string): Draft {
  const out = blank(), body: string[] = [];
  const keys: Record<string, "from" | "date" | "to" | "cc" | "subject" | "files" | "id" | "reply"> = { de: "from", date: "date", "à": "to", a: "to", to: "to", cc: "cc", objet: "subject", subject: "subject", joindre: "files", identifiant: "id", "réponse à": "reply" };
  for (const raw of text.replace(/\r\n/g, "\n").split("\n")) {
    if (body.length) { body.push(raw); continue; }
    const clean = raw.trim().replace(/\\$/, "").trim();
    if (!clean || clean.startsWith(">")) continue;
    const cut = clean.indexOf(":"), key = keys[clean.slice(0, cut).trim().replace(/\*/g, "").toLowerCase()];
    if (cut < 0 || !key) { body.push(raw); continue; }
    const value = clean.slice(cut + 1).replace(/\*/g, "").replace(/\[([^\]]*)\]\(mailto:[^)]*\)/g, "$1").trim();
    if (key === "files") out.files.push(...value.split(",").map((f) => f.trim()).filter(Boolean));
    else out[key] = value;
  }
  out.body = body.join("\n").trim();
  return out;
}
const one = (s: string) => s.replace(/[\r\n]+/g, " ").trim();
const serialize = (d: Draft) => [`À : ${one(d.to)}`, d.cc.trim() ? `Cc : ${one(d.cc)}` : "", `Objet : ${one(d.subject)}`, d.files.length ? `Joindre : ${d.files.join(", ")}` : "", d.reply ? `Réponse à : ${one(d.reply)}` : ""].filter(Boolean).join("\n") + `\n\n${d.body}\n`;

async function read(path: string) {
  return parse(await (await fetch(`${ws.raw(path)}&t=${Date.now()}`)).text());
}
async function show(path: string) {
  await keep();
  note.value = "";
  open.value = path;
  const d = await read(path);
  if (path.startsWith("Brouillons/")) { form.value = d; draftPath.value = path; view.value = null; saved = serialize(d); }
  else { view.value = d; form.value = null; draftPath.value = ""; }
}
function close() { open.value = ""; view.value = null; form.value = null; draftPath.value = ""; }

let saved = "", timer: any;
// Le brouillon est enregistré au fil de la frappe.
async function keep() {
  clearTimeout(timer);
  if (!form.value) return true;
  const content = serialize(form.value);
  if (content === saved) return true;
  if (!form.value.to.trim() && !form.value.subject.trim() && (!form.value.body.trim() || form.value.body.trim() === signText.value.trim()) && !draftPath.value) return true;
  const r = await ws.post("write", draftPath.value ? { path: draftPath.value, content } : { path: "Brouillons/message.md", content, fresh: true });
  if (!r) return false;
  draftPath.value = r.path; open.value = r.path; saved = content;
  await refresh();
  return true;
}
const touched = () => { clearTimeout(timer); timer = setTimeout(keep, 900); };

async function compose(start: Partial<Draft> = {}) {
  await keep();
  note.value = ""; view.value = null; open.value = ""; draftPath.value = ""; saved = "";
  form.value = { ...blank(), ...start };
  box.value = "Brouillons";
}
const prefix = (p: string, s: string) => (s.toLowerCase().startsWith(p.toLowerCase()) ? s : `${p} ${s}`);
const area = ref<HTMLTextAreaElement>();
/** Un nouveau message, signé ; le curseur attend au-dessus de la signature et de ce qui est cité. */
async function write(start: Partial<Draft> = {}) {
  await loadSigns();
  const body = signed(start.body ?? "", signText.value);
  await compose({ ...start, body: body.startsWith("\n") || !body ? body : `\n\n${body}` });
  await nextTick();
  if (start.to) { area.value?.focus(); area.value?.setSelectionRange(0, 0); area.value?.scrollTo(0, 0); }
}
const answer = (all: boolean) => {
  const d = view.value; if (!d) return;
  return write({ ...(all ? everyone(d, me.value) : { to: address(d.from), cc: "" }), subject: prefix("Re :", d.subject), body: `\n\n${quoted(d)}`, reply: d.id });
};
const others = computed(() => !!view.value && !!everyone(view.value, me.value).cc);
const forward = () => view.value && write({ subject: prefix("Tr :", view.value.subject), body: `\n\n${quoted(view.value)}`, files: [...view.value.files] });

// ---- signatures : un fichier par signature, dans « Signatures » ; la dernière choisie sert pour les suivants ----
const signs = ref<Record<string, string>>({}), sign = ref(""), signing = ref(false), me = ref("");
const signText = computed(() => signs.value[sign.value] ?? "");
const signKey = () => `ades.signature:${ws.project}|${ws.space}`;
const edited = ref({ was: "", name: "", text: "" });
async function loadSigns() {
  const paths: string[] = ws.entries.filter((e: any) => !e.folder && /^Signatures\/[^/]+\.md$/.test(e.path)).map((e: any) => e.path);
  const all = await Promise.all(paths.map(async (p) => [p.slice(11, -3), (await (await fetch(`${ws.raw(p)}&t=${Date.now()}`)).text()).replace(/\r\n/g, "\n").trim()]));
  signs.value = Object.fromEntries(all);
  const kept = localStorage.getItem(signKey());
  sign.value = kept === "" ? "" : kept && kept in signs.value ? kept : Object.keys(signs.value)[0] ?? "";
}
function useSign(name: string) {
  const before = signText.value;
  sign.value = name; localStorage.setItem(signKey(), name);
  if (form.value) { form.value.body = signed(form.value.body, signText.value, before); touched(); }
}
const editSign = (name = "") => (edited.value = { was: name, name: name || (Object.keys(signs.value).length ? "" : "Ma signature"), text: signs.value[name] ?? "" });
async function toggleSigns() {
  signing.value = !signing.value; autos.value = false;
  if (signing.value) { await keep(); await loadSigns(); editSign(sign.value); }
}
async function saveSign() {
  const { was, text } = edited.value, name = edited.value.name.replace(/[\\/:*?"<>|\n]/g, " ").trim();
  if (!name || !text.trim()) return;
  if (name !== was && name in signs.value) { note.value = `Une signature s'appelle déjà « ${name} ».`; return; }
  if (!(await ws.post("write", { path: `Signatures/${name}.md`, content: `${text.trim()}\n` }))) return;
  if (was && was !== name) await ws.post("trash", { path: `Signatures/${was}.md` });
  localStorage.setItem(signKey(), name);
  await ws.refresh(); await loadSigns(); editSign(name);
  note.value = `Signature « ${name} » enregistrée.`;
}
async function dropSign() {
  if (!edited.value.was || !(await ws.post("trash", { path: `Signatures/${edited.value.was}.md` }))) return;
  localStorage.removeItem(signKey());
  await ws.refresh(); await loadSigns(); editSign(sign.value);
}

async function send() {
  if (!(await keep()) || !draftPath.value) return;
  busy.value = true; note.value = "Envoi en cours…";
  try {
    const r = await $fetch<any>("/api/ui/mail/send", { method: "POST", body: { ...query(), path: draftPath.value } });
    form.value = null; draftPath.value = "";
    await ws.refresh(); await refresh();
    box.value = "Envoyés"; await show(r.sent); note.value = "Envoyé.";
  } catch (e: any) { note.value = e?.data?.message || "Le message n'est pas parti."; } finally { busy.value = false; }
}
async function sync() {
  busy.value = true; note.value = "Relève en cours…";
  try {
    const r = await $fetch<any>("/api/ui/mail/sync", { method: "POST", body: { ...query(), path: "" } });
    await ws.refresh(); await refresh();
    note.value = r.added.length ? `${r.added.length} nouveau(x) message(s).` : "Aucun nouveau message.";
  } catch (e: any) { note.value = e?.data?.message || "La boîte mail ne répond pas."; } finally { busy.value = false; }
}
const importing = ref(false);
async function imported(n: number) {
  importing.value = false;
  await ws.refresh(); await refresh();
  note.value = n ? `${n} mail${n > 1 ? "s" : ""} importé${n > 1 ? "s" : ""}.` : "Ces mails sont déjà ici.";
}
async function trash(path: string) {
  clearTimeout(timer);
  if (path && !(await ws.post("trash", { path }))) return;
  close(); await refresh();
}

// ---- pièces jointes ----
const attachable = computed(() => ws.entries.filter((e: any) => !e.folder && e.path !== "SPACE.md" && !/^(Reçus|Brouillons|Envoyés)\//.test(e.path) && !form.value?.files.includes(e.path)).map((e: any) => e.path));
function attach(event: Event) {
  const select = event.target as HTMLSelectElement;
  if (select.value && form.value) { form.value.files.push(select.value); touched(); }
  select.value = "";
}
const fromComputer = () => ws.pickFiles(async (files: File[]) => {
  const added: string[] = await ws.upload(files, "Pièces jointes");
  if (form.value) { form.value.files.push(...added); touched(); }
});

// ---- automatisations ----
type Rule = { id: string; trigger: string; filter: string; minutes: number; instruction: string; enabled: boolean };
const autos = ref(false), rules = ref<Rule[]>([]);
const rule = ref({ trigger: "mail", filter: "", minutes: 5, instruction: "" });
async function loadRules() { rules.value = await $fetch<Rule[]>("/api/ui/automations", { query: query() }).catch(() => []); }
async function act(action: string, id = "", created?: any) {
  try {
    await $fetch("/api/ui/automations", { method: "POST", body: { action, id, rule: created } });
    await loadRules();
    return true;
  } catch (e: any) { note.value = e?.data?.message || "L'automatisation n'a pas été enregistrée."; return false; }
}
async function addRule() {
  const here = ws.names.spaces.find((s: any) => s.key === ws.space) ?? {};
  const ok = await act("add", "", { project: ws.project, project_name: ws.names.project || ws.project, space: ws.space, space_name: here.name || ws.space, space_type: here.type || "Communication", specs: here.specs || "", ...rule.value, minutes: Number(rule.value.minutes) || 5 });
  if (ok) rule.value = { trigger: "mail", filter: "", minutes: 5, instruction: "" };
}
function toggleAutos() { autos.value = !autos.value; signing.value = false; if (autos.value) loadRules(); }

watch(() => [ws.project, ws.space], () => { close(); autos.value = signing.value = false; refresh(); loadSigns(); }, { immediate: true });
// Un agent ou la relève a changé les fichiers : la liste suit.
watch(() => ws.entries.map((e: any) => `${e.path}:${e.at}`).join("|"), async () => {
  await refresh();
  if (open.value && !items.value.some((m) => m.path === open.value)) close();
});
// Un fichier de mail ouvert depuis l'explorateur ou l'historique s'affiche ici.
watch(() => ws.open, async (path: string) => {
  if (path && /^(Reçus|Brouillons|Envoyés)\/.*\.md$/.test(path) && path !== open.value) { box.value = path.split("/")[0]!; await show(path); }
}, { immediate: true });
</script>

<template>
  <div class="mail">
    <ImportFrom v-if="importing" :ws="ws" mode="mail" @close="importing = false" @done="imported" />
    <div class="bar">
      <button type="button" class="main" @click="autos = signing = false; write()">Nouveau message</button>
      <button type="button" :disabled="busy" @click="sync">Relever</button>
      <button type="button" @click="importing = true">Importer</button>
      <button type="button" :class="{ on: autos }" @click="toggleAutos">Automatisations</button>
      <button type="button" :class="{ on: signing }" @click="toggleSigns">Signatures</button>
      <span role="status">{{ note || (linked ? "" : "Pour recevoir et envoyer : ajoute MAIL_USER, MAIL_PASSWORD, MAIL_IMAP et MAIL_SMTP dans le Vault.") }}</span>
    </div>

    <div v-if="autos" class="autos">
      <p v-if="!rules.length" class="dim">Aucune automatisation. Elles tournent tant qu'ADES SYSTEM est ouvert.</p>
      <div v-for="r in rules" :key="r.id" class="rule">
        <div><b>{{ r.trigger === "mail" ? `À chaque nouveau mail${r.filter ? ` contenant « ${r.filter} »` : ""}` : `Toutes les ${r.minutes} min` }}</b><p>{{ r.instruction }}</p></div>
        <button type="button" @click="act(r.enabled ? 'off' : 'on', r.id)">{{ r.enabled ? "Arrêter" : "Activer" }}</button>
        <button type="button" @click="act('delete', r.id)">Supprimer</button>
      </div>
      <form class="new" @submit.prevent="addRule">
        <label>Quand <select v-model="rule.trigger"><option value="mail">à chaque nouveau mail</option><option value="every">à intervalle régulier</option></select></label>
        <label v-if="rule.trigger === 'mail'">Expéditeur ou objet contient <input v-model="rule.filter" placeholder="facultatif" /></label>
        <label>{{ rule.trigger === "mail" ? "Relever toutes les" : "Toutes les" }} <input v-model.number="rule.minutes" type="number" min="1" max="10080" /> min</label>
        <textarea v-model="rule.instruction" rows="3" required placeholder="Ce que l'agent doit faire, ex. : réponds que j'ai bien reçu et que je reviens sous 48 h." aria-label="Ce que l'agent doit faire"></textarea>
        <button type="submit" class="main">Ajouter</button>
      </form>
    </div>

    <form v-else-if="signing" class="autos signs" @submit.prevent="saveSign">
      <div class="names">
        <button v-for="(_, name) in signs" :key="name" type="button" :class="{ on: edited.was === name }" @click="editSign(name)">{{ name }}</button>
        <button type="button" :class="{ on: !edited.was }" @click="editSign()">+ Nouvelle signature</button>
      </div>
      <input v-model="edited.name" placeholder="Nom, ex. : Travail" aria-label="Nom de la signature" maxlength="60" required />
      <textarea v-model="edited.text" rows="7" placeholder="Prénom Nom&#10;Fonction, entreprise&#10;Téléphone" aria-label="Texte de la signature" required></textarea>
      <p class="dim">Elle s'ajoute à chaque nouveau message et à chaque réponse. Tu peux en changer dans le message.</p>
      <footer><button type="submit" class="main">Enregistrer</button><button v-if="edited.was" type="button" @click="dropSign">Supprimer</button></footer>
    </form>

    <div v-else class="body" :class="{ reading: view || form }">
      <aside>
        <nav><button v-for="[key, label] in BOXES" :key="key" type="button" :class="{ on: box === key }" @click="box = key">{{ label }} <small>{{ count(key) || "" }}</small></button></nav>
        <input v-model="search" type="search" placeholder="Rechercher" aria-label="Rechercher un message" />
        <ul>
          <li v-for="m in list" :key="m.path">
            <button type="button" :class="{ on: open === m.path }" @click="show(m.path)">
              <span class="who"><b>{{ m.who || "(sans destinataire)" }}</b><small>{{ m.date.slice(0, 10) }}</small></span>
              <b>{{ m.subject || "(sans objet)" }}</b>
              <span class="dim">{{ m.preview }}</span>
            </button>
          </li>
          <li v-if="!list.length" class="dim none">Aucun message.</li>
        </ul>
      </aside>

      <article v-if="view">
        <header>
          <button type="button" class="back" @click="close">‹ Retour</button>
          <h2>{{ view.subject || "(sans objet)" }}</h2>
          <p class="dim">{{ view.from ? `De ${view.from}` : `À ${view.to}` }}<template v-if="view.date"> · {{ view.date.slice(0, 16).replace("T", " ") }}</template></p>
          <p v-if="view.files.length" class="dim">Joint : <button v-for="f in view.files" :key="f" type="button" @click="ws.openFile(f)">{{ f.split("/").pop() }}</button></p>
        </header>
        <pre>{{ view.body }}</pre>
        <footer>
          <button v-if="open.startsWith('Reçus/')" type="button" class="main" @click="answer(false)">Répondre</button>
          <button v-if="open.startsWith('Reçus/') && others" type="button" @click="answer(true)">Répondre à tous</button>
          <button type="button" @click="forward">Transférer</button>
          <button type="button" @click="trash(open)">Supprimer</button>
        </footer>
      </article>

      <form v-else-if="form" class="compose" @submit.prevent="send" @input="touched">
        <button type="button" class="back" @click="keep().then(close)">‹ Retour</button>
        <label>À<input v-model="form.to" placeholder="adresse@exemple.fr" required /></label>
        <label>Cc<input v-model="form.cc" /></label>
        <label>Objet<input v-model="form.subject" required /></label>
        <textarea ref="area" v-model="form.body" placeholder="Ton message" aria-label="Message" required></textarea>
        <div class="files">
          <span v-for="(f, i) in form.files" :key="f" class="chip">{{ f.split("/").pop() }}<button type="button" :aria-label="`Retirer ${f}`" @click="form.files.splice(i, 1); touched()">×</button></span>
          <select aria-label="Joindre un fichier du Space" @change="attach" @input.stop><option value="">Joindre un fichier du Space…</option><option v-for="p in attachable" :key="p" :value="p">{{ p }}</option></select>
          <button type="button" @click="fromComputer">Depuis l'ordinateur</button>
        </div>
        <footer>
          <button type="submit" class="main" :disabled="busy">Envoyer</button>
          <button type="button" @click="trash(draftPath)">Supprimer</button>
          <label v-if="Object.keys(signs).length" class="sign">Signature <select :value="sign" @change="useSign(($event.target as HTMLSelectElement).value)" @input.stop><option v-for="(_, name) in signs" :key="name" :value="name">{{ name }}</option><option value="">Aucune</option></select></label>
        </footer>
      </form>

      <div v-else class="nothing dim">Choisis un message, ou écris-en un. Tu peux aussi demander à l'agent d'envoyer à ta place.</div>
    </div>
  </div>
</template>

<style scoped>
.mail { flex: 1; min-height: 0; display: flex; flex-direction: column; color: #E8E6F5; container-type: inline-size; }
button, input, select, textarea { border: 0; border-radius: 8px; background: #1C1A2E; color: inherit; font: inherit; font-size: 13px; padding: 7px 11px; }
button { cursor: pointer; } button.main { background: #7B6EF6; color: #0B0A12; font-weight: 700; } button.on { background: #252238; color: #D9D5FF; } button:disabled { opacity: .4; }
.dim { color: #9B98B8; font-size: 12.5px; }
.bar { display: flex; flex-wrap: wrap; align-items: center; gap: 8px; padding: 8px 12px; } .bar span { flex: 1; min-width: 0; font-size: 13px; color: #9B98B8; }
.body { flex: 1; min-height: 0; display: flex; }
aside { width: 290px; flex: none; display: flex; flex-direction: column; gap: 6px; padding: 0 8px 8px; min-height: 0; background: #100F1A; }
nav { display: flex; gap: 4px; padding-top: 8px; } nav button { flex: 1; background: transparent; } nav button.on { background: #252238; }
ul { list-style: none; margin: 0; padding: 0; overflow: auto; flex: 1; }
li button { width: 100%; text-align: left; background: transparent; display: flex; flex-direction: column; gap: 2px; margin-bottom: 2px; } li button:hover, li button.on { background: #1C1A2E; }
li b, li span { overflow: hidden; white-space: nowrap; text-overflow: ellipsis; max-width: 100%; }
.who { display: flex; justify-content: space-between; gap: 8px; } .who b { min-width: 0; font-weight: inherit; overflow: hidden; text-overflow: ellipsis; white-space: nowrap; } .who small { flex: none; color: #8C89A8; } .none { padding: 12px; }
article, .compose { flex: 1; min-width: 0; overflow: auto; padding: 14px 20px; display: flex; flex-direction: column; gap: 10px; }
h2 { margin: 0; font-size: 18px; } header p { margin: 4px 0 0; }
pre { white-space: pre-wrap; overflow-wrap: anywhere; font: inherit; font-size: 14px; line-height: 1.55; margin: 0; flex: 1; }
footer { display: flex; gap: 8px; }
.compose label { display: flex; align-items: center; gap: 10px; font-size: 13px; color: #9B98B8; } .compose label input { flex: 1; color: #E8E6F5; }
.compose textarea { flex: 1; min-height: 160px; resize: vertical; line-height: 1.55; font-size: 14px; }
.files { display: flex; flex-wrap: wrap; gap: 6px; align-items: center; } .files select { max-width: 240px; }
.chip { display: inline-flex; align-items: center; gap: 4px; background: #252238; border-radius: 8px; padding: 2px 4px 2px 10px; font-size: 12.5px; } .chip button { background: transparent; padding: 2px 6px; }
.nothing { margin: auto; padding: 20px; text-align: center; }
.back { align-self: flex-start; display: none; }
.autos { flex: 1; overflow: auto; padding: 8px 16px; display: flex; flex-direction: column; gap: 10px; }
.rule { display: flex; align-items: center; gap: 8px; background: #151423; border-radius: 10px; padding: 10px 14px; } .rule div { flex: 1; min-width: 0; } .rule p { margin: 4px 0 0; font-size: 13px; color: #A9A6C6; }
.signs { max-width: 560px; } .names { display: flex; flex-wrap: wrap; gap: 6px; } .signs textarea { line-height: 1.55; resize: vertical; }
.compose .sign { margin-left: auto; }
.new { display: flex; flex-direction: column; gap: 8px; max-width: 560px; background: #100F1A; border-radius: 12px; padding: 12px; } .new label { font-size: 13px; color: #9B98B8; } .new input[type="number"] { width: 90px; } .new button { align-self: flex-start; }
@container (max-width: 640px) {
  aside { width: 100%; box-sizing: border-box; } .body article, .body .compose { display: none; } .body .nothing { display: none; }
  .body.reading aside { display: none; } .body.reading article, .body.reading .compose { display: flex; } .back { display: inline-block; }
}
</style>
