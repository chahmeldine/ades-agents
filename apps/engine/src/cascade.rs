//! Quand un fact ou un artefact change (ou disparaît), tout ce qui en dépend reçoit une tâche, sans qu'on la demande.
//! `reactive` dit quoi est à revoir ; ici, TWO en fait des missions, une par artefact, dans l'ordre des dépendances.

use crate::{agents::{chat_key, Space}, db::text, error::Result, plans::Context, App};
use chrono::{DateTime, Duration, SecondsFormat, Utc};
use rusqlite::params;
use serde_json::Value;
use std::collections::HashSet;

/// Plusieurs corrections d'affilée donnent une seule vague de tâches.
const QUIET: i64 = 20;
/// Deux fichiers qui dépendent l'un de l'autre ne doivent pas se relancer sans fin.
const PER_HOUR: i64 = 3;
/// Au-delà, lire chaque document coûterait trop : la personne décide.
const MAX_TO_READ: usize = 5;

fn stamp(at: DateTime<Utc>) -> String {
    at.to_rfc3339_opts(SecondsFormat::Millis, true)
}

impl App {
    /// Retient les Spaces d'un projet tels que l'écran les décrit : il les faut pour lancer des tâches sans l'écran.
    pub(crate) fn remember_spaces(&self, project: &str, name: &str, spaces: &[Space]) -> Result<()> {
        let mut known = self.known_spaces(project)?.map(|(_, s)| s).unwrap_or_default();
        for s in spaces {
            match known.iter_mut().find(|k| k.key == s.key) {
                Some(k) => *k = s.clone(),
                None => known.push(s.clone()),
            }
        }
        let text = serde_json::to_string(&known).unwrap_or_default();
        self.db.run("insert into project_spaces values(?,?,?) on conflict(project) do update set name=excluded.name, spaces=excluded.spaces", params![project, name, text])
    }

    pub(crate) fn known_spaces(&self, project: &str) -> Result<Option<(String, Vec<Space>)>> {
        Ok(self.db.one("select name,spaces from project_spaces where project=?", [project])?.map(|r| (text(&r, "name").to_string(), serde_json::from_str(text(&r, "spaces")).unwrap_or_default())))
    }

    /// Un fichier supprimé : ce qui avait été produit en le lisant est à revoir, une seule fois.
    fn spread_deletions(&self, project: &str) -> Result<()> {
        let gone = self.db.all("select id,path from artefacts a where project=? and deleted=1 and exists(select 1 from inputs where artefact=a.id) and not exists(select 1 from stale where cause=a.id and new=?)", params![project, crate::reactive::DELETED])?;
        for a in gone {
            self.artefact_deleted(project, text(&a, "id"))?;
        }
        Ok(())
    }

    /// Tous les projets dont quelque chose a changé. Appelé en continu tant qu'ADÈS tourne.
    pub fn update_all(&self, at: DateTime<Utc>) -> Result<()> {
        self.all_sheets()?;
        for r in self.db.all("select project from project_spaces", [])? {
            self.update_dependents(text(&r, "project"), at)?;
        }
        Ok(())
    }

    /// Crée et lance les tâches de mise à jour d'un projet. Rend le nombre de tâches créées.
    pub fn update_dependents(&self, project: &str, at: DateTime<Utc>) -> Result<usize> {
        if self.saved_state()["pGone"].as_array().is_some_and(|g| g.iter().any(|p| p == project)) {
            return Ok(0);
        }
        self.spread_deletions(project)?;
        let settled = stamp(at - Duration::seconds(QUIET));
        let pending = self.db.all("select s.* from stale s where project=? and resolved is null and ts<=? and not exists(select 1 from stale_planned where stale=s.id)", params![project, settled])?;
        let Some((name, spaces)) = self.known_spaces(project)? else { return Ok(0) };
        // Un agent travaille ou attend une réponse : les tâches partiront après.
        let lacking = self.incomplete_records(project)?;
        if (pending.is_empty() && lacking.is_empty()) || self.db.one("select 1 from missions where project_id=? and status in ('doing','asking') limit 1", [project])?.is_some() {
            return Ok(0);
        }
        let key = chat_key(project, "");
        if !self.busy.lock().unwrap_or_else(|e| e.into_inner()).insert(key.clone()) {
            return Ok(0);
        }
        let ctx = Context { project: project.into(), project_name: name, spaces, key: key.clone() };
        let done = self.without_model(&ctx, pending, at).and_then(|left| match (left.is_empty(), lacking.is_empty()) {
            (false, _) => self.plan_updates(ctx, &left, at),
            (true, false) => self.complete_records(ctx, &lacking),
            (true, true) => Ok(0),
        });
        self.busy.lock().unwrap_or_else(|e| e.into_inner()).remove(&key);
        done
    }

