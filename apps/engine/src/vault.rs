//! Le Vault : le coffre chiffré local, le compte Infisical de la personne, ou OpenBao. Portage de `vault.py`.
//!
//! Les clés valables partout sont à la racine ; chaque projet a son dossier. Aucune valeur ne sort d'ici vers
//! un agent, la base, un journal ou le navigateur. Le chiffrement vient d'une bibliothèque, jamais d'ici.

use crate::{error::{refused, Result}, App};
use aes_gcm::{aead::Aead, Aes256Gcm, KeyInit, Nonce};
use serde_json::{json, Map, Value};
use std::{fs, path::{Path, PathBuf}, sync::{Arc, Mutex}, time::{Duration, Instant}};

/// Écrit un fichier lisible par la personne seule.
fn write_private(file: &Path, bytes: &[u8]) -> Result<()> {
    if let Some(dir) = file.parent() {
        fs::create_dir_all(dir)?;
    }
    fs::write(file, bytes)?;
    #[cfg(unix)]
    fs::set_permissions(file, std::os::unix::fs::PermissionsExt::from_mode(0o600))?;
    Ok(())
}

/// Le fichier garde le format du moteur Python : AES-256-GCM, iv 12, tag 16, puis le chiffré.
pub struct Local(PathBuf);

impl Local {
    fn cipher(&self) -> Result<Aes256Gcm> {
        let file = self.0.join("vault.key");
        if !file.exists() {
            let mut key = [0u8; 32];
            getrandom::fill(&mut key).map_err(|_| refused("Impossible de créer la clé du coffre"))?;
            write_private(&file, &key)?;
        }
        Aes256Gcm::new_from_slice(&fs::read(file)?).map_err(|_| refused("Clé du coffre illisible"))
    }

    fn load(&self) -> Result<Map<String, Value>> {
        let file = self.0.join("vault.enc");
        if !file.exists() {
            return Ok(Map::new());
        }
        let b = fs::read(file)?;
        let unreadable = || refused("Coffre local illisible");
        if b.len() < 28 {
            return Err(unreadable());
        }
        let sealed = [&b[28..], &b[12..28]].concat();
        let plain = self.cipher()?.decrypt(Nonce::from_slice(&b[..12]), sealed.as_ref()).map_err(|_| unreadable())?;
        serde_json::from_slice(&plain).map_err(|_| unreadable())
    }

    fn slot(project: Option<&str>) -> String {
        project.map_or_else(|| "/global".into(), |p| format!("/projet/{p}"))
    }

    fn put(&self, key: &str, value: &str, project: Option<&str>) -> Result<()> {
        let mut data = self.load()?;
        let slot = data.entry(Local::slot(project)).or_insert_with(|| json!({}));
        slot[key] = value.into();
        let mut iv = [0u8; 12];
        getrandom::fill(&mut iv).map_err(|_| refused("Aléa indisponible"))?;
        let out = self.cipher()?.encrypt(Nonce::from_slice(&iv), serde_json::to_vec(&data).map_err(|e| refused(e.to_string()))?.as_ref()).map_err(|_| refused("Chiffrement impossible"))?;
        let (body, tag) = out.split_at(out.len() - 16);
        write_private(&self.0.join("vault.enc"), &[&iv[..], tag, body].concat())
    }
}

fn safe(project: &str) -> String {
    project.chars().map(|c| if c.is_ascii_alphanumeric() || "_-".contains(c) { c } else { '-' }).collect()
}

fn client() -> Result<reqwest::blocking::Client> {
    reqwest::blocking::Client::builder().timeout(Duration::from_secs(20)).build().map_err(|e| refused(e.to_string()))
}

fn sent(request: reqwest::blocking::RequestBuilder, who: &str) -> Result<(u16, Value)> {
    let response = request.send().map_err(|_| refused(format!("{who} : injoignable")))?;
    let status = response.status().as_u16();
    Ok((status, response.json().unwrap_or_default()))
}

pub struct Infisical {
    site: String,
    id: String,
    secret: String,
    project: String,
    env: String,
    token: Mutex<Option<(String, Instant)>>,
}

impl Infisical {
    fn new(site: &str, id: &str, secret: &str, project: &str, env: &str) -> Infisical {
        Infisical { site: site.trim_end_matches('/').into(), id: id.into(), secret: secret.into(), project: project.into(), env: env.into(), token: Mutex::default() }
    }

