//! Les liens entre les fichiers du Space Knowledge : `[[titre]]` ou `[[titre|texte affiché]]`. Portage de `wiki.py`.
//! Un lien vers un fichier qui n'existe pas est signalé, jamais inventé.

use crate::{error::{Error, Result}, files, knowledge, App};
use regex::Regex;
use serde_json::{json, Value};
use std::{collections::{BTreeMap, HashMap}, fs, sync::LazyLock};
use unicode_normalization::{char::is_combining_mark, UnicodeNormalization};

static LINK: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"\[\[([^\[\]|\n]{1,120})(?:\|([^\[\]\n]{1,120}))?\]\]").expect("expression fixe"));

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
}

fn nodes(app: &App, project: &str, space: &str) -> Result<Vec<Node>> {
    let texts = texts(app, project, space)?;
    let idx = index(&texts);
    let mut nodes = Vec::new();
    for (path, text) in &texts {
        nodes.push(Node { path: path.clone(), title: knowledge::title(path, text), out: Vec::new(), back: Vec::new(), broken: Vec::new(), private: app.locked(project, space, false, path, "")? });
    }
    let at: HashMap<String, usize> = nodes.iter().enumerate().map(|(i, n)| (n.path.clone(), i)).collect();
    for (i, text) in texts.values().enumerate() {
        for m in LINK.captures_iter(&plain(text)) {
            let title = m[1].trim().to_string();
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
    let edges: Vec<Value> = nodes.iter().flat_map(|n| n.out.iter().map(|to| json!({ "from": n.path, "to": to }))).collect();
    let nodes: Vec<Value> = nodes.iter().map(|n| json!({ "path": n.path, "title": n.title, "out": n.out, "back": n.back, "broken": n.broken, "private": n.private })).collect();
    Ok(json!({ "space": space, "nodes": nodes, "edges": edges }))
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
