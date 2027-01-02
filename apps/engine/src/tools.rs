//! Les outils des agents. Chaque niveau ne reçoit que les siens ; tout chemin est confiné au Space. Portage de `tools.py`.

use crate::{agents::Space, db::{int, text}, error::{refused, Error, Result}, files, llm::Tool, routes::extract, App};
use serde_json::{json, Map, Value};
use std::{cell::RefCell, collections::BTreeSet, fs, net::ToSocketAddrs, path::Path, time::Duration};

/// Ce qu'un agent lit d'une erreur.
pub fn said(e: Error) -> String {
    match e {
        Error::Refused(m) | Error::NotFound(m) | Error::Forbidden(m) => m,
        Error::Missing => "Fichier introuvable".into(),
    }
}

pub fn arg(a: &Value, key: &str) -> String {
    match &a[key] {
        Value::String(s) => s.clone(),
        Value::Null => String::new(),
        other => other.to_string(),
    }
}

fn cut(s: &str, n: usize) -> String {
    s.chars().take(n).collect()
}

pub fn mark(written: &mut Map<String, Value>, path: &str, key: &str, spot: Option<Value>) {
    let entry = written.entry(path.to_string()).or_insert_with(|| json!({ "path": path }));
    if let Some(spot) = spot {
        entry[key] = spot;
    }
}

pub fn read_tools<'a>(folder: &'a Path, seen: Option<&'a RefCell<BTreeSet<String>>>) -> Vec<Tool<'a>> {
    vec![
        Tool::new("list_files", "Liste les fichiers du Space.", &[], move |_| {
            let lines = files::listing(folder).map_err(said)?.iter().map(|e| format!("{}{}", e["path"].as_str().unwrap_or_default(), if e["folder"] == true { "/" } else { "" })).collect::<Vec<_>>().join("\n");
            Ok(if lines.is_empty() { "(aucun fichier)".into() } else { lines })
        }),
        Tool::new("read_file", "Lit un fichier (texte, PDF, Word, Excel).", &[("path", "texte")], move |a| {
            let path = arg(a, "path");
            let content = cut(&extract(&files::inside(folder, &path).map_err(said)?).map_err(said)?, 40_000);
            if let Some(seen) = seen {
                seen.borrow_mut().insert(path);
            }
            Ok(content)
        }),
    ]
}

impl App {
    /// Les fichiers d'un Space que `reader` a le droit de voir, dossiers compris.
    pub fn visible_files(&self, project: &str, reader: &str, space: &str) -> Result<Vec<String>> {
        let mut out = Vec::new();
        for e in files::listing(&self.files().space_dir(project, space)?)? {
            let path = e["path"].as_str().unwrap_or_default();
            if !self.hidden(project, reader, space, path, "")? {
                out.push(format!("{path}{}", if e["folder"] == true { "/" } else { "" }));
            }
        }
        Ok(out)
    }

