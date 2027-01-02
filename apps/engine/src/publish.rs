//! La mise en ligne d'un site : code sur GitHub, site sur Vercel, API sur Render. Portage de `human.py`.
//! Seule la personne la déclenche. Ne part que ce qui est validé ; les clés restent dans le Vault.

use crate::{db::{int, now, text}, error::{refused, Error, Result}, files, App};
use base64::Engine as _;
use rusqlite::params;
use serde_json::{json, Value};
use sha2::{Digest, Sha256};
use std::{collections::BTreeMap, fs, path::Path, process::{Command, Stdio}, time::Duration};

fn why(e: Error) -> String {
    match e {
        Error::Refused(m) | Error::NotFound(m) | Error::Forbidden(m) => m,
        Error::Missing => "Fichier introuvable".into(),
    }
}

fn step(name: &str, ok: bool, kind: &str, detail: impl Into<String>) -> Value {
    json!({ "name": name, "ok": ok, "kind": kind, "detail": detail.into() })
}

/// Un appel à un service : (réussi, code, corps).
fn call(request: reqwest::blocking::RequestBuilder, token: &str) -> Result<(bool, u16, Value)> {
    let res = request.bearer_auth(token).header("user-agent", "ades").send().map_err(|_| refused("Service injoignable"))?;
    let status = res.status();
    Ok((status.is_success(), status.as_u16(), res.json().unwrap_or_default()))
}

/// Le dossier du Vault des clés d'un seul Space.
pub(crate) fn space_scope(project: &str, space: &str) -> String {
    format!("{project}--{space}")
}

fn client() -> Result<reqwest::blocking::Client> {
    reqwest::blocking::Client::builder().timeout(Duration::from_secs(60)).build().map_err(|_| refused("Connexion impossible"))
}

impl App {
    /// La clé du Space passe avant celle du projet, puis celle du compte.
    pub(crate) fn space_secret(&self, project: &str, space: &str, key: &str) -> Result<String> {
        match self.vault()?.get(key, Some(&space_scope(project, space)))? {
            Some(v) if !v.is_empty() => Ok(v),
            _ => self.project_secret(project, key),
        }
    }

    /// La clé du projet passe avant celle du compte.
    pub(crate) fn project_secret(&self, project: &str, key: &str) -> Result<String> {
        match self.vault()?.get(key, Some(project))? {
            Some(v) if !v.is_empty() => Ok(v),
            _ => self.server_secret(key),
        }
    }

    pub(crate) fn audit(&self, keys: &str, command: &str, ok: bool) -> Result<()> {
        let command: String = command.chars().take(4000).collect();
        self.db.run("insert into audit(ts,agent,keys,command,code) values(?,?,?,?,?)", params![now(), "Toi", keys, command, i64::from(!ok)])
    }

    /// Déploie des fichiers sur Vercel et attend le résultat.
    pub(crate) fn vercel_deploy(&self, project: &str, name: &str, files: Vec<Value>, settings: Value) -> Result<Value> {
        let token = self.project_secret(project, "VERCEL_API_TOKEN")?;
        let client = client()?;
        let (_, _, teams) = call(client.get("https://api.vercel.com/v2/teams"), &token)?;
        let team: Vec<(&str, String)> = teams["teams"][0]["id"].as_str().map(|id| vec![("teamId", id.to_string())]).unwrap_or_default();
        let (ok, status, d) = call(client.post("https://api.vercel.com/v13/deployments").query(&team).query(&[("skipAutoDetectionConfirmation", "1")])
            .json(&json!({ "name": name, "files": files, "target": "production", "projectSettings": settings })), &token)?;
        self.audit("VERCEL_API_TOKEN", &format!("vercel deploy {name}"), ok)?;
        if !ok {
            let reason = d["error"]["message"].as_str().map_or_else(|| format!("refusé ({status})"), str::to_string);
            return Ok(step("Vercel", false, "site", reason));
        }
        let (mut state, mut alias) = (d["readyState"].clone(), d["alias"].clone());
        for _ in 0..30 {
            if state == "READY" || state == "ERROR" {
                break;
            }
            std::thread::sleep(Duration::from_secs(3));
            let (_, _, s) = call(client.get(format!("https://api.vercel.com/v13/deployments/{}", d["id"].as_str().unwrap_or_default())).query(&team), &token)?;
            state = s["readyState"].clone();
            if s["alias"].as_array().is_some_and(|a| !a.is_empty()) {
                alias = s["alias"].clone();
            }
        }
        let short: Vec<&str> = alias.as_array().into_iter().flatten().filter_map(Value::as_str).filter(|a| a.ends_with(".vercel.app")).collect();
        let host = short.iter().find(|a| **a == format!("{name}.vercel.app")).or_else(|| short.iter().find(|a| !a.contains("-projects"))).or(short.first())
            .copied().unwrap_or_else(|| d["url"].as_str().unwrap_or_default());
        let (_, _, domains) = call(client.get(format!("https://api.vercel.com/v9/projects/{name}/domains")).query(&team), &token)?;
        let public = domains["domains"].as_array().into_iter().flatten().filter_map(|x| x["name"].as_str()).find(|n| !n.contains("-projects")).unwrap_or(host);
        let ready = state == "READY";
        let detail = if ready { "en ligne".into() } else { format!("état : {}", state.as_str().unwrap_or("inconnu")) };
        let mut out = step("Site (Vercel)", ready, "site", detail);
        out["url"] = format!("https://{public}").into();
        Ok(out)
    }