    fn token(&self) -> Result<String> {
        let mut held = self.token.lock().unwrap_or_else(|e| e.into_inner());
        if let Some((token, until)) = held.as_ref() {
            if Instant::now() < *until {
                return Ok(token.clone());
            }
        }
        let request = client()?.post(format!("{}/api/v1/auth/universal-auth/login", self.site)).json(&json!({ "clientId": self.id, "clientSecret": self.secret }));
        let (status, body) = sent(request, "Infisical")?;
        let token = body["accessToken"].as_str().filter(|_| status == 200).ok_or_else(|| refused(format!("Infisical : connexion refusée ({status})")))?.to_string();
        let life = body["expiresIn"].as_u64().unwrap_or(60).saturating_sub(60);
        *held = Some((token.clone(), Instant::now() + Duration::from_secs(life)));
        Ok(token)
    }

    fn call(&self, method: reqwest::Method, path: &str, query: &[(&str, &str)], body: Option<&Value>) -> Result<(u16, Value)> {
        let mut request = client()?.request(method, format!("{}{path}", self.site)).bearer_auth(self.token()?).query(query);
        if let Some(body) = body {
            request = request.json(body);
        }
        sent(request, "Infisical")
    }

    fn folders(&self) -> Result<Vec<String>> {
        let (status, body) = self.call(reqwest::Method::GET, "/api/v1/folders", &[("workspaceId", &self.project), ("environment", &self.env), ("path", "/")], None)?;
        if status != 200 {
            return Err(refused(format!("Infisical : dossiers illisibles ({status})")));
        }
        Ok(body["folders"].as_array().into_iter().flatten().filter_map(|f| f["name"].as_str().map(str::to_string)).collect())
    }

    /// Le dossier d'un projet : « nom-du-projet--identifiant », lisible dans Infisical.
    fn path(&self, project: Option<&str>, create_as: Option<&str>) -> Result<Option<String>> {
        let Some(project) = project else { return Ok(Some("/".into())) };
        let safe = safe(project);
        if let Some(found) = self.folders()?.into_iter().find(|n| *n == safe || n.ends_with(&format!("--{safe}"))) {
            return Ok(Some(format!("/{found}")));
        }
        let Some(name) = create_as else { return Ok(None) };
        let body = json!({ "workspaceId": self.project, "environment": self.env, "path": "/", "name": name });
        let (status, _) = self.call(reqwest::Method::POST, "/api/v1/folders", &[], Some(&body))?;
        if status >= 300 {
            return Err(refused(format!("Infisical : dossier du projet impossible à créer ({status})")));
        }
        Ok(Some(format!("/{name}")))
    }

    fn read(&self, project: Option<&str>) -> Result<Map<String, Value>> {
        let Some(path) = self.path(project, None)? else { return Ok(Map::new()) };
        let (status, body) = self.call(reqwest::Method::GET, "/api/v3/secrets/raw", &[("workspaceId", &self.project), ("environment", &self.env), ("secretPath", &path)], None)?;
        if status == 404 && project.is_some() {
            return Ok(Map::new());
        }
        if status != 200 {
            return Err(refused(format!("Infisical : lecture impossible ({status})")));
        }
        Ok(body["secrets"].as_array().into_iter().flatten().filter_map(|s| Some((s["secretKey"].as_str()?.to_string(), s["secretValue"].clone()))).collect())
    }

    fn put(&self, key: &str, value: &str, project: Option<&str>) -> Result<()> {
        let folder = project.map(safe).unwrap_or_default();
        let path = self.path(project, Some(&folder))?.unwrap_or_else(|| "/".into());
        let body = json!({ "workspaceId": self.project, "environment": self.env, "secretPath": path, "secretValue": value });
        let at = format!("/api/v3/secrets/raw/{key}");
        let (mut status, _) = self.call(reqwest::Method::POST, &at, &[], Some(&body))?;
        if status == 400 {
            status = self.call(reqwest::Method::PATCH, &at, &[], Some(&body))?.0;
        }
        if status >= 300 {
            return Err(refused(format!("Infisical : écriture impossible ({status})")));
        }
        Ok(())
    }
}

pub struct OpenBao {
    url: String,
    token: String,
    mount: String,
    space: String,
    renewed: Mutex<Option<Instant>>,
}

