//! Relie un Space de code à un dépôt GitHub ou GitLab. Le dossier Git vit dans les données de
//! l'application : ni les agents ni un dépôt cloné ne peuvent toucher à sa configuration.

use crate::{error::{refused, Result}, App};
use base64::Engine;
use serde_json::{json, Value};
use std::{fs, path::{Path, PathBuf}, process::{Command, Stdio}};

/// Jamais envoyés, même s'ils sont dans le Space.
const EXCLUDED: &str = "SPACE.md\n.env\n.env.*\n!.env.example\n*.key\n*.pem\nnode_modules/\n";

pub(crate) struct Repo {
    pub dir: PathBuf,
    pub work: PathBuf,
    pub url: String,
    /// En-tête d'authentification et clé à masquer ; vide pour un dépôt public.
    pub auth: Option<(String, String)>,
}

impl Repo {
    fn git(&self, args: &[&str]) -> Result<String> {
        let mut command = Command::new("git");
        command.arg("--git-dir").arg(&self.dir).arg("--work-tree").arg(&self.work).arg("-c").arg({
            let mut hooks = std::ffi::OsString::from("core.hooksPath=");
            hooks.push(self.dir.join("sans-hooks"));
            hooks
        });
        command.args(["-c", "core.symlinks=false", "-c", "core.fsmonitor=false", "-c", "user.name=ADES", "-c", "user.email=ades@localhost"])
            .args(args).current_dir(&self.work).env_clear().stdin(Stdio::null());
        for key in ["PATH", "Path", "PATHEXT", "SystemRoot", "ComSpec", "TEMP", "TMP", "HOME", "USERPROFILE", "APPDATA", "LOCALAPPDATA", "HTTPS_PROXY", "SSL_CERT_FILE", "GIT_SSL_CAINFO"] {
            if let Some(v) = std::env::var_os(key) {
                command.env(key, v);
            }
        }
        command.env("GIT_TERMINAL_PROMPT", "0").env("GCM_INTERACTIVE", "never");
        // La clé passe par l'environnement : ni dans la ligne de commande, ni dans le dépôt.
        if let Some((header, _)) = &self.auth {
            let site: String = self.url.splitn(4, '/').take(3).collect::<Vec<_>>().join("/");
            command.env("GIT_CONFIG_COUNT", "1").env("GIT_CONFIG_KEY_0", format!("http.{site}/.extraheader")).env("GIT_CONFIG_VALUE_0", header);
        }
        #[cfg(windows)]
        std::os::windows::process::CommandExt::creation_flags(&mut command, 0x0800_0000);
        let out = command.output().map_err(|_| refused("Git n'est pas installé sur cette machine"))?;
        if out.status.success() {
            return Ok(String::from_utf8_lossy(&out.stdout).into_owned());
        }
        let mut why = String::from_utf8_lossy(&out.stderr).into_owned();
        if let Some((header, token)) = &self.auth {
            why = why.replace(token.as_str(), "••••").replace(header.as_str(), "••••");
        }
        Err(refused(format!("Git : {}", why.trim().chars().take(300).collect::<String>())))
    }

    /// Récupère le dépôt dans le Space. Un fichier déjà là et différent n'est jamais écrasé.
    pub(crate) fn connect(&self) -> Result<String> {
        if self.dir.exists() {
            fs::remove_dir_all(&self.dir)?;
        }
        fs::create_dir_all(&self.dir)?;
        self.git(&["init", "-q"])?;
        fs::create_dir_all(self.dir.join("info"))?;
        fs::write(self.dir.join("info/exclude"), EXCLUDED)?;
        let head = self.git(&["ls-remote", "--symref", &self.url, "HEAD"])?;
        let found = head.lines().find_map(|l| l.strip_prefix("ref: refs/heads/").and_then(|r| r.split_whitespace().next()));
        let branch = found.unwrap_or("main").to_string();
        checked(&branch)?;
        self.git(&["symbolic-ref", "HEAD", &format!("refs/heads/{branch}")])?;
        if found.is_some() {
            self.git(&["fetch", "-q", &self.url, &branch])?;
            self.git(&["reset", "-q", "FETCH_HEAD"])?;
            // Sans -f : git n'écrit que les fichiers absents du Space.
            let missing = self.git(&["ls-files", "--deleted", "-z"])?;
            for path in missing.split('\0').filter(|p| !p.is_empty()) {
                self.git(&["checkout-index", "-q", "--", path])?;
            }
        }
        Ok(branch)
    }

