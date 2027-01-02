//! Le moteur d'ADÈS : sert l'interface et l'API, sur cette machine seulement.
//!
//! Portage en cours depuis `apps/api` (Python) : mêmes adresses, mêmes fichiers de données.
//! Une route pas encore portée répond 501 et le dit.

mod agents;
mod artefacts;
mod canvas;
mod connect;
mod contract;
mod db;
mod error;
mod files;
mod ffmpeg;
mod flow;
mod git;
mod history;
mod ingest;
mod knowledge;
mod sheets;
mod records;
mod shelves;
mod live;
mod llm;
mod lookout;
mod mail;
mod thunderbird;
mod figma;
mod sculta;
mod studio;
mod actions;
mod automations;
mod cascade;
mod checkin;
mod papers;
mod pilot;
mod memory;
mod one;
mod office;
mod plans;
mod publish;
mod rag;
mod reactive;
mod required;
mod referential;
mod styx;
mod tartaros;
mod browser;
mod sync;
mod passwords;
mod onebot;
mod protection;
mod refs;
mod review;
mod store;
mod routes;
mod skills;
mod snapshots;
pub mod subscriptions;
mod term;
mod tools;
mod vault;
mod voice;
mod whisper;
mod wiki;

use axum::{
    extract::{Request, State},
    http::{header, Method, StatusCode, Uri},
    middleware::{self, Next},
    response::{IntoResponse, Redirect, Response},
    routing::{any, get},
    Json, Router,
};
use error::fail;
use serde_json::{json, Value};
use std::{collections::{HashMap, HashSet}, ffi::OsString, fs, io, net::SocketAddr, path::PathBuf, sync::{Arc, Mutex}};

#[derive(rust_embed::Embed)]
#[folder = "../demo/.output/public"]
struct Interface;

pub struct App {
    pub data: PathBuf,
    /// Les dossiers des projets, ceux que la personne ouvre elle-même.
    pub workspace: PathBuf,
    pub path: OsString,
    db: db::Db,
    /// Les discussions où un agent travaille.
    busy: Mutex<HashSet<String>>,
    /// Une relecture des documents à la fois ; quand les fichiers de chaque projet ont été recensés.
    reading: Mutex<HashMap<String, std::time::Instant>>,
    /// Où en est chaque workflow lancé.
    flows: Mutex<std::collections::HashMap<String, serde_json::Value>>,
    vault: Mutex<Option<Arc<vault::Vault>>>,
    store_cache: Mutex<store::Cache>,
    skills_cache: Mutex<skills::Catalogue>,
    /// La clé de la fenêtre : sans elle, un autre compte du même ordinateur ne passe pas.
    key: Option<String>,
    /// Le port écouté : le navigateur des agents ne doit pas ouvrir ADÈS lui-même.
    port: std::sync::atomic::AtomicU16,
    /// Les aperçus ouverts : adresse secrète → projet et Space.
    previews: Mutex<HashMap<String, (String, String)>>,
    /// Les navigateurs affichés dans les widgets, un par Space.
    lives: live::Lives,
    /// L'accès depuis un autre appareil, fermé tant que la personne ne l'ouvre pas.
    link: Mutex<connect::Link>,
}

impl App {
    pub fn new(data: PathBuf, workspace: PathBuf, path: OsString) -> io::Result<App> {
        let db = db::Db::open(&data).map_err(|e| io::Error::other(format!("base de données : {e:?}")))?;
        Ok(App { data, workspace, path, db, busy: Mutex::default(), reading: Mutex::default(), flows: Mutex::default(), vault: Mutex::default(), store_cache: Mutex::default(), skills_cache: Mutex::default(), key: None, previews: Mutex::default(), lives: Default::default(), port: Default::default(), link: Mutex::default() })
    }
}

type Shared = Arc<App>;

/// 256 bits au hasard, en hexadécimal.
pub fn secret() -> io::Result<String> {
    let mut bytes = [0u8; 32];
    getrandom::fill(&mut bytes).map_err(|e| io::Error::other(e.to_string()))?;
    Ok(bytes.iter().map(|b| format!("{b:02x}")).collect())
}