    /// Chaque fichier dans sa version validée, identique à ce qui est sur le disque. Un seul brouillon, et rien ne part.
    pub(crate) fn approved_files(&self, project: &str, space: &str) -> Result<BTreeMap<String, Vec<u8>>> {
        let folder = self.files().space_dir(project, space)?;
        let store = self.store(project, space);
        let (mut out, mut drafts) = (BTreeMap::new(), Vec::new());
        for e in files::listing(&folder)? {
            if e["folder"] == true {
                continue;
            }
            let path = e["path"].as_str().unwrap_or_default().to_string();
            if !crate::artefacts::tracked(&path) {
                if path == "SPACE.md" || path.rsplit('/').next() == Some(".gitignore") {
                    out.insert(path.clone(), fs::read(folder.join(&path))?);
                }
                continue; // les autres fichiers cachés ne sont jamais publiés
            }
            let data = fs::read(folder.join(&path))?;
            let a = store.adopt(&path, &files::inside(&folder, &path)?)?;
            let valid = match a.filter(|a| int(a, "stable_version") > 0) {
                Some(a) => self.content_of(text(&a, "id"), int(&a, "stable_version"))? == data,
                None => false,
            };
            if valid {
                out.insert(path, data);
            } else {
                drafts.push(path);
            }
        }
        if !drafts.is_empty() {
            return Err(refused(format!("Publication refusée, à valider d'abord ({}) : {}", drafts.len(), drafts.iter().take(20).cloned().collect::<Vec<_>>().join(", "))));
        }
        if !out.keys().any(|p| p != "SPACE.md") {
            return Err(refused("Publication refusée : aucun fichier validé à publier"));
        }
        Ok(out)
    }

    /// Un commit au-dessus de la branche distante. Jamais de push forcé : l'historique reste.
    fn github(&self, project: &str, folder: &Path, name: &str) -> Result<Value> {
        let (token, owner) = (self.project_secret(project, "GITHUB_TOKEN")?, self.project_secret(project, "GITHUB_OWNER")?);
        let client = client()?;
        let (_, _, me) = call(client.get("https://api.github.com/user"), &token)?;
        let create = if me["login"] == owner.as_str() { "https://api.github.com/user/repos".to_string() } else { format!("https://api.github.com/orgs/{}/repos", crate::knowledge::quote(&owner)) };
        let (ok, status, _) = call(client.post(create).json(&json!({ "name": name, "private": true, "description": "Créé par ADES SYSTEM" })), &token)?;
        if !ok && status != 422 {
            return Ok(step("GitHub", false, "code", format!("création du dépôt refusée ({status})")));
        }
        let header = format!("AUTHORIZATION: basic {}", base64::engine::general_purpose::STANDARD.encode(format!("x-access-token:{token}")));
        let url = format!("https://github.com/{owner}/{name}.git");
        let git = |args: &[&str]| -> std::result::Result<(), String> {
            let mut command = Command::new("git");
            command.arg("-C").arg(folder).args(["-c", "user.name=ADES", "-c", "user.email=ades@localhost"]).args(args)
                .env_clear().stdin(Stdio::null()).stdout(Stdio::null());
            for key in ["PATH", "Path", "PATHEXT", "SystemRoot", "ComSpec", "TEMP", "TMP", "HOME", "USERPROFILE", "APPDATA", "HTTPS_PROXY", "SSL_CERT_FILE", "GIT_SSL_CAINFO"] {
                if let Some(v) = std::env::var_os(key) {
                    command.env(key, v);
                }
            }
            // La clé passe par l'environnement : ni dans la ligne de commande, ni dans le dépôt.
            command.env("GIT_TERMINAL_PROMPT", "0").env("GIT_CONFIG_COUNT", "1").env("GIT_CONFIG_KEY_0", "http.https://github.com/.extraheader").env("GIT_CONFIG_VALUE_0", &header);
            #[cfg(windows)]
            std::os::windows::process::CommandExt::creation_flags(&mut command, 0x0800_0000);
            let out = command.output().map_err(|_| "Git n'est pas installé sur cette machine".to_string())?;
            if out.status.success() {
                return Ok(());
            }
            Err(String::from_utf8_lossy(&out.stderr).replace(token.as_str(), "••••").replace(&header, "••••").chars().take(300).collect())
        };
        let push = || -> std::result::Result<(), String> {
            git(&["init", "-q", "-b", "main"])?;
            if git(&["fetch", "-q", "--depth", "1", &url, "main"]).is_ok() {
                git(&["reset", "-q", "--soft", "FETCH_HEAD"])?; // un dépôt vide n'a rien à reprendre
            }
            git(&["add", "-A"])?;
            let _ = git(&["commit", "-q", "-m", "Publication par ADES SYSTEM"]); // rien à valider
            git(&["push", "-q", &url, "HEAD:main"])
        };
        let pushed = push();
        self.audit("GITHUB_TOKEN", &format!("git push {owner}/{name}"), pushed.is_ok())?;
        Ok(match pushed {
            Ok(()) => json!({ "name": "GitHub", "ok": true, "kind": "code", "detail": "code poussé sur main", "url": format!("https://github.com/{owner}/{name}"), "repo": format!("{owner}/{name}") }),
            Err(e) => step("GitHub", false, "code", e),
        })
    }

