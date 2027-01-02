//! Étiquettes de fichiers et synchronisation d'un Space avec un dossier cloud.
//!
//! La synchronisation passe par le dossier que Google Drive, OneDrive, Dropbox… tiennent déjà sur
//! l'ordinateur : ADÈS ne demande aucun compte et ne garde aucun jeton. Rien n'est supprimé.

use crate::{db::{now, text}, error::{refused, Result}, files, App};
use serde_json::{json, Value};
use sha2::{Digest, Sha256};
use std::{collections::BTreeSet, fs, path::{Path, PathBuf}};

const MAX_FILE: u64 = 100 * 1024 * 1024;
const MAX_FILES: usize = 3000;

fn home() -> Option<PathBuf> {
    std::env::var_os(if cfg!(windows) { "USERPROFILE" } else { "HOME" }).map(PathBuf::from)
}

fn provider(name: &str) -> Option<&'static str> {
    let n = name.to_lowercase();
    [("googledrive", "Google Drive"), ("google drive", "Google Drive"), ("onedrive", "OneDrive"), ("dropbox", "Dropbox"), ("icloud", "iCloud Drive"), ("nextcloud", "Nextcloud"), ("pcloud", "pCloud"), ("proton drive", "Proton Drive"), ("box", "Box")]
        .into_iter()
        .find(|(start, _)| n.starts_with(start))
        .map(|p| p.1)
}

/// Les dossiers cloud présents sur cette machine.
pub(crate) fn detect(home: &Path) -> Vec<(String, PathBuf)> {
    let mut found = Vec::new();
    for base in [home.to_path_buf(), home.join("Library/CloudStorage")] {
        for entry in fs::read_dir(base).into_iter().flatten().flatten() {
            if let Some(kind) = provider(&entry.file_name().to_string_lossy()) {
                if entry.path().is_dir() {
                    found.push((kind.to_string(), entry.path()));
                }
            }
        }
    }
    let icloud = home.join("Library/Mobile Documents/com~apple~CloudDocs");
    if icloud.is_dir() {
        found.push(("iCloud Drive".into(), icloud));
    }
    if cfg!(windows) {
        for drive in ["G:\\My Drive", "G:\\Mon Drive"] {
            if Path::new(drive).is_dir() {
                found.push(("Google Drive".into(), drive.into()));
            }
        }
    }
    found.sort();
    found
}

/// Un autre dossier que la personne désigne : seulement dans son dossier personnel, jamais un dossier caché.
fn chosen(home: &Path, folder: &str) -> Result<PathBuf> {
    let found = detect(home);
    if let Some((_, path)) = found.iter().find(|(_, p)| p.to_string_lossy() == folder) {
        return Ok(path.clone());
    }
    let path = dunce::canonicalize(folder).map_err(|_| refused("Dossier introuvable"))?;
    let home = dunce::canonicalize(home)?;
    let inner = path.strip_prefix(&home).map_err(|_| refused("Choisis un dossier de ton dossier personnel"))?;
    if !path.is_dir() || inner.components().next().is_none() || inner.components().any(|c| c.as_os_str().to_string_lossy().starts_with('.')) {
        return Err(refused("Ce dossier ne peut pas être synchronisé"));
    }
    Ok(path)
}

fn walk(root: &Path, base: &Path, out: &mut BTreeSet<String>) -> Result<()> {
    for entry in fs::read_dir(base)?.flatten() {
        let path = files::relative(root, &entry.path());
        let kind = entry.file_type()?;
        if kind.is_symlink() || files::private(&path) || path == "SPACE.md" || out.len() >= MAX_FILES {
            continue;
        }
        if kind.is_dir() {
            walk(root, &entry.path(), out)?;
        } else if entry.metadata()?.len() <= MAX_FILE {
            out.insert(path);
        }
    }
    Ok(())
}

fn read(folder: &Path, p: &str) -> Result<Option<(Vec<u8>, String)>> {
    let full = files::inside(folder, p)?;
    if !full.is_file() {
        return Ok(None);
    }
    let bytes = fs::read(full)?;
    let hash = Sha256::digest(&bytes).iter().map(|b| format!("{b:02x}")).collect();
    Ok(Some((bytes, hash)))
}

fn write(folder: &Path, p: &str, bytes: &[u8]) -> Result<()> {
    let full = files::inside(folder, p)?;
    if let Some(parent) = full.parent() {
        fs::create_dir_all(parent)?;
    }
    fs::write(full, bytes)?;
    Ok(())
}

impl App {
    pub(crate) fn labels(&self) -> Result<Value> {
        let rows = self.db.all("select project,space,path,label from labels order by label", [])?;
        Ok(Value::Array(rows.iter().map(|r| json!({ "project": text(r, "project"), "space": text(r, "space"), "path": text(r, "path"), "label": text(r, "label") })).collect()))
    }

    pub(crate) fn set_labels(&self, project: &str, space: &str, path: &str, labels: &[String]) -> Result<()> {
        if !files::ID.is_match(project) || (!space.is_empty() && !files::ID.is_match(space)) || path.chars().count() > 300 {
            return Err(refused("Requête invalide"));
        }
        if labels.len() > 20 || labels.iter().any(|l| l.trim().is_empty() || l.chars().count() > 40) {
            return Err(refused("Étiquette trop longue ou trop nombreuse"));
        }
        self.db.run("delete from labels where project=? and space=? and path=?", [project, space, path])?;
        for label in labels {
            self.db.run("insert or ignore into labels values(?,?,?,?)", [project, space, path, label.trim()])?;
        }
        Ok(())
    }

