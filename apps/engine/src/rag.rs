//! Recherche par le sens, facultative (architecture, chapitre 7). Portage de `rag.py`.
//!
//! Active quand le service d'embeddings, Qdrant et Meilisearch sont indiqués. Le périmètre d'abord : rien ne sort des
//! Spaces autorisés, même si un index renvoyait autre chose. L'index est dérivé : il se reconstruit depuis les fichiers.

use std::{collections::HashMap, fs, time::Duration};

use base64::Engine;
use rusqlite::params;
use serde_json::{json, Value};
use sha2::{Digest, Sha256};

use crate::{db::text, error::{refused, Result}, files, App};

#[derive(Clone)]
pub(crate) struct Config {
    pub embed: String,
    pub meili: String,
    pub meili_key: String,
    pub qdrant: String,
    pub qdrant_key: String,
    pub index: String,
}

impl Config {
    /// Rien tant que les trois services ne sont pas tous indiqués.
    pub fn from_env() -> Option<Config> {
        let e = |k: &str| std::env::var(k).unwrap_or_default();
        let c = Config { embed: e("ACROM_AGENTS_URL"), meili: e("ACROM_MEILI_URL"), meili_key: e("ACROM_MEILI_KEY"), qdrant: e("ACROM_QDRANT_URL"), qdrant_key: e("ACROM_QDRANT_KEY"),
            index: Some(e("ACROM_RAG_INDEX")).filter(|i| !i.is_empty()).unwrap_or_else(|| "acrom".into()) };
        (!c.embed.is_empty() && !c.meili.is_empty() && !c.qdrant.is_empty()).then_some(c)
    }

    fn call(&self, method: reqwest::Method, url: &str, body: Option<&Value>, key: (&str, String)) -> Result<(u16, Value)> {
        let client = reqwest::blocking::Client::builder().timeout(Duration::from_secs(120)).build().map_err(|_| refused("Recherche indisponible"))?;
        let mut request = client.request(method, url);
        if !key.0.is_empty() {
            request = request.header(key.0, key.1);
        }
        if let Some(body) = body {
            request = request.json(body);
        }
        let response = request.send().map_err(|_| refused("Le service de recherche ne répond pas"))?;
        Ok((response.status().as_u16(), response.json().unwrap_or_default()))
    }

    fn ok(&self, method: reqwest::Method, url: &str, body: Option<&Value>, key: (&str, String)) -> Result<Value> {
        let (status, value) = self.call(method, url, body, key)?;
        if status >= 300 {
            return Err(refused(format!("Recherche : le service répond {status}")));
        }
        Ok(value)
    }

    fn meili(&self, method: reqwest::Method, path: &str, body: Option<&Value>) -> Result<Value> {
        let auth = || ("authorization", format!("Bearer {}", self.meili_key));
        let out = self.ok(method, &format!("{}/indexes/{}{path}", self.meili, self.index), body, auth())?;
        // Les écritures de Meilisearch sont asynchrones : on attend qu'elles soient cherchables.
        if let Some(task) = out["taskUid"].as_u64() {
            for _ in 0..240 {
                let t = self.ok(reqwest::Method::GET, &format!("{}/tasks/{task}", self.meili), None, auth())?;
                match t["status"].as_str() {
                    Some("succeeded") => break,
                    Some("failed" | "canceled") => return Err(refused("Meilisearch a refusé l'écriture")),
                    _ => std::thread::sleep(Duration::from_millis(250)),
                }
            }
        }
        Ok(out)
    }

    fn qdrant(&self, method: reqwest::Method, kind: &str, path: &str, body: Option<&Value>) -> Result<Value> {
        self.ok(method, &format!("{}/collections/{}-{kind}{path}", self.qdrant, self.index), body, ("api-key", self.qdrant_key.clone()))
    }

    /// La collection est créée à la première utilisation, à la taille du modèle d'embeddings.
    fn collection(&self, kind: &str, size: usize) -> Result<()> {
        let url = format!("{}/collections/{}-{kind}", self.qdrant, self.index);
        let (status, _) = self.call(reqwest::Method::GET, &url, None, ("api-key", self.qdrant_key.clone()))?;
        if status == 404 {
            self.ok(reqwest::Method::PUT, &url, Some(&json!({ "vectors": { "size": size, "distance": "Cosine" } })), ("api-key", self.qdrant_key.clone()))?;
        }
        Ok(())
    }

