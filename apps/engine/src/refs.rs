//! Références dynamiques : un document écrit `{{chemin#fact}}` au lieu de recopier la valeur. Portage de `refs.py`.
//! Une référence inconnue ou protégée reste visible, et la vérification d'une mission la refuse.

use crate::{artefacts::Store, db::{int, text, Row}, error::Result, files, App};
use regex::Regex;
use rusqlite::params;
use std::{fs, sync::LazyLock};

static REF: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"\{\{[ \t]*(?:([\w~-]+):)?([\w./'’()&,+@!-]+(?: [\w./'’()&,+@!-]+)*)[ \t]*(?:#[ \t]*([\w.-]+)[ \t]*)?\}\}").expect("expression fixe"));
static FILE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"^\w[\w ./'’()&,+@!-]*\.\w{1,8}$").expect("expression fixe"));
static INLINE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"(?i)\.(md|txt|csv|json|html?)$").expect("expression fixe"));
static TEXT: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"(?i)\.(md|txt|html|csv|json|svg|ts|js|vue|py|css)$").expect("expression fixe"));

fn encode(value: &str) -> String {
    value.bytes().map(|b| if b.is_ascii_alphanumeric() || b"_.-~/".contains(&b) { (b as char).to_string() } else { format!("%{b:02X}") }).collect()
}

enum Found {
    Fact(String),
    File(Row),
}

impl App {
    fn lookup(&self, project: &str, here: &str, reader: &str, space: Option<&str>, path: &str, name: &str) -> Result<std::result::Result<Found, String>> {
        let space = space.unwrap_or(here);
        if space != reader && self.locked(project, space, false, "", "")? {
            return Ok(Err("Space protégé".into()));
        }
        // Par identifiant : le renvoi tient même si le fichier change de nom ou de Space.
        let known = if path.starts_with("art_") || crate::records::is_record(path) { self.artefact(path)?.filter(|a| text(a, "project") == project) } else { None };
        let place = known.as_ref().map(|a| text(a, "space").to_string());
        let space = place.as_deref().unwrap_or(space);
        let store = self.store(project, space);
        let mut artefact = match known { Some(a) => Some(a), None => store.find(path)? };
        if artefact.is_none() {
            let mut known: Vec<Row> = store.in_space()?.into_iter().filter(|x| text(x, "path").rsplit('/').next() == Some(path)).collect();
            if known.len() == 1 {
                artefact = known.pop();
            }
        }
        let Some(artefact) = artefact else { return Ok(Err(format!("fichier « {path} » inconnu dans « {space} »"))) };
        if self.hidden(project, reader, space, text(&artefact, "path"), name)? {
            return Ok(Err("fichier ou fact protégé".into()));
        }
        if name.is_empty() {
            self.record_read(text(&artefact, "id"), int(&artefact, "version"), None)?;
            return Ok(Ok(Found::File(artefact)));
        }
        let fact = self.facts(text(&artefact, "id"), true)?.into_iter().find(|f| text(f, "name") == name);
        Ok(match fact {
            Some(f) if text(&f, "status") == "retired" => {
                let note = text(&f, "note");
                Err(format!("fact « {name} » retiré, il est obsolète : {}", if note.is_empty() { "plus à jour" } else { note }))
            }
            Some(f) => {
                self.record_read(text(&artefact, "id"), int(&artefact, "version"), Some(name))?;
                Ok(Found::Fact(text(&f, "value").to_string()))
            }
            None => Err(format!("fact « {name} » inconnu dans « {path} »")),
        })
    }

    /// Le fichier cité : son texte pour un document, l'adresse de sa version publiée pour une image.
    fn quoted_file(&self, a: &Row) -> String {
        let version = Some(int(a, "stable_version")).filter(|v| *v > 0).unwrap_or_else(|| int(a, "version"));
        if INLINE.is_match(text(a, "path")) {
            return self.content_of(text(a, "id"), version).ok().and_then(|b| String::from_utf8(b).ok()).map(|s| s.chars().take(20_000).collect()).unwrap_or_default();
        }
        format!("/api/ui/asset?project={}&space={}&path={}", encode(text(a, "project")), encode(text(a, "space")), encode(text(a, "path")))
    }

    /// Le texte avec les valeurs d'aujourd'hui, et les références qui ne mènent à rien.
    pub fn render(&self, project: &str, here: &str, source: &str) -> Result<(String, Vec<String>)> {
        self.render_as(project, here, source, here)
    }

    /// Même chose pour un lecteur précis ; un lecteur vide ne possède aucun Space (publication).
    pub fn render_as(&self, project: &str, here: &str, source: &str, reader: &str) -> Result<(String, Vec<String>)> {
        let mut broken = Vec::new();
        let mut out = String::new();
        let mut last = 0;
        for m in REF.captures_iter(source) {
            let all = m.get(0).expect("correspondance");
            let (space, path, name) = (m.get(1).map(|g| g.as_str()), m.get(2).map_or("", |g| g.as_str()).trim(), m.get(3).map_or("", |g| g.as_str()));
            out.push_str(&source[last..all.start()]);
            last = all.end();
            if name.is_empty() && !FILE.is_match(path) {
                out.push_str(all.as_str()); // pas une référence d'ADÈS
                continue;
            }
            match self.lookup(project, here, reader, space, path, name)? {
                Ok(Found::Fact(value)) => out.push_str(&value),
                Ok(Found::File(a)) => out.push_str(&self.quoted_file(&a)),
                Err(why) => {
                    if !name.is_empty() || space.is_some() {
                        broken.push(format!("{} ({why})", all.as_str()));
                    }
                    out.push_str(all.as_str());
                }
            }
        }
        out.push_str(&source[last..]);
        Ok((out, broken))
    }

    /// Les références d'un fichier qui ne mènent à rien.
    pub fn broken_in(&self, project: &str, space: &str, path: &str) -> Result<Vec<String>> {
        let full = files::inside(&self.files().space_dir(project, space)?, path)?;
        if !TEXT.is_match(path) || !full.exists() {
            return Ok(Vec::new());
        }
        match fs::read_to_string(full) {
            Ok(source) => Ok(self.render(project, space, &source)?.1),
            Err(_) => Ok(Vec::new()),
        }
    }
}

/// Quelles références ce fichier contient : de quoi savoir qui dépend de quel fact.
pub fn index(store: &Store, path: &str, full: &std::path::Path) -> Result<()> {
    let Some(a) = store.find(path)?.filter(|_| TEXT.is_match(path)) else { return Ok(()) };
    let source = fs::read_to_string(full).unwrap_or_default();
    let source: String = source.chars().take(2_000_000).collect();
    store.db.run("delete from refs where artefact=?", [text(&a, "id")])?;
    for m in REF.captures_iter(&source) {
        let (path, name) = (m.get(2).map_or("", |g| g.as_str()).trim(), m.get(3).map_or("", |g| g.as_str()));
        if !name.is_empty() || FILE.is_match(path) {
            store.db.run("insert or ignore into refs values(?,?,?,?,?)", params![text(&a, "id"), store.project, m.get(1).map_or(store.space, |g| g.as_str()), path, name])?;
        }
    }
    Ok(())
}