    /// Les identifiants de connexion, sans leur mot de passe.
    pub(crate) fn logins(&self) -> Result<Value> {
        let rows = self.db.all("select project,key,label,url,username from vault_logins order by label", [])?;
        Ok(Value::Array(rows.iter().map(|r| json!({ "project": text(r, "project"), "key": text(r, "key"), "label": text(r, "label"), "url": text(r, "url"), "username": text(r, "username") })).collect()))
    }

    pub(crate) fn set_login(&self, project: &str, key: &str, label: &str, url: &str, username: &str) -> Result<()> {
        self.db.run("insert or replace into vault_logins values(?,?,?,?,?)", [project, key, label, url, username])?;
        Ok(())
    }

    pub(crate) fn cloud_status(&self, project: &str, space: &str) -> Result<Value> {
        let providers: Vec<Value> = home().map(|h| detect(&h)).unwrap_or_default().into_iter().map(|(name, path)| json!({ "name": name, "path": path.to_string_lossy() })).collect();
        let link = self.db.one("select folder,last_sync from cloud_links where project=? and space=?", [project, space])?;
        Ok(json!({ "providers": providers, "link": link.map(|r| json!({ "folder": text(&r, "folder"), "last": text(&r, "last_sync") })) }))
    }

    /// Relie le Space à « <dossier choisi>/ADES/<projet>/<space> ».
    pub(crate) fn cloud_link(&self, project: &str, space: &str, folder: &str) -> Result<Value> {
        let home = home().ok_or_else(|| refused("Dossier personnel introuvable"))?;
        self.cloud_link_from(&home, project, space, folder)
    }

    pub(crate) fn cloud_link_from(&self, home: &Path, project: &str, space: &str, folder: &str) -> Result<Value> {
        let local = self.files().space_dir(project, space)?;
        let root = chosen(home, folder)?;
        let name = if local.starts_with(&self.workspace) { files::relative(&self.workspace, &local) } else { format!("{project}/{space}") };
        let target = root.join("ADES").join(name);
        let workspace = dunce::canonicalize(&self.workspace).unwrap_or_else(|_| self.workspace.clone());
        if target.starts_with(&workspace) || workspace.starts_with(&target) {
            return Err(refused("Ce dossier contient déjà les fichiers d'ADES SYSTEM"));
        }
        fs::create_dir_all(&target)?;
        self.db.run("delete from cloud_seen where project=? and space=?", [project, space])?;
        self.db.run("insert or replace into cloud_links values(?,?,?,'')", [project, space, &target.to_string_lossy()])?;
        self.audit("cloud", &format!("synchronisation reliée : {project}/{space}"), true)?;
        self.cloud_sync(project, space)
    }

    pub(crate) fn cloud_unlink(&self, project: &str, space: &str) -> Result<()> {
        self.db.run("delete from cloud_links where project=? and space=?", [project, space])?;
        self.db.run("delete from cloud_seen where project=? and space=?", [project, space])
    }

    /// Les deux sens. Une suppression ne se propage pas ; deux versions modifiées sont toutes deux gardées.
    pub(crate) fn cloud_sync(&self, project: &str, space: &str) -> Result<Value> {
        let link = self.db.one("select folder from cloud_links where project=? and space=?", [project, space])?.ok_or_else(|| refused("Ce Space n'est relié à aucun dossier cloud"))?;
        let cloud = PathBuf::from(text(&link, "folder"));
        if !cloud.is_dir() {
            return Err(refused("Le dossier cloud est introuvable : l'application cloud est-elle lancée ?"));
        }
        let local = self.files().space_dir(project, space)?;
        let mut paths = BTreeSet::new();
        walk(&local, &local, &mut paths)?;
        walk(&cloud, &cloud, &mut paths)?;
        let (mut sent, mut received, mut conflicts) = (0, 0, 0);
        for path in &paths {
            let seen = self.db.one("select hash from cloud_seen where project=? and space=? and path=?", [project, space, path])?.map(|r| text(&r, "hash").to_string());
            let kept = match (read(&local, path)?, read(&cloud, path)?) {
                (Some(a), Some(b)) if a.1 == b.1 => a.1,
                (Some(a), Some(b)) if seen.as_deref() == Some(&a.1) => {
                    self.files().save(&local, path, &b.0)?;
                    received += 1;
                    b.1
                }
                (Some(a), Some(b)) => {
                    if seen.as_deref() != Some(&b.1) {
                        let dot = path.rfind('.').filter(|d| *d > path.rfind('/').map_or(0, |i| i + 1)).unwrap_or(path.len());
                        let copy = files::free_path(&local, &format!("{} (conflit cloud){}", &path[..dot], &path[dot..]))?;
                        self.files().save(&local, &copy, &b.0)?;
                        write(&cloud, &copy, &b.0)?;
                        conflicts += 1;
                    }
                    write(&cloud, path, &a.0)?;
                    sent += 1;
                    a.1
                }
                // Présent d'un seul côté et inchangé depuis la dernière fois : il a été supprimé de l'autre, on le laisse.
                (Some(a), None) if seen.as_deref() != Some(&a.1) => {
                    write(&cloud, path, &a.0)?;
                    sent += 1;
                    a.1
                }
                (None, Some(b)) if seen.as_deref() != Some(&b.1) => {
                    self.files().save(&local, path, &b.0)?;
                    received += 1;
                    b.1
                }
                _ => continue,
            };
            self.db.run("insert or replace into cloud_seen values(?,?,?,?)", [project, space, path, &kept])?;
        }
        self.db.run("update cloud_links set last_sync=? where project=? and space=?", [&now(), project, space])?;
        self.audit("cloud", &format!("synchronisation {project}/{space} : {sent} envoyés, {received} reçus, {conflicts} conflits"), true)?;
        Ok(json!({ "sent": sent, "received": received, "conflicts": conflicts }))
    }
}
