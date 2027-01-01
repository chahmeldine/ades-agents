//! TWO prend le relais d'un projet créé : il donne des nouvelles et pose ses questions de lui-même, sans harceler.
//! Le moment et le contenu viennent des faits (missions, fiche) : aucun modèle n'est appelé pour écrire ces messages.

use crate::{agents::{chat_key, demand}, artefacts::HUMAN, db::{now, text}, error::{refused, Result}, referential, App};
use chrono::{DateTime, Duration, Utc};
use rusqlite::params;
use serde_json::{Map, Value};
use std::fs;

/// Des nouvelles : jamais plus d'un message par quart d'heure.
const NEWS_EVERY: i64 = 15;
/// Une question sans nouvelles : au plus une par jour.
const ASK_EVERY: i64 = 24 * 60;

impl App {
    pub(crate) fn saved_state(&self) -> Value {
        fs::read_to_string(self.data.join("projects.json")).ok().and_then(|t| serde_json::from_str(&t).ok()).unwrap_or_default()
    }

    /// Ce que TWO a appris de la personne depuis la création.
    pub(crate) fn learned(&self, project: &str) -> Result<Map<String, Value>> {
        let rows = self.db.all("select key,value from project_info where project=? and value<>''", [project])?;
        Ok(rows.iter().map(|r| (text(r, "key").to_string(), Value::from(text(r, "value")))).collect())
    }

    /// Range une information de la fiche, vérifiée comme à la création. `None` : la personne ne sait pas, on ne redemande plus.
    pub(crate) fn note_info(&self, project: &str, field: &str, value: Option<&str>) -> Result<String> {
        let (key, label, said) = referential::record(field, value).ok_or_else(|| refused("Champ inconnu ou valeur irrecevable (jamais la valeur d'un secret ; « autonomie » : Prudent, Équilibré ou Autonome)"))?;
        self.db.run("insert into project_info values(?,?,?,?) on conflict(project,key) do update set value=excluded.value, ts=excluded.ts", params![project, key, said, now()])?;
        let status = if said.is_empty() { "inconnu" } else { "dit" };
        self.log_sheet(project, &key, &said, status, "toi", "TWO")?;
        Ok(label)
    }

    /// Une ligne de plus à l'historique de la fiche.
    pub(crate) fn log_sheet(&self, project: &str, key: &str, value: &str, status: &str, source: &str, author: &str) -> Result<()> {
        self.db.run("insert into sheet_log(project,key,value,status,source,author,ts) values(?,?,?,?,?,?,?)", params![project, key, value, status, source, author, now()])
    }

    /// Les questions encore ouvertes, sans celles que la personne a écartées.
    pub(crate) fn open_questions(&self, project: &str) -> Result<Vec<referential::Question>> {
        let passed = self.db.all("select key from project_info where project=? and value=''", [project])?;
        let mut open = referential::open_questions(&self.saved_state(), &self.learned(project)?, project);
        open.retain(|q| !passed.iter().any(|r| text(r, "key") == q.key));
        Ok(open)
    }

    pub(crate) fn pause_questions(&self, project: &str, paused: bool) -> Result<()> {
        self.db.run("insert into checkins values(?,'',?,?) on conflict(project) do update set paused=excluded.paused", params![project, now(), paused])
    }

    /// Passe sur chaque projet créé : accueil, nouvelles, ou question. Rend le nombre de messages écrits.
    pub fn check_in(&self, at: DateTime<Utc>) -> Result<usize> {
        // Deux passages en même temps (enregistrement et minuterie) écriraient deux fois.
        static ONE_AT_A_TIME: std::sync::Mutex<()> = std::sync::Mutex::new(());
        let _lock = ONE_AT_A_TIME.lock().unwrap_or_else(|e| e.into_inner());
        let state = self.saved_state();
        let gone = |id: &str| state["pGone"].as_array().is_some_and(|g| g.iter().any(|x| x == id));
        let mut written = 0;
        for p in state["pNew"].as_array().into_iter().flatten() {
            let (Some(id), Some(name)) = (p["id"].as_str(), p["name"].as_str()) else { continue };
            let chat = chat_key(id, "");
            if gone(id) || p["brief"].as_array().is_none_or(Vec::is_empty) || self.is_busy(&chat) {
                continue;
            }
            written += usize::from(self.check_one(&state, id, name, &chat, at)?);
        }
        Ok(written)
    }

