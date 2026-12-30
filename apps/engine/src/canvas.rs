//! Le canevas : une grande maquette ne tient pas dans le contexte d'un modèle, il la lit par planches.

use crate::{files, llm::Tool, tools::{arg, mark, said}, App};
use serde_json::{json, Map, Value};
use std::{cell::RefCell, fs, path::Path};

const PATCH: [&str; 13] = ["type", "name", "x", "y", "w", "h", "text", "fill", "fontSize", "radius", "src", "stroke", "strokeWidth"];

fn num(n: &Value, key: &str) -> f64 {
    n[key].as_f64().unwrap_or(0.0)
}

fn id(n: &Value) -> &str {
    n["id"].as_str().unwrap_or_default()
}

fn nodes(doc: &Value) -> Vec<Value> {
    doc["nodes"].as_array().cloned().unwrap_or_default()
}

fn number(x: f64) -> Value {
    if x.fract() == 0.0 { Value::from(x as i64) } else { Value::from(x) }
}

/// Un élément appartient à la dernière planche qui contient son centre.
fn boards(all: &[Value]) -> Vec<(usize, Vec<usize>)> {
    let frames: Vec<usize> = (0..all.len()).filter(|i| all[*i]["type"] == "frame").collect();
    let mut out: Vec<(usize, Vec<usize>)> = frames.iter().map(|f| (*f, Vec::new())).collect();
    for (i, n) in all.iter().enumerate() {
        if n["type"] == "frame" {
            continue;
        }
        let (cx, cy) = (num(n, "x") + num(n, "w") / 2.0, num(n, "y") + num(n, "h") / 2.0);
        if let Some(board) = out.iter_mut().rev().find(|(f, _)| {
            let f = &all[*f];
            num(f, "x") <= cx && cx <= num(f, "x") + num(f, "w") && num(f, "y") <= cy && cy <= num(f, "y") + num(f, "h")
        }) {
            board.1.push(i);
        }
    }
    out
}

fn brief(n: &Value) -> Value {
    let mut b = json!({ "id": n["id"], "type": n["type"], "name": n["name"] });
    for k in ["x", "y", "w", "h"] {
        b[k] = Value::from(num(n, k).round_ties_even() as i64);
    }
    if let Some(t) = n["text"].as_str().filter(|t| !t.is_empty()) {
        b["text"] = t.chars().take(80).collect::<String>().into();
    }
    for k in ["fill", "fontSize"] {
        if !n[k].is_null() {
            b[k] = n[k].clone();
        }
    }
    b
}

fn load(folder: &Path, path: &str) -> Result<Value, String> {
    if !path.to_lowercase().ends_with(".acrom") {
        return Err("Ce n'est pas un canevas .acrom".into());
    }
    let full = files::inside(folder, path).map_err(said)?;
    if !full.exists() {
        return Ok(json!({ "w": 1080, "h": 1080, "bg": "#ffffff", "boards": true, "nodes": [] }));
    }
    serde_json::from_str(&fs::read_to_string(full).map_err(|e| e.to_string())?).map_err(|_| "Canevas illisible".into())
}

struct Canvas<'a> {
    app: &'a App,
    folder: &'a Path,
    agent: &'static str,
    mission: &'a str,
    written: &'a RefCell<Map<String, Value>>,
}

