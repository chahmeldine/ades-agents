//! Les liens entre les fichiers du Space Knowledge : `[[titre]]` ou `[[titre|texte affiché]]`. Portage de `wiki.py`.
//! Un lien vers un fichier qui n'existe pas est signalé, jamais inventé.

use crate::{error::{Error, Result}, files, knowledge, App};
use regex::Regex;
use serde_json::{json, Value};
use std::{collections::{BTreeMap, HashMap}, fs, sync::LazyLock};
use unicode_normalization::{char::is_combining_mark, UnicodeNormalization};

static LINK: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"\[\[([^\[\]|\n]{1,300})(?:\|([^\[\]\n]{1,300}))?\]\]").expect("expression fixe"));

/// Un fichier d'un autre Space : `space:dossier/fichier.ext`.
static ELSEWHERE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"^([\w~-]+):(.+\.\w{1,8})$").expect("expression fixe"));
/// Un fichier montré dans la page : `{{space:fichier}}` ou `{{space:fichier#valeur}}`.
static SHOWN: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"\{\{[ \t]*([\w~-]+:[^{}#\n]+?)[ \t]*(?:#[^{}\n]*)?\}\}").expect("expression fixe"));

/// Le nom d'un fichier s'écrit-il dans `{{…}}` ?
pub fn citable(path: &str) -> bool {
    path.chars().all(|c| c.is_alphanumeric() || "_ ./'’()&,+@!-".contains(c)) && !path.contains("  ") && path.starts_with(|c: char| c.is_alphanumeric())
}

/// Et dans `[[…]]` ?
pub fn linkable(path: &str) -> bool {
    path.chars().count() <= 240 && !path.contains(['[', ']', '|', '\n'])
}

fn elsewhere(target: &str) -> Option<(String, String)> {
    ELSEWHERE.captures(target.trim()).map(|m| (m[1].to_string(), m[2].trim().to_string()))
}

fn key(s: &str) -> String {
    let bare: String = s.trim().to_lowercase().nfd().filter(|c| !is_combining_mark(*c)).collect();
    let mut out = String::new();
    for c in bare.chars() {
        if c.is_whitespace() || c == '_' || c == '-' {
            if !out.ends_with(' ') {
                out.push(' ');
            }
        } else {
            out.push(c);
        }
    }
    out
}

fn plain(text: &str) -> String {
    text.replace("\\[", "[").replace("\\]", "]")
}

pub fn texts(app: &App, project: &str, space: &str) -> Result<BTreeMap<String, String>> {
    let folder = app.files().space_dir(project, space)?;
    let mut out = BTreeMap::new();
    for e in files::listing(&folder)? {
        let path = e["path"].as_str().unwrap_or_default();
        if !e["folder"].as_bool().unwrap_or(false) && knowledge::is_page(path) {
            out.insert(path.to_string(), String::from_utf8_lossy(&fs::read(folder.join(path))?).into_owned());
        }
    }
    Ok(out)
}

/// Nom ou titre normalisé → chemin ; en cas d'homonymes, le premier par ordre alphabétique.
pub fn index(texts: &BTreeMap<String, String>) -> HashMap<String, String> {
    let mut out = HashMap::new();
    for (path, text) in texts {
        let stem = &path[..path.len() - 3];
        for k in [key(stem), key(stem.rsplit('/').next().unwrap_or(stem)), key(&knowledge::title(path, text))] {
            out.entry(k).or_insert_with(|| path.clone());
        }
    }
    out
}

struct Node {
    path: String,
    title: String,
    out: Vec<String>,
    back: Vec<String>,
    broken: Vec<String>,
    private: bool,
    /// Les fichiers des autres Spaces que cette page montre ou relie.
    files: Vec<(String, String)>,
}