impl OpenBao {
    fn call(&self, method: reqwest::Method, path: &str, body: Option<&Value>, merge: bool) -> Result<(u16, Value)> {
        let mut renewed = self.renewed.lock().unwrap_or_else(|e| e.into_inner());
        if renewed.is_none_or(|at| at.elapsed() > Duration::from_secs(12 * 3600)) {
            let (status, _) = sent(client()?.post(format!("{}/v1/auth/token/renew-self", self.url)).header("x-vault-token", &self.token), "OpenBao")?;
            if status != 200 {
                return Err(refused(format!("OpenBao : jeton refusé ({status})")));
            }
            *renewed = Some(Instant::now());
        }
        let mut request = client()?.request(method, format!("{}/v1/{path}", self.url)).header("x-vault-token", &self.token);
        if let Some(body) = body {
            request = request.json(body);
        }
        if merge {
            request = request.header("content-type", "application/merge-patch+json");
        }
        sent(request, "OpenBao")
    }

    fn data(&self, project: Option<&str>) -> String {
        let slot = project.map_or_else(|| "global".into(), |p| format!("projet/{}", safe(p)));
        format!("{}/data/{}/{slot}", self.mount, self.space)
    }

    fn read(&self, project: Option<&str>) -> Result<Map<String, Value>> {
        let (status, body) = self.call(reqwest::Method::GET, &self.data(project), None, false)?;
        match status {
            404 => Ok(Map::new()),
            200 => Ok(body["data"]["data"].as_object().cloned().unwrap_or_default()),
            _ => Err(refused(format!("OpenBao : lecture impossible ({status})"))),
        }
    }

    fn projects(&self) -> Result<Vec<String>> {
        let (status, body) = self.call(reqwest::Method::GET, &format!("{}/metadata/{}/projet?list=true", self.mount, self.space), None, false)?;
        match status {
            404 => Ok(Vec::new()),
            200 => Ok(body["data"]["keys"].as_array().into_iter().flatten().filter_map(Value::as_str).map(|k| k.trim_end_matches('/').to_string()).collect()),
            _ => Err(refused(format!("OpenBao : projets illisibles ({status})"))),
        }
    }

    fn put(&self, key: &str, value: &str, project: Option<&str>) -> Result<()> {
        let mut data = Map::new();
        data.insert(key.into(), value.into());
        let body = json!({ "data": data });
        let at = self.data(project);
        let (mut status, _) = self.call(reqwest::Method::PATCH, &at, Some(&body), true)?;
        if status == 404 {
            status = self.call(reqwest::Method::POST, &at, Some(&body), false)?.0; // premier secret de cet espace
        }
        if status >= 300 {
            return Err(refused(format!("OpenBao : écriture impossible ({status})")));
        }
        Ok(())
    }
}

pub enum Vault {
    Local(Local),
    Infisical(Infisical),
    OpenBao(OpenBao),
}

impl Vault {
    pub fn name(&self) -> &'static str {
        match self {
            Vault::Local(_) => "coffre local chiffré",
            Vault::Infisical(_) => "Infisical",
            Vault::OpenBao(_) => "OpenBao",
        }
    }

    fn read(&self, project: Option<&str>) -> Result<Map<String, Value>> {
        match self {
            Vault::Local(v) => Ok(v.load()?.get(&Local::slot(project)).and_then(Value::as_object).cloned().unwrap_or_default()),
            Vault::Infisical(v) => v.read(project),
            Vault::OpenBao(v) => v.read(project),
        }
    }

    pub fn projects(&self) -> Result<Vec<String>> {
        let mut out: Vec<String> = match self {
            Vault::Local(v) => v.load()?.keys().filter_map(|k| k.strip_prefix("/projet/").map(str::to_string)).collect(),
            Vault::Infisical(v) => v.folders()?.iter().map(|n| n.rsplit("--").next().unwrap_or(n).to_string()).collect(),
            Vault::OpenBao(v) => v.projects()?,
        };
        out.sort();
        Ok(out)
    }

    /// Les noms seulement.
    pub fn keys(&self, project: Option<&str>) -> Result<Vec<String>> {
        let mut keys: Vec<String> = self.read(project)?.keys().cloned().collect();
        keys.sort();
        Ok(keys)
    }

    pub fn get(&self, key: &str, project: Option<&str>) -> Result<Option<String>> {
        Ok(self.read(project)?.get(key).and_then(Value::as_str).map(str::to_string))
    }

    pub fn put(&self, key: &str, value: &str, project: Option<&str>) -> Result<()> {
        match self {
            Vault::Local(v) => v.put(key, value, project),
            Vault::Infisical(v) => v.put(key, value, project),
            Vault::OpenBao(v) => v.put(key, value, project),
        }
    }
}

