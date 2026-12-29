//! Tout fichier d'un Space est un artefact : un identifiant stable posé sur le fichier et des versions immuables.
//! Portage partiel de `artefacts.py` : versions, renommage, corbeille. Les facts, les liens et le passage
//! en « stable » viennent avec la tranche des agents.

use crate::{db::{int, now, text, uid, Db, Row}, error::Result};
use regex::Regex;
use rusqlite::params;
use sha2::{Digest, Sha256};
use std::{fs, path::Path, sync::LazyLock};

pub const HUMAN: &str = "Toi";
/// Une personne qui tape enregistre toutes les secondes : ses frappes rapprochées font une seule version.
const MERGE_S: i64 = 120;

static TYPES: LazyLock<Vec<(Regex, &str)>> = LazyLock::new(|| {
    [(r"\.(acrom|canvas\.json)$", "maquette"), (r"\.(md|docx|txt|pdf)$", "document"), (r"\.(csv|xlsx|json)$", "dataset"),
     (r"\.(png|jpe?g|gif|webp|svg)$", "visuel"), (r"\.(ts|tsx|js|jsx|mjs|vue|html|css|py|sh)$", "code")]
        .into_iter().map(|(rx, t)| (Regex::new(&format!("(?i){rx}")).expect("expression fixe"), t)).collect()
});

pub fn type_of(path: &str) -> &'static str {
    TYPES.iter().find(|(rx, _)| rx.is_match(path)).map_or("fichier", |(_, t)| t)
}

fn tracked(path: &str) -> bool {
    path != "SPACE.md" && !path.split('/').any(|part| part.starts_with('.'))
}

pub struct Store<'a> {
    pub db: &'a Db,
    pub data: &'a Path,
    pub project: &'a str,
    pub space: &'a str,
}

impl Store<'_> {
    fn keep(&self, bytes: &[u8]) -> Result<String> {
        let hash: String = Sha256::digest(bytes).iter().map(|b| format!("{b:02x}")).collect();
        let file = self.data.join("versions").join(&hash);
        if !file.exists() {
            fs::create_dir_all(self.data.join("versions"))?;
            fs::write(file, bytes)?;
        }
        Ok(hash)
    }

    pub fn find(&self, path: &str) -> Result<Option<Row>> {
        self.db.one("select * from artefacts where project=? and space=? and path=? and deleted=0", params![self.project, self.space, path])
    }

    fn register(&self, path: &str) -> Result<Row> {
        let id = format!("art_{}", uid());
        self.db.run("insert into artefacts(id,project,space,path,type,created_at) values(?,?,?,?,?,?)",
            params![id, self.project, self.space, path, type_of(path), now()])?;
        Ok(self.find(path)?.expect("artefact qui vient d'être créé"))
    }

    fn add_version(&self, artefact: &Row, bytes: &[u8], author: &str) -> Result<()> {
        let id = text(artefact, "id");
        let hash = self.keep(bytes)?;
        let last = self.db.one("select * from artefact_versions where artefact_id=? order by version desc limit 1", [id])?;
        if let Some(last) = &last {
            if text(last, "hash") == hash {
                return Ok(());
            }
            let version = int(last, "version");
            let pinned = Some(version) == artefact.get("stable_version").and_then(|v| v.as_i64())
                || version == 1
                || self.db.one("select 1 from links where target=? and version=?", params![id, version])?.is_some();
            if !pinned && author == HUMAN && text(last, "author") == HUMAN {
                let fresh = chrono::DateTime::parse_from_rfc3339(text(last, "ts"))
                    .is_ok_and(|t| chrono::Utc::now().signed_duration_since(t).num_seconds() < MERGE_S);
                if fresh {
                    return self.db.run("update artefact_versions set hash=?, ts=? where artefact_id=? and version=?", params![hash, now(), id, version]);
                }
            }
        }
        let next = last.as_ref().map_or(0, |l| int(l, "version")) + 1;
        self.db.run("insert into artefact_versions values(?,?,?,?,?,?)", params![id, next, hash, author, None::<String>, now()])?;
        self.db.run("update artefacts set version=? where id=?", params![next, id])
    }

    /// Autour de toute écriture : l'état d'avant est gardé s'il ne l'était pas, puis celui d'après.
    pub fn record_write(&self, path: &str, full: &Path, author: &str, write: impl FnOnce() -> std::io::Result<()>) -> Result<()> {
        if !tracked(path) {
            return Ok(write()?);
        }
        if full.exists() {
            let before = match self.find(path)? {
                Some(a) => a,
                None => self.register(path)?,
            };
            let who = if int(&before, "version") > 0 { "Hors Acrom" } else { HUMAN };
            self.add_version(&before, &fs::read(full)?, who)?;
        }
        write()?;
        let after = match self.find(path)? {
            Some(a) => a,
            None => self.register(path)?,
        };
        self.add_version(&after, &fs::read(full)?, author)?;
        self.db.run("update stale set resolved=? where artefact=? and resolved is null", params![now(), text(&after, "id")])
    }

    fn under(&self, path: &str) -> Result<Vec<Row>> {
        let all = self.db.all("select * from artefacts where project=? and space=? and deleted=0 order by path", params![self.project, self.space])?;
        Ok(all.into_iter().filter(|a| {
            let p = text(a, "path");
            p == path || p.strip_prefix(path).is_some_and(|rest| rest.starts_with('/'))
        }).collect())
    }

    /// Renommer ne change pas l'identifiant : les liens tiennent. Un dossier emporte ses fichiers et leur protection.
    pub fn record_move(&self, src: &str, dst: &str) -> Result<()> {
        for r in self.db.all("select path,fact from protection where project=? and space=? and path<>''", params![self.project, self.space])? {
            let old = text(&r, "path");
            if old == src || old.strip_prefix(src).is_some_and(|rest| rest.starts_with('/')) {
                self.db.run("update or replace protection set path=? where project=? and space=? and path=? and fact=?",
                    params![format!("{dst}{}", &old[src.len()..]), self.project, self.space, old, text(&r, "fact")])?;
            }
        }
        for a in self.under(src)? {
            let to = format!("{dst}{}", &text(&a, "path")[src.len()..]);
            self.db.run("update artefacts set path=?, type=? where id=?", params![to, type_of(&to), text(&a, "id")])?;
        }
        Ok(())
    }

    pub fn record_trash(&self, path: &str) -> Result<()> {
        for a in self.under(path)? {
            self.db.run("update artefacts set deleted=1 where id=?", [text(&a, "id")])?;
        }
        Ok(())
    }
}
