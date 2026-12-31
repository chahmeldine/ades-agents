//! Workflow à nœuds : un fichier « nom.flow.json » d'un Space. Chaque nœud reçoit ce que produisent ceux
//! qui le précèdent. Une liste fait tourner la suite une fois par élément ; un juge renvoie au travail
//! tant que le critère n'est pas tenu. Un nœud « agent » confie une mission à l'agent d'un Space.

use crate::{error::{refused, Error, Result}, files, llm, papers, studio, App};
use base64::Engine as _;
use serde::Deserialize;
use serde_json::{json, Map, Value};
use std::{collections::{BTreeMap, BTreeSet}, path::Path, sync::Arc, time::Duration};

const MAX_NODES: usize = 40;
const MAX_ITEMS: usize = 25;
const KINDS: [&str; 12] = ["texte", "liste", "fichier", "ia", "agent", "image", "visuel", "retouche", "montage", "document", "mail", "juge"];
const PICTURES: [&str; 5] = ["png", "jpg", "jpeg", "webp", "gif"];

#[derive(Debug, Default)]
pub(crate) struct Node {
    pub id: String,
    pub kind: String,
    pub inputs: Vec<String>,
    /// Les réglages du nœud (tout sauf sa place à l'écran).
    pub set: BTreeMap<String, String>,
}

impl Node {
    fn get(&self, key: &str) -> &str {
        self.set.get(key).map_or("", |v| v.trim())
    }
}

/// Qui fait tourner le workflow : cela décide de ce qui peut partir sans redemander.
pub(crate) enum By<'a> {
    Person,
    Schedule,
    Agent(&'a str),
}

/// Un Space du projet, pour les nœuds « agent ».
#[derive(Deserialize, Default, Clone)]
pub(crate) struct Team {
    #[serde(default, rename = "projectName")]
    pub project_name: String,
    #[serde(default)]
    pub spaces: Vec<crate::agents::Space>,
}

pub(crate) struct Run<'a> {
    pub by: By<'a>,
    /// Absent pour un agent : un workflow qu'il lance ne lance pas d'autres agents.
    pub app: Option<(&'a Arc<App>, &'a Team)>,
}

fn ancestors(nodes: &[Node], id: &str) -> BTreeSet<String> {
    let mut seen = BTreeSet::new();
    let mut left = vec![id.to_string()];
    while let Some(one) = left.pop() {
        for input in nodes.iter().filter(|n| n.id == one).flat_map(|n| &n.inputs) {
            if seen.insert(input.clone()) {
                left.push(input.clone());
            }
        }
    }
    seen
}