    /// Ce qu'un Space donne à lire : la version stable si elle existe, sinon le brouillon, signalé.
    pub fn read_published(&self, project: &str, space: &str, path: &str, pinned: Option<i64>, reader: &str) -> Result<String> {
        let path = self.canonical(project, space, path)?;
        if self.hidden(project, reader, space, &path, "")? {
            return Err(refused("Protégé en lecture"));
        }
        let full = files::inside(&self.files().space_dir(project, space)?, &path)?;
        let Some(a) = self.store(project, space).adopt(&path, &full)?.filter(|a| int(a, "version") > 0) else {
            return Ok(cut(&extract(&full)?, 40_000));
        };
        let stable_version = int(&a, "stable_version");
        let (version, stable) = match pinned {
            Some(v) => (v, true),
            None if stable_version > 0 => (stable_version, true),
            None => (int(&a, "version"), false),
        };
        let id = text(&a, "id").to_string();
        let content = if version == int(&a, "version") && full.exists() {
            extract(&full)?
        } else {
            String::from_utf8_lossy(&self.content_of(&id, version)?).into_owned()
        };
        let mut facts = Vec::new();
        for x in self.facts(&id, false)? {
            if !self.hidden(project, reader, space, &path, text(&x, "name"))? {
                let confirm = if text(&x, "status") == "stable" || text(&x, "author") == crate::sheets::SIX { "" } else { " (à confirmer)" };
                let proposal = text(&x, "proposal");
                let proposed = if proposal.is_empty() { String::new() } else { format!(" (proposé : {proposal})") };
                facts.push(format!("- {} = {}{confirm}{proposed}", text(&x, "name"), text(&x, "value")));
            }
        }
        let shown = self.render(project, space, &content)?.0;
        if pinned.is_none() {
            // Un lien figé a choisi sa version ; sinon, si la source change, on sait ce qui est touché.
            self.record_read(&id, version, None)?;
        }
        let state = if stable { "stable" } else { "en-cours, pas encore validé par l’utilisateur" };
        let mut head = format!("[{id} · {path} · version {version} · {state}]");
        if !facts.is_empty() {
            head.push_str(&format!("\nFacts :\n{}", facts.join("\n")));
        }
        Ok(format!("{head}\n\n{}", cut(&shown, 40_000)))
    }
}

fn find_space<'a>(others: &'a [Space], name: &str) -> Option<&'a Space> {
    others.iter().find(|s| s.key == name || s.name.to_lowercase() == name.to_lowercase())
}

pub fn project_tools<'a>(app: &'a App, project: &'a str, others: &'a [Space]) -> Vec<Tool<'a>> {
    if others.is_empty() {
        return Vec::new();
    }
    let names = others.iter().map(|s| format!("« {} »", s.name)).collect::<Vec<_>>().join(", ");
    let unknown = format!("Space inconnu ou protégé. Lisibles : {names}.");
    let unknown2 = unknown.clone();
    vec![
        Tool::new("list_space", format!("Liste les fichiers d'un autre Space du projet (lecture seule) : {names}."), &[("space", "texte")], move |a| {
            let Some(s) = find_space(others, &arg(a, "space")) else { return Ok(unknown.clone()) };
            let lines = app.visible_files(project, "", &s.key).map_err(said)?.join("\n");
            Ok(if lines.is_empty() { "(aucun fichier)".into() } else { lines })
        }),
        Tool::new("read_space_file", "Lit un fichier d'un autre Space du projet (lecture seule).", &[("space", "texte"), ("path", "texte")], move |a| {
            let Some(s) = find_space(others, &arg(a, "space")) else { return Ok(unknown2.clone()) };
            app.read_published(project, &s.key, &arg(a, "path"), None, "").map_err(said)
        }),
    ]
}

/// La valeur, lue dans la fiche du document : aucun agent n'est dérangé, rien n'est deviné.
pub fn get_fact<'a>(app: &'a App, project: &'a str, reader: &'a str) -> Tool<'a> {
    Tool::new("get_fact", "Donne la valeur exacte d'un fact du projet, dans n'importe quel Space lisible, par son identifiant (« art_x#prix », « client_lea-morel#adresse »), par son nom (« prix »), ou par la chose (« Léa Morel#adresse » ; « facture_2027-001 » donne toute la fiche). Pour la citer dans un document : {{art_x#prix}}, elle restera à jour.", &[("fact", "identifiant ou nom")], move |a| {
        let found = app.fact_by_id(project, reader, &arg(a, "fact")).map_err(said)?;
        Ok(if found.is_empty() { "Aucun fact de ce nom ou de cet identifiant. N'invente pas la valeur.".into() } else { Value::from(found).to_string() })
    })
}

