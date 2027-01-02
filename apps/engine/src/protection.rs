//! La protection d'un Space, d'un fichier ou d'un fact, en lecture, en écriture ou les deux. Portage de `protection.py`.
//! Le plus restrictif gagne. Un Space créé sous les anciens types Legal ou Finance reste protégé par défaut.

use crate::{db::int, error::{refused, Result}, files, App};
use rusqlite::params;
use serde_json::{json, Value};

pub fn legacy_name(text: &str) -> bool {
    let low = text.to_lowercase();
    ["legal", "légal", "finance", "juridique", "compta"].iter().any(|w| low.contains(w))
}

impl App {
    fn legacy(&self, project: &str, space: &str, kind: &str) -> Result<bool> {
        if legacy_name(space) || legacy_name(kind) {
            return Ok(true);
        }
        // Le nom donné à la main compte aussi.
        let named = crate::one::project_of(self, project)?.is_some_and(|(_, spaces)| spaces.iter().any(|s| s.0 == space && legacy_name(&s.1)));
        if named {
            return Ok(true);
        }
        let head: String = std::fs::read_to_string(self.files().space_dir(project, space)?.join("SPACE.md")).unwrap_or_default().chars().take(400).collect();
        Ok(head.split_once("Type : ").is_some_and(|(_, rest)| legacy_name(rest.lines().next().unwrap_or_default())))
    }

    /// Le réglage du Space lui-même : (lecture, écriture).
    pub fn level(&self, project: &str, space: &str, kind: &str) -> Result<(bool, bool)> {
        if let Some(row) = self.db.one("select r,w from protection where project=? and space=? and path='' and fact=''", params![project, space])? {
            return Ok((int(&row, "r") != 0, int(&row, "w") != 0));
        }
        let both = self.legacy(project, space, kind)?;
        Ok((both, both))
    }

    /// Vrai si le Space, le fichier ou le fact est protégé pour ce mode.
    pub fn locked(&self, project: &str, space: &str, write: bool, path: &str, fact: &str) -> Result<bool> {
        let level = self.level(project, space, "")?;
        if (write && level.1) || (!write && level.0) {
            return Ok(true);
        }
        let column = if write { "w" } else { "r" };
        if !path.is_empty() && self.db.one(&format!("select 1 from protection where project=? and space=? and path=? and fact='' and {column}=1"), params![project, space, path])?.is_some() {
            return Ok(true);
        }
        Ok(!fact.is_empty() && !path.is_empty()
            && self.db.one(&format!("select 1 from protection where project=? and space=? and path=? and fact=? and {column}=1"), params![project, space, path, fact])?.is_some())
    }

    /// Vrai si le Space `reader` ne doit pas lire ce Space, ce fichier ou ce fact. Un Space voit toujours le sien.
    pub fn hidden(&self, project: &str, reader: &str, space: &str, path: &str, fact: &str) -> Result<bool> {
        if let Some(hidden) = self.record_hidden(project, reader, path, fact)? {
            return Ok(hidden || (reader != space && !fact.is_empty() && self.db.one("select 1 from protection where project=? and space=? and path=? and fact in ('',?) and r=1", params![project, space, path, fact])?.is_some()));
        }
        Ok(reader != space && self.locked(project, space, false, path, fact)?)
    }

    /// Le nom unique d'un fichier dans son Space : « ./a.md » et « x/../a.md » désignent « a.md ».
    pub fn canonical(&self, project: &str, space: &str, path: &str) -> Result<String> {
        let folder = self.files().space_dir(project, space)?;
        let full = files::inside(&folder, path)?;
        Ok(files::relative(&dunce::canonicalize(&folder)?, &full))
    }

    pub fn set_protection(&self, project: &str, space: &str, read: bool, write: bool, path: &str, fact: &str) -> Result<Value> {
        if !fact.is_empty() && path.is_empty() {
            return Err(refused("Un fact se protège avec son fichier"));
        }
        self.db.run("insert into protection(project,space,path,fact,r,w) values(?,?,?,?,?,?) on conflict(project,space,path,fact) do update set r=excluded.r, w=excluded.w",
            params![project, space, path, fact, read, write])?;
        Ok(json!({ "project": project, "space": space, "path": path, "fact": fact, "read": read, "write": write }))
    }

    pub fn protections(&self, project: &str) -> Result<Vec<Value>> {
        Ok(self.db.all("select space,path,fact,r,w from protection where project=? order by space,path,fact", [project])?.iter()
            .map(|r| json!({ "space": r["space"], "path": r["path"], "fact": r["fact"], "read": int(r, "r") != 0, "write": int(r, "w") != 0 })).collect())
    }
}
