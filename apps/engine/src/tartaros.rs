//! Tartaros : exécuter une commande sur une copie d'un Space, dans une sandbox OpenSandbox jetable. Portage de `tartaros.py`.
//!
//! La sandbox n'a aucune variable de la machine, aucun réseau sauf les domaines cités, un CPU et une mémoire bornés.
//! `run` n'écrit rien dans le Space : il rend les changements, et `apply` les reporte.
//! Réglages : ADES_SANDBOX_KEY (obligatoire, c'est elle qui active la sandbox), ADES_SANDBOX_URL, ADES_SANDBOX_IMAGE,
//! ADES_SANDBOX_ALLOW (domaines, par des virgules), ADES_SANDBOX_TIMEOUT.

use std::{collections::{BTreeMap, BTreeSet}, fs, io::{BufRead, BufReader, Read}, path::Path, sync::atomic::{AtomicBool, Ordering}, sync::Arc, time::{Duration, Instant}};

use flate2::{read::GzDecoder, write::GzEncoder, Compression};
use reqwest::blocking::{multipart, Client};
use serde_json::{json, Value};

const SKIP: [&str; 4] = [".git", "node_modules", ".venv", "__pycache__"];
const MAX_BYTES: u64 = 50 * 1024 * 1024;
const UID: u32 = 1000;

pub(crate) type Files = BTreeMap<String, Vec<u8>>;
type Failed = String;

pub(crate) struct Config {
    pub url: String,
    pub key: String,
    pub image: String,
    pub allow: Vec<String>,
    pub timeout: u64,
}

impl Config {
    /// La sandbox n'est utilisée que si sa clé est donnée : le serveur de sandbox doit être protégé.
    pub fn from_env() -> Option<Config> {
        let e = |k: &str, or: &str| std::env::var(k).ok().filter(|v| !v.is_empty()).unwrap_or_else(|| or.to_string());
        let key = e("ADES_SANDBOX_KEY", "");
        (!key.is_empty()).then(|| Config {
            url: e("ADES_SANDBOX_URL", "127.0.0.1:8080"), key, image: e("ADES_SANDBOX_IMAGE", "python:3.12-slim-bookworm"),
            allow: e("ADES_SANDBOX_ALLOW", "").split(',').map(str::trim).filter(|d| !d.is_empty()).map(str::to_string).collect(),
            timeout: e("ADES_SANDBOX_TIMEOUT", "300").parse().unwrap_or(300),
        })
    }
}

#[derive(Debug)]
pub(crate) struct Outcome {
    pub code: Option<i64>,
    pub changed: Files,
    pub deleted: Vec<String>,
    pub folders: Vec<String>,
    pub before: Files,
}

fn secret(name: &str) -> bool {
    name == ".env" || name.starts_with(".env.") || name.ends_with(".pem") || name.ends_with(".key")
}

/// Les fichiers et dossiers envoyés à la sandbox. Liens symboliques et fichiers de secrets restent dehors.
pub(crate) fn snapshot(root: &Path) -> Result<(Files, BTreeSet<String>), Failed> {
    fn walk(root: &Path, dir: &Path, files: &mut Files, folders: &mut BTreeSet<String>, total: &mut u64) -> Result<(), Failed> {
        for entry in fs::read_dir(dir).map_err(|e| e.to_string())? {
            let entry = entry.map_err(|e| e.to_string())?;
            let (path, name, kind) = (entry.path(), entry.file_name().to_string_lossy().into_owned(), entry.file_type().map_err(|e| e.to_string())?);
            let relative = path.strip_prefix(root).unwrap_or(&path).to_string_lossy().replace('\\', "/");
            if kind.is_dir() {
                if !SKIP.contains(&name.as_str()) {
                    folders.insert(relative);
                    walk(root, &path, files, folders, total)?;
                }
            } else if kind.is_file() && !secret(&name) {
                *total += entry.metadata().map_err(|e| e.to_string())?.len();
                if *total > MAX_BYTES {
                    return Err("Space trop gros pour la sandbox (50 Mo maximum)".into());
                }
                files.insert(relative, fs::read(&path).map_err(|e| e.to_string())?);
            }
        }
        Ok(())
    }
    let (mut files, mut folders, mut total) = (Files::new(), BTreeSet::new(), 0);
    walk(root, root, &mut files, &mut folders, &mut total)?;
    Ok((files, folders))
}