pub fn artefact_tools<'a>(app: &'a App, project: &'a str, key: &'a str, folder: &'a Path, others: &'a [Space], author: Option<&'static str>) -> Vec<Tool<'a>> {
    let own = move |path: &str| -> Result<String> {
        let full = files::inside(folder, path)?;
        let a = app.store(project, key).adopt(path, &full)?.ok_or_else(|| refused(format!("Aucun artefact « {path} » dans ce Space")))?;
        Ok(text(&a, "id").to_string())
    };
    let list = move |_: &Value| -> Result<String> {
        let store = app.store(project, key);
        for e in files::listing(folder)? {
            if e["folder"] != true {
                let path = e["path"].as_str().unwrap_or_default();
                store.adopt(path, &files::inside(folder, path)?)?;
            }
        }
        let mut artefacts = Vec::new();
        for a in store.in_space()? {
            let facts: Map<String, Value> = app.facts(text(&a, "id"), false)?.iter().map(|f| (text(f, "name").to_string(), f["value"].clone())).collect();
            let status = if int(&a, "stable_version") == int(&a, "version") { "stable" } else { "en-cours" };
            let mut entry = json!({ "id": a["id"], "path": a["path"], "type": a["type"], "version": a["version"], "statut": status, "facts": facts });
            let late = app.stale_reasons(text(&a, "id"), Some(key))?;
            if !late.is_empty() {
                entry["à_revoir"] = json!(late);
            }
            artefacts.push(entry);
        }
        let mut links = Vec::new();
        for link in app.links_from(project, key)? {
            let target = match app.artefact(text(&link, "target"))? {
                Some(t) => {
                    let secret = app.hidden(project, key, text(&t, "space"), text(&t, "path"), text(&link, "fact"))?;
                    json!({ "id": t["id"], "space": t["space"], "path": if secret { Value::from("(protégé)") } else { t["path"].clone() } })
                }
                None => Value::from("supprimé"),
            };
            links.push(json!({ "id": link["id"], "vers": target, "mode": link["mode"], "version": link["version"] }));
        }
        Ok(cut(&json!({ "artefacts": artefacts, "liens": links }).to_string(), 38_000))
    };
    let read_link = move |a: &Value| -> Result<String> {
        let gone = "Lien inconnu, rompu ou vers un Space protégé.".to_string();
        let Some(link) = app.links_from(project, key)?.into_iter().find(|x| text(x, "id") == arg(a, "id")) else { return Ok(gone) };
        let Some(t) = app.artefact(text(&link, "target"))? else { return Ok(gone) };
        let space = text(&t, "space");
        if space != key && !others.iter().any(|s| s.key == space) {
            return Ok(gone);
        }
        let pinned = (text(&link, "mode") == "figé").then(|| int(&link, "version"));
        app.read_published(project, space, text(&t, "path"), pinned, key)
    };
    let mut out = vec![
        Tool::new("list_artefacts", "Les artefacts de ce Space (ID, statut, version, facts) et ses liens vers d'autres Spaces.", &[], move |a| list(a).map_err(said)),
        Tool::new("read_link", "Lit l'artefact visé par un lien de ce Space, dans la version que le lien suit.", &[("id", "texte")], move |a| read_link(a).map_err(said)),
    ];
    out.push(get_fact(app, project, key));
    let Some(author) = author else { return out };
    out.push(Tool::new("set_fact", "Enregistre une valeur précise d'un fichier de ce Space (siren, adresse, couleur_principale…) pour que les autres Spaces la retrouvent. N'invente jamais une valeur. « path » accepte aussi la fiche d'une facture ou d'un devis de ce Space (« facture_2027-001 »).", &[("path", "texte"), ("name", "texte"), ("value", "texte")], move |a| {
        let path = arg(a, "path");
        let id = if app.record_in(project, key, &path).map_err(said)? { path } else { own(&path).map_err(said)? };
        app.set_fact(&id, &arg(a, "name"), &cut(&arg(a, "value"), 4000), author).map_err(said)?;
        Ok("Fact enregistré.".into())
    }));
    let link = move |a: &Value| -> Result<String> {
        let mode = arg(a, "mode");
        if mode != "vivant" && mode != "figé" {
            return Err(refused("mode : « vivant » ou « figé »"));
        }
        let Some(s) = find_space(others, &arg(a, "space")) else { return Ok("Space inconnu ou protégé.".into()) };
        let path = app.canonical(project, &s.key, &arg(a, "path"))?;
        if app.hidden(project, key, &s.key, &path, "")? {
            return Ok("Ce fichier est protégé en lecture.".into());
        }
        let full = files::inside(&app.files().space_dir(project, &s.key)?, &path)?;
        let Some(t) = app.store(project, &s.key).adopt(&path, &full)? else { return Ok("Ce fichier n'existe pas dans ce Space.".into()) };
        let id = text(&t, "id").to_string();
        Ok(format!("Lien posé : {} → {id}", app.link(project, key, &id, &mode, author)?))
    };
    out.push(Tool::new("link_artefact", "Relie ce Space à un artefact d'un autre Space (pointeur, jamais une copie). mode « vivant » suit la source, « figé » garde la version d'aujourd'hui.", &[("space", "texte"), ("path", "texte"), ("mode", "vivant | figé")], move |a| link(a).map_err(said)));
    out
}