/// Les nœuds dans l'ordre d'exécution. Lien vers un nœud absent, type inconnu ou boucle de liens : refusés.
pub(crate) fn plan(flow: &str) -> Result<Vec<Node>> {
    let flow: Value = serde_json::from_str(flow).map_err(|_| refused("Ce workflow est illisible."))?;
    let nodes = flow["nodes"].as_array().filter(|n| !n.is_empty() && n.len() <= MAX_NODES).ok_or_else(|| refused("Un workflow a de 1 à 40 nœuds."))?;
    let mut waiting: BTreeMap<String, Node> = BTreeMap::new();
    for n in nodes {
        let of = |k: &str| n[k].as_str().unwrap_or_default().to_string();
        let (id, mut kind) = (of("id"), of("type"));
        if kind == "ameliorer" {
            kind = "ia".into();
        }
        if id.is_empty() || id.len() > 40 || !id.chars().all(|c| c.is_ascii_alphanumeric() || c == '-') || !KINDS.contains(&kind.as_str()) {
            return Err(refused(format!("Un nœud a un identifiant et un type parmi : {}.", KINDS.join(", "))));
        }
        let set = n.as_object().into_iter().flatten().filter(|(k, _)| !["id", "type", "x", "y"].contains(&k.as_str())).map(|(k, v)| (k.clone(), v.as_str().map_or_else(|| v.to_string(), str::to_string))).collect();
        if waiting.insert(id.clone(), Node { id, kind, inputs: Vec::new(), set }).is_some() {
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
        let id = ready.ok_or_else(|| refused("Les liens forment une boucle : pour recommencer, ajoute un nœud « juge »."))?;
        ordered.extend(waiting.remove(&id));
    }
    for n in ordered.iter().filter(|n| n.kind == "juge" && !n.get("back").is_empty()) {
        if !ancestors(&ordered, &n.id).contains(n.get("back")) {
            return Err(refused("Un juge ne renvoie qu'à un nœud qui le précède."));
        }
    }
    Ok(ordered)
}

/// Les fichiers du Space avec leur date, pour voir ce qu'une mission a produit.
fn stamps(folder: &Path, dir: &Path, out: &mut BTreeMap<String, std::time::SystemTime>) {
    for entry in std::fs::read_dir(dir).into_iter().flatten().flatten().take(3000) {
        let path = entry.path();
        let name = entry.file_name().to_string_lossy().into_owned();
        if name.starts_with('.') || name == "SPACE.md" || name == "node_modules" {
            continue;
        }
        if path.is_dir() {
            stamps(folder, &path, out);
        } else if let (Ok(relative), Ok(at)) = (path.strip_prefix(folder), entry.metadata().and_then(|m| m.modified())) {
            out.insert(relative.to_string_lossy().replace('\\', "/"), at);
        }
    }
}

struct Flow<'a> {
    app: &'a App,
    project: &'a str,
    space: &'a str,
    folder: std::path::PathBuf,
    stem: String,
}

impl Flow<'_> {
    fn is_file(&self, value: &str) -> bool {
        !value.contains('\n') && value.len() < 300 && files::inside(&self.folder, value).is_ok_and(|p| p.is_file())
    }

    /// Un nom libre à côté du workflow.
    fn name(&self, id: &str, ext: &str) -> Result<String> {
        (1..1000)
            .map(|n| format!("{}-{id}-{n}.{ext}", self.stem))
            .find(|p| files::inside(&self.folder, p).is_ok_and(|full| !full.exists()))
            .ok_or_else(|| refused("Trop de résultats pour ce nœud : fais le ménage."))
    }

    fn save(&self, id: &str, ext: &str, bytes: &[u8]) -> Result<String> {
        let name = self.name(id, ext)?;
        self.app.files().save_as(&self.folder, &name, bytes, "Workflow", None)?;
        Ok(name)
    }

    /// Le texte des entrées (un fichier est lu) et les images à montrer au modèle.
    fn read(&self, values: &[String]) -> (String, Vec<String>) {
        let mut images = Vec::new();
        let text: Vec<String> = values.iter().map(|v| {
            if !self.is_file(v) {
                return v.clone();
            }
            let Ok(full) = files::inside(&self.folder, v) else { return v.clone() };
            if PICTURES.contains(&studio::extension(v).as_str()) {
                images.push(full.to_string_lossy().into_owned());
                return format!("(image {v} jointe)");
            }
            format!("Fichier {v} :\n{}", crate::office::extract(&full).unwrap_or_default().chars().take(20_000).collect::<String>())
        }).collect();
        (text.join("\n"), images)
    }

    fn ask(&self, level: &str, prompt: &str, images: &[String]) -> Result<String> {
        Ok(llm::ask_level(self.app, level, None)?(prompt, images).map_err(refused)?.text.trim().to_string())
    }
}

/// Retire l'emballage ``` qu'un modèle met souvent autour d'un code.
fn bare(text: &str) -> &str {
    let text = text.trim();
    let Some(inside) = text.strip_prefix("```") else { return text };
    inside.split_once('\n').map_or(inside, |(_, rest)| rest).trim_end().trim_end_matches("```")
}

fn paragraphs(text: &str) -> String {
    if text.trim_start().starts_with('<') {
        return text.to_string();
    }
    let escaped = text.replace('&', "&amp;").replace('<', "&lt;").replace('>', "&gt;");
    escaped.lines().map(|l| match l.strip_prefix("# ") {
        Some(title) => format!("<h1>{title}</h1>"),
        None if l.trim().is_empty() => String::new(),
        None => format!("<p>{l}</p>"),
    }).collect()
}