    fn plan_updates(&self, ctx: Context, pending: &[crate::db::Row], at: DateTime<Utc>) -> Result<usize> {
        let (mut wanted, mut looping) = (HashSet::new(), Vec::new());
        let hour = stamp(at - Duration::hours(1));
        for r in pending {
            let artefact = text(r, "artefact").to_string();
            let times = self.db.one("select count(distinct plan) n from stale_planned where artefact=? and ts>? and plan<>''", params![artefact, hour])?.map_or(0, |c| crate::db::int(&c, "n"));
            if times >= PER_HOUR {
                looping.push(artefact);
            } else {
                wanted.insert(artefact);
            }
        }
        let (steps, skipped) = self.refresh_steps(&ctx, Some(&wanted))?;
        let two = format!("TWO-{}", ctx.project_name);
        let mark = |plan: &str| -> Result<()> {
            for r in pending {
                self.db.run("insert or ignore into stale_planned values(?,?,?,?)", params![crate::db::int(r, "id"), text(r, "artefact"), plan, stamp(at)])?;
            }
            Ok(())
        };
        let mut left = skipped;
        for id in looping {
            if let Some(a) = self.artefact(&id)? {
                left.push(format!("« {} » : déjà remis à jour {PER_HOUR} fois en une heure, je m'arrête là", text(&a, "path")));
            }
        }
        let left = if left.is_empty() { String::new() } else { format!("\n\nÀ voir par toi :\n- {}", left.join("\n- ")) };
        if steps.is_empty() {
            mark("")?;
            if !left.is_empty() {
                self.say(&ctx.key, &two, &format!("Une source a changé.{left}"), "message")?;
            }
            return Ok(0);
        }
        let listed = steps.iter().map(|s| format!("- {}", s["task"].as_str().unwrap_or_default().split(". Relis la source").next().unwrap_or_default())).collect::<Vec<_>>().join("\n");
        let mission = self.create_mission(&ctx.project, "two", &two, "Automatisation", &format!("Mettre à jour {} fichier(s) après un changement", steps.len()), None, None)?;
        self.db.run("update missions set trigger='dependency_propagation' where id=?", [&mission])?;
        let count = steps.len();
        let plan = self.create_plan(&ctx, &mission, &Value::from(steps))?;
        mark(&plan)?;
        self.say(&ctx.key, &two, &format!("Une source a changé. J'ai créé {count} tâche(s) :\n{listed}{left}"), "message")?;
        self.follow_plan(&ctx, &two, &mission, &plan)?;
        Ok(count)
    }

    /// Une facture à la mise en page libre : un agent la lit une seule fois, puis ses valeurs se retrouvent par leur identifiant.
    fn complete_records(&self, ctx: Context, lacking: &[crate::records::Incomplete]) -> Result<usize> {
        for r in lacking {
            self.db.run("update records set asked=1 where doc=?", [&r.doc])?;
        }
        let two = format!("TWO-{}", ctx.project_name);
        let open = |r: &&crate::records::Incomplete| ctx.spaces.iter().any(|s| s.key == r.space && !s.protect.1);
        let (ours, theirs): (Vec<_>, Vec<_>) = lacking.iter().partition(open);
        let line = |r: &&crate::records::Incomplete| format!("- {} : {}", r.path, r.lacks);
        if ours.len() > MAX_TO_READ || !theirs.is_empty() {
            let listed = lacking.iter().take(20).map(|r| line(&r)).collect::<Vec<_>>().join("\n");
            self.say(&ctx.key, &two, &format!("{} document(s) ne disent pas clairement toutes leurs valeurs :\n{listed}\nDemande-moi de les compléter si tu en as besoin.", lacking.len()), "message")?;
            return Ok(0);
        }
        let steps: Vec<Value> = ours.iter().enumerate().map(|(n, r)| serde_json::json!({ "id": format!("lire{}", n + 1), "space": r.space, "after": [], "needs": [],
            "task": format!("Lis « {} » et enregistre ce qui manque dans la fiche « {} » avec set_fact : {}. Ne modifie aucun fichier. Une valeur absente du document reste absente.", r.path, r.thing, r.lacks) })).collect();
        let mission = self.create_mission(&ctx.project, "two", &two, "Automatisation", &format!("Compléter {} fiche(s)", steps.len()), None, None)?;
        let count = steps.len();
        let plan = self.create_plan(&ctx, &mission, &Value::from(steps))?;
        self.say(&ctx.key, &two, &format!("Je fais lire {count} document(s) une fois, pour compléter leur fiche :\n{}", ours.iter().map(line).collect::<Vec<_>>().join("\n")), "message")?;
        self.follow_plan(&ctx, &two, &mission, &plan)?;
        Ok(count)
    }

    fn follow_plan(&self, ctx: &Context, two: &str, mission: &str, plan: &str) -> Result<()> {
        let outcome = self.advance_plan(plan);
        let blocked = self.db.one("select 1 from plan_steps where plan=? and status<>'done' limit 1", [plan])?.is_some();
        let summary = outcome.as_ref().map_or_else(|_| "Le plan n'a pas pu avancer.".to_string(), Clone::clone);
        self.status(mission, if blocked { "blocked" } else { "done" }, true, Some(&summary))?;
        self.event(mission, if blocked { "blocked" } else { "done" }, two, None)?;
        self.say(&ctx.key, two, &summary, "message")
    }
}