/// Comparaison en temps constant : la durée ne dit rien sur la clé.
fn same(a: &str, b: &str) -> bool {
    a.len() == b.len() && a.bytes().zip(b.bytes()).fold(0, |d, (x, y)| d | (x ^ y)) == 0
}

impl App {
    /// Exige la clé : la fenêtre l'obtient en ouvrant `/ouvrir/{clé}`, qui la range dans un cookie.
    pub fn protect(&mut self, key: String) {
        self.key = Some(key);
    }

    /// L'adresse secrète d'un aperçu : la page isolée n'envoie pas le cookie pour ses images et ses styles.
    pub(crate) fn preview_address(&self, project: &str, space: &str) -> io::Result<String> {
        let mut open = self.previews.lock().unwrap_or_else(|e| e.into_inner());
        if let Some((token, _)) = open.iter().find(|(_, (p, s))| p == project && s == space) {
            return Ok(token.clone());
        }
        let token = secret()?;
        open.insert(token.clone(), (project.into(), space.into()));
        Ok(token)
    }

    pub(crate) fn previewed(&self, token: &str) -> Option<(String, String)> {
        self.previews.lock().unwrap_or_else(|e| e.into_inner()).get(token).cloned()
    }

    pub(crate) fn protected(&self) -> bool {
        self.key.is_some()
    }
}

fn local_host(host: &str) -> bool {
    let (name, port) = match host.rsplit_once(':') {
        Some((n, p)) => (n, Some(p)),
        None => (host, None),
    };
    matches!(name, "127.0.0.1" | "localhost") && port.is_none_or(|p| !p.is_empty() && p.bytes().all(|b| b.is_ascii_digit()))
}

/// Comme le moteur Python : seul `localhost` répond, et une écriture doit venir de la page d'ADÈS.
fn allowed(req: &Request) -> bool {
    let value = |k: header::HeaderName| req.headers().get(k).and_then(|v| v.to_str().ok());
    let host = value(header::HOST).unwrap_or_default();
    let writes = !matches!(*req.method(), Method::GET | Method::HEAD);
    let elsewhere = writes && value(header::ORIGIN).is_some_and(|o| o.split_once("://").map(|(_, h)| h) != Some(host));
    local_host(host) && !elsewhere
}

/// Un appareil distant : nom du tunnel, même origine, clé d'appareil approuvé, et liste fermée d'actions.
/// Rend la raison du refus, s'il y en a une.
fn remote_refusal(app: &App, req: &Request) -> Option<&'static str> {
    let value = |k: header::HeaderName| req.headers().get(k).and_then(|v| v.to_str().ok());
    let host = value(header::HOST).unwrap_or_default();
    let elsewhere = !matches!(*req.method(), Method::GET | Method::HEAD) && value(header::ORIGIN).is_some_and(|o| o.split_once("://").map(|(_, h)| h) != Some(host));
    if !app.linked_host(host) || elsewhere {
        return Some("Origine refusée");
    }
    let path = req.uri().path();
    if ["/appareil", "/api/appareil/join", "/api/appareil/wait"].contains(&path) {
        return None;
    }
    if !app.known_device(req.headers()) {
        return Some("Cet appareil n'est pas approuvé. Scanne le QR code affiché par ADES SYSTEM.");
    }
    (!connect::permitted(req.method(), path)).then_some("Cette action se fait sur l'ordinateur.")
}

async fn gate(State(app): State<Shared>, req: Request, next: Next) -> Response {
    let local = req.headers().get(header::HOST).and_then(|v| v.to_str().ok()).is_some_and(local_host);
    if connect::remote(req.headers(), local) {
        return match remote_refusal(&app, &req) {
            Some(why) => fail(StatusCode::FORBIDDEN, why),
            None => next.run(req).await,
        };
    }
    if !allowed(&req) {
        return fail(StatusCode::FORBIDDEN, "Origine refusée");
    }
    if let Some(key) = &app.key {
        let path = req.uri().path();
        if path.strip_prefix("/ouvrir/").is_some_and(|k| same(k, key)) {
            let cookie = format!("ades={key}; HttpOnly; SameSite=Strict; Path=/");
            return ([(header::SET_COOKIE, cookie)], Redirect::temporary("/")).into_response();
        }
        // Restent ouverts : le témoin de santé, la documentation publiée et les aperçus (leur adresse est le secret).
        let open = path == "/api/health" || path.starts_with("/docs/") || path.starts_with("/apercu/");
        let known = req.headers().get_all(header::COOKIE).iter().filter_map(|v| v.to_str().ok()).flat_map(|v| v.split(';'))
            .any(|c| c.trim().strip_prefix("ades=").is_some_and(|k| same(k, key)));
        if !open && !known {
            return fail(StatusCode::FORBIDDEN, "Ouvre ADES SYSTEM depuis son application");
        }
    }
    next.run(req).await
}

