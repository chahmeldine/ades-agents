//! Relie un Space de code à un dépôt GitHub ou GitLab. Le dossier Git vit dans les données de
//! l'application : ni les agents ni un dépôt cloné ne peuvent toucher à sa configuration.

use crate::{error::{refused, Result}, App};
use base64::Engine;
use serde_json::{json, Value};
use std::{fs, path::{Path, PathBuf}, process::{Command, Stdio}};

/// Jamais envoyés, même s'ils sont dans le Space.
const EXCLUDED: &str = "SPACE.md\n.env\n.env.*\n!.env.example\n*.key\n*.pem\nnode_modules/\n";

/// Le début du nom des branches de mission : les agents n'écrivent jamais sur une autre.
const MISSION: &str = "acrom/";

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
            self.mark_sent(&branch, "FETCH_HEAD");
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
            return self.fork(branch);
        }
        if !exists && !local {
            return Err(refused("Branche inconnue dans ce dépôt"));
        }
        // Un fichier nouveau compte aussi : il suivrait vers l'autre branche et y serait envoyé.
        if self.dirty()? {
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
        if exists {
            self.mark_sent(branch, "FETCH_HEAD");
        }
        Ok(())
    }

    /// Retient ce que le dépôt distant a déjà reçu pour une branche : c'est le point de comparaison de `pending`.
    fn mark_sent(&self, branch: &str, at: &str) {
        let _ = self.git(&["update-ref", &format!("refs/ades/envoye/{branch}"), at]);
    }

    pub(crate) fn current(&self) -> Result<String> {
        Ok(self.git(&["symbolic-ref", "--short", "HEAD"])?.trim().to_string())
    }

    /// Une branche nouvelle, depuis l'état actuel du Space, changements compris.
    fn fork(&self, branch: &str) -> Result<()> {
        let from = format!("refs/ades/envoye/{}", self.current()?);
        self.git(&["checkout", "-q", "-b", branch])?;
        self.mark_sent(branch, &from);
        Ok(())
    }

    /// Des fichiers pas encore enregistrés sur la branche.
    fn dirty(&self) -> Result<bool> {
        Ok(!self.git(&["status", "--porcelain", "--untracked-files=all"])?.trim().is_empty())
    }

    /// Combien de fichiers du Space le dépôt distant n'a pas encore, enregistrés sur la branche ou non.
    /// Ne demande rien au service distant.
    pub(crate) fn pending(&self) -> Result<usize> {
        let sent = format!("refs/ades/envoye/{}", self.current()?);
        if self.git(&["rev-parse", "--verify", "-q", &sent]).is_err() {
            return Ok(self.git(&["status", "--porcelain", "--untracked-files=all"])?.lines().count());
        }
        let count = |args: &[&str]| self.git(args).map(|out| out.lines().count());
        Ok(count(&["diff", "--name-only", &sent])? + count(&["ls-files", "--others", "--exclude-standard"])?)
    }

    /// Combien de commits sur la branche courante, et les cinq derniers. Un dépôt encore vide n'en a aucun.
    pub(crate) fn commits(&self) -> (usize, Vec<Value>) {
        let count = self.git(&["rev-list", "--count", "HEAD"]).ok().and_then(|n| n.trim().parse().ok()).unwrap_or(0);
        let last = self.git(&["log", "-5", "--format=%h%x1f%s%x1f%an%x1f%ct"]).unwrap_or_default();
        (count, last.lines().filter_map(|l| {
            let p: Vec<&str> = l.split('\u{1f}').collect();
            (p.len() == 4).then(|| json!({ "id": p[0], "text": p[1], "by": p[2], "at": p[3].parse::<i64>().unwrap_or(0) * 1000 }))
        }).collect())
    }

    /// Enregistre l'état du Space sur la branche courante, sans rien envoyer.
    pub(crate) fn commit(&self, message: &str) -> Result<()> {
        if self.dirty()? {
            self.git(&["add", "-A"])?;
            self.git(&["commit", "-q", "-m", message])?;
        }
        Ok(())
    }

    /// Met le Space sur la branche d'une mission, sans réseau. Rend vrai si elle vient d'être créée.
    pub(crate) fn mission(&self, branch: &str) -> Result<bool> {
        checked(branch)?;
        let current = self.current()?;
        if current == branch {
            return Ok(false);
        }
        // Le travail d'une autre mission reste sur sa branche à elle.
        if current.starts_with(MISSION) {
            self.commit("Travail en cours")?;
        }
        if self.git(&["rev-parse", "--verify", "-q", &format!("refs/heads/{branch}")]).is_err() {
            self.fork(branch)?;
            return Ok(true);
        }
        if self.dirty()? {
            return Err(refused(format!("Cette mission travaille sur la branche {branch}, mais des changements ne sont pas envoyés sur {current}. Envoie-les, puis relance")));
        }
        self.git(&["checkout", "-q", branch])?;
        Ok(false)
    }

    pub(crate) fn pull(&self, branch: &str) -> Result<()> {
        self.git(&["fetch", "-q", &self.url, branch])?;
        self.git(&["merge", "-q", "--ff-only", "FETCH_HEAD"])?;
        self.mark_sent(branch, "FETCH_HEAD");
        Ok(())
    }

    /// Un commit puis un envoi simple : jamais de push forcé.
    pub(crate) fn push(&self, branch: &str, message: &str) -> Result<bool> {
        let changed = self.pending()? > 0;
        self.commit(message)?;
        self.git(&["push", "-q", &self.url, &format!("HEAD:refs/heads/{branch}")])?;
        self.mark_sent(branch, "HEAD");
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
        let repo = self.linked_repo(project, space).ok().map(|(repo, _)| repo);
        let pending = repo.as_ref().and_then(|r| r.pending().ok()).unwrap_or(0);
        let (commits, recent) = repo.map(|r| r.commits()).unwrap_or_default();
        Ok(json!({ "linked": self.linked(&self.git_files(project, space).1), "pending": pending, "commits": commits, "recent": recent, "tokens": { "github": has("GITHUB_TOKEN"), "gitlab": has("GITLAB_TOKEN") } }))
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

    /// La branche d'une mission, créée juste avant que FOURTH écrive. Rien si aucun dépôt n'est relié.
    /// Rend le nom de la branche et celle d'où elle part, si elle vient d'être créée.
    pub(crate) fn mission_branch(&self, project: &str, space: &str, mission: &str) -> Result<Option<(String, Option<String>)>> {
        let Ok((repo, mut linked)) = self.linked_repo(project, space) else { return Ok(None) };
        let current = repo.current()?;
        // Deux missions en même temps partagent les mêmes fichiers, donc la même branche.
        if linked["mission"].as_str().is_some_and(|m| m != mission) && self.code_busy(&linked)? && current.starts_with(MISSION) {
            return Ok(Some((current, None)));
        }
        let branch = format!("{MISSION}{mission}");
        let created = repo.mission(&branch)?;
        linked["branch"] = json!(branch);
        linked["mission"] = json!(mission);
        fs::write(self.git_files(project, space).1, linked.to_string())?;
        Ok(Some((branch, created.then_some(current))))
    }

    /// La mission est finie : son travail est enregistré sur sa branche. L'envoi reste à la personne.
    pub(crate) fn mission_commit(&self, project: &str, space: &str, branch: &str, message: &str) -> Result<()> {
        let (repo, _) = self.linked_repo(project, space)?;
        if repo.current()? == branch { repo.commit(message) } else { Ok(()) }
    }

    fn code_busy(&self, linked: &Value) -> Result<bool> {
        let Some(mission) = linked["mission"].as_str() else { return Ok(false) };
        Ok(self.db.one("select 1 from missions where id=? and status='doing'", [mission])?.is_some())
    }

    /// Changer de branche, récupérer ou envoyer pendant qu'un agent écrit mélangerait les deux.
    fn code_free(&self, linked: &Value) -> Result<()> {
        if self.code_busy(linked)? { Err(refused("THREE travaille sur ce code. Attends la fin de sa mission")) } else { Ok(()) }
    }

    /// Ce que THREE et FOURTH savent de l'endroit où vit le code : la même chose que l'écran.
    pub(crate) fn code_place(&self, project: &str, space: &str) -> String {
        let Some(l) = self.linked(&self.git_files(project, space).1) else {
            return "\nLe code est dans le dossier du Space, sur la machine d'ADES SYSTEM ; aucun dépôt n'est relié.".into();
        };
        let field = |k: &str| l[k].as_str().unwrap_or_default();
        format!("\nLe code est dans le dossier du Space, sur la machine d'ADES SYSTEM, relié au dépôt {} « {} », branche actuelle « {} ». Chaque mission de THREE a sa branche « acrom/… » : THREE l'ouvre en confiant le travail à FOURTH, et le travail y est enregistré à la fin, les deux automatiquement. C'est la personne qui les envoie au dépôt avec « Envoyer ». N'affirme jamais que c'est envoyé, et ne change pas de branche toi-même.", field("provider"), field("repo"), field("branch"))
    }

    pub fn git_branches(&self, project: &str, space: &str) -> Result<Value> {
        let repo = self.linked_repo(project, space)?.0;
        let mut all = repo.branches()?;
        // Une branche de mission pas encore envoyée n'existe que sur cette machine.
        for local in repo.git(&["for-each-ref", "--format=%(refname:lstrip=2)", "refs/heads"])?.lines() {
            if !all.iter().any(|b| b == local) {
                all.push(local.to_string());
            }
        }
        Ok(json!({ "branches": all }))
    }

    pub fn git_switch(&self, project: &str, space: &str, branch: &str, create: bool) -> Result<Value> {
        let (repo, mut linked) = self.linked_repo(project, space)?;
        self.code_free(&linked)?;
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
        self.code_free(&linked)?;
        let (provider, name, branch) = (field("provider"), field("repo"), field("branch"));
        let repo = self.git_repo(project, space, provider, name)?;
        let (_, _, key) = site(provider)?;
        let message = if message.trim().is_empty() { "Mise à jour depuis ADES SYSTEM" } else { message.trim() };
        let done = if send { repo.push(branch, message).map(|changed| if changed { "Envoyé" } else { "Rien de nouveau à envoyer" }) } else { repo.pull(branch).map(|()| "À jour") };
        self.audit(key, &format!("git {} {provider}:{name}", if send { "push" } else { "pull" }), done.is_ok())?;
        Ok(json!({ "message": done? }))
    }
}