    /// Les branches du dépôt distant.
    pub(crate) fn branches(&self) -> Result<Vec<String>> {
        Ok(self.git(&["ls-remote", "--heads", &self.url])?.lines().filter_map(|l| l.split_once("refs/heads/").map(|(_, b)| b.to_string())).collect())
    }

    /// Passe sur une branche. Une branche nouvelle part de l'état actuel, changements compris. Pour une branche
    /// existante, rien n'est écrasé : des changements pas encore envoyés bloquent le passage.
    pub(crate) fn switch(&self, branch: &str, create: bool) -> Result<()> {
        checked(branch)?;
        let exists = self.branches()?.iter().any(|b| b == branch);
        let local = self.git(&["rev-parse", "--verify", "-q", &format!("refs/heads/{branch}")]).is_ok();
        if create {
            if exists || local {
                return Err(refused("Cette branche existe déjà"));
            }
            self.git(&["checkout", "-q", "-b", branch])?;
            return Ok(());
        }
        if !exists && !local {
            return Err(refused("Branche inconnue dans ce dépôt"));
        }
        if !self.git(&["status", "--porcelain", "--untracked-files=no"])?.trim().is_empty() {
            return Err(refused("Envoie d'abord tes changements, puis change de branche"));
        }
        if exists {
            self.git(&["fetch", "-q", &self.url, branch])?;
        }
        if local {
            self.git(&["checkout", "-q", branch])?;
            if exists {
                // Des commits pas encore partis restent sur la branche.
                let _ = self.git(&["merge", "-q", "--ff-only", "FETCH_HEAD"]);
            }
        } else {
            self.git(&["checkout", "-q", "-b", branch, "FETCH_HEAD"])?;
        }
        Ok(())
    }

    pub(crate) fn pull(&self, branch: &str) -> Result<()> {
        self.git(&["fetch", "-q", &self.url, branch])?;
        self.git(&["merge", "-q", "--ff-only", "FETCH_HEAD"])?;
        Ok(())
    }

    /// Un commit puis un envoi simple : jamais de push forcé.
    pub(crate) fn push(&self, branch: &str, message: &str) -> Result<bool> {
        self.git(&["add", "-A"])?;
        let changed = !self.git(&["status", "--porcelain", "--untracked-files=no"])?.trim().is_empty();
        if changed {
            self.git(&["commit", "-q", "-m", message])?;
        }
        self.git(&["push", "-q", &self.url, &format!("HEAD:refs/heads/{branch}")])?;
        Ok(changed)
    }
}

fn checked(branch: &str) -> Result<()> {
    let sound = !branch.is_empty() && branch.len() <= 200 && !branch.starts_with(['-', '/', '.']) && !branch.ends_with(['/', '.'])
        && !branch.contains("..") && !branch.contains("//") && branch.chars().all(|c| c.is_alphanumeric() || "-_./".contains(c));
    if sound { Ok(()) } else { Err(refused("Nom de branche refusé")) }
}

fn site(provider: &str) -> Result<(&'static str, &'static str, &'static str)> {
    match provider {
        "github" => Ok(("https://github.com", "x-access-token", "GITHUB_TOKEN")),
        "gitlab" => Ok(("https://gitlab.com", "oauth2", "GITLAB_TOKEN")),
        _ => Err(refused("Choisis GitHub ou GitLab")),
    }
}

/// Accepte « compte/depot » ou l'adresse complète copiée du navigateur.
pub(crate) fn repo_name(provider: &str, typed: &str) -> Result<String> {
    let (base, _, _) = site(provider)?;
    let typed = typed.trim();
    let name = typed.strip_prefix(base).unwrap_or(typed).trim_matches('/');
    let name = name.strip_suffix(".git").unwrap_or(name);
    let parts: Vec<&str> = name.split('/').collect();
    let sound = |p: &&str| !p.is_empty() && !p.starts_with(['-', '.']) && p.chars().all(|c| c.is_ascii_alphanumeric() || "-_.".contains(c));
    if parts.len() < 2 || (provider == "github" && parts.len() != 2) || name.len() > 200 || !parts.iter().all(sound) {
        return Err(refused("Écris le dépôt sous la forme compte/depot"));
    }
    Ok(name.to_string())
}

