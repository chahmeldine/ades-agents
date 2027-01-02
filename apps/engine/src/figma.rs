//! Importer un projet Figma par son lien. Le token (FIGMA_TOKEN) reste dans le Vault : il ne part que vers Figma.

use crate::{error::{refused, Result}, App};
use base64::Engine as _;
use serde_json::{json, Map, Value};
use std::{collections::BTreeSet, io::Read, time::Duration};

const API: &str = "https://api.figma.com";
const FILE_MAX: u64 = 150_000_000;
const IMAGE_MAX: u64 = 25_000_000;
const IMAGES_MAX: usize = 300;

/// La clé du fichier et, si le lien vise une planche, son identifiant.
fn target(link: &str) -> Option<(String, Option<String>)> {
    let url = reqwest::Url::parse(link.trim()).ok()?;
    let host = url.host_str()?;
    if host != "figma.com" && !host.ends_with(".figma.com") {
        return None;
    }
    let mut parts = url.path_segments()?;
    parts.find(|p| ["file", "design", "proto"].contains(p))?;
    let key = parts.next().filter(|k| k.len() > 5 && k.chars().all(|c| c.is_ascii_alphanumeric()))?.to_string();
    let node = url.query_pairs().find(|(k, _)| k == "node-id").map(|(_, v)| v.replace('-', ":")).filter(|v| v.chars().all(|c| c.is_ascii_digit() || ":;I".contains(c)));
    // « 0:1 » est la première page, pas une planche.
    Some((key, node.filter(|n| !n.is_empty() && n != "0:1")))
}

fn image_refs(node: &Value, out: &mut BTreeSet<String>) {
    for paint in node["fills"].as_array().into_iter().flatten() {
        if let Some(r) = paint["imageRef"].as_str() {
            out.insert(r.to_string());
        }
    }
    for child in node["children"].as_array().into_iter().flatten() {
        image_refs(child, out);
    }
}

fn get(request: reqwest::blocking::RequestBuilder, max: u64) -> Result<Vec<u8>> {
    let res = request.send().map_err(|_| refused("Figma est injoignable."))?;
    match res.status().as_u16() {
        200..=299 => {}
        401 | 403 => return Err(refused("Figma refuse l'accès : vérifie le token FIGMA_TOKEN dans le Vault et que ton compte peut ouvrir ce fichier.")),
        404 => return Err(refused("Fichier Figma introuvable avec ce compte.")),
        429 => return Err(refused("Figma limite le nombre de demandes. Réessaie dans quelques minutes.")),
        _ => return Err(refused("Figma n'a pas donné ce fichier.")),
    }
    let mut bytes = Vec::new();
    res.take(max + 1).read_to_end(&mut bytes).map_err(|_| refused("Figma a coupé la connexion."))?;
    if bytes.len() as u64 > max { Err(refused("Ce fichier Figma est trop lourd. Copie le lien d'une seule planche.")) } else { Ok(bytes) }
}

impl App {
    pub(crate) fn figma_import(&self, project: &str, space: &str, link: &str) -> Result<Value> {
        let (key, node) = target(link).ok_or_else(|| refused("Ce n'est pas le lien d'un fichier Figma (figma.com/design/…)."))?;
        let Ok(token) = self.space_secret(project, space, "FIGMA_TOKEN") else { return Ok(json!({ "needs": "FIGMA_TOKEN" })) };
        let out = self.figma_read(API, &token, &key, node.as_deref());
        self.audit("FIGMA_TOKEN", &format!("lecture du fichier Figma {key}"), out.is_ok())?;
        out
    }