fn var(name: &str) -> Option<String> {
    std::env::var(name).ok().filter(|v| !v.is_empty())
}

impl App {
    fn configured(&self) -> Result<Vault> {
        let saved = self.data.join("infisical.json"); // le compte que la personne a branché depuis sa page compte
        if saved.exists() {
            let c: Value = serde_json::from_str(&fs::read_to_string(saved)?).map_err(|_| refused("infisical.json est illisible"))?;
            let get = |k: &str| c[k].as_str().unwrap_or_default().to_string();
            return Ok(Vault::Infisical(Infisical::new(&get("url"), &get("clientId"), &get("clientSecret"), &get("projectId"), &get("env"))));
        }
        if let (Some(url), Some(token), Some(space)) = (var("ACROM_OPENBAO_URL"), var("ACROM_OPENBAO_TOKEN"), var("ACROM_OPENBAO_SPACE")) {
            let mount = var("ACROM_OPENBAO_MOUNT").unwrap_or_else(|| "acrom".into());
            return Ok(Vault::OpenBao(OpenBao { url: url.trim_end_matches('/').into(), token, mount, space, renewed: Mutex::default() }));
        }
        if let (Some(id), Some(secret), Some(project)) = (var("ACROM_INFISICAL_CLIENT_ID"), var("ACROM_INFISICAL_CLIENT_SECRET"), var("ACROM_INFISICAL_PROJECT_ID")) {
            let site = var("ACROM_INFISICAL_URL").unwrap_or_else(|| "https://app.infisical.com".into());
            return Ok(Vault::Infisical(Infisical::new(&site, &id, &secret, &project, &var("ACROM_INFISICAL_ENV").unwrap_or_else(|| "prod".into()))));
        }
        Ok(Vault::Local(Local(self.data.clone())))
    }

    pub fn vault(&self) -> Result<Arc<Vault>> {
        let mut held = self.vault.lock().unwrap_or_else(|e| e.into_inner());
        if held.is_none() {
            *held = Some(Arc::new(self.configured()?));
        }
        Ok(held.clone().expect("posé juste au-dessus"))
    }

    /// Branche le compte Infisical de la personne. Les clés déjà saisies en local y sont copiées, sans rien écraser.
    pub fn connect_infisical(&self, client_id: &str, client_secret: &str, project_id: &str) -> Result<()> {
        // Les adresses possibles sont fixées ici ou par l'administrateur, jamais par le formulaire.
        let sites = var("ACROM_INFISICAL_SITES").unwrap_or_else(|| "https://app.infisical.com,https://eu.infisical.com".into());
        let mut why = String::new();
        let found = sites.split(',').find_map(|site| {
            let candidate = Infisical::new(site.trim(), client_id, client_secret, project_id, "prod");
            match candidate.read(None) {
                Ok(_) => Some(candidate),
                Err(e) => {
                    why = crate::tools::said(e);
                    None
                }
            }
        });
        let found = Vault::Infisical(found.ok_or_else(|| refused(format!("Infisical n'a pas accepté ces identifiants. Vérifie que l'identité est bien ajoutée au projet. ({why})")))?);
        let local = Vault::Local(Local(self.data.clone()));
        for project in std::iter::once(None).chain(local.projects()?.iter().map(|p| Some(p.as_str()))) {
            let there = found.keys(project)?;
            for key in local.keys(project)? {
                if !there.contains(&key) {
                    found.put(&key, &local.get(&key, project)?.unwrap_or_default(), project)?;
                }
            }
        }
        let Vault::Infisical(account) = &found else { return Ok(()) };
        let saved = json!({ "url": account.site, "clientId": client_id, "clientSecret": client_secret, "projectId": project_id, "env": "prod" });
        write_private(&self.data.join("infisical.json"), saved.to_string().as_bytes())?;
        *self.vault.lock().unwrap_or_else(|e| e.into_inner()) = Some(Arc::new(found));
        Ok(())
    }

    pub fn disconnect_infisical(&self) -> Result<()> {
        let saved = self.data.join("infisical.json");
        if saved.exists() {
            fs::remove_file(saved)?;
        }
        *self.vault.lock().unwrap_or_else(|e| e.into_inner()) = None;
        Ok(())
    }

    /// Réservé au serveur : jamais exposé par une route ni par un outil d'agent.
    pub fn server_secret(&self, key: &str) -> Result<String> {
        self.vault()?.get(key, None)?.filter(|v| !v.is_empty()).ok_or_else(|| refused(format!("Accès absent du Vault : {key}")))
    }
}
