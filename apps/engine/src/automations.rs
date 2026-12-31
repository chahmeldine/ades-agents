//! Les automatisations de la personne : « à chaque nouveau mail » ou « toutes les N minutes », une consigne
//! confiée au chef du Space. Elles vivent en base : seul l'écran en crée, aucun agent ne s'en donne.

use crate::{agents::{self, Space, Turn}, db::{int, text, uid}, error::{refused, Result}, App};
use serde::Deserialize;
use serde_json::{json, Value};
use std::{sync::Arc, time::{SystemTime, UNIX_EPOCH}};

#[derive(Deserialize, Default)]
pub(crate) struct Rule {
    pub project: String,
    pub project_name: String,
    pub space: String,
    pub space_name: String,
    pub space_type: String,
    #[serde(default)]
    pub specs: String,
    /// « mail » ou « every ».
    pub trigger: String,
    #[serde(default)]
    pub filter: String,
    pub minutes: i64,
    pub instruction: String,
}

fn now() -> i64 {
    SystemTime::now().duration_since(UNIX_EPOCH).map_or(0, |d| d.as_secs() as i64)
}

fn inbox(app: &App, project: &str, space: &str) -> Vec<String> {
    let Ok(folder) = app.files().space_dir(project, space) else { return Vec::new() };
    let mut out: Vec<String> = std::fs::read_dir(folder.join("Reçus")).into_iter().flatten().flatten().map(|e| format!("Reçus/{}", e.file_name().to_string_lossy())).filter(|p| p.ends_with(".md")).collect();
    out.sort();
    out
}

/// Le filtre porte sur l'expéditeur et l'objet, jamais sur le corps.
fn matches(content: &str, filter: &str) -> bool {
    let filter = filter.trim().to_lowercase();
    filter.is_empty() || content.lines().take(8).filter(|l| l.starts_with("De : ") || l.starts_with("Objet : ")).any(|l| l.to_lowercase().contains(&filter))
}

impl App {
    pub(crate) fn automations(&self, project: &str, space: &str) -> Result<Value> {
        let rows = self.db.all("select id,trigger,filter,minutes,instruction,enabled from automations where project=? and space=? order by rowid", [project, space])?;
        Ok(rows.iter().map(|r| json!({ "id": text(r, "id"), "trigger": text(r, "trigger"), "filter": text(r, "filter"), "minutes": int(r, "minutes"), "instruction": text(r, "instruction"), "enabled": int(r, "enabled") == 1 })).collect())
    }

    pub(crate) fn save_automation(&self, rule: &Rule) -> Result<()> {
        if !["mail", "every"].contains(&rule.trigger.as_str()) || rule.instruction.trim().is_empty() || rule.instruction.len() > 4000 || !(1..=10_080).contains(&rule.minutes) {
            return Err(refused("Choisis quand, et écris ce qu'il faut faire."));
        }
        let id = uid();
        // Un workflow répété est figé tel qu'il est approuvé : s'il change, la répétition s'arrête.
        let specs = match rule.instruction.trim().strip_prefix("workflow:") {
            Some(path) if rule.trigger == "every" => self.flow_print(&rule.project, &rule.space, path)?,
            _ => rule.specs.clone(),
        };
        self.db.run("insert into automations(id,project,project_name,space,space_name,space_type,specs,trigger,filter,minutes,instruction,enabled,last_run) values(?,?,?,?,?,?,?,?,?,?,?,1,?)",
            rusqlite::params![id, rule.project, rule.project_name, rule.space, rule.space_name, rule.space_type, specs, rule.trigger, rule.filter, rule.minutes, rule.instruction.trim(), now()])?;
        // Les messages déjà là ne déclenchent rien.
        for path in inbox(self, &rule.project, &rule.space) {
            self.db.run("insert or ignore into automation_seen values(?,?)", [&id, &path])?;
        }
        Ok(())
    }

    pub(crate) fn switch_automation(&self, id: &str, action: &str) -> Result<()> {
        match action {
            "delete" => {
                self.db.run("delete from automation_seen where rule=?", [id])?;
                self.db.run("delete from automations where id=?", [id])?
            }
            "on" => self.db.run("update automations set enabled=1 where id=?", [id])?,
            "off" => self.db.run("update automations set enabled=0 where id=?", [id])?,
            _ => return Err(refused("Action inconnue")),
        };
        Ok(())
    }
}

fn launch(app: &Arc<App>, r: &serde_json::Map<String, Value>, files: Vec<String>) -> Result<()> {
    let space = Space { key: text(r, "space").into(), name: text(r, "space_name").into(), r#type: text(r, "space_type").into(), specs: text(r, "specs").into(), ..Default::default() };
    let turn = Turn {
        project: text(r, "project").into(), project_name: text(r, "project_name").into(), space: space.key.clone(), spaces: vec![space],
        text: text(r, "instruction").into(), files, folder: String::new(), model: None, by: None, parent: None,
    };
    agents::start(app, turn)
}

/// Appelé chaque minute tant qu'ADÈS tourne. Une mission à la fois par Space : le reste attend le tour suivant.
pub(crate) fn tick(app: &Arc<App>) -> Result<()> {
    for r in app.db.all("select * from automations where enabled=1", [])? {
        let (id, project, space) = (text(&r, "id").to_string(), text(&r, "project").to_string(), text(&r, "space").to_string());
        let due = now() - int(&r, "last_run") >= int(&r, "minutes") * 60;
        if let Some(path) = text(&r, "instruction").strip_prefix("workflow:").filter(|_| text(&r, "trigger") == "every") {
            if due {
                if app.flow_print(&project, &space, path).ok().as_deref() != Some(text(&r, "specs")) {
                    app.db.run("update automations set enabled=0 where id=?", [&id])?;
                } else if crate::flow::start(app, &project, &space, path, serde_json::from_str(text(&r, "filter")).unwrap_or_default(), true).is_ok() {
                    app.db.run("update automations set last_run=? where id=?", rusqlite::params![now(), id])?;
                }
            }
            continue;
        }
        if text(&r, "trigger") == "every" {
            if due && launch(app, &r, Vec::new()).is_ok() {
                app.db.run("update automations set last_run=? where id=?", rusqlite::params![now(), id])?;
            }
            continue;
        }
        if due {
            if let Err(e) = app.mail_sync(&project, &space) {
                eprintln!("automatisation, mail : {e:?}");
            }
            app.db.run("update automations set last_run=? where id=?", rusqlite::params![now(), id])?;
        }
        let folder = app.files().space_dir(&project, &space)?;
        for path in inbox(app, &project, &space) {
            if app.db.one("select 1 from automation_seen where rule=? and path=?", [&id, &path])?.is_some() {
                continue;
            }
            let wanted = matches(&std::fs::read_to_string(folder.join(&path)).unwrap_or_default(), text(&r, "filter"));
            // Occupé : on réessaiera ce message.
            if wanted && launch(app, &r, vec![path.clone()]).is_err() {
                break;
            }
            app.db.run("insert or ignore into automation_seen values(?,?)", [&id, &path])?;
            if wanted {
                break;
            }
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    #[test]
    fn le_filtre_ne_regarde_que_l_expediteur_et_l_objet() {
        let mail = "> x\n\nDe : Léa <lea@exemple.fr>\nDate : d\nObjet : Devis\n\nmot : facture\n";
        assert!(super::matches(mail, "lea@") && super::matches(mail, "devis") && super::matches(mail, ""));
        assert!(!super::matches(mail, "facture"));
    }
}
