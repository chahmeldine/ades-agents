//! Workflow à nœuds : un fichier « nom.flow.json » d'un Space. Des nœuds reliés ; chacun reçoit le texte de
//! ceux qui le précèdent. « texte » : une consigne ; « ameliorer » : un modèle la réécrit ; « image » : une API
//! d'images (compatible OpenAI) réglée dans le Vault (IMAGE_API_URL, IMAGE_MODEL, IMAGE_API_KEY) la dessine.

use crate::{error::{refused, Result}, files, llm, App};
use base64::Engine as _;
use serde_json::{json, Map, Value};
use std::{collections::BTreeMap, time::Duration};

const MAX_NODES: usize = 30;

#[derive(Debug)]
pub(crate) struct Node {
    pub id: String,
    pub kind: String,
    pub text: String,
    pub size: String,
    pub inputs: Vec<String>,
}

/// Les nœuds dans l'ordre d'exécution. Un lien vers un nœud absent, un type inconnu ou une boucle sont refusés.
pub(crate) fn plan(flow: &str) -> Result<Vec<Node>> {
    let flow: Value = serde_json::from_str(flow).map_err(|_| refused("Ce workflow est illisible."))?;
    let nodes = flow["nodes"].as_array().filter(|n| !n.is_empty() && n.len() <= MAX_NODES).ok_or_else(|| refused("Un workflow a de 1 à 30 nœuds."))?;
    let mut waiting: BTreeMap<String, Node> = BTreeMap::new();
    for n in nodes {
        let of = |k: &str| n[k].as_str().unwrap_or_default().to_string();
        let id = of("id");
        if id.is_empty() || id.len() > 40 || !id.chars().all(|c| c.is_ascii_alphanumeric() || c == '-') || !["texte", "ameliorer", "image"].contains(&of("type").as_str()) {
            return Err(refused("Un nœud a un identifiant et un type : texte, ameliorer ou image."));
        }
        if waiting.insert(id.clone(), Node { id, kind: of("type"), text: of("text"), size: of("size"), inputs: Vec::new() }).is_some() {
            return Err(refused("Deux nœuds ont le même identifiant."));
        }
    }
    for link in flow["links"].as_array().into_iter().flatten() {
        let (from, to) = (link[0].as_str().unwrap_or_default().to_string(), link[1].as_str().unwrap_or_default());
        if !waiting.contains_key(&from) {
            return Err(refused("Un lien part d'un nœud qui n'existe pas."));
        }
        waiting.get_mut(to).ok_or_else(|| refused("Un lien mène à un nœud qui n'existe pas."))?.inputs.push(from);
    }
    let mut ordered: Vec<Node> = Vec::new();
    while !waiting.is_empty() {
        let ready = waiting.values().find(|n| n.inputs.iter().all(|i| ordered.iter().any(|o| &o.id == i))).map(|n| n.id.clone());
        let id = ready.ok_or_else(|| refused("Les liens forment une boucle."))?;
        ordered.extend(waiting.remove(&id));
    }
    Ok(ordered)
}

impl App {
    /// Exécute un workflow. Chaque image produite est un nouveau fichier à côté du workflow.
    pub(crate) fn run_flow(&self, project: &str, space: &str, path: &str) -> Result<Value> {
        let folder = self.files().space_dir(project, space)?;
        let stem = path.strip_suffix(".flow.json").ok_or_else(|| refused("Ce fichier n'est pas un workflow."))?;
        let text = std::fs::read_to_string(files::inside(&folder, path)?).map_err(|_| refused("Workflow introuvable."))?;
        let mut said: BTreeMap<String, String> = BTreeMap::new();
        let mut outputs = Map::new();
        for node in plan(&text)? {
            let input: Vec<&str> = node.inputs.iter().filter_map(|i| said.get(i)).map(String::as_str).chain(Some(node.text.trim()).filter(|t| node.kind != "ameliorer" && !t.is_empty())).collect();
            let input = input.join("\n");
            if input.trim().is_empty() {
                return Err(refused(format!("Le nœud « {} » n'a rien à traiter.", node.id)));
            }
            let out = match node.kind.as_str() {
                "texte" => input,
                "ameliorer" => {
                    let how = if node.text.trim().is_empty() { "Réécris cette demande en une consigne précise pour un générateur d'images." } else { node.text.trim() };
                    let prompt = format!("{how}\nRéponds par le texte seul, sans commentaire.\n\n{input}");
                    llm::ask_level(self, "four", None)?(&prompt, &[]).map_err(refused)?.text.trim().to_string()
                }
                _ => {
                    let bytes = self.draw(project, space, &input, &node.size)?;
                    let name = (1..1000)
                        .map(|n| format!("{stem}-{}-{n}.png", node.id))
                        .find(|p| files::inside(&folder, p).is_ok_and(|full| !full.exists()))
                        .ok_or_else(|| refused("Trop d'images pour ce nœud."))?;
                    self.files().save_as(&folder, &name, &bytes, "Workflow", None)?;
                    name
                }
            };
            outputs.insert(node.id.clone(), json!(out));
            said.insert(node.id, out);
        }
        Ok(json!({ "outputs": outputs }))
    }

