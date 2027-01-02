//! Ce qui est confirmé, ce qui ne l'est pas, ce qui est périmé. Portage de `obsolete.py`.
//! Rien n'est signalé parce que « vieux » : un fait précis le rend périmé, avec sa raison.

use crate::{db::{text, Row}, error::Result, App};
use serde_json::{json, Value};

impl App {
    /// Les Spaces que `here` a le droit de voir : le sien et ceux dont la lecture n'est pas protégée.
    fn visible(&self, project: &str, spaces: &[(String, String, String)], here: &str) -> Result<Vec<String>> {
        let mut out = Vec::new();
        for (key, _, kind) in spaces {
            if key == here || !self.level(project, key, kind)?.0 {
                out.push(key.clone());
            }
        }
        Ok(out)
    }

    pub fn review(&self, project: &str, spaces: &[(String, String, String)], here: &str) -> Result<Value> {
        let visible = self.visible(project, spaces, here)?;
        let mine = |space: &str| visible.iter().any(|s| s == space) && (here.is_empty() || space == here);
        let rows = self.db.all("select f.*, a.space, a.path from facts f join artefacts a on a.id=f.artefact_id where a.project=? and a.deleted=0 and f.status<>'retired' and f.name<>'resume' order by a.space, a.path, f.name", [project])?;
        // Lue dans le document : valider le document suffit.
        let proposed = |r: &Row| (text(r, "status") == "en-cours" && text(r, "author") != crate::sheets::SIX) || r.get("proposal").is_some_and(|p| !p.is_null());
        let to_confirm: Vec<Value> = rows.iter().filter(|r| proposed(r) && mine(text(r, "space"))).map(|r| {
            let proposal = text(r, "proposal");
            let id = text(r, "artefact_id");
            let label = if crate::records::is_record(id) { self.title(id).ok() } else { None };
            json!({ "label": label, "space": text(r, "space"), "path": if label.is_some() { id } else { text(r, "path") }, "name": text(r, "name"), "value": if proposal.is_empty() { text(r, "value") } else { proposal },
                "was": if proposal.is_empty() { None } else { Some(text(r, "value")) }, "by": if text(r, "proposal_by").is_empty() { text(r, "author") } else { text(r, "proposal_by") } })
        }).collect();
        let mut old = Vec::new();
        let seen = |space: &str| visible.iter().any(|s| s == space);
        // Deux clients ont deux SIREN : cela ne rend aucun des deux périmé.
        let named: std::collections::HashSet<String> = self.db.all("select doc from records where project=?", [project])?.iter().map(|r| text(r, "doc").to_string()).collect();
        let rows: Vec<&Row> = rows.iter().filter(|r| !crate::records::is_record(text(r, "artefact_id")) && !named.contains(text(r, "artefact_id"))).collect();
        for f in rows.iter().filter(|f| seen(text(f, "space"))) {
            // Un document peut avoir plusieurs adresses ou couleurs.
            if ["email", "telephone", "url", "couleur"].contains(&text(f, "name").split('_').next().unwrap_or_default()) || (text(f, "author") == crate::sheets::SIX && !text(f, "name").starts_with("sire")) {
                continue;
            }
            let newer = rows.iter().find(|o| text(o, "name") == text(f, "name") && text(o, "artefact_id") != text(f, "artefact_id") && text(o, "value") != text(f, "value") && text(o, "ts") > text(f, "ts") && seen(text(o, "space")));
            if let Some(o) = newer {
                old.push(json!({ "kind": "fact", "space": text(f, "space"), "path": text(f, "path"), "name": text(f, "name"), "why": format!("« {} » plus récent dans « {} » ; celui-ci dit « {} »", text(o, "value"), text(o, "path"), text(f, "value")) }));
            }
        }
        for late in self.stale_listing(project, None)? {
            if seen(late["space"].as_str().unwrap_or_default()) {
                old.push(json!({ "kind": "artefact", "space": late["space"], "path": late["path"], "name": "", "why": format!("à revoir : {}", late["why"].as_str().unwrap_or_default()) }));
            }
        }
        for link in self.db.all("select * from links where project=?", [project])? {
            let target = self.db.one("select * from artefacts where id=?", [text(&link, "target")])?;
            if target.as_ref().is_none_or(|t| crate::db::int(t, "deleted") != 0) && seen(text(&link, "space")) {
                let path = target.as_ref().map_or_else(|| text(&link, "target"), |t| text(t, "path"));
                old.push(json!({ "kind": "lien", "space": text(&link, "space"), "path": path, "name": "", "why": "le fichier visé a été supprimé" }));
            }
        }
        for r in self.db.all("select r.*, a.space, a.path from refs r join artefacts a on a.id=r.artefact where r.project=? and a.deleted=0", [project])? {
            if !seen(text(&r, "space")) {
                continue;
            }
            let fact = text(&r, "fact");
            let tail = if fact.is_empty() { String::new() } else { format!("#{fact}") };
            let quoted = format!("{{{{{}:{}{tail}}}}}", text(&r, "source_space"), text(&r, "source_path"));
            if let Some(bad) = self.render(project, text(&r, "space"), &quoted)?.1.first() {
                let why = bad.strip_prefix(&quoted).unwrap_or(bad).trim();
                let why = why.strip_prefix('(').and_then(|w| w.strip_suffix(')')).unwrap_or(why).to_string();
                old.push(json!({ "kind": "référence", "space": text(&r, "space"), "path": text(&r, "path"), "name": fact, "why": format!("{quoted} : {why}") }));
            }
        }
        old.retain(|o| mine(o["space"].as_str().unwrap_or_default()));
        Ok(json!({ "toConfirm": to_confirm, "obsolete": old }))
    }
}
