//! Les routes des Spaces, des fichiers et de la discussion. Mêmes adresses et mêmes réponses que `main.py`.

use crate::{error::{refused, Error, Result}, files::{self, Files}, Shared};
use axum::{
    body::Body,
    extract::{FromRequest, Multipart, Query, Request, State},
    http::header,
    response::{IntoResponse, Response},
    routing::{get, post},
    Json, Router,
};
use base64::Engine;
use serde::{de::DeserializeOwned, Deserialize};
use serde_json::{json, Value};
use std::{fs, path::{Path, PathBuf}};

/// Un corps JSON ; toute forme inattendue donne la même réponse que le moteur Python.
pub struct Payload<T>(pub T);

impl<T: DeserializeOwned, S: Send + Sync> FromRequest<S> for Payload<T> {
    type Rejection = Error;
    async fn from_request(req: Request, state: &S) -> Result<Self> {
        Json::<T>::from_request(req, state).await.map(|Json(v)| Payload(v)).map_err(|_| refused("Requête invalide"))
    }
}

#[derive(Deserialize)]
struct Space {
    project: String,
    space: String,
}

#[derive(Deserialize)]
struct InSpace {
    project: String,
    space: String,
    path: String,
}

fn bounded(value: &str, max: usize) -> Result<()> {
    if value.chars().count() > max { Err(refused("Requête invalide")) } else { Ok(()) }
}

impl crate::App {
    pub fn files(&self) -> Files<'_> {
        Files { db: &self.db, data: &self.data, workspace: &self.workspace }
    }

    fn folder(&self, q: &Space) -> Result<PathBuf> {
        self.files().space_dir(&q.project, &q.space)
    }

    fn full(&self, q: &InSpace) -> Result<PathBuf> {
        files::inside(&self.files().space_dir(&q.project, &q.space)?, &q.path)
    }
}

async fn list(State(app): State<Shared>, Query(q): Query<Space>) -> Result<Json<Value>> {
    Ok(Json(Value::Array(files::listing(&app.folder(&q)?)?)))
}

#[derive(Deserialize, serde::Serialize)]
struct SpaceIn {
    project: String,
    #[serde(rename = "projectName")]
    project_name: String,
    space: String,
    #[serde(rename = "spaceName")]
    space_name: String,
    r#type: String,
    specs: String,
    fields: Option<std::collections::BTreeMap<String, String>>,
    brief: Option<String>,
    spaces: Option<Vec<Named>>,
    agents: Option<Vec<AgentIn>>,
}

#[derive(Deserialize, serde::Serialize)]
struct Named {
    name: String,
    r#type: String,
}

#[derive(Deserialize, serde::Serialize)]
struct AgentIn {
    name: String,
    space: String,
    role: String,
}

