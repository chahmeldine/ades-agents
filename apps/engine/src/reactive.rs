//! Quand une source change, on sait ce qui en dépend. Portage de `reactive.py`.
//! Rien n'est réécrit tout seul : l'artefact passe « à revoir », et une mission le met à jour.

use crate::{db::{int, now, text, Row}, error::Result, App};
use rusqlite::params;
use serde_json::{json, Value};
use std::{cell::RefCell, collections::{HashSet, VecDeque}};

thread_local!(static MISSION: RefCell<Option<String>> = const { RefCell::new(None) });

/// Tant que ce garde vit, les lectures de ce fil sont comptées pour la mission.
pub struct Reading(Option<String>);

impl Reading {
    pub fn new(mission: Option<&str>) -> Self {
        Reading(MISSION.replace(mission.map(str::to_string)))
    }
}

impl Drop for Reading {
    fn drop(&mut self) {
        MISSION.set(self.0.take());
    }
}

/// Marque d'une source qui n'existe plus.
pub const DELETED: &str = "(supprimé)";

impl App {
    pub(crate) fn artefact_deleted(&self, project: &str, artefact: &str) -> Result<()> {
        let readers = self.readers("select distinct mission from inputs where artefact=?", params![artefact])?;
        self.spread(project, artefact, readers, artefact, "", "", DELETED)
    }

    fn record_input(&self, mission: &str, artefact: &str, version: i64, fact: &str, value: &str) -> Result<()> {
        self.db.run("insert into inputs values(?,?,?,?,?,?) on conflict(mission,artefact,fact) do update set version=excluded.version, value=excluded.value, ts=excluded.ts",
            params![mission, artefact, fact, version, value, now()])
    }

    /// La mission en cours a lu cet artefact, tel qu'il est : ses facts avec leurs valeurs d'aujourd'hui.
    pub fn record_read(&self, artefact: &str, version: i64, only: Option<&str>) -> Result<()> {
        let Some(mission) = MISSION.with_borrow(Clone::clone) else { return Ok(()) };
        if only.is_none() {
            self.record_input(&mission, artefact, version, "", "")?;
        }
        for f in self.facts(artefact, false)? {
            if only.is_none_or(|name| text(&f, "name") == name) {
                self.record_input(&mission, artefact, version, text(&f, "name"), text(&f, "value"))?;
            }
        }
        Ok(())
    }

    /// Les artefacts produits par ces missions sont touchés ; puis, de proche en proche, ceux qui les ont lus.
    #[allow(clippy::too_many_arguments)]
    fn spread(&self, project: &str, source: &str, readers: Vec<String>, cause: &str, fact: &str, old: &str, new: &str) -> Result<()> {
        let mut seen = HashSet::from([source.to_string()]);
        let mut front: VecDeque<(String, String, bool)> = readers.into_iter().map(|m| (m, source.to_string(), true)).collect();
        while let Some((mission, via, direct)) = front.pop_front() {
            for out in self.db.all("select id from artefacts where mission_id=? and deleted=0 and id<>?", params![mission, source])? {
                let id = text(&out, "id").to_string();
                if !seen.insert(id.clone()) {
                    continue;
                }
                match self.db.one("select id from stale where artefact=? and cause=? and fact=? and resolved is null", params![id, cause, fact])? {
                    // La source a encore changé : la tâche déjà créée ne suffit plus.
                    Some(open) => {
                        self.db.run("delete from stale_planned where stale=?", [int(&open, "id")])?;
                        self.db.run("update stale set new=?, ts=? where id=?", params![new, now(), int(&open, "id")])?
                    }
                    None => self.db.run("insert into stale(project,artefact,cause,fact,old,new,via,direct,ts) values(?,?,?,?,?,?,?,?,?)",
                        params![project, id, cause, fact, old, new, if direct { "" } else { &via }, direct, now()])?,
                }
                for r in self.db.all("select distinct mission from inputs where artefact=?", [&id])? {
                    front.push_back((text(&r, "mission").to_string(), id.clone(), false));
                }
            }
        }
        Ok(())
    }