fn nodes(app: &App, project: &str, space: &str) -> Result<Vec<Node>> {
    let texts = texts(app, project, space)?;
    let idx = index(&texts);
    let mut nodes = Vec::new();
    for (path, text) in &texts {
        nodes.push(Node { path: path.clone(), title: knowledge::title(path, text), out: Vec::new(), back: Vec::new(), broken: Vec::new(), private: app.locked(project, space, false, path, "")?, files: Vec::new() });
    }
    let at: HashMap<String, usize> = nodes.iter().enumerate().map(|(i, n)| (n.path.clone(), i)).collect();
    let mut known: HashMap<(String, String), bool> = HashMap::new();
    for (i, text) in texts.values().enumerate() {
        let text = plain(text);
        let mut add = |node: &mut Node, target: &str| -> Result<bool> {
            let Some(file) = elsewhere(target) else { return Ok(false) };
            let there = match known.get(&file) {
                Some(x) => *x,
                None => {
                    let x = app.reachable(project, &file.0, &file.1)?;
                    known.insert(file.clone(), x);
                    x
                }
            };
            if there && !node.files.contains(&file) {
                node.files.push(file);
            }
            Ok(there)
        };
        for m in SHOWN.captures_iter(&text) {
            add(&mut nodes[i], &m[1])?;
        }
        for m in LINK.captures_iter(&text) {
            let title = m[1].trim().to_string();
            if add(&mut nodes[i], &title)? {
                continue;
            }
            match idx.get(&key(&title)) {
                None => {
                    if !nodes[i].broken.contains(&title) {
                        nodes[i].broken.push(title);
                    }
                }
                Some(to) if *to != nodes[i].path && !nodes[i].out.contains(to) => {
                    let from = nodes[i].path.clone();
                    nodes[i].out.push(to.clone());
                    nodes[at[to]].back.push(from);
                }
                Some(_) => {}
            }
        }
    }
    Ok(nodes)
}

pub fn scan(app: &App, project: &str, space: &str) -> Result<Value> {
    let nodes = nodes(app, project, space)?;
    let id = |f: &(String, String)| format!("{}:{}", f.0, f.1);
    let edges: Vec<Value> = nodes.iter().flat_map(|n| n.out.iter().cloned().chain(n.files.iter().map(id)).map(|to| json!({ "from": n.path, "to": to }))).collect();
    let mut files: Vec<&(String, String)> = nodes.iter().flat_map(|n| &n.files).collect();
    files.sort();
    files.dedup();
    let files: Vec<Value> = files.into_iter().map(|f| json!({ "path": id(f), "title": f.1.rsplit('/').next(), "file": { "space": f.0, "path": f.1 } })).collect();
    let nodes: Vec<Value> = nodes.iter().map(|n| json!({ "path": n.path, "title": n.title, "out": n.out, "back": n.back, "broken": n.broken, "private": n.private })).collect();
    Ok(json!({ "space": space, "nodes": nodes, "files": files, "edges": edges }))
}

impl App {
    /// Le fichier d'un autre Space existe et se lit depuis Knowledge.
    fn reachable(&self, project: &str, space: &str, path: &str) -> Result<bool> {
        if self.locked(project, space, false, path, "")? {
            return Ok(false);
        }
        let Ok(folder) = self.files().space_dir(project, space) else { return Ok(false) };
        Ok(files::inside(&folder, path).is_ok_and(|f| f.is_file()))
    }

    /// Les fichiers des autres Spaces qu'une note peut citer ; rien de protégé.
    pub fn citable_files(&self, project: &str, own: &str) -> Result<Value> {
        let (_, spaces) = crate::one::project_of(self, project)?.unwrap_or_default();
        let mut out = Vec::new();
        for (key, name, _) in spaces.into_iter().filter(|s| s.0 != own) {
            if self.locked(project, &key, false, "", "")? {
                continue;
            }
            for e in files::listing(&self.files().space_dir(project, &key)?).unwrap_or_default() {
                let path = e["path"].as_str().unwrap_or_default();
                if e["folder"] != true && path != "SPACE.md" && !path.contains("/.") && citable(path) && !self.locked(project, &key, false, path, "")? {
                    out.push(json!({ "space": key, "spaceName": name, "path": path }));
                }
            }
        }
        Ok(Value::Array(out))
    }
}

/// Ce que cite un fichier, ce qui le cite, et ce qui n'existe pas encore.
pub fn link_page(app: &App, project: &str, space: &str, path: &str) -> Result<Value> {
    let nodes = nodes(app, project, space)?;
    let node = nodes.iter().find(|n| n.path == path).ok_or_else(|| Error::NotFound("Fichier inconnu dans ce Space".into()))?;
    let pick = |paths: &[String]| paths.iter().filter_map(|p| nodes.iter().find(|n| &n.path == p)).map(|n| json!({ "path": n.path, "title": n.title })).collect::<Vec<_>>();
    Ok(json!({ "out": pick(&node.out), "back": pick(&node.back), "broken": node.broken }))
}

/// Pour le site : un lien devient un lien de page, un lien sans fichier devient son texte.
pub fn publish(text: &str, idx: &HashMap<String, String>) -> String {
    LINK.replace_all(&plain(text), |m: &regex::Captures| {
        let shown = m.get(2).map_or(&m[1], |g| g.as_str()).trim().to_string();
        match idx.get(&key(&m[1])) {
            Some(to) => format!("[{shown}](/{})", knowledge::quote(&to[..to.len() - 3])),
            None => shown,
        }
    }).into_owned()
}