    fn check_one(&self, state: &Value, id: &str, name: &str, chat: &str, at: DateTime<Utc>) -> Result<bool> {
        let row = self.db.one("select field,posted,paused from checkins where project=?", [id])?;
        let posted = row.as_ref().map(|r| text(r, "posted").to_string());
        let paused = row.as_ref().is_some_and(|r| r.get("paused").and_then(Value::as_i64) == Some(1));
        let open = self.open_questions(id)?;
        // La question posée est close quand la personne a écrit depuis, ou que l'information est connue.
        let mut asked = row.as_ref().map(|r| text(r, "field").to_string()).unwrap_or_default();
        if !asked.is_empty() && (!open.iter().any(|q| q.field == asked) || self.db.one("select 1 from chat where project_id=? and role=? and ts>? limit 1", params![chat, HUMAN, posted])?.is_some()) {
            asked.clear();
            self.db.run("update checkins set field='' where project=?", [id])?;
        }
        // Un agent attend déjà une réponse : on n'en ajoute pas une seconde.
        let waiting = self.db.one("select 1 from missions where project_id=? and status='asking' limit 1", [id])?.is_some();
        let question = open.first().filter(|_| !paused && !waiting && asked.is_empty());
        let ask = question.map(|q| format!("{} (ça me sert pour {} ; « plus tard » si tu ne sais pas)", q.ask, q.sert));

        let message = match &posted {
            None => {
                let spaces = state["spNames"].as_object().into_iter().flatten().filter(|(k, _)| k.starts_with(&format!("{id}|"))).filter_map(|(_, v)| v.as_str()).collect::<Vec<_>>().join(", ");
                let ready = if spaces.is_empty() { String::new() } else { format!(" Les Spaces sont prêts : {spaces}.") };
                Some(format!("Je prends le relais sur {name}.{ready} Dis-moi quoi lancer, je m'en occupe et je te tiens au courant.{}", ask.as_ref().map(|a| format!("\n\nPour commencer : {a}")).unwrap_or_default()))
            }
            Some(since) => {
                let elapsed = DateTime::parse_from_rfc3339(since).map(|t| at - t.with_timezone(&Utc)).unwrap_or_else(|_| Duration::zero());
                let news = self.news(id, since)?;
                if !news.is_empty() && elapsed >= Duration::minutes(NEWS_EVERY) {
                    Some(format!("Des nouvelles de {name} :\n{news}{}", ask.as_ref().map(|a| format!("\n\nEt une question : {a}")).unwrap_or_default()))
                } else {
                    ask.as_ref().filter(|_| elapsed >= Duration::minutes(ASK_EVERY)).map(|a| format!("Une question pour avancer sur {name} : {a}"))
                }
            }
        };
        let Some(message) = message else { return Ok(false) };
        let field = question.map_or(asked, |q| q.field.clone());
        self.say(chat, &format!("TWO-{name}"), &message, "message")?;
        self.db.run("insert into checkins values(?,?,?,?) on conflict(project) do update set field=excluded.field, posted=excluded.posted", params![id, field, at.to_rfc3339_opts(chrono::SecondsFormat::Millis, true), paused])?;
        Ok(true)
    }

    /// Ce qui s'est passé dans les Spaces depuis le dernier message.
    fn news(&self, project: &str, since: &str) -> Result<String> {
        let rows = self.db.all("select task,status from missions where project_id=? and level='three' and coalesce(ended_at,created_at)>? order by created_at", params![project, since])?;
        let mut lines = Vec::new();
        for (statuses, title) in [(&["done", "validated"][..], "terminé"), (&["to_validate", "waiting"], "attend ton accord"), (&["asking"], "attend ta réponse"), (&["blocked", "failed", "refused"], "bloqué")] {
            let tasks: Vec<String> = rows.iter().filter(|r| statuses.contains(&text(r, "status"))).map(|r| demand(text(r, "task")).chars().take(90).collect()).collect();
            if !tasks.is_empty() {
                let more = if tasks.len() > 3 { format!(" (et {} de plus)", tasks.len() - 3) } else { String::new() };
                lines.push(format!("- {title} : {}{more}", tasks.iter().take(3).cloned().collect::<Vec<_>>().join(" ; ")));
            }
        }
        Ok(lines.join("\n"))
    }
}