    fn readers(&self, sql: &str, params: impl rusqlite::Params) -> Result<Vec<String>> {
        Ok(self.db.all(sql, params)?.iter().map(|r| text(r, "mission").to_string()).collect())
    }

    pub fn fact_changed(&self, artefact: &str, name: &str, old: &str, new: &str) -> Result<()> {
        let Some(a) = self.artefact(artefact)? else { return Ok(()) };
        // Lu en entier ou lu comme fact : seul celui qui a déjà la nouvelle valeur n'est pas touché.
        let mut readers = self.readers("select distinct mission from inputs where artefact=? and fact='' and mission not in (select mission from inputs where artefact=? and fact=? and value=?)", params![artefact, artefact, name, new])?;
        for r in self.readers("select distinct mission from inputs where artefact=? and fact=? and value<>?", params![artefact, name, new])? {
            if !readers.contains(&r) {
                readers.push(r);
            }
        }
        self.spread(text(&a, "project"), artefact, readers, artefact, name, old, new)
    }

    pub fn stable_changed(&self, artefact: &str, version: i64) -> Result<()> {
        let Some(a) = self.artefact(artefact)? else { return Ok(()) };
        let readers = self.readers("select distinct mission from inputs where artefact=? and fact='' and coalesce(version,0)<?", params![artefact, version])?;
        self.spread(text(&a, "project"), artefact, readers, artefact, "", "", &format!("version {version}"))
    }

    /// `reader` : le Space qui lira la raison ; rien = la personne. Une valeur protégée n'y figure pas.
    fn reason(&self, row: &Row, reader: Option<&str>) -> Result<String> {
        let source = self.artefact(text(row, "cause"))?;
        if let (Some(reader), Some(s)) = (reader, &source) {
            if self.hidden(text(s, "project"), reader, text(s, "space"), text(s, "path"), text(row, "fact"))? {
                return Ok("une source protégée a changé".into());
            }
        }
        let place = source.as_ref().map_or_else(|| "une source supprimée".into(), |s| if crate::records::is_record(text(s, "id")) { format!("la fiche {}", text(s, "id")) } else { format!("« {} »", text(s, "path")) });
        let mut what = if text(row, "new") == DELETED && text(row, "fact").is_empty() {
            let old = self.db.one("select path from artefacts where id=?", [text(row, "cause")])?;
            format!("« {} » a été supprimé", old.map_or_else(|| "une source".into(), |a| text(&a, "path").to_string()))
        } else if text(row, "fact").is_empty() {
            format!("{place} a une nouvelle version stable ({})", text(row, "new"))
        } else {
            format!("le fact {} de {place} est passé de « {} » à « {} »", text(row, "fact"), text(row, "old"), text(row, "new"))
        };
        if int(row, "direct") == 0 {
            let via = self.artefact(text(row, "via"))?.map_or_else(|| "?".into(), |v| text(&v, "path").to_string());
            what.push_str(&format!(", et « {via} », dont cet artefact dépend, est lui-même à revoir"));
        }
        Ok(what)
    }

    /// Pourquoi cet artefact est à revoir, s'il l'est.
    pub fn stale_reasons(&self, artefact: &str, reader: Option<&str>) -> Result<Vec<String>> {
        self.db.all("select * from stale where artefact=? and resolved is null order by id", [artefact])?.iter().map(|r| self.reason(r, reader)).collect()
    }

    /// Les artefacts à revoir du projet, du plus direct au plus indirect.
    pub fn stale_listing(&self, project: &str, reader: Option<&str>) -> Result<Vec<Value>> {
        let (mut out, mut seen) = (Vec::new(), HashSet::new());
        for r in self.db.all("select * from stale where project=? and resolved is null order by direct desc, id", [project])? {
            let Some(a) = self.artefact(text(&r, "artefact"))? else { continue };
            if seen.insert(text(&a, "id").to_string()) {
                out.push(json!({ "artefact": a["id"], "space": a["space"], "path": a["path"], "cause": r["cause"], "via": r["via"], "direct": int(&r, "direct") != 0, "why": self.reason(&r, reader)? }));
            }
        }
        Ok(out)
    }
}