impl App {
    fn git_files(&self, project: &str, space: &str) -> (PathBuf, PathBuf) {
        let base = self.data.join("git");
        (base.join(format!("{project}--{space}")), base.join(format!("{project}--{space}.json")))
    }

    fn linked(&self, record: &Path) -> Option<Value> {
        serde_json::from_str(&fs::read_to_string(record).ok()?).ok()
    }

    fn git_repo(&self, project: &str, space: &str, provider: &str, name: &str) -> Result<Repo> {
        let (base, user, key) = site(provider)?;
        let auth = self.space_secret(project, space, key).ok().filter(|t| !t.is_empty()).map(|token| {
            (format!("AUTHORIZATION: basic {}", base64::engine::general_purpose::STANDARD.encode(format!("{user}:{token}"))), token)
        });
        Ok(Repo { dir: self.git_files(project, space).0, work: self.files().space_dir(project, space)?, url: format!("{base}/{name}.git"), auth })
    }

    pub fn git_status(&self, project: &str, space: &str) -> Result<Value> {
        self.files().space_dir(project, space)?; // refuse un identifiant inventé
        let has = |key| self.space_secret(project, space, key).is_ok_and(|t| !t.is_empty());
        Ok(json!({ "linked": self.linked(&self.git_files(project, space).1), "tokens": { "github": has("GITHUB_TOKEN"), "gitlab": has("GITLAB_TOKEN") } }))
    }

    pub fn git_connect(&self, project: &str, space: &str, provider: &str, repo: &str, token: &str) -> Result<Value> {
        let (_, _, key) = site(provider)?;
        let name = repo_name(provider, repo)?;
        self.files().space_dir(project, space)?;
        if !token.trim().is_empty() {
            self.vault()?.put(key, token.trim(), Some(project))?;
        }
        let repo = self.git_repo(project, space, provider, &name)?;
        let done = repo.connect();
        self.audit(key, &format!("git clone {provider}:{name}"), done.is_ok())?;
        let branch = done?;
        fs::write(self.git_files(project, space).1, json!({ "provider": provider, "repo": name, "branch": branch }).to_string())?;
        self.git_status(project, space)
    }

    /// Le dépôt relié à ce Space : (objet Git, fiche).
    fn linked_repo(&self, project: &str, space: &str) -> Result<(Repo, Value)> {
        let linked = self.linked(&self.git_files(project, space).1).ok_or_else(|| refused("Aucun dépôt relié à ce Space"))?;
        let field = |k: &str| linked[k].as_str().unwrap_or_default().to_string();
        Ok((self.git_repo(project, space, &field("provider"), &field("repo"))?, linked))
    }

    pub fn git_branches(&self, project: &str, space: &str) -> Result<Value> {
        Ok(json!({ "branches": self.linked_repo(project, space)?.0.branches()? }))
    }

    pub fn git_switch(&self, project: &str, space: &str, branch: &str, create: bool) -> Result<Value> {
        let (repo, mut linked) = self.linked_repo(project, space)?;
        let branch = branch.trim();
        repo.switch(branch, create)?;
        linked["branch"] = json!(branch);
        fs::write(self.git_files(project, space).1, linked.to_string())?;
        self.git_status(project, space)
    }

    pub fn git_sync(&self, project: &str, space: &str, send: bool, message: &str) -> Result<Value> {
        let record = self.git_files(project, space).1;
        let linked = self.linked(&record).ok_or_else(|| refused("Aucun dépôt relié à ce Space"))?;
        let field = |k: &str| linked[k].as_str().unwrap_or_default();
        let (provider, name, branch) = (field("provider"), field("repo"), field("branch"));
        let repo = self.git_repo(project, space, provider, name)?;
        let (_, _, key) = site(provider)?;
        let message = if message.trim().is_empty() { "Mise à jour depuis ADÈS" } else { message.trim() };
        let done = if send { repo.push(branch, message).map(|changed| if changed { "Envoyé" } else { "Rien de nouveau à envoyer" }) } else { repo.pull(branch).map(|()| "À jour") };
        self.audit(key, &format!("git {} {provider}:{name}", if send { "push" } else { "pull" }), done.is_ok())?;
        Ok(json!({ "message": done? }))
    }
}