    fn embed(&self, kind: &str, inputs: &[String]) -> Result<Vec<Value>> {
        let out = self.ok(reqwest::Method::POST, &format!("{}/embed", self.embed), Some(&json!({ "kind": kind, "inputs": inputs })), ("", String::new()))?;
        out["vectors"].as_array().filter(|v| v.len() == inputs.len()).cloned().ok_or_else(|| refused("Réponse d'embeddings inattendue"))
    }
}

/// Morceaux d'environ 1 200 caractères, coupés aux paragraphes quand il y en a.
pub(crate) fn pieces(body: &str) -> Vec<String> {
    const SIZE: usize = 1200;
    let (mut out, mut current) = (Vec::new(), String::new());
    for para in body.split("\n\n") {
        let chars: Vec<char> = para.chars().collect();
        for piece in chars.chunks(SIZE).map(|c| c.iter().collect::<String>()) {
            if !current.is_empty() && current.chars().count() + piece.chars().count() > SIZE {
                out.push(current.trim().to_string());
                current.clear();
            }
            current.push_str(&piece);
            current.push_str("\n\n");
        }
        if out.len() >= 200 {
            break;
        }
    }
    if !current.trim().is_empty() {
        out.push(current.trim().to_string());
    }
    out
}

/// Qdrant veut un UUID.
fn id_of(parts: &[&str]) -> String {
    let h: String = Sha256::digest(parts.join("\0").as_bytes()).iter().map(|b| format!("{b:02x}")).collect();
    format!("{}-{}-{}-{}-{}", &h[..8], &h[8..12], &h[12..16], &h[16..20], &h[20..32])
}

fn picture(path: &str) -> bool {
    let low = path.to_lowercase();
    ["png", "jpg", "jpeg", "gif", "webp"].iter().any(|e| low.ends_with(&format!(".{e}")))
}

impl App {
    fn rag_forget(&self, c: &Config, project: &str, space: &str, path: &str) -> Result<()> {
        let file = id_of(&[project, space, path]);
        c.meili(reqwest::Method::POST, "/documents/delete", Some(&json!({ "filter": format!("file = \"{file}\"") })))?;
        let filter = json!({ "filter": { "must": [{ "key": "file", "match": { "value": file } }] } });
        for kind in ["text", "image"] {
            let _ = c.qdrant(reqwest::Method::POST, kind, "/points/delete", Some(&filter)); // la collection peut ne pas exister
        }
        self.db.run("delete from rag_files where project=? and space=? and path=?", [project, space, path])?;
        Ok(())
    }

    fn rag_add(&self, c: &Config, project: &str, space: &str, path: &str, at: f64) -> Result<()> {
        let full = files::inside(&self.files().space_dir(project, space)?, path)?;
        let file = id_of(&[project, space, path]);
        let base = json!({ "file": file, "project": project, "scope": format!("{project}/{space}"), "space": space, "path": path });
        let with = |id: &str, body: &str| {
            let mut payload = base.clone();
            payload["id"] = id.into();
            payload["text"] = body.into();
            payload
        };
        if picture(path) {
            let data = base64::engine::general_purpose::STANDARD.encode(fs::read(full)?);
            let vector = c.embed("clip-image", &[data])?.remove(0);
            c.collection("image", vector.as_array().map_or(0, Vec::len))?;
            c.qdrant(reqwest::Method::PUT, "image", "/points?wait=true", Some(&json!({ "points": [{ "id": file, "vector": vector, "payload": with(&file, "(image)") }] })))?;
        } else {
            // Illisible : le fichier reste trouvable par son nom.
            let body: String = if path.to_lowercase().ends_with(".acrom") { String::new() } else { crate::office::extract(&full).unwrap_or_default().chars().take(240_000).collect() };
            let parts = pieces(&format!("{path}\n\n{body}"));
            let ids: Vec<String> = (0..parts.len()).map(|i| id_of(&[&file, &i.to_string()])).collect();
            for (n, batch) in parts.chunks(32).enumerate() {
                let vectors = c.embed("text", batch)?;
                c.collection("text", vectors.first().and_then(Value::as_array).map_or(0, Vec::len))?;
                let points: Vec<Value> = batch.iter().zip(vectors).enumerate().map(|(k, (t, v))| json!({ "id": ids[n * 32 + k], "vector": v, "payload": with(&ids[n * 32 + k], t) })).collect();
                c.qdrant(reqwest::Method::PUT, "text", "/points?wait=true", Some(&json!({ "points": points })))?;
            }
            let documents: Vec<Value> = parts.iter().zip(&ids).map(|(t, id)| with(id, t)).collect();
            c.meili(reqwest::Method::POST, "/documents?primaryKey=id", Some(&documents.into()))?;
        }
        self.db.run("insert into rag_files values(?,?,?,?) on conflict(project,space,path) do update set at=excluded.at", params![project, space, path, at])?;
        Ok(())
    }

