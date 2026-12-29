//! La machine à remonter le temps du Projet : des points de restauration, du Projet entier ou d'un seul Space. Portage de `timemachine.py`.
//!
//! Un point garde les fichiers des Spaces et l'état de leurs artefacts. Aucun secret n'y entre : `.env`, clés et
//! configurations sensibles sont laissés de côté, et le Vault est ailleurs. Une restauration prend d'abord un point
//! « avant restauration » : elle se défait elle-même. Elle ne défait pas ce qui est sorti d'ADÈS.

use crate::{db::{now, text, uid, Row}, error::{refused, Result}, files, App};
use regex::Regex;
use rusqlite::{params, params_from_iter, types::Value as Sql};
use serde_json::{json, Value};
use std::{collections::BTreeSet, fs, io::{Read, Write}, path::{Path, PathBuf}, sync::LazyLock};

/// Au-delà, le fichier reste en place mais n'entre pas dans le point.
const MAX_FILE: u64 = 50_000_000;
static SECRET: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"(?i)(^|/)(\.env[^/]*|\.mcp\.json|id_rsa|id_ed25519|secrets?\.(json|ya?ml)|[^/]*\.(pem|key|p12|pfx|age))$").expect("expression fixe"));
static NAME: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"^[a-z_]+$").expect("expression fixe"));

const TABLES: [&str; 7] = ["artefacts", "artefact_versions", "facts", "fact_history", "links", "stale", "refs"];

fn kept(rel: &str) -> bool {
    !files::IGNORED.is_match(rel) && !files::SENSITIVE.is_match(rel) && !SECRET.is_match(rel)
}

fn zip_error(e: impl std::fmt::Display) -> crate::error::Error {
    refused(format!("Point de restauration illisible : {e}"))
}

fn marks(n: usize) -> String {
    if n == 0 { "''".into() } else { vec!["?"; n].join(",") }
}

fn bind(v: &Value) -> Sql {
    match v {
        Value::Null => Sql::Null,
        Value::Number(n) => n.as_i64().map_or_else(|| Sql::Real(n.as_f64().unwrap_or(0.0)), Sql::Integer),
        Value::String(s) => Sql::Text(s.clone()),
        other => Sql::Text(other.to_string()),
    }
}

fn walk(dir: &Path, out: &mut Vec<PathBuf>) -> Result<()> {
    for e in fs::read_dir(dir)? {
        let e = e?;
        let kind = e.file_type()?;
        if kind.is_symlink() {
            continue;
        }
        if kind.is_dir() {
            walk(&e.path(), out)?;
        }
        out.push(e.path());
    }
    Ok(())
}

impl App {
    fn snapshot_folder(&self, project: &str) -> Result<PathBuf> {
        if !files::ID.is_match(project) {
            return Err(refused("Projet inconnu"));
        }
        let d = self.data.join("snapshots").join(project);
        fs::create_dir_all(&d)?;
        Ok(d)
    }

    /// Tous les Spaces connus du projet : artefacts, dossier nommé ou dossier de données.
    fn spaces_of(&self, project: &str) -> Result<Vec<String>> {
        let mut found: BTreeSet<String> = self.db.all("select distinct space from artefacts where project=?", [project])?.iter().map(|r| text(r, "space").to_string()).collect();
        found.extend(self.files().registry().keys().filter_map(|k| k.split_once('|')).filter(|k| k.0 == project).map(|k| k.1.to_string()));
        if let Ok(entries) = fs::read_dir(self.data.join("files").join(project)) {
            found.extend(entries.flatten().filter(|e| e.path().is_dir()).map(|e| e.file_name().to_string_lossy().into_owned()));
        }
        Ok(found.into_iter().filter(|s| files::ID.is_match(s)).collect())
    }

    /// Les lignes d'un Projet ou de quelques Spaces, table par table.
    fn scope(table: &str, project: &str, spaces: &[String], ids: &[String]) -> (String, Vec<String>) {
        let by_space = || {
            let mut args = vec![project.to_string()];
            args.extend_from_slice(spaces);
            (format!("project=? and space in ({})", marks(spaces.len())), args)
        };
        match table {
            "artefacts" | "links" => by_space(),
            "stale" | "refs" => {
                let mut args = vec![project.to_string()];
                args.extend_from_slice(ids);
                (format!("project=? and artefact in ({})", marks(ids.len())), args)
            }
            _ => (format!("artefact_id in ({})", marks(ids.len())), ids.to_vec()),
        }
    }