    fn figma_read(&self, api: &str, token: &str, key: &str, node: Option<&str>) -> Result<Value> {
        let client = reqwest::blocking::Client::builder().timeout(Duration::from_secs(120)).build().map_err(|_| refused("Connexion impossible"))?;
        let ask = |path: String| client.get(format!("{api}/v1/files/{key}{path}")).header("X-Figma-Token", token);
        let odd = || refused("Réponse de Figma illisible.");
        let raw = match node {
            Some(id) => get(ask("/nodes".into()).query(&[("ids", id), ("geometry", "paths")]), FILE_MAX)?,
            None => get(ask(String::new()).query(&[("geometry", "paths")]), FILE_MAX)?,
        };
        let mut file: Value = serde_json::from_slice(&raw).map_err(|_| odd())?;
        let document = match node {
            Some(id) => file["nodes"][id]["document"].take(),
            None => file["document"].take(),
        };
        if !document.is_object() {
            return Err(refused("Cette planche n'existe plus dans le fichier Figma."));
        }
        let mut refs = BTreeSet::new();
        image_refs(&document, &mut refs);
        let mut images = Map::new();
        if !refs.is_empty() {
            let list: Value = serde_json::from_slice(&get(ask("/images".into()), 20_000_000)?).map_err(|_| odd())?;
            for r in refs.iter().take(IMAGES_MAX) {
                let Some(url) = list["meta"]["images"][r].as_str().filter(|u| u.starts_with("https://") || u.starts_with(api)) else { continue };
                // Le token ne part pas vers le serveur d'images. Une image perdue n'arrête pas l'import.
                if let Ok(bytes) = get(client.get(url), IMAGE_MAX) {
                    images.insert(r.clone(), base64::engine::general_purpose::STANDARD.encode(bytes).into());
                }
            }
        }
        Ok(json!({ "name": file["name"], "document": document, "images": images }))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::Write;

    #[test]
    fn le_lien_donne_le_fichier_et_la_planche() {
        assert_eq!(target("https://www.figma.com/design/AbC123xyz/Mon-projet?node-id=12-34&t=x"), Some(("AbC123xyz".into(), Some("12:34".into()))));
        assert_eq!(target("https://www.figma.com/file/AbC123xyz/Mon-projet?node-id=0-1"), Some(("AbC123xyz".into(), None)));
        assert_eq!(target("https://figma.com.piege.example/design/AbC123xyz/x"), None);
        assert_eq!(target("https://www.figma.com/community/plugin/1"), None);
    }

    #[test]
    fn le_token_ne_part_pas_vers_le_serveur_d_images() {
        let server = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
        let api = format!("http://{}", server.local_addr().unwrap());
        let image = format!("{api}/image");
        let seen = std::thread::spawn(move || {
            let mut seen = Vec::new();
            for _ in 0..3 {
                let (mut s, _) = server.accept().unwrap();
                let (mut head, mut b) = (Vec::new(), [0u8; 1]);
                while !head.ends_with(b"\r\n\r\n") && s.read(&mut b).unwrap() == 1 { head.push(b[0]); }
                let head = String::from_utf8_lossy(&head).to_lowercase();
                let body = if head.starts_with("get /image") { "octets".to_string() }
                    else if head.contains("/images ") { json!({ "meta": { "images": { "r1": image } } }).to_string() }
                    else { json!({ "name": "Essai", "document": { "children": [{ "fills": [{ "type": "IMAGE", "imageRef": "r1" }] }] } }).to_string() };
                write!(s, "HTTP/1.1 200 OK\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{body}", body.len()).unwrap();
                seen.push((head.lines().next().unwrap().to_string(), head.contains("x-figma-token: secret")));
            }
            seen
        });
        let d = std::env::temp_dir().join(format!("ades-figma-{}", crate::db::uid()));
        std::fs::create_dir_all(&d).unwrap();
        let app = App::new(d.clone(), d.join("workspace"), std::ffi::OsString::new()).unwrap();
        let got = app.figma_read(&api, "secret", "abc", None).unwrap();
        assert_eq!((got["name"].as_str(), got["images"]["r1"].as_str()), (Some("Essai"), Some("b2N0ZXRz")));
        assert_eq!(seen.join().unwrap().iter().map(|s| s.1).collect::<Vec<_>>(), [true, true, false]);
    }
}