async fn read_projects(State(app): State<Shared>) -> Response {
    match fs::read_to_string(app.data.join("projects.json")) {
        Ok(text) => match serde_json::from_str::<Value>(&text) {
            Ok(v) => Json(v).into_response(),
            Err(_) => fail(StatusCode::BAD_REQUEST, "projects.json est illisible"),
        },
        Err(e) if e.kind() == io::ErrorKind::NotFound => Json(json!({})).into_response(),
        Err(e) => fail(StatusCode::BAD_REQUEST, &e.to_string()),
    }
}

/// Écrit à côté puis renomme : une coupure ne laisse jamais un fichier à moitié écrit.
fn write_json(file: PathBuf, value: &Value) -> io::Result<()> {
    if let Some(dir) = file.parent() {
        fs::create_dir_all(dir)?;
    }
    let tmp = file.with_extension("part");
    fs::write(&tmp, serde_json::to_vec(value)?)?;
    fs::rename(tmp, file)
}

async fn save_projects(State(app): State<Shared>, Json(state): Json<serde_json::Map<String, Value>>) -> Response {
    match write_json(app.data.join("projects.json"), &Value::Object(state)) {
        Ok(()) => {
            tokio::task::spawn_blocking(move || {
                if let Err(e) = app.check_in(chrono::Utc::now()) {
                    eprintln!("relève par TWO : {e:?}");
                }
            });
            Json(json!({ "ok": true })).into_response()
        }
        Err(e) => fail(StatusCode::BAD_REQUEST, &e.to_string()),
    }
}

impl App {
    /// Les abonnements que la personne autorise ADÈS à utiliser.
    fn allowed(&self) -> Vec<String> {
        chosen(self).unwrap_or_default()
    }
}

fn chosen(app: &App) -> Option<Vec<String>> {
    let text = fs::read_to_string(app.data.join("subscriptions.json")).ok()?;
    serde_json::from_value(serde_json::from_str::<Value>(&text).ok()?["allowed"].clone()).ok()
}

async fn get_subscriptions(State(app): State<Shared>) -> Response {
    let allowed = chosen(&app);
    let tools = subscriptions::detect(&app.path).await;
    let finder = app.clone();
    let (local, keys) = tokio::task::spawn_blocking(move || finder.detected()).await.unwrap_or_default();
    let ollama = local.is_some();
    Json(json!({ "tools": tools, "allowed": allowed, "local": local.unwrap_or_default(), "ollama": ollama, "keys": keys })).into_response()
}

#[derive(serde::Deserialize)]
struct Allowed {
    allowed: Vec<String>,
}

async fn post_subscriptions(State(app): State<Shared>, Json(a): Json<Allowed>) -> Response {
    if !a.allowed.iter().all(|id| subscriptions::TOOLS.iter().any(|t| t.id == id)) {
        return fail(StatusCode::BAD_REQUEST, "Outil inconnu");
    }
    match write_json(app.data.join("subscriptions.json"), &json!({ "allowed": a.allowed })) {
        Ok(()) => Json(json!({ "ok": true })).into_response(),
        Err(e) => fail(StatusCode::BAD_REQUEST, &e.to_string()),
    }
}

async fn not_ported() -> Response {
    fail(StatusCode::NOT_IMPLEMENTED, "Pas encore disponible dans cette version d'ADES SYSTEM")
}