    /// Seuls les fichiers nouveaux, modifiés ou disparus sont traités.
    fn rag_sync(&self, c: &Config, project: &str, space: &str) -> Result<()> {
        let mut known: HashMap<String, f64> = self.db.all("select path,at from rag_files where project=? and space=?", [project, space])?
            .iter().map(|r| (text(r, "path").to_string(), r.get("at").and_then(Value::as_f64).unwrap_or(0.0))).collect();
        let listed = files::listing(&self.files().space_dir(project, space)?)?;
        for e in listed.iter().filter(|e| e["folder"] != true && e["path"] != "SPACE.md" && e["size"].as_u64().unwrap_or(0) < 25_000_000).take(1500) {
            let (path, at) = (e["path"].as_str().unwrap_or_default(), e["at"].as_f64().unwrap_or(0.0));
            match known.remove(path) {
                Some(before) if (before - at).abs() < 1.0 => continue,
                Some(_) => self.rag_forget(c, project, space, path)?,
                None => {}
            }
            self.rag_add(c, project, space, path, at)?;
        }
        for path in known.keys() {
            self.rag_forget(c, project, space, path)?;
        }
        Ok(())
    }

    /// Cherche dans les Spaces autorisés, et nulle part ailleurs. Rend trois listes classées : sens, mots, images,
    /// chaque résultat sous la forme (space, path, texte).
    pub(crate) fn rag_search(&self, c: &Config, project: &str, spaces: &[String], query: &str) -> Result<Vec<Vec<(String, String, String)>>> {
        if spaces.is_empty() {
            return Ok(Vec::new());
        }
        c.meili(reqwest::Method::PATCH, "/settings", Some(&json!({ "filterableAttributes": ["file", "scope"], "searchableAttributes": ["path", "text"] })))?;
        for s in spaces {
            self.rag_sync(c, project, s)?;
        }
        let scopes: Vec<String> = spaces.iter().map(|s| format!("{project}/{s}")).collect();
        let filter = json!({ "must": [{ "key": "scope", "match": { "any": scopes } }] });
        // Même si un index renvoyait autre chose, rien ne sort du périmètre.
        let keep = |rows: Vec<&Value>| -> Vec<(String, String, String)> {
            rows.into_iter().filter(|r| r["scope"].as_str().is_some_and(|s| scopes.iter().any(|x| x == s)))
                .map(|r| { let f = |k: &str| r[k].as_str().unwrap_or_default().to_string(); (f("space"), f("path"), f("text")) }).collect()
        };
        let near = |kind: &str, embed: &str, limit: usize| -> Result<Value> {
            let vector = c.embed(embed, &[query.to_string()])?.remove(0);
            c.collection(kind, vector.as_array().map_or(0, Vec::len))?;
            c.qdrant(reqwest::Method::POST, kind, "/points/search", Some(&json!({ "vector": vector, "filter": filter, "limit": limit, "with_payload": true })))
        };
        let sense = near("text", "text", 20)?;
        let list = scopes.iter().map(|s| format!("\"{s}\"")).collect::<Vec<_>>().join(",");
        let words = c.meili(reqwest::Method::POST, "/search", Some(&json!({ "q": query, "filter": format!("scope IN [{list}]"), "limit": 20 })))?;
        let images = near("image", "clip-text", 4)?;
        let payloads = |v: &'_ Value| -> Vec<(String, String, String)> { keep(v["result"].as_array().into_iter().flatten().map(|p| &p["payload"]).collect()) };
        Ok(vec![payloads(&sense), keep(words["hits"].as_array().into_iter().flatten().collect()), payloads(&images)])
    }
}
