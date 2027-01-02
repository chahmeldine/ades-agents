// Pages de la porte d'entrée. HTML simple, aux couleurs d'ADÈS.
export const esc = (s) => String(s ?? "").replace(/[&<>"']/g, (c) => ({ "&": "&amp;", "<": "&lt;", ">": "&gt;", '"': "&quot;", "'": "&#39;" })[c]);

const shell = (title, body) => `<!doctype html><html lang="fr"><meta charset="utf-8"><meta name="viewport" content="width=device-width">
<title>${esc(title)} · ADES SYSTEM</title><style>
body{margin:0;min-height:100vh;display:grid;place-items:center;background:#0B0A12;color:#E8E6F5;font:15px/1.5 "DM Sans",system-ui,sans-serif}
main{width:min(400px,calc(100vw - 32px));background:#100F1A;border:1px solid #252238;border-radius:16px;padding:28px;box-sizing:border-box;margin:24px 0}
h1{font:600 22px/1.2 Syne,system-ui,sans-serif;margin:0 0 6px} h2{font-size:14px;margin:26px 0 8px;color:#A79EFA}
p{color:#A9A6C6;margin:0 0 18px} label{display:block;font-size:13px;color:#A9A6C6;margin:12px 0 0}
input{display:block;margin-top:5px;color:#E8E6F5;width:100%;box-sizing:border-box;background:#151423;border:1px solid #252238;border-radius:10px;color:#E8E6F5;padding:10px 12px;font:inherit}
input:focus{outline:2px solid #7B6EF6;border-color:transparent}
button,.btn{display:block;width:100%;box-sizing:border-box;margin-top:16px;border:0;border-radius:10px;background:#7B6EF6;color:#0B0A12;font:600 15px system-ui,sans-serif;padding:11px;cursor:pointer;text-align:center;text-decoration:none}
button.soft{background:#1C1A2E;color:#E8E6F5} .msg{background:#1C1A2E;border:1px solid #7B6EF6;border-radius:10px;padding:9px 12px;margin-bottom:14px;font-size:13px}
.row{display:flex;align-items:center;gap:10px;padding:8px 0;border-top:1px solid #1C1A2E} .row span{flex:1;min-width:0;overflow-wrap:anywhere;font-size:13px}
.row form{margin:0} .row em{font-size:12px;color:#A79EFA} details{border-top:1px solid #1C1A2E;padding:8px 0} summary{cursor:pointer;font-size:13px} .code{font:600 26px "DM Mono",ui-monospace,monospace;letter-spacing:.12em;text-align:center;background:#151423;border-radius:10px;padding:14px;user-select:all} .row button{margin:0;width:auto;padding:6px 10px;font-size:12px}
</style><main>${body}</main></html>`;
const msg = (m) => (m ? `<div class="msg" role="alert">${esc(m)}</div>` : "");
const field = (name, label, type, extra = "") => `<label>${label}<input name="${name}" type="${type}" required ${extra}></label>`;
const password = (name = "password", label = "Mot de passe") => field(name, label, "password", 'minlength="8" maxlength="128"');

export const login = (m) => shell("Connexion", `<h1>ADES SYSTEM</h1><p>Connecte-toi pour ouvrir tes projets.</p>${msg(m)}
<form method="post" action="/_porte/connexion">${field("email", "Email", "email", "autofocus")}${password()}<button>Se connecter</button></form>`);

export const setup = (m) => shell("Installation", `<h1>Bienvenue</h1><p>Crée le premier compte. Ce sera le compte de niveau ONE : accès complet, et c'est lui qui ajoute les autres personnes.</p>${msg(m)}
<form method="post" action="/_porte/installation">${field("name", "Ton prénom", "text", "autofocus")}${field("email", "Email", "email")}${password()}<button>Créer mon compte</button></form>`);

const post = (action, fields, label) => `<form method="post" action="/_porte/${action}">${Object.entries(fields).map(([k, v]) => `<input type="hidden" name="${k}" value="${esc(v)}">`).join("")}<button class="soft">${label}</button></form>`;
function subscription(here, gpt) {
  const whose = here.team ? "de l'équipe " + esc(here.name) : "de ton espace personnel";
  let body;
  if (!gpt) body = "<p>Ton espace ne répond pas pour le moment. Recharge la page dans quelques secondes.</p>";
  else if (gpt.connected) body = "<p>Connecté. Les agents " + whose + " utilisent cet abonnement.</p>" + post("chatgpt", { action: "logout" }, "Déconnecter");
  else if (gpt.pending && gpt.code) body = '<p>1. Ouvre <a style="color:#A79EFA" href="' + esc(gpt.url) + '" target="_blank" rel="noopener">' + esc(gpt.url) + '</a><br>2. Connecte-toi à ChatGPT<br>3. Entre ce code :</p><div class="code">' + esc(gpt.code) + '</div><p style="margin-top:12px">Si ChatGPT refuse le code, active « device code authorization » dans ses réglages de sécurité.</p><a class="btn" href="/_porte/compte">C\'est fait</a>' + post("chatgpt", { action: "logout" }, "Annuler");
  else body = "<p>Branche ton abonnement ChatGPT pour les agents " + whose + "." + (here.team ? " Tous les membres de cette équipe pourront s'en servir." : "") + "</p>" + post("chatgpt", { action: "start" }, "Connecter mon abonnement ChatGPT");
  return "<h2>Abonnement ChatGPT</h2>" + body;
}
function vault(here, state) {
  if (here.droit !== "tout") return "";
  const a = (href, label) => '<a style="color:#A79EFA" href="' + href + '" target="_blank" rel="noopener">' + label + "</a>";
  let body;
  if (!state) body = "<p>Ton espace ne répond pas pour le moment. Recharge la page dans quelques secondes.</p>";
  else if (state.managed) body = "<p>Ton Vault est prêt : il a été créé avec ton compte" + (here.team ? " d'équipe" : "") + ", avec un espace par projet. Rien à faire.</p>";
  else if (state.connected) body = "<p>Branché. Les clés sont dans ton compte Infisical, avec un dossier par projet.</p>" + post("infisical", { action: "disconnect" }, "Débrancher");
  else body = "<p>Tes clés iront dans ton compte Infisical" + (here.team ? " d'équipe" : "") + ", avec un dossier par projet. Une seule fois, deux minutes :</p><p>1. Crée ton compte gratuit sur " + a("https://app.infisical.com/signup", "app.infisical.com") + "<br>2. Crée un projet « ADES SYSTEM » (Secrets Management) et copie son <b>Project ID</b><br>3. Dans ce projet : Access Control, Machine Identities, ajoute une identité avec le rôle <b>Member</b><br>4. Ouvre-la, Universal Auth : copie le <b>Client ID</b> et crée un <b>Client Secret</b></p>"
    + '<form method="post" action="/_porte/infisical">' + field("projectId", "Project ID", "text", 'autocomplete="off"') + field("clientId", "Client ID", "text", 'autocomplete="off"') + field("clientSecret", "Client Secret", "password", 'autocomplete="off"') + "<button>Brancher mon Infisical</button></form>";
  return "<h2>" + (here.team ? "Vault de l'équipe" : "Mon Vault") + "</h2>" + body;
}
function teams(user, here, list, users) {
  const rows = [{ id: "", name: "Mon espace personnel" }, ...list].map((t) => '<div class="row"><span>' + esc(t.name) + "</span>" + ((t.id || "") === (here.team || "") ? "<em>ouvert</em>" : post("ouvrir", { id: t.id }, "Ouvrir")) + "</div>").join("");
  if (user.role !== "admin") return "<h2>Où je travaille</h2>" + rows;
  const manage = list.map((t) => "<details><summary>Membres de " + esc(t.name) + "</summary>" + (users.filter((u) => u.role !== "admin").map((u) => { const d = t.members[u.id], act = (action, label) => post("membre", { equipe: t.id, id: u.id, action }, label); return '<div class="row"><span>' + esc(u.name) + "<br>" + esc(u.email) + (d ? "<br><em>" + (d === "lire" ? "Lecture seule" : "Peut modifier") + "</em>" : "") + "</span>" + (d ? act(d === "lire" ? "modifier" : "lire", d === "lire" ? "Laisser modifier" : "Lecture seule") + act("retirer", "Retirer") : act("ajouter", "Ajouter")) + "</div>"; }).join("") || "<p>Ajoute d'abord une personne, plus bas.</p>") + "</details>").join("");
  return "<h2>Où je travaille</h2>" + rows + "<h2>Collaboration</h2>" + manage + '<form method="post" action="/_porte/equipe">' + field("name", "Nouvelle équipe", "text", 'maxlength="60"') + "<button class=\"soft\">Créer l'équipe</button></form>";
}

export const account = ({ user, users, here, list, gpt, infisical }, m) => shell("Compte", `<h1>${esc(user.name)}</h1><p>${esc(user.email)} · ${user.role === "admin" ? "Niveau 1 · ONE" : "Membre"}</p>${msg(m)}
<a class="btn" href="/">Ouvrir ADES SYSTEM</a>
${teams(user, here, list, users)}
${subscription(here, gpt)}
${vault(here, infisical)}
<h2>Changer mon mot de passe</h2><form method="post" action="/_porte/mot-de-passe">${password("current", "Mot de passe actuel")}${password("next", "Nouveau mot de passe")}<button class="soft">Changer</button></form>
${user.role === "admin" ? `<h2>Personnes</h2>${users.map((u) => `<div class="row"><span>${esc(u.name)}<br>${esc(u.email)}</span>${u.id === user.id ? "" : `<form method="post" action="/_porte/retirer"><input type="hidden" name="id" value="${esc(u.id)}"><button class="soft">Retirer</button></form>`}</div>`).join("")}
<h2>Ajouter une personne</h2><form method="post" action="/_porte/ajouter">${field("name", "Prénom", "text")}${field("email", "Email", "email", 'autocomplete="off"')}${field("password", "Mot de passe provisoire", "text", 'minlength="8" maxlength="128" autocomplete="off"')}<button class="soft">Ajouter</button></form>` : ""}
<h2>Session</h2><form method="post" action="/_porte/deconnexion"><button class="soft">Me déconnecter</button></form>`);

export const wait = (m) => shell("Un instant", `<h1>Un instant</h1><p>${esc(m)}</p><a class="btn" href="/">Réessayer</a>`);