pub(crate) fn pack(files: &Files, folders: &BTreeSet<String>, root: &Path) -> Result<Vec<u8>, Failed> {
    let mut archive = tar::Builder::new(GzEncoder::new(Vec::new(), Compression::default()));
    let entry = |kind: tar::EntryType, size: u64, mode: u32| {
        let mut header = tar::Header::new_gnu();
        header.set_entry_type(kind);
        header.set_size(size);
        header.set_mode(mode);
        header
    };
    for name in folders {
        archive.append_data(&mut entry(tar::EntryType::Directory, 0, 0o755), name, std::io::empty()).map_err(|e| e.to_string())?;
    }
    for (name, data) in files {
        #[cfg(unix)]
        let executable = std::os::unix::fs::PermissionsExt::mode(&fs::metadata(root.join(name)).map(|m| m.permissions()).unwrap_or_else(|_| std::os::unix::fs::PermissionsExt::from_mode(0o644))) & 0o111 != 0;
        #[cfg(not(unix))]
        let executable = { let _ = root; false };
        archive.append_data(&mut entry(tar::EntryType::Regular, data.len() as u64, if executable { 0o755 } else { 0o644 }), name, data.as_slice()).map_err(|e| e.to_string())?;
    }
    archive.into_inner().and_then(|gz| gz.finish()).map_err(|e| e.to_string())
}

/// Un chemin venu de la sandbox, donc non fiable : relatif, sans « .. », hors des dossiers ignorés et des secrets.
fn safe(path: &Path) -> Option<String> {
    let parts: Option<Vec<&str>> = path.components().filter(|c| !matches!(c, std::path::Component::CurDir))
        .map(|c| match c { std::path::Component::Normal(n) => n.to_str(), _ => None }).collect();
    let parts = parts?;
    if parts.is_empty() || parts.iter().any(|p| SKIP.contains(p)) || secret(parts[parts.len() - 1]) {
        return None;
    }
    Some(parts.join("/"))
}

/// Lit en mémoire l'archive rendue : fichiers et dossiers ordinaires seulement.
pub(crate) fn unpack(blob: &[u8]) -> Result<(Files, BTreeSet<String>), Failed> {
    let (mut files, mut folders, mut total) = (Files::new(), BTreeSet::new(), 0);
    let mut archive = tar::Archive::new(GzDecoder::new(blob));
    for entry in archive.entries().map_err(|e| e.to_string())? {
        let mut entry = entry.map_err(|e| e.to_string())?;
        let Some(name) = entry.path().ok().and_then(|p| safe(&p)) else { continue };
        match entry.header().entry_type() {
            tar::EntryType::Directory => {
                folders.insert(name);
            }
            tar::EntryType::Regular => {
                total += entry.size();
                if total > MAX_BYTES {
                    return Err("Résultat trop gros (50 Mo maximum)".into());
                }
                let mut data = Vec::new();
                entry.read_to_end(&mut data).map_err(|e| e.to_string())?;
                files.insert(name, data);
            }
            _ => {}
        }
    }
    Ok((files, folders))
}

/// Reporte les changements dans le Space. Rend les chemins refusés : lien symbolique, ou fichier changé entre-temps.
pub(crate) fn apply(root: &Path, out: &Outcome) -> Vec<String> {
    let mut refused = Vec::new();
    // Aucun élément du chemin ne doit être un lien qui sortirait du Space.
    let inside = |name: &str| {
        let mut at = root.to_path_buf();
        for part in name.split('/') {
            at.push(part);
            if fs::symlink_metadata(&at).is_ok_and(|m| m.file_type().is_symlink()) {
                return None;
            }
        }
        Some(at)
    };
    for name in &out.folders {
        if !inside(name).is_some_and(|t| fs::create_dir_all(t).is_ok()) {
            refused.push(name.clone());
        }
    }
    for name in out.deleted.iter().chain(out.changed.keys()) {
        let done = inside(name).is_some_and(|target| {
            if fs::read(&target).ok().as_ref() != out.before.get(name) {
                return false;
            }
            match out.changed.get(name) {
                Some(data) => target.parent().is_none_or(|p| fs::create_dir_all(p).is_ok()) && fs::write(&target, data).is_ok(),
                None => fs::remove_file(&target).is_ok(),
            }
        });
        if !done {
            refused.push(name.clone());
        }
    }
    refused
}