    fn artefact_ids(&self, project: &str, spaces: &[String]) -> Result<Vec<String>> {
        let (clause, args) = App::scope("artefacts", project, spaces, &[]);
        Ok(self.db.all(&format!("select id from artefacts where {clause}"), params_from_iter(args))?.iter().map(|r| text(r, "id").to_string()).collect())
    }

    pub fn snapshot(&self, project: &str, cause: &str, by: &str, kind: &str, space: Option<&str>) -> Result<Row> {
        let spaces = match space { Some(s) => vec![s.to_string()], None => self.spaces_of(project)? };
        let id = format!("pt_{}", uid());
        let target = self.snapshot_folder(project)?.join(format!("{id}.zip"));
        let mut archive = zip::ZipWriter::new(fs::File::create(&target)?);
        let options = zip::write::SimpleFileOptions::default().compression_method(zip::CompressionMethod::Deflated);
        let (mut count, mut skipped) = (0, 0);
        for s in &spaces {
            let folder = self.files().space_dir(project, s)?;
            let mut found = Vec::new();
            walk(&folder, &mut found)?;
            found.sort();
            for f in found.into_iter().filter(|f| f.is_file()) {
                let rel = files::relative(&folder, &f);
                if !kept(&rel) {
                    continue;
                }
                if fs::metadata(&f)?.len() > MAX_FILE {
                    skipped += 1;
                    continue;
                }
                archive.start_file(format!("files/{s}/{rel}"), options).map_err(zip_error)?;
                archive.write_all(&fs::read(&f)?)?;
                count += 1;
            }
        }
        let ids = self.artefact_ids(project, &spaces)?;
        let mut tables = serde_json::Map::new();
        for t in TABLES {
            let (clause, args) = App::scope(t, project, &spaces, &ids);
            tables.insert(t.into(), self.db.all(&format!("select * from {t} where {clause}"), params_from_iter(args))?.into_iter().map(Value::from).collect());
        }
        archive.start_file("state.json", options).map_err(zip_error)?;
        archive.write_all(json!({ "project": project, "spaces": spaces, "tables": tables }).to_string().as_bytes())?;
        archive.finish().map_err(zip_error)?;
        let cause: String = cause.chars().take(200).collect();
        self.db.run("insert into snapshots(id,project,space,kind,cause,by_who,ts,files,skipped) values(?,?,?,?,?,?,?,?,?)", params![id, project, space, kind, cause, by, now(), count, skipped])?;
        self.db.one("select * from snapshots where id=?", [&id])?.ok_or_else(|| refused("Point de restauration inconnu"))
    }

    pub fn snapshots(&self, project: &str) -> Result<Vec<Row>> {
        self.db.all("select id,space,kind,cause,by_who,ts,files,skipped from snapshots where project=? order by ts desc, rowid desc", [project])
    }

    /// Un point par semaine par défaut (ACROM_SNAPSHOT_DAYS) : pris quand on travaille sur le projet et qu'il manque.
    pub fn ensure_regular(&self, project: &str) -> Result<()> {
        let days: f64 = std::env::var("ACROM_SNAPSHOT_DAYS").ok().and_then(|v| v.parse().ok()).unwrap_or(7.0);
        if days <= 0.0 || self.spaces_of(project)?.is_empty() {
            return Ok(());
        }
        let limit = (chrono::Utc::now() - chrono::Duration::seconds((days * 86400.0) as i64)).to_rfc3339_opts(chrono::SecondsFormat::Millis, true);
        let fresh = self.db.one("select ts from snapshots where project=? and space is null order by ts desc limit 1", [project])?.is_some_and(|r| text(&r, "ts") >= limit.as_str());
        if !fresh {
            self.snapshot(project, "point régulier", "Acrom", "régulier", None)?;
        }
        Ok(())
    }