#[allow(clippy::too_many_arguments)]
pub fn write_tool<'a>(app: &'a App, folder: &'a Path, chat_key: &'a str, agent: &'static str, mission: &'a str, written: &'a RefCell<Map<String, Value>>) -> Tool<'a> {
    Tool::new("write_file", "Crée ou remplace un fichier du Space, contenu COMPLET. Texte (md, csv, json, html, svg, code).", &[("path", "texte"), ("content", "texte")], move |a| {
        let (path, content) = (arg(a, "path"), arg(a, "content"));
        let low = path.to_lowercase();
        if [".png", ".jpg", ".jpeg", ".gif", ".webp", ".mp4", ".mp3", ".wav"].iter().any(|e| low.ends_with(e)) {
            return Ok("Pour une image : render_image, edit_image ou generate_image. Pour une vidéo ou un son : montage.".into());
        }
        if [".docx", ".pdf", ".pptx", ".xlsx"].iter().any(|e| low.ends_with(e)) {
            return Ok("Pour Excel : write_table. Pour Word, PDF ou PowerPoint : write_document.".into());
        }
        if path == "SPACE.md" {
            return Ok("SPACE.md est tenu par Acrom.".into());
        }
        let full = files::inside(folder, &path).map_err(said)?;
        let canvas = low.ends_with(".acrom");
        if canvas && full.metadata().is_ok_and(|m| m.len() > 30_000) {
            return Ok("Cette maquette est grande : modifie-la avec read_canvas puis arrange_boards ou edit_canvas.".into());
        }
        let before = (full.exists() && !canvas).then(|| String::from_utf8_lossy(&fs::read(&full).unwrap_or_default()).into_owned());
        app.files().save_as(folder, &path, content.as_bytes(), agent, Some(mission)).map_err(said)?;
        let line = before.map(|b| {
            let (old, new): (Vec<&str>, Vec<&str>) = (b.split('\n').collect(), content.split('\n').collect());
            old.iter().zip(&new).take_while(|(x, y)| x == y).count() + 1
        });
        mark(&mut written.borrow_mut(), &path, "line", line.map(Value::from));
        app.say(chat_key, agent, &format!("{agent} a écrit {path}"), "event").map_err(said)?;
        Ok("Écrit.".into())
    })
}

fn global(ip: std::net::IpAddr) -> bool {
    match ip {
        std::net::IpAddr::V4(v) => {
            let [a, b, ..] = v.octets();
            !(v.is_private() || v.is_loopback() || v.is_link_local() || v.is_broadcast() || v.is_documentation() || v.is_multicast() || a == 0 || a >= 240 || (a == 100 && (64..128).contains(&b)) || (a == 198 && (b == 18 || b == 19)) || (a == 192 && b == 0))
        }
        std::net::IpAddr::V6(v) => match v.to_ipv4_mapped() {
            Some(v4) => global(v4.into()),
            // Seules les adresses publiques attribuées (2000::/3), hors documentation.
            None => (v.segments()[0] & 0xe000) == 0x2000 && !(v.segments()[0] == 0x2001 && v.segments()[1] == 0x0db8),
        },
    }
}