impl Canvas<'_> {
    fn store(&self, path: &str, doc: &Value) -> Result<(), String> {
        let full = files::inside(self.folder, path).map_err(said)?;
        let mut before = Value::Null;
        if full.exists() {
            before = serde_json::from_str(&fs::read_to_string(&full).map_err(|e| e.to_string())?).unwrap_or_default();
            // L'état d'avant la première retouche d'un agent reste récupérable.
            if let (Some(parent), Some(name)) = (full.parent(), full.file_name()) {
                let backup = parent.join(".originaux").join(name);
                if !backup.exists() {
                    fs::create_dir_all(parent.join(".originaux")).map_err(|e| e.to_string())?;
                    fs::copy(&full, backup).map_err(|e| e.to_string())?;
                }
            }
        }
        let bytes = serde_json::to_vec_pretty(doc).map_err(|e| e.to_string())?;
        self.app.files().save_as(self.folder, path, &bytes, self.agent, Some(self.mission)).map_err(said)?;
        let old = nodes(&before);
        let changed = nodes(doc).into_iter().find(|n| old.iter().find(|o| id(o) == id(n)) != Some(n)).map(|n| n["id"].clone());
        mark(&mut self.written.borrow_mut(), path, "node", changed);
        Ok(())
    }

    fn arrange(&self, a: &Value) -> Result<String, String> {
        let path = arg(a, "path");
        let mut doc = load(self.folder, &path)?;
        let mut all: Vec<Value> = nodes(&doc).into_iter().filter(|n| !id(n).starts_with("section-")).collect();
        let found = boards(&all);
        let per_row = a["perRow"].as_i64().or_else(|| a["perRow"].as_str().and_then(|s| s.parse().ok())).filter(|n| *n != 0).unwrap_or(10).clamp(1, 40);
        let (gap, mut y, mut moved) = (120.0, 0.0, 0);
        let groups = a["groups"].as_array().ok_or("« groups » est une liste")?;
        for (i, group) in groups.iter().enumerate() {
            let wanted = group["boards"].as_array().ok_or("chaque groupe a une liste « boards »")?;
            let chosen: Vec<&(usize, Vec<usize>)> = wanted.iter().filter_map(|b| found.iter().find(|(f, _)| Some(id(&all[*f])) == b.as_str())).collect();
            if chosen.is_empty() {
                continue;
            }
            all.push(json!({ "id": format!("section-{i}"), "type": "text", "x": 0, "y": number(y), "w": 900, "h": 110, "text": group["title"], "fontSize": 84, "fill": "#7B6EF6" }));
            y += 180.0;
            let (mut x, mut row, mut count) = (0.0, 0.0_f64, 0);
            for (frame, content) in chosen {
                if count == per_row {
                    x = 0.0;
                    y += row + gap;
                    row = 0.0;
                    count = 0;
                }
                let (dx, dy) = (x - num(&all[*frame], "x"), y - num(&all[*frame], "y"));
                for n in std::iter::once(frame).chain(content) {
                    let (nx, ny) = (num(&all[*n], "x") + dx, num(&all[*n], "y") + dy);
                    all[*n]["x"] = number(nx);
                    all[*n]["y"] = number(ny);
                }
                x += num(&all[*frame], "w") + gap;
                row = row.max(num(&all[*frame], "h"));
                count += 1;
                moved += 1;
            }
            y += row + 3.0 * gap;
        }
        if moved == 0 {
            return Ok("Aucune planche reconnue : vérifie les identifiants avec read_canvas.".into());
        }
        doc["nodes"] = all.into();
        self.store(&path, &doc)?;
        Ok(format!("{moved} planches rangées."))
    }

    fn edit(&self, a: &Value) -> Result<String, String> {
        let path = arg(a, "path");
        let mut doc = load(self.folder, &path)?;
        let mut all = nodes(&doc);
        let found = boards(&all);
        let mut changed = 0;
        for change in a["change"].as_array().into_iter().flatten() {
            let Some(i) = all.iter().position(|x| x["id"] == change["id"]) else { continue };
            let patch: Vec<(String, Value)> = change.as_object().into_iter().flatten().filter(|(k, _)| PATCH.contains(&k.as_str()) && *k != "type").map(|(k, v)| (k.clone(), v.clone())).collect();
            if all[i]["type"] == "frame" {
                // Déplacer une planche déplace son contenu.
                let get = |k: &str| patch.iter().find(|(key, _)| key == k).and_then(|(_, v)| v.as_f64()).unwrap_or_else(|| num(&all[i], k));
                let (dx, dy) = (get("x") - num(&all[i], "x"), get("y") - num(&all[i], "y"));
                for child in found.iter().find(|(f, _)| *f == i).map(|(_, c)| c.clone()).unwrap_or_default() {
                    let (nx, ny) = (num(&all[child], "x") + dx, num(&all[child], "y") + dy);
                    all[child]["x"] = number(nx);
                    all[child]["y"] = number(ny);
                }
            }
            for (k, v) in patch {
                all[i][k] = v;
            }
            changed += 1;
        }
        let gone: Vec<&str> = a["remove"].as_array().into_iter().flatten().filter_map(Value::as_str).collect();
        all.retain(|n| !gone.contains(&id(n)));
        let added = a["add"].as_array().cloned().unwrap_or_default();
        let stamp = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(0, |d| d.as_nanos());
        for (i, n) in added.iter().enumerate() {
            let mut node = json!({ "type": "rect", "x": 0, "y": 0, "w": 200, "h": 120 });
            for (k, v) in n.as_object().into_iter().flatten().filter(|(k, _)| PATCH.contains(&k.as_str())) {
                node[k] = v.clone();
            }
            node["id"] = format!("a{stamp:x}{i}").into();
            all.push(node);
        }
        doc["nodes"] = all.into();
        self.store(&path, &doc)?;
        Ok(format!("{changed} modifiés, {} ajoutés, {} retirés.", added.len(), gone.len()))
    }
}