fn verdict(reply: &str) -> (bool, String) {
    let cut = reply.find('{').zip(reply.rfind('}')).filter(|(a, b)| a < b).and_then(|(a, b)| serde_json::from_str::<Value>(&reply[a..=b]).ok()).unwrap_or_default();
    (cut["ok"] == true, cut["reason"].as_str().unwrap_or("réponse illisible du juge").to_string())
}

impl App {
    /// Exécute un workflow. « told » reçoit l'état de chaque nœud au fil de l'eau.
    pub(crate) fn run_flow(&self, project: &str, space: &str, path: &str, run: &Run, told: &mut dyn FnMut(&str, &str, &[String])) -> Result<Value> {
        let folder = self.files().space_dir(project, space)?;
        let stem = path.strip_suffix(".flow.json").ok_or_else(|| refused("Ce fichier n'est pas un workflow."))?.to_string();
        let text = std::fs::read_to_string(files::inside(&folder, path)?).map_err(|_| refused("Workflow introuvable."))?;
        let nodes = plan(&text)?;
        let flow = Flow { app: self, project, space, folder, stem };
        let mut done: BTreeMap<String, Vec<String>> = BTreeMap::new();
        let mut feedback: BTreeMap<String, String> = BTreeMap::new();
        let mut tries: BTreeMap<String, u32> = BTreeMap::new();
        let (mut at, mut redo): (usize, Option<BTreeSet<String>>) = (0, None);
        while at < nodes.len() {
            let node = &nodes[at];
            // Pendant une reprise, seuls le nœud visé et ce qui en dépend recommencent.
            if done.contains_key(&node.id) && redo.as_ref().is_some_and(|r| !r.contains(&node.id)) {
                at += 1;
                continue;
            }
            told(&node.id, "en cours", &[]);
            let inputs: Vec<&Vec<String>> = node.inputs.iter().filter_map(|i| done.get(i)).collect();
            let out = flow.node(node, &inputs, feedback.get(&node.id).map_or("", String::as_str), run);
            let out = match out {
                Ok(out) => out,
                Err(e) => {
                    let why = crate::tools::said(e);
                    told(&node.id, "échec", std::slice::from_ref(&why));
                    return Err(Error::Refused(format!("Nœud « {} » : {why}", node.id)));
                }
            };
            if node.kind == "juge" {
                let (text, images) = flow.read(&out);
                let reply = flow.ask("five", &format!("Critère à tenir : {}\n\nRésultat à juger :\n{text}\n\nRéponds par ce JSON seul : {{\"ok\": true ou false, \"reason\": \"pourquoi, en une phrase\"}}", node.get("text")), &images)?;
                let (ok, reason) = verdict(&reply);
                if !ok {
                    let back = node.get("back").to_string();
                    let max: u32 = node.get("max").parse().unwrap_or(3).clamp(1, 6);
                    let tried = tries.entry(node.id.clone()).or_insert(1);
                    if back.is_empty() || *tried >= max {
                        told(&node.id, "échec", std::slice::from_ref(&reason));
                        return Err(refused(format!("Le juge « {} » refuse après {tried} essai(s) : {reason}", node.id)));
                    }
                    *tried += 1;
                    told(&node.id, "à refaire", std::slice::from_ref(&reason));
                    feedback.insert(back.clone(), reason);
                    at = nodes.iter().position(|n| n.id == back).unwrap_or(0);
                    redo = Some(nodes.iter().filter(|n| n.id == back || ancestors(&nodes, &n.id).contains(&back)).map(|n| n.id.clone()).collect());
                    for id in redo.iter().flatten() {
                        done.remove(id);
                    }
                    continue;
                }
            }
            told(&node.id, "fait", &out);
            done.insert(node.id.clone(), out);
            at += 1;
        }
        Ok(json!({ "outputs": done.into_iter().map(|(k, v)| (k, json!(v))).collect::<Map<_, _>>() }))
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

/// Lance le workflow en arrière-plan ; « flow_state » dit où il en est.
pub(crate) fn start(app: &Arc<App>, project: &str, space: &str, path: &str, team: Team, scheduled: bool) -> Result<()> {
    let key = format!("{project}\n{space}\n{path}");
    {
        let mut flows = app.flows.lock().unwrap_or_else(|e| e.into_inner());
        if flows.get(&key).is_some_and(|f| f["running"] == true) {
            return Err(refused("Ce workflow tourne déjà."));
        }
        flows.insert(key.clone(), json!({ "running": true, "nodes": {} }));
    }
    let (app, project, space, path) = (app.clone(), project.to_string(), space.to_string(), path.to_string());
    std::thread::spawn(move || {
        let run = Run { by: if scheduled { By::Schedule } else { By::Person }, app: Some((&app, &team)) };
        let update = |change: &dyn Fn(&mut Value)| {
            if let Some(f) = app.flows.lock().unwrap_or_else(|e| e.into_inner()).get_mut(&key) {
                change(f);
            }
        };
        let done = app.run_flow(&project, &space, &path, &run, &mut |id, state, values| update(&|f| f["nodes"][id] = json!({ "state": state, "values": values })));
        let error = done.err().map(crate::tools::said);
        update(&|f| {
            f["running"] = json!(false);
            f["error"] = json!(error);
        });
    });
    Ok(())
}

impl App {
    pub(crate) fn flow_state(&self, project: &str, space: &str, path: &str) -> Value {
        self.flows.lock().unwrap_or_else(|e| e.into_inner()).get(&format!("{project}\n{space}\n{path}")).cloned().unwrap_or_else(|| json!({ "running": false, "nodes": {} }))
    }

    /// Ce que fait un workflow, sans la place des nœuds : une répétition s'arrête si cela change.
    pub(crate) fn flow_print(&self, project: &str, space: &str, path: &str) -> Result<String> {
        let folder = self.files().space_dir(project, space)?;
        let text = std::fs::read_to_string(files::inside(&folder, path)?).map_err(|_| refused("Workflow introuvable."))?;
        Ok(format!("{:?}", plan(&text)?))
    }
}

impl Flow<'_> {
    /// Un nœud : répété pour chaque élément d'une liste, sauf ceux qui rassemblent tout.
    fn node(&self, node: &Node, inputs: &[&Vec<String>], feedback: &str, run: &Run) -> Result<Vec<String>> {
        let all: Vec<String> = inputs.iter().flat_map(|v| v.iter().cloned()).collect();
        let needs = || if all.is_empty() && node.get("text").is_empty() { Err(refused("Ce nœud n'a rien à traiter.")) } else { Ok(()) };
        Ok(match node.kind.as_str() {
            "texte" => {
                let mut text = all.join("\n");
                if !node.get("text").is_empty() {
                    text = [text.as_str(), node.get("text")].iter().filter(|t| !t.is_empty()).copied().collect::<Vec<_>>().join("\n");
                }
                if !feedback.is_empty() {
                    text.push_str(&format!("\nÀ corriger : {feedback}"));
                }
                if text.is_empty() {
                    return Err(refused("Écris le texte de ce nœud."));
                }
                vec![text]
            }
            "liste" => {
                let source = if node.get("text").is_empty() { all.join("\n") } else { node.get("text").to_string() };
                let items: Vec<String> = source.lines().map(|l| l.trim().trim_start_matches(['-', '*']).trim().to_string()).filter(|l| !l.is_empty()).collect();
                if items.is_empty() || items.len() > MAX_ITEMS {
                    return Err(refused("Une liste a de 1 à 25 lignes."));
                }
                items
            }
            "fichier" => {
                let files: Vec<String> = node.get("file").lines().map(str::trim).filter(|f| !f.is_empty()).map(str::to_string).collect();
                if files.is_empty() || !files.iter().all(|f| self.is_file(f)) {
                    return Err(refused("Choisis un fichier du Space."));
                }
                files
            }
            "juge" => {
                if all.is_empty() || node.get("text").is_empty() {
                    return Err(refused("Un juge a un résultat à juger et un critère."));
                }
                all
            }
            "montage" => vec![self.montage(node, &all)?],
            "document" => {
                needs()?;
                let (text, _) = self.read(&all);
                let html = paragraphs(&[node.get("text"), &text].iter().filter(|t| !t.is_empty()).copied().collect::<Vec<_>>().join("\n"));
                match node.get("format") {
                    "pdf" => {
                        let page = studio::sealed(&self.folder, &html, "@page{size:A4;margin:18mm}body{font:11pt sans-serif;line-height:1.45}")?;
                        vec![self.save(&node.id, "pdf", &studio::pdf(&page)?)?]
                    }
                    "md" => vec![self.save(&node.id, "md", text.as_bytes())?],
                    "pptx" => {
                        let slides: Vec<Value> = text.split("\n\n").filter(|b| !b.trim().is_empty()).map(|b| {
                            let mut lines = b.lines();
                            json!({ "title": lines.next().unwrap_or_default().trim_start_matches('#').trim(), "lines": lines.collect::<Vec<_>>() })
                        }).collect();
                        vec![self.save(&node.id, "pptx", &papers::presentation(&slides)?)?]
                    }
                    _ => {
                        let name = self.name(&node.id, "docx")?;
                        crate::office::write_docx(&self.app.files(), &self.folder, &name, &html)?;
                        vec![name]
                    }
                }
            }
            "mail" => vec![self.mail(node, &all, run)?],
            "agent" => self.agent(node, &all, feedback, run)?,
            _ => {
                needs()?;
                let turns = inputs.iter().map(|v| v.len()).max().unwrap_or(1).max(1);
                let mut out = Vec::new();
                for i in 0..turns.min(MAX_ITEMS) {
                    let one: Vec<String> = inputs.iter().filter_map(|v| v.get(i).or_else(|| v.last())).cloned().collect();
                    out.push(self.one(node, &one, feedback)?);
                }
                out
            }
        })
    }

    fn one(&self, node: &Node, values: &[String], feedback: &str) -> Result<String> {
        let (input, images) = self.read(values);
        let fix = if feedback.is_empty() { String::new() } else { format!("\nUn contrôle a refusé l'essai précédent. À corriger : {feedback}") };
        let prompt = [node.get("text"), input.as_str()].iter().filter(|t| !t.is_empty()).copied().collect::<Vec<_>>().join("\n");
        Ok(match node.kind.as_str() {
            "ia" => self.ask("four", &format!("{}\nRéponds par le résultat seul, sans commentaire.{fix}\n\n{input}", if node.get("text").is_empty() { "Améliore ce texte." } else { node.get("text") }), &images)?,
            "image" => {
                let bytes = self.app.draw(self.project, self.space, &format!("{prompt}{fix}"), node.get("size"))?;
                self.save(&node.id, "png", &bytes)?
            }
            "visuel" => {
                let (w, h) = node.get("size").split_once('x').unwrap_or(("1080", "1080"));
                let (w, h): (u32, u32) = (w.parse().unwrap_or(1080).clamp(64, 2048), h.parse().unwrap_or(1080).clamp(64, 2048));
                let html = self.ask("four", &format!("Compose ce visuel en une page HTML avec CSS intégré, de {w} sur {h} pixels, sans script ni adresse web. Les images locales s'écrivent <img src=\"nom\">. Réponds par le HTML seul.{fix}\n\n{prompt}"), &images)?;
                let page = studio::sealed(&self.folder, bare(&html), &format!("html,body{{margin:0;width:{w}px;height:{h}px;overflow:hidden}}"))?;
                self.save(&node.id, "png", &studio::shot(&page, w, h)?)?
            }
            "retouche" => {
                let source = values.iter().find(|v| self.is_file(v) && PICTURES.contains(&studio::extension(v).as_str())).ok_or_else(|| refused("Relie une image à retoucher."))?;
                let value: f64 = node.get("value").parse().unwrap_or(0.0);
                let op = match node.get("op") {
                    "" | "gray" => json!({ "op": "gray" }),
                    "resize" => json!({ "op": "resize", "width": if value > 0.0 { value } else { 800.0 }, "height": 8000 }),
                    "rotate" => json!({ "op": "rotate", "degrees": if value == 0.0 { 90.0 } else { value } }),
                    "flip" => json!({ "op": "flip" }),
                    other => json!({ "op": other, "value": value }),
                };
                let out = self.name(&node.id, "png")?;
                let bytes = studio::edit_image(&self.folder, source, &out, &[op])?;
                self.app.files().save_as(&self.folder, &out, &bytes, "Workflow", None)?;
                out
            }
            _ => return Err(refused("Nœud inconnu.")),
        })
    }

    fn montage(&self, node: &Node, values: &[String]) -> Result<String> {
        const SOUND: [&str; 6] = ["mp3", "wav", "ogg", "m4a", "flac", "aac"];
        let media: Vec<&String> = values.iter().filter(|v| self.is_file(v)).collect();
        if media.is_empty() {
            return Err(refused("Relie des images, des vidéos ou des sons à monter."));
        }
        let sound_only = media.iter().all(|m| SOUND.contains(&studio::extension(m).as_str()));
        let seconds: f64 = node.get("seconds").parse().unwrap_or(3.0);
        let clips: Vec<Value> = media.iter().enumerate().map(|(i, m)| {
            let ext = studio::extension(m);
            let mut clip = json!({ "file": m, "fade": if sound_only { 0.0 } else { 0.3 } });
            if PICTURES.contains(&ext.as_str()) {
                clip["seconds"] = json!(seconds.clamp(0.5, 60.0));
            }
            if i == 0 && !node.get("text").is_empty() && !sound_only {
                clip["text"] = json!(node.get("text"));
            }
            clip
        }).collect();
        let out = self.name(&node.id, if sound_only { "mp3" } else { "mp4" })?;
        let mut spec = json!({ "size": if node.get("size").is_empty() { "1280x720" } else { node.get("size") }, "clips": clips, "out": out });
        if !node.get("file").is_empty() {
            spec["music"] = json!({ "file": node.get("file"), "volume": 0.3 });
        }
        let bytes = studio::render_montage(&self.folder, &spec, &out)?;
        self.app.files().save_as(&self.folder, &out, &bytes, "Workflow", None)?;
        // Le montage reste modifiable à la main.
        let plan = out.rsplit_once('.').map_or(out.as_str(), |(a, _)| a);
        self.app.files().save_as(&self.folder, &format!("{plan}.montage.json"), serde_json::to_string_pretty(&spec).unwrap_or_default().as_bytes(), "Workflow", None)?;
        Ok(out)
    }

    fn mail(&self, node: &Node, values: &[String], run: &Run) -> Result<String> {
        let files: Vec<&str> = values.iter().filter(|v| self.is_file(v)).map(String::as_str).collect();
        let text: Vec<&str> = values.iter().filter(|v| !self.is_file(v)).map(String::as_str).collect();
        let line = |v: &str| v.replace(['\n', '\r'], " ");
        let mut note = format!("À : {}\nObjet : {}\n", line(node.get("to")), line(node.get("subject")));
        if !files.is_empty() {
            note.push_str(&format!("Joindre : {}\n", files.join(", ")));
        }
        note.push_str(&format!("\n{}\n", [node.get("text"), &text.join("\n\n")].iter().filter(|t| !t.is_empty()).copied().collect::<Vec<_>>().join("\n\n")));
        if let By::Agent(mission) = run.by {
            let asked = self.app.asked(self.project, self.space)?;
            let unknown = self.app.unknown_recipients(self.project, self.space, &asked, &note)?;
            if !unknown.is_empty() {
                self.app.granted(mission, &format!("envoyer un mail à {}", unknown.join(", ")))?;
            }
        }
        let draft = files::free_path(&self.folder, &format!("Brouillons/{}.md", node.id))?;
        self.app.files().save_as(&self.folder, &draft, note.as_bytes(), "Workflow", None)?;
        let sent = self.app.mail_send(self.project, self.space, &draft)?;
        Ok(sent["sent"].as_str().unwrap_or_default().to_string())
    }

    /// Confie la tâche à l'agent d'un Space, attend sa fin et rend ses fichiers (sinon sa réponse).
    fn agent(&self, node: &Node, values: &[String], feedback: &str, run: &Run) -> Result<Vec<String>> {
        let (app, team) = run.app.ok_or_else(|| refused("Un agent qui lance un workflow ne peut pas y faire travailler d'autres agents."))?;
        let key = if node.get("space").is_empty() { self.space } else { node.get("space") };
        let space = team.spaces.iter().find(|s| s.key == key).cloned().ok_or_else(|| refused("Choisis le Space de l'agent."))?;
        let (input, _) = self.read(&values.iter().filter(|v| !self.is_file(v)).cloned().collect::<Vec<_>>());
        let attached: Vec<String> = if key == self.space { values.iter().filter(|v| self.is_file(v)).cloned().collect() } else { Vec::new() };
        let mut task = [node.get("text"), input.as_str()].iter().filter(|t| !t.is_empty()).copied().collect::<Vec<_>>().join("\n\n");
        if task.is_empty() {
            return Err(refused("Écris ce que l'agent doit faire."));
        }
        if !feedback.is_empty() {
            task.push_str(&format!("\n\nUn contrôle a refusé le résultat précédent. À corriger : {feedback}"));
        }
        let target = self.app.files().space_dir(self.project, key)?;
        let mut before = BTreeMap::new();
        stamps(&target, &target, &mut before);
        // La consigne d'un workflow n'est pas la parole de la personne : un envoi à un inconnu redemandera.
        let turn = crate::agents::Turn { project: self.project.into(), project_name: team.project_name.clone(), space: key.into(), spaces: vec![space], text: task, files: attached, folder: String::new(), model: None, by: Some("Workflow".into()), parent: None };
        crate::agents::start(app, turn)?;
        let chat = crate::agents::chat_key(self.project, key);
        let started = std::time::Instant::now();
        while app.is_busy(&chat) {
            if started.elapsed() > Duration::from_secs(1800) {
                return Err(refused("L'agent n'a pas fini en 30 minutes."));
            }
            std::thread::sleep(Duration::from_millis(300));
        }
        let answer = self.app.db.one("select text from chat where project_id=? and kind='message' order by id desc limit 1", [&chat])?.map(|r| crate::db::text(&r, "text").to_string()).unwrap_or_default();
        let mut after = BTreeMap::new();
        stamps(&target, &target, &mut after);
        let mut made = Vec::new();
        for (path, at) in after {
            if before.get(&path) == Some(&at) || made.len() >= MAX_ITEMS {
                continue;
            }
            if key == self.space {
                made.push(path);
            } else {
                // Un fichier d'un autre Space est apporté ici pour la suite du workflow.
                let name = files::free_path(&self.folder, path.rsplit('/').next().unwrap_or(&path))?;
                self.app.files().save_as(&self.folder, &name, &std::fs::read(files::inside(&target, &path)?)?, "Workflow", None)?;
                made.push(name);
            }
        }
        Ok(if made.is_empty() { vec![answer] } else { made })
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
        // Un juge ne renvoie qu'en arrière.
        assert!(super::plan(r#"{"nodes":[{"id":"a","type":"juge","back":"b"},{"id":"b","type":"texte"}]}"#).is_err());
    }

    #[test]
    fn le_verdict_du_juge_se_lit_meme_entoure_de_texte() {
        assert!(super::verdict("Voici : {\"ok\": true, \"reason\": \"bien\"}").0);
        assert!(!super::verdict("{\"ok\": false}").0);
        assert!(!super::verdict("oui").0);
        assert_eq!(super::bare("```html\n<p>a</p>\n```").trim(), "<p>a</p>");
    }
}