/// La sandbox est toujours détruite, même si la commande échoue ou si la personne l'arrête.
struct Sandbox {
    client: Client,
    api: String,
    key: String,
    id: String,
}

impl Sandbox {
    fn kill(&self) {
        let _ = self.client.delete(format!("{}/sandboxes/{}", self.api, self.id)).header("OPEN-SANDBOX-API-KEY", &self.key).send();
    }
}

impl Drop for Sandbox {
    fn drop(&mut self) {
        self.kill();
    }
}

/// Les services d'exécution dans la sandbox. La clé du serveur n'y est jamais envoyée.
struct Execd {
    client: Client,
    base: String,
    headers: Vec<(String, String)>,
}

impl Execd {
    fn request(&self, method: reqwest::Method, path: &str) -> reqwest::blocking::RequestBuilder {
        let mut request = self.client.request(method, format!("{}{path}", self.base));
        for (k, v) in &self.headers {
            request = request.header(k, v);
        }
        request
    }

    /// Lance une commande et suit ses événements. Rend son code de sortie.
    fn command(&self, command: &str, cwd: &str, seconds: u64, output: &mut dyn FnMut(&str)) -> Result<Option<i64>, Failed> {
        let response = self.request(reqwest::Method::POST, "/command").header("accept", "text/event-stream").timeout(Duration::from_secs(seconds + 30))
            .json(&json!({ "command": command, "cwd": cwd, "timeout": seconds * 1000, "uid": UID, "gid": UID })).send().map_err(|_| "la sandbox ne répond plus".to_string())?;
        if !response.status().is_success() {
            return Err(format!("commande refusée ({})", response.status().as_u16()));
        }
        let mut code = None;
        for line in BufReader::new(response).lines() {
            let line = line.map_err(|_| "flux interrompu".to_string())?;
            let data = line.strip_prefix("data:").unwrap_or(&line).trim();
            let Ok(event) = serde_json::from_str::<Value>(data) else { continue };
            match event["type"].as_str() {
                Some("stdout" | "stderr") => output(event["text"].as_str().unwrap_or_default()),
                Some("error") => {
                    code = event["error"]["exit_code"].as_i64().or_else(|| event["error"]["evalue"].as_str().and_then(|v| v.parse().ok())).or(Some(1));
                }
                Some("execution_complete") => code = code.or(Some(0)),
                _ => {}
            }
        }
        code.map(Some).ok_or_else(|| "la commande ne s'est pas terminée".into())
    }

    fn must(&self, command: &str) -> Result<(), Failed> {
        let mut said = String::new();
        match self.command(command, "/tmp", 60, &mut |t| said.push_str(t))? {
            Some(0) => Ok(()),
            _ => Err(format!("Échange avec la sandbox impossible : {}", said.chars().take(300).collect::<String>())),
        }
    }
}

fn quote(path: &str) -> String {
    format!("'{}'", path.replace('\'', r"'\''"))
}