fn asset(path: &str) -> Option<Response> {
    let file = Interface::get(path)?;
    let kind = mime_guess::from_path(path).first_or_octet_stream();
    Some(([(header::CONTENT_TYPE, kind.as_ref().to_string())], file.data.into_owned()).into_response())
}

async fn interface(State(app): State<Shared>, uri: Uri) -> Response {
    let path = uri.path().trim_start_matches('/');
    // Première arrivée : on choisit ses abonnements avant tout projet.
    if path.is_empty() && chosen(&app).is_none() {
        return Redirect::temporary("/welcome").into_response();
    }
    if path == "welcome" {
        let page = include_str!("welcome.html");
        return ([(header::CONTENT_TYPE, "text/html; charset=utf-8")], page).into_response();
    }
    let found = if path.is_empty() { None } else { asset(path) };
    found
        .or_else(|| asset(&format!("{}/index.html", path.trim_end_matches('/'))))
        .or_else(|| path.is_empty().then(|| asset("index.html")).flatten())
        .unwrap_or_else(|| fail(StatusCode::NOT_FOUND, "Introuvable"))
}

pub fn router(app: App) -> Router {
    build(Arc::new(app))
}

fn build(app: Shared) -> Router {
    Router::new()
        .route("/api/ui/projects", get(read_projects).post(save_projects))
        .route("/api/ui/subscriptions", get(get_subscriptions).post(post_subscriptions))
        .merge(routes::routes())
        .route("/api/{*rest}", any(not_ported))
        .fallback(get(interface))
        .layer(axum::extract::DefaultBodyLimit::max(500_000_000))
        .layer(middleware::from_fn_with_state(app.clone(), gate))
        .with_state(app)
}

/// Démarre le moteur sur `127.0.0.1`. Le port préféré garde les réglages de l'interface ; sinon un port libre.
pub async fn serve(app: App, preferred: u16) -> io::Result<(SocketAddr, impl std::future::Future<Output = io::Result<()>>)> {
    let listener = match tokio::net::TcpListener::bind(("127.0.0.1", preferred)).await {
        Ok(l) => l,
        Err(_) => tokio::net::TcpListener::bind(("127.0.0.1", 0)).await?,
    };
    let address = listener.local_addr()?;
    app.port.store(address.port(), std::sync::atomic::Ordering::SeqCst);
    ffmpeg::prepare(&app.data);
    whisper::remember(&app.data);
    let data = app.data.clone();
    std::thread::spawn(move || browser::sweep(&data));
    let app = Arc::new(app);
    if let Err(e) = agents::resume_interrupted(&app) {
        eprintln!("reprise des missions : {e:?}");
    }
    if let Err(e) = plans::resume_plans(&app) {
        eprintln!("reprise des plans : {e:?}");
    }
    // Lookout relève ses cibles tant que l'application tourne ; ACROM_LOOKOUT_SECONDS=0 l'arrête.
    let step: u64 = std::env::var("ACROM_LOOKOUT_SECONDS").ok().and_then(|v| v.parse().ok()).unwrap_or(60);
    if step > 0 {
        let watched = app.clone();
        std::thread::spawn(move || loop {
            std::thread::sleep(std::time::Duration::from_secs(step));
            if let Err(e) = watched.run_checks() {
                eprintln!("surveillance : {e:?}");
            }
        });
    }
    {
        let watched = app.clone();
        std::thread::spawn(move || loop {
            std::thread::sleep(std::time::Duration::from_secs(60));
            if let Err(e) = automations::tick(&watched) {
                eprintln!("automatisations : {e:?}");
            }
            if let Err(e) = watched.check_in(chrono::Utc::now()) {
                eprintln!("relève par TWO : {e:?}");
            }
        });
    }
    {
        let watched = app.clone();
        std::thread::spawn(move || loop {
            std::thread::sleep(std::time::Duration::from_secs(20));
            if let Err(e) = watched.update_all(chrono::Utc::now()) {
                eprintln!("mises à jour en chaîne : {e:?}");
            }
        });
    }
    let routes = build(app);
    Ok((address, async move { axum::serve(listener, routes).await }))
}

#[cfg(test)]
mod tests;