async fn ensure_space(State(app): State<Shared>, Payload(d): Payload<SpaceIn>) -> Result<Json<Value>> {
    bounded(&d.project_name, 60)?;
    bounded(&d.space_name, 80)?;
    bounded(&d.r#type, 30)?;
    bounded(&d.specs, 6000)?;
    bounded(d.brief.as_deref().unwrap_or_default(), 2000)?;
    let value = serde_json::to_value(&d).map_err(|_| refused("Requête invalide"))?;
    let folder = app.files().ensure_space(&value)?;
    Ok(Json(json!({ "folder": folder.to_string_lossy(), "root": app.workspace.to_string_lossy(), "specs": files::saved_specs(&folder) })))
}

/// Un fichier importé ne doit jamais s'exécuter dans l'application : type sûr et bac à sable.
async fn raw(State(app): State<Shared>, Query(q): Query<InSpace>) -> Result<Response> {
    let full = app.full(&q)?;
    let meta = fs::metadata(&full)?;
    if !meta.is_file() {
        return Err(refused("Pas un fichier"));
    }
    let ext = full.extension().map(|e| e.to_string_lossy().to_lowercase()).unwrap_or_default();
    let kind = match ext.as_str() {
        "png" => "image/png", "jpg" | "jpeg" => "image/jpeg", "gif" => "image/gif", "webp" => "image/webp",
        "svg" => "image/svg+xml", "pdf" => "application/pdf", _ => "text/plain; charset=utf-8",
    };
    let mut res = Body::from(tokio::fs::read(&full).await?).into_response();
    let headers = res.headers_mut();
    headers.insert(header::CONTENT_TYPE, header::HeaderValue::from_static(kind));
    headers.insert(header::X_CONTENT_TYPE_OPTIONS, header::HeaderValue::from_static("nosniff"));
    headers.insert(header::CACHE_CONTROL, header::HeaderValue::from_static("no-store"));
    if ext != "pdf" {
        headers.insert(header::CONTENT_SECURITY_POLICY, header::HeaderValue::from_static("sandbox"));
    }
    Ok(res)
}

/// Le texte d'un fichier. PDF, Word et Excel ne sont pas encore portés.
fn extract(full: &Path) -> Result<String> {
    let ext = full.extension().map(|e| e.to_string_lossy().to_lowercase()).unwrap_or_default();
    if matches!(ext.as_str(), "pdf" | "docx" | "xlsx") {
        return Err(Error::Refused(format!("La lecture des fichiers .{ext} n'est pas encore disponible dans cette version d'ADÈS")));
    }
    if matches!(ext.as_str(), "png" | "jpg" | "jpeg" | "gif" | "webp") {
        return Ok("(image : joins-la au message pour que je la voie)".into());
    }
    let bytes = fs::read(full)?;
    if bytes.iter().take(4000).any(|b| *b == 0) {
        return Ok("(fichier binaire, illisible en texte)".into());
    }
    Ok(String::from_utf8_lossy(&bytes).into_owned())
}

async fn text(State(app): State<Shared>, Query(q): Query<InSpace>) -> Result<Json<Value>> {
    let text: String = extract(&app.full(&q)?)?.chars().take(200_000).collect();
    Ok(Json(json!({ "text": text })))
}

#[derive(Deserialize)]
struct WriteIn {
    path: String,
    content: String,
    #[serde(default)]
    fresh: bool,
    #[serde(default)]
    base64: bool,
}

async fn write(State(app): State<Shared>, Query(q): Query<Space>, Payload(d): Payload<WriteIn>) -> Result<Json<Value>> {
    bounded(&d.path, 300)?;
    bounded(&d.content, 40_000_000)?;
    let folder = app.folder(&q)?;
    let path = if d.fresh { files::free_path(&folder, &d.path)? } else { d.path };
    let bytes = if d.base64 {
        base64::engine::general_purpose::STANDARD.decode(d.content.as_bytes()).map_err(|_| refused("Requête invalide"))?
    } else {
        d.content.into_bytes()
    };
    app.files().save(&folder, &path, &bytes)?;
    Ok(Json(json!({ "path": path })))
}

#[derive(Deserialize)]
struct PathIn {
    path: String,
}

#[derive(Deserialize)]
struct MoveIn {
    from: String,
    to: String,
}

async fn mkdir(State(app): State<Shared>, Query(q): Query<Space>, Payload(d): Payload<PathIn>) -> Result<Json<Value>> {
    bounded(&d.path, 300)?;
    let folder = app.folder(&q)?;
    let path = files::free_path(&folder, &d.path)?;
    fs::create_dir_all(files::inside(&folder, &path)?)?;
    Ok(Json(json!({ "path": path })))
}

async fn rename(State(app): State<Shared>, Query(q): Query<Space>, Payload(d): Payload<MoveIn>) -> Result<Json<Value>> {
    bounded(&d.from, 300)?;
    bounded(&d.to, 300)?;
    app.files().rename(&app.folder(&q)?, &d.from, &d.to)?;
    Ok(Json(json!({ "ok": true })))
}

async fn trash(State(app): State<Shared>, Query(q): Query<Space>, Payload(d): Payload<PathIn>) -> Result<Json<Value>> {
    bounded(&d.path, 300)?;
    app.files().trash(&app.folder(&q)?, &d.path)?;
    Ok(Json(json!({ "ok": true })))
}

#[derive(Deserialize)]
struct UploadQuery {
    project: String,
    space: String,
    #[serde(default)]
    dir: String,
    #[serde(default)]
    unzip: String,
}

async fn upload(State(app): State<Shared>, Query(q): Query<UploadQuery>, mut form: Multipart) -> Result<Json<Value>> {
    let bad = |_| refused("Requête invalide");
    let mut paths: Vec<String> = Vec::new();
    let mut uploads = Vec::new();
    while let Some(part) = form.next_field().await.map_err(bad)? {
        match part.file_name().map(str::to_string) {
            Some(name) if !name.is_empty() => uploads.push((name, part.bytes().await.map_err(bad)?)),
            _ if part.name() == Some("paths") => paths = serde_json::from_str(&part.text().await.map_err(bad)?).map_err(|_| refused("Requête invalide"))?,
            _ => {}
        }
        if uploads.len() > 5000 {
            return Err(refused("Requête invalide"));
        }
    }
    let folder = app.files().space_dir(&q.project, &q.space)?;
    let forbidden = regex::Regex::new(r#"[:*?"<>|]"#).expect("expression fixe");
    let (mut added, mut skipped) = (Vec::new(), 0usize);
    for (n, (filename, data)) in uploads.iter().enumerate() {
        if !q.unzip.is_empty() && filename.to_lowercase().ends_with(".zip") {
            if data.len() > 100_000_000 {
                skipped += 1;
                continue;
            }
            let (root, count, left) = app.files().unzip_into(&folder, filename, data)?;
            skipped += left;
            if count > 0 {
                added.push(root);
            }
            continue;
        }
        let source = paths.get(n).filter(|p| !p.is_empty()).unwrap_or(filename);
        let name = source.split(['\\', '/']).filter(|s| !matches!(*s, "" | "..")).map(|s| forbidden.replace_all(s, "_").into_owned()).collect::<Vec<_>>().join("/");
        let wanted = if q.dir.is_empty() { name } else { format!("{}/{name}", q.dir) };
        // Un fichier de design (Adobe XD, export Figma) pèse souvent bien plus qu'un document.
        let lower = wanted.to_lowercase();
        let limit = if lower.ends_with(".xd") || lower.ends_with(".figacrom") { 400_000_000 } else { 25_000_000 };
        if files::IGNORED.is_match(&wanted) || data.len() > limit {
            skipped += 1;
            continue;
        }
        let path = files::free_path(&folder, &wanted)?;
        app.files().save(&folder, &path, data)?;
        added.push(path);
    }
    Ok(Json(json!({ "added": added, "skipped": skipped })))
}

#[derive(Deserialize)]
struct ChatQuery {
    project: String,
    #[serde(default)]
    space: String,
}

async fn chat(State(app): State<Shared>, Query(q): Query<ChatQuery>) -> Result<Json<Value>> {
    let key = format!("ui:{}:{}", q.project, if q.space.is_empty() { "two" } else { &q.space });
    let messages = app.db.all("select id,role,kind,text from chat where project_id=? order by id", [key])?;
    // `busy` reste faux tant que les agents ne sont pas portés.
    Ok(Json(json!({ "busy": false, "messages": messages })))
}

async fn health() -> Json<Value> {
    Json(json!({ "ok": true }))
}

async fn busy(State(app): State<Shared>) -> Result<Json<Value>> {
    Ok(Json(json!({ "busy": app.db.one("select 1 from missions where status='doing' limit 1", [])?.is_some() })))
}

pub fn routes() -> Router<Shared> {
    Router::new()
        .route("/api/health", get(health))
        .route("/api/busy", get(busy))
        .route("/api/ui/files", get(list))
        .route("/api/ui/space", post(ensure_space))
        .route("/api/ui/raw", get(raw))
        .route("/api/ui/text", get(text))
        .route("/api/ui/write", post(write))
        .route("/api/ui/mkdir", post(mkdir))
        .route("/api/ui/move", post(rename))
        .route("/api/ui/trash", post(trash))
        .route("/api/ui/upload", post(upload))
        .route("/api/ui/chat", get(chat))
}