pub(crate) fn run(c: &Config, root: &Path, cwd: &str, command: &str, cancel: &Arc<AtomicBool>, output: &mut dyn FnMut(&str)) -> Result<Outcome, Failed> {
    let stopped = || cancel.load(Ordering::SeqCst);
    let (before, known) = snapshot(root)?;
    let client = Client::builder().timeout(Duration::from_secs(120)).build().map_err(|e| e.to_string())?;
    let api = format!("{}/v1", if c.url.contains("://") { c.url.clone() } else { format!("http://{}", c.url) });
    let call = |request: reqwest::blocking::RequestBuilder| -> Result<Value, Failed> {
        let response = request.header("OPEN-SANDBOX-API-KEY", &c.key).send().map_err(|_| "le serveur de sandbox ne répond pas".to_string())?;
        if !response.status().is_success() {
            return Err(format!("le serveur de sandbox refuse ({})", response.status().as_u16()));
        }
        response.json().map_err(|_| "réponse illisible du serveur de sandbox".into())
    };
    if stopped() {
        return Err("arrêté".into());
    }
    let rules: Vec<Value> = c.allow.iter().map(|d| json!({ "action": "allow", "target": d })).collect();
    // Durée de vie bornée côté serveur : la sandbox disparaît même si ADÈS s'arrête en route.
    let created = call(client.post(format!("{api}/sandboxes")).json(&json!({ "image": { "uri": c.image }, "entrypoint": ["tail", "-f", "/dev/null"],
        "timeout": c.timeout + 120, "resourceLimits": { "cpu": "1", "memory": "1Gi" }, "networkPolicy": { "defaultAction": "deny", "egress": rules } })))?;
    let id = created["id"].as_str().ok_or("sandbox sans identifiant")?.to_string();
    let sandbox = Sandbox { client: client.clone(), api: api.clone(), key: c.key.clone(), id: id.clone() };
    let endpoint = call(client.get(format!("{api}/sandboxes/{id}/endpoints/44772")))?;
    let address = endpoint["endpoint"].as_str().ok_or("sandbox injoignable")?;
    let headers = endpoint["headers"].as_object().into_iter().flatten().filter_map(|(k, v)| Some((k.clone(), v.as_str()?.to_string()))).collect();
    let execd = Execd { client: client.clone(), base: if address.contains("://") { address.to_string() } else { format!("http://{address}") }, headers };
    let start = Instant::now();
    while !execd.request(reqwest::Method::GET, "/ping").send().is_ok_and(|r| r.status().is_success()) {
        if stopped() || start.elapsed() > Duration::from_secs(90) {
            return Err(if stopped() { "arrêté".into() } else { "la sandbox n'est pas prête".into() });
        }
        std::thread::sleep(Duration::from_millis(500));
    }
    // Le veilleur détruit la sandbox dès que la personne arrête : la commande en cours s'interrompt.
    let done = Arc::new(AtomicBool::new(false));
    let watcher = {
        let (done, cancel) = (done.clone(), cancel.clone());
        let other = Sandbox { client: client.clone(), api: api.clone(), key: c.key.clone(), id: id.clone() };
        std::thread::spawn(move || {
            while !done.load(Ordering::SeqCst) {
                if cancel.load(Ordering::SeqCst) {
                    other.kill();
                    break;
                }
                std::thread::sleep(Duration::from_millis(200));
            }
            std::mem::forget(other); // la destruction finale est faite par le propriétaire
        })
    };
    let work = (|| -> Result<Outcome, Failed> {
        let archive = pack(&before, &known, root)?;
        let form = multipart::Form::new()
            .part("metadata", multipart::Part::text(json!({ "path": "/tmp/in.tgz", "mode": 644 }).to_string()).file_name("metadata").mime_str("application/json").map_err(|e| e.to_string())?)
            .part("file", multipart::Part::bytes(archive).file_name("/tmp/in.tgz"));
        if !execd.request(reqwest::Method::POST, "/files/upload").multipart(form).send().is_ok_and(|r| r.status().is_success()) {
            return Err("envoi des fichiers refusé".into());
        }
        let here = if cwd.is_empty() { "/tmp/space".to_string() } else { format!("/tmp/space/{cwd}") };
        execd.must(&format!("mkdir /tmp/space && tar -xzf /tmp/in.tgz -C /tmp/space && mkdir -p {}", quote(&here)))?;
        if stopped() {
            return Err("arrêté".into());
        }
        let code = execd.command(command, &here, c.timeout, output)?;
        execd.must(&format!("tar -czf /tmp/out.tgz -C /tmp/space . && test $(stat -c %s /tmp/out.tgz) -le {MAX_BYTES}"))?;
        let response = execd.request(reqwest::Method::GET, "/files/download").query(&[("path", "/tmp/out.tgz")]).send().map_err(|_| "résultat illisible".to_string())?;
        if !response.status().is_success() {
            return Err("résultat illisible".into());
        }
        let mut blob = Vec::new();
        response.take(MAX_BYTES + 1).read_to_end(&mut blob).map_err(|_| "résultat illisible".to_string())?;
        let (after, folders) = unpack(&blob)?;
        Ok(Outcome {
            code,
            deleted: before.keys().filter(|n| !after.contains_key(*n)).cloned().collect(),
            folders: folders.difference(&known).cloned().collect(),
            changed: after.into_iter().filter(|(n, d)| before.get(n) != Some(d)).collect(),
            before,
        })
    })();
    done.store(true, Ordering::SeqCst);
    let _ = watcher.join();
    drop(sandbox);
    if stopped() {
        return Err("arrêté".into());
    }
    work
}