    fn render_com(&self, project: &str, name: &str, repo: Option<&str>) -> Result<Value> {
        let Some(repo) = repo else { return Ok(step("API (Render)", false, "mon", "il faut d'abord le dépôt GitHub")) };
        let (token, owner) = (self.project_secret(project, "RENDER_API_KEY")?, self.project_secret(project, "RENDER_OWNER_ID")?);
        let client = client()?;
        let service = format!("{name}-api");
        let (_, _, found) = call(client.get("https://api.render.com/v1/services").query(&[("name", service.as_str()), ("limit", "1")]), &token)?;
        let mut svc = found[0]["service"].clone();
        if svc.is_null() {
            let body = json!({ "type": "web_service", "name": service, "ownerId": owner, "repo": format!("https://github.com/{repo}"), "branch": "main", "rootDir": "api", "autoDeploy": "yes",
                "serviceDetails": { "runtime": "node", "plan": "free", "region": "frankfurt", "envSpecificDetails": { "buildCommand": "npm install", "startCommand": "node server.js" } } });
            let (ok, status, answer) = call(client.post("https://api.render.com/v1/services").json(&body), &token)?;
            self.audit("RENDER_API_KEY", &format!("render create {service}"), ok)?;
            if !ok {
                return Ok(step("API (Render)", false, "mon", answer["message"].as_str().map_or_else(|| format!("refusé ({status})"), str::to_string)));
            }
            svc = answer["service"].clone();
        } else {
            let (ok, _, _) = call(client.post(format!("https://api.render.com/v1/services/{}/deploys", svc["id"].as_str().unwrap_or_default())).json(&json!({})), &token)?;
            self.audit("RENDER_API_KEY", &format!("render deploy {service}"), ok)?;
        }
        let mut out = step("API (Render)", true, "mon", "déploiement lancé (2 à 5 minutes)");
        out["url"] = svc["serviceDetails"]["url"].as_str().map_or_else(|| format!("https://{service}.onrender.com"), str::to_string).into();
        Ok(out)
    }

    /// Met en ligne le Space de code : une copie des versions validées, jamais le dossier de travail.
    pub fn publish_site(&self, project: &str, project_name: &str) -> Result<Vec<Value>> {
        let approved = self.approved_files(project, "coding")?;
        let name = crate::one::slug(project_name);
        let proof: serde_json::Map<String, Value> = approved.iter().map(|(p, d)| {
            let hash: String = Sha256::digest(d).iter().map(|b| format!("{b:02x}")).collect();
            (p.clone(), hash[..12].into())
        }).collect();
        self.audit("", &format!("publication {name} : {}", Value::from(proof)), true)?;
        let mut unique = [0u8; 8];
        getrandom::fill(&mut unique).map_err(|_| refused("Erreur interne"))?;
        let folder = std::env::temp_dir().join(format!("ades-pub-{:x}", u64::from_le_bytes(unique)));
        let run = || -> Result<Vec<Value>> {
            for (path, data) in &approved {
                let full = folder.join(path);
                if let Some(parent) = full.parent() {
                    fs::create_dir_all(parent)?;
                }
                fs::write(full, data)?;
            }
            let safely = |label: &str, kind: &str, out: Result<Value>| out.unwrap_or_else(|e| step(label, false, kind, why(e).chars().take(300).collect::<String>()));
            let mut steps = vec![safely("GitHub", "code", self.github(project, &folder, &name))];
            let hidden = regex::Regex::new(r"^(api/|SPACE\.md$|\.git)").expect("expression fixe");
            let site: Vec<Value> = approved.iter().filter(|(p, _)| !hidden.is_match(p)).map(|(p, d)| json!({ "file": p, "data": String::from_utf8_lossy(d) })).collect();
            steps.push(safely("Site (Vercel)", "site", self.vercel_deploy(project, &name, site, json!({ "framework": null }))));
            if folder.join("api").join("server.js").exists() {
                let repo = steps[0]["repo"].as_str().map(str::to_string);
                steps.push(safely("API (Render)", "mon", self.render_com(project, &name, repo.as_deref())));
            }
            Ok(steps)
        };
        let out = run();
        let _ = fs::remove_dir_all(&folder);
        out
    }
}