/// Une page publique en https, telle quelle : code, adresse finale, contenu. L'adresse est vérifiée à chaque redirection.
pub(crate) fn download(url: &str, redirects: u8) -> std::result::Result<(u16, reqwest::Url, Vec<u8>), String> {
    let refused = || "URL refusée.".to_string();
    let parsed = reqwest::Url::parse(url).map_err(|_| refused())?;
    let host = parsed.host_str().filter(|_| parsed.scheme() == "https").ok_or_else(refused)?.trim_matches(['[', ']']).to_string();
    let addresses: Vec<_> = (host.as_str(), 443).to_socket_addrs().map_err(|_| refused())?.collect();
    if addresses.is_empty() || !addresses.iter().all(|a| global(a.ip())) {
        return Err(refused());
    }
    // On se connecte à l'adresse vérifiée : le nom ne peut pas changer de cible entre-temps.
    let client = reqwest::blocking::Client::builder().timeout(Duration::from_secs(10)).redirect(reqwest::redirect::Policy::none()).no_proxy().resolve(&host, addresses[0]).build().map_err(|e| e.to_string())?;
    let response = client.get(parsed.clone()).send().map_err(|e| e.to_string())?;
    let status = response.status().as_u16();
    if let Some(next) = response.headers().get("location").and_then(|v| v.to_str().ok()).filter(|_| redirects > 0 && (300..400).contains(&status)) {
        return download(parsed.join(next).map_err(|_| refused())?.as_str(), redirects - 1);
    }
    if response.content_length().is_some_and(|n| n > 8_000_000) {
        return Err("Page trop lourde.".into());
    }
    Ok((status, parsed, response.bytes().map_err(|e| e.to_string())?.to_vec()))
}

/// Le texte lisible d'une page ou d'un document.
pub(crate) fn readable(url: &reqwest::Url, body: &[u8]) -> std::result::Result<String, String> {
    Ok(match ["pdf", "docx"].into_iter().find(|ext| url.path().to_lowercase().ends_with(&format!(".{ext}"))) {
        Some(ext) => {
            let file = std::env::temp_dir().join(format!("ades-lien-{}.{ext}", crate::db::uid()));
            std::fs::write(&file, body).map_err(|e| e.to_string())?;
            let text = crate::office::extract(&file).map_err(|_| "Document illisible.".to_string());
            let _ = std::fs::remove_file(&file);
            text?
        }
        None => regex::Regex::new(r"(?is)<script[\s\S]*?</script>|<style[\s\S]*?</style>|<[^>]+>").expect("expression fixe").replace_all(&String::from_utf8_lossy(body), " ").split_whitespace().collect::<Vec<_>>().join(" "),
    })
}

pub(crate) fn fetch(url: &str, limit: usize, redirects: u8) -> std::result::Result<(u16, String), String> {
    let (status, found, body) = download(url, redirects)?;
    Ok((status, readable(&found, &body)?.chars().take(limit).collect()))
}

pub(crate) fn check_url(url: &str) -> std::result::Result<String, String> {
    fetch(url, 3000, 0).map(|(status, text)| format!("HTTP {status}\n{text}"))
}

pub fn fetch_tool<'a>() -> Tool<'a> {
    Tool::new("check_url", "Vérifie qu'une page publique répond et donne son début.", &[("url", "texte")], |a| Ok(check_url(&arg(a, "url")).unwrap_or_else(|e| e)))
}

#[cfg(test)]
mod tests {
    #[test]
    fn les_adresses_internes_sont_refusees() {
        for ip in ["127.0.0.1", "10.0.0.1", "192.168.1.1", "169.254.169.254", "100.64.0.1", "::1", "fd00::1", "fe80::1", "::ffff:127.0.0.1"] {
            assert!(!super::global(ip.parse().unwrap()), "{ip}");
        }
        assert!(super::global("93.184.216.34".parse().unwrap()));
    }
}