    /// Remet le Projet (ou un Space) dans l'état d'un point. Le point « avant restauration » est pris d'abord.
    pub fn restore_snapshot(&self, project: &str, id: &str, by: &str, space: Option<&str>, project_name: &str) -> Result<Value> {
        let snap = self.db.one("select * from snapshots where id=? and project=?", [id, project])?.ok_or_else(|| refused("Point de restauration inconnu"))?;
        let only = text(&snap, "space").to_string();
        if !only.is_empty() && space.is_some_and(|s| s != only) {
            return Err(refused("Ce point ne contient pas ce Space"));
        }
        let path = self.snapshot_folder(project)?.join(format!("{}.zip", text(&snap, "id")));
        if !path.exists() {
            return Err(refused("Le fichier de ce point a disparu"));
        }
        if space.is_none() && !only.is_empty() {
            return Err(refused("Ce point ne contient qu'un Space : restaurez ce Space"));
        }
        let mut archive = zip::ZipArchive::new(fs::File::open(&path)?).map_err(zip_error)?;
        let mut state = String::new();
        archive.by_name("state.json").map_err(zip_error)?.read_to_string(&mut state)?;
        let state: Value = serde_json::from_str(&state).map_err(zip_error)?;
        let held: Vec<String> = state["spaces"].as_array().into_iter().flatten().filter_map(|s| s.as_str().map(str::to_string)).collect();
        let have = match space { Some(s) => vec![s.to_string()], None => held.clone() };
        if have.iter().any(|s| !held.contains(s)) {
            return Err(refused("Ce Space n'est pas dans ce point"));
        }
        let (level, agent) = match space {
            None => ("two", format!("TWO-{}", if project_name.is_empty() { project } else { project_name })),
            Some(s) => ("three", format!("THREE-{s}")),
        };
        let what = space.map_or_else(|| "le Projet".into(), |s| format!("le Space {s}"));
        let cause = text(&snap, "cause").to_string();
        let mission = self.create_mission(project, level, &agent, by, &format!("Restaurer {what} au point « {cause} » ({})", text(&snap, "ts")), None, None)?;
        let before = self.snapshot(project, &format!("avant la restauration du point « {cause} »"), by, "avant-restauration", space)?;
        let before = text(&before, "id").to_string();
        let event = |name: &str, reason: &str| self.db.run("insert into mission_events(mission_id,ts,event,by_agent,reason) values(?,?,?,?,?)", params![mission, now(), name, agent, reason]);
        event("snapshot", &before)?;
        let names: Vec<String> = archive.file_names().map(|n| n.map(|n| n.into_owned())).collect::<std::result::Result<_, _>>().map_err(zip_error)?;
        for s in &have {
            let folder = self.files().space_dir(project, s)?;
            let mut found = Vec::new();
            walk(&folder, &mut found)?;
            found.sort();
            for f in found.iter().rev().filter(|f| kept(&files::relative(&folder, f))) {
                if f.is_file() {
                    fs::remove_file(f)?;
                } else {
                    let _ = fs::remove_dir(f); // seulement s'il est vide
                }
            }
            let prefix = format!("files/{s}/");
            for name in &names {
                let Some(rel) = name.strip_prefix(&prefix).filter(|r| !r.is_empty() && kept(r)) else { continue };
                let target = files::inside(&folder, rel)?;
                if let Some(parent) = target.parent() {
                    fs::create_dir_all(parent)?;
                }
                let mut bytes = Vec::new();
                archive.by_name(name).map_err(zip_error)?.read_to_end(&mut bytes)?;
                fs::write(target, bytes)?;
            }
        }
        self.restore_rows(project, &have, &state["tables"])?;
        event("restored", text(&snap, "id"))?;
        self.status(&mission, "done", true, Some(&format!("Restauré au point {}. Un point « avant restauration » ({before}) permet de revenir en arrière.", text(&snap, "id"))))?;
        Ok(json!({ "mission": mission, "before": before, "restored": text(&snap, "id"), "spaces": have }))
    }

    fn restore_rows(&self, project: &str, spaces: &[String], tables: &Value) -> Result<()> {
        let mut ids = self.artefact_ids(project, spaces)?;
        ids.extend(tables["artefacts"].as_array().into_iter().flatten().filter_map(|a| a["id"].as_str().map(str::to_string)));
        // Les artefacts en dernier : les autres tables se désignent par leurs identifiants.
        for t in ["facts", "fact_history", "artefact_versions", "stale", "refs", "links", "artefacts"] {
            let (clause, args) = App::scope(t, project, spaces, &ids);
            self.db.run(&format!("delete from {t} where {clause}"), params_from_iter(args))?;
        }
        for t in TABLES {
            for row in tables[t].as_array().into_iter().flatten().filter_map(Value::as_object) {
                let columns: Vec<&str> = row.keys().map(String::as_str).collect();
                if columns.iter().any(|c| !NAME.is_match(c)) {
                    return Err(refused("Point de restauration illisible"));
                }
                self.db.run(&format!("insert or replace into {t}({}) values({})", columns.join(","), marks(columns.len())), params_from_iter(row.values().map(bind)))?;
            }
        }
        Ok(())
    }
}