    pub(crate) fn draw(&self, project: &str, space: &str, prompt: &str, size: &str) -> Result<Vec<u8>> {
        let get = |key: &str| self.space_secret(project, space, key).ok().filter(|v| !v.trim().is_empty());
        let base = get("IMAGE_API_URL").ok_or_else(|| refused("Aucun générateur d'images : ajoute IMAGE_API_URL et IMAGE_MODEL (et IMAGE_API_KEY) dans le Vault."))?;
        let model = get("IMAGE_MODEL").ok_or_else(|| refused("Ajoute IMAGE_MODEL dans le Vault : le nom du modèle d'images."))?;
        let size = if ["512x512", "1024x1024", "1024x1536", "1536x1024"].contains(&size) { size } else { "1024x1024" };
        let client = reqwest::blocking::Client::builder().timeout(Duration::from_secs(300)).build().map_err(|_| refused("Connexion impossible"))?;
        let mut request = client.post(format!("{}/images/generations", base.trim_end_matches('/'))).json(&json!({ "model": model, "prompt": prompt, "size": size, "n": 1 }));
        if let Some(key) = get("IMAGE_API_KEY") {
            request = request.bearer_auth(key);
        }
        let reply = request.send().map_err(|_| refused("Le générateur d'images ne répond pas."))?;
        let status = reply.status();
        let body: Value = reply.json().unwrap_or_default();
        self.audit("IMAGE_API_KEY", &format!("image demandée à {model}"), status.is_success())?;
        if !status.is_success() {
            return Err(refused(format!("Le générateur d'images a refusé ({}).", status.as_u16())));
        }
        let first = &body["data"][0];
        if let Some(data) = first["b64_json"].as_str() {
            return base64::engine::general_purpose::STANDARD.decode(data).map_err(|_| refused("Image illisible."));
        }
        let url = first["url"].as_str().filter(|u| u.starts_with("https://") || u.starts_with(base.trim_end_matches('/'))).ok_or_else(|| refused("Le générateur n'a pas rendu d'image."))?;
        let bytes = client.get(url).send().and_then(|r| r.error_for_status()).and_then(|r| r.bytes()).map_err(|_| refused("Image introuvable chez le générateur."))?;
        Ok(bytes.to_vec())
    }
}

#[cfg(test)]
mod tests {
    #[test]
    fn les_noeuds_s_executent_dans_l_ordre_et_sans_boucle() {
        let flow = r#"{"nodes":[{"id":"b","type":"image"},{"id":"a","type":"texte","text":"un chat"}],"links":[["a","b"]]}"#;
        let order: Vec<String> = super::plan(flow).unwrap().into_iter().map(|n| n.id).collect();
        assert_eq!(order, ["a", "b"]);
        let loop_ = r#"{"nodes":[{"id":"a","type":"texte"},{"id":"b","type":"texte"}],"links":[["a","b"],["b","a"]]}"#;
        assert!(super::plan(loop_).is_err());
        assert!(super::plan(r#"{"nodes":[{"id":"../x","type":"image"}]}"#).is_err());
    }
}