pub fn read_tools<'a>(folder: &'a Path) -> Vec<Tool<'a>> {
    vec![
        Tool::new("read_canvas", "Résumé d'un canevas .acrom : ses planches (id, nom, position, taille, nombre d'éléments). À préférer à read_file.", &[("path", "texte")], move |a| {
            let all = nodes(&load(folder, &arg(a, "path"))?);
            let found = boards(&all);
            let used: Vec<usize> = found.iter().flat_map(|(_, c)| c.clone()).collect();
            let plates: Vec<Value> = found.iter().map(|(f, c)| {
                let mut b = brief(&all[*f]);
                b["elements"] = c.len().into();
                b
            }).collect();
            let loose: Vec<Value> = (0..all.len()).filter(|i| all[*i]["type"] != "frame" && !used.contains(i)).take(60).map(|i| brief(&all[i])).collect();
            Ok(json!({ "planches": plates, "horsPlanche": loose }).to_string().chars().take(38_000).collect())
        }),
        Tool::new("read_board", "Les éléments d'une planche.", &[("path", "texte"), ("board", "texte")], move |a| {
            let all = nodes(&load(folder, &arg(a, "path"))?);
            let wanted = arg(a, "board");
            Ok(match boards(&all).into_iter().find(|(f, _)| id(&all[*f]) == wanted) {
                Some((f, c)) => json!({ "planche": brief(&all[f]), "elements": c.iter().map(|i| brief(&all[*i])).collect::<Vec<_>>() }).to_string().chars().take(38_000).collect(),
                None => "Planche inconnue.".into(),
            })
        }),
    ]
}

pub fn write_tools<'a>(app: &'a App, folder: &'a Path, agent: &'static str, mission: &'a str, written: &'a RefCell<Map<String, Value>>) -> Vec<Tool<'a>> {
    let mut out = read_tools(folder);
    let canvas = Canvas { app, folder, agent, mission, written };
    let other = Canvas { app, folder, agent, mission, written };
    out.push(Tool::new("arrange_boards", "Range des planches par groupes titrés (par exemple Ordinateur et Mobile), avec leur contenu. Les groupes sont placés l'un sous l'autre.", &[("path", "texte"), ("groups", "liste de {title, boards: liste d'id}"), ("perRow?", "nombre")], move |a| canvas.arrange(a)));
    out.push(Tool::new("edit_canvas", "Modifie un canevas : changer des éléments (déplacer une planche déplace son contenu), en ajouter (type frame, rect, ellipse, text, line, image) ou en retirer. Crée le fichier s'il n'existe pas.", &[("path", "texte"), ("change?", "liste de {id, ...propriétés}"), ("add?", "liste de {type, x, y, w, h, ...}"), ("remove?", "liste d'id")], move |a| other.edit(a)));
    out
}
