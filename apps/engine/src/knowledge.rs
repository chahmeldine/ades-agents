//! Le Space Knowledge : ce que sait le projet, publiable comme un site de documentation. Portage de `knowledge.py`.
//! La publication prend les fichiers lisibles par tous : ce qui est protégé reste dehors, rien n'est inventé.

use crate::{db::{int, now, text}, error::{refused, Error, Result}, files, shelves, wiki, App};
use pulldown_cmark::{CowStr, Event, Options, Parser, Tag};
use regex::{Regex, RegexBuilder};
use rusqlite::params;
use serde_json::{json, Value};
use std::{cell::Cell, fs, path::Path, sync::LazyLock};

const HOLE: &str = "[non publié]";
const START: &str = "<!-- auto:start -->";
const END: &str = "<!-- auto:end -->";

static SKIP: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"(^|/)(SPACE\.md|\.[^/]+)(/|$)").expect("expression fixe"));
static AUTO: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"(?s)<!-- auto:start -->.*?<!-- auto:end -->").expect("expression fixe"));

/// La note qui relie toutes les autres.
const HOME: &str = "Accueil.md";

/// La fiche du Space et les dossiers cachés ne se publient pas.
pub fn is_page(path: &str) -> bool {
    path.to_lowercase().ends_with(".md") && !SKIP.is_match(path)
}

pub fn title(path: &str, content: &str) -> String {
    let heading = Regex::new(r"(?m)^#[ \t]+(\S.*)$").expect("expression fixe");
    match heading.captures(content) {
        Some(m) => m[1].trim().to_string(),
        None => {
            let name = path.rsplit('/').next().unwrap_or(path);
            name[..name.len() - 3].replace(['-', '_'], " ").trim().to_string()
        }
    }
}

pub fn quote(s: &str) -> String {
    s.bytes().map(|b| if b.is_ascii_alphanumeric() || b"_.-~/".contains(&b) { (b as char).to_string() } else { format!("%{b:02X}") }).collect()
}

fn redact(t: &str) -> String {
    let token = Regex::new(r"\b(sk|ghp|gho|github_pat|vcp|xox[abp]|AKIA|rnd|napi)[-_A-Za-z0-9]{12,}").expect("expression fixe");
    let url = Regex::new(r"://[^\s/@]+:[^\s/@]+@").expect("expression fixe");
    let line = RegexBuilder::new(r"^(\s*[A-Z0-9_]*(KEY|TOKEN|SECRET|PASSWORD)[A-Z0-9_]*\s*[=:]).+$").multi_line(true).build().expect("expression fixe");
    let t = token.replace_all(t, "[masqué]");
    let t = url.replace_all(&t, "://[masqué]@");
    line.replace_all(&t, "${1} [masqué]").into_owned()
}

#[derive(Clone)]
struct Space {
    key: String,
    name: String,
    kind: String,
}

fn chief(spaces: &[Space], space: &str) -> String {
    spaces.iter().find(|s| s.key == space).map_or_else(|| "THREE-Knowledge".into(), |s| format!("THREE-{}", s.name))
}

/// La page du Knowledge qui rassemble le harnais d'un Space.
fn page_of(s: &Space) -> String {
    let rubric = if s.kind == "Communication" { "Réseaux et stats" } else { "Spaces" };
    let name = Regex::new(r"[^\w .-]").expect("expression fixe").replace_all(&s.name, "_").trim().to_string();
    format!("{rubric}/{name}.md")
}

struct Page {
    path: String,
    title: String,
    content: String,
}

struct Site {
    space: String,
    files: Vec<(String, String)>,
    pages: usize,
    private: Vec<String>,
    broken: Vec<String>,
    menu: Vec<Value>,
}

thread_local!(static BUSY: Cell<bool> = const { Cell::new(false) });

impl App {
    fn project_spaces(&self, project: &str) -> Result<(String, Vec<Space>)> {
        let (name, spaces) = crate::one::project_of(self, project)?.unwrap_or_default();
        Ok((name, spaces.into_iter().map(|(key, name, kind)| Space { key, name, kind }).collect()))
    }

    /// Le Space Knowledge du projet (il n'y en a qu'un).
    pub fn knowledge_space(&self, project: &str) -> Result<Option<String>> {
        Ok(self.project_spaces(project)?.1.into_iter().find(|s| s.kind == "Knowledge").map(|s| s.key))
    }

    fn own_space(&self, project: &str) -> Result<String> {
        self.knowledge_space(project)?.ok_or_else(|| Error::NotFound("Ce projet n'a pas de Space Knowledge".into()))
    }

    fn space_locked(&self, project: &str, s: &Space) -> Result<bool> {
        Ok(self.level(project, &s.key, &s.kind)?.0)
    }

    /// Les pages venues d'un Space protégé : elles ne se publient jamais, même écrites avant la protection.
    fn withheld(&self, project: &str, spaces: &[Space], own: &str) -> Result<Vec<String>> {
        let mut out = Vec::new();
        for s in spaces.iter().filter(|s| s.key != own) {
            if self.space_locked(project, s)? {
                out.push(page_of(s));
            }
        }
        Ok(out)
    }

    fn site(&self, project: &str) -> Result<Site> {
        let space = self.own_space(project)?;
        let (name, spaces) = self.project_spaces(project)?;
        let folder = self.files().space_dir(project, &space)?;
        let withheld = self.withheld(project, &spaces, &space)?;
        let mut public = std::collections::BTreeMap::new();
        let (mut private, mut broken, mut items) = (Vec::new(), Vec::new(), Vec::new());
        for e in files::listing(&folder)? {
            let path = e["path"].as_str().unwrap_or_default().to_string();
            if e["folder"].as_bool().unwrap_or(false) || !is_page(&path) {
                continue;
            }
            if withheld.contains(&path) || self.locked(project, &space, false, &path, "")? {
                private.push(path);
                continue;
            }
            public.insert(path.clone(), String::from_utf8_lossy(&fs::read(folder.join(&path))?).into_owned());
        }
        let idx = wiki::index(&public); // un lien [[...]] ne mène qu'à une page publiée
        for (path, raw) in &public {
            let (mut content, bad) = self.render_as(project, &space, raw, "")?; // publié : rien de protégé, même du Space lui-même
            for b in &bad {
                broken.push(format!("{path} : {b}"));
                content = content.replace(b.split(" (").next().unwrap_or(b), HOLE);
            }
            let content = wiki::publish(&content, &idx);
            let heading = title(path, &content);
            items.push(Page { path: path.clone(), title: heading, content: self.carry(project, &redact(&content).replace("{{", "&#123;&#123;"))? });
        }
        let name = if name.is_empty() { project.to_string() } else { name };
        let home = items.iter().position(|i| ["accueil.md", "index.md", "readme.md"].contains(&i.path.to_lowercase().as_str()));
        let home = home.map(|i| items.remove(i));
        let link = |i: &Page| json!({ "text": i.title, "link": format!("/{}", &i.path[..i.path.len() - 3]) });
        let mut menu: Vec<Value> = items.iter().filter(|i| !i.path.contains('/')).map(link).collect();
        let mut groups: Vec<(String, Vec<Value>)> = Vec::new();
        for i in items.iter().filter(|i| i.path.contains('/')) {
            let folder = i.path.split('/').next().unwrap_or_default().to_string();
            match groups.iter_mut().find(|g| g.0 == folder) {
                Some(g) => g.1.push(link(i)),
                None => groups.push((folder, vec![link(i)])),
            }
        }
        menu.extend(groups.into_iter().map(|(k, v)| json!({ "text": k.replace(['-', '_'], " "), "items": v })));
        let pages = items.len() + usize::from(home.is_some());
        let index = home.map_or_else(|| format!("# {name}\n\n{}\n", items.iter().map(|i| format!("- [{}](/{})", i.title, &i.path[..i.path.len() - 3])).collect::<Vec<_>>().join("\n")), |h| h.content);
        let mut out: Vec<(String, String)> = items.into_iter().map(|i| (i.path, i.content)).collect();
        let config = json!({ "title": name, "themeConfig": { "sidebar": menu } });
        out.push(("index.md".into(), index));
        out.push((".vitepress/config.mjs".into(), format!("export default {}\n", pretty(&config))));
        out.push(("package.json".into(), format!("{}\n", pretty(&json!({ "private": true, "scripts": { "build": "vitepress build" }, "devDependencies": { "vitepress": "^1.0.0" } })))));
        Ok(Site { space, files: out, pages, private, broken, menu })
    }

    /// Une page publiée se suffit à elle-même : les images citées y sont incluses, le code cité y est écrit.
    fn carry(&self, project: &str, content: &str) -> Result<String> {
        static CITED: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"/api/ui/asset\?project=([\w.~%-]+)&space=([\w.~%-]+)&path=([\w.~%/-]+)").expect("expression fixe"));
        let mut out = String::new();
        let mut last = 0;
        for m in CITED.captures_iter(content) {
            let all = m.get(0).expect("correspondance");
            out.push_str(&content[last..all.start()]);
            last = all.end();
            let (owner, space, path) = (unquote(&m[1]), unquote(&m[2]), unquote(&m[3]));
            let name = path.rsplit('/').next().unwrap_or(&path).to_string();
            let ext = name.rsplit_once('.').map_or(String::new(), |x| x.1.to_lowercase());
            let art = if owner == project && !self.locked(project, &space, false, &path, "")? { self.store(project, &space).find(&path)? } else { None };
            let bytes = art.and_then(|a| self.content_of(text(&a, "id"), Some(int(&a, "stable_version")).filter(|v| *v > 0).unwrap_or_else(|| int(&a, "version"))).ok());
            let kind = match ext.as_str() { "png" => "image/png", "jpg" | "jpeg" => "image/jpeg", "gif" => "image/gif", "webp" => "image/webp", "svg" => "image/svg+xml", _ => "" };
            match bytes {
                Some(b) if !kind.is_empty() && b.len() <= 3_000_000 => {
                    use base64::Engine;
                    out.push_str(&format!("![{}](data:{kind};base64,{})", name.replace(['[', ']'], " "), base64::engine::general_purpose::STANDARD.encode(b)));
                }
                Some(b) if ["vue", "tsx", "jsx", "svelte", "dart", "swift", "kt", "ts", "js", "css"].contains(&ext.as_str()) => {
                    let code: String = redact(&String::from_utf8_lossy(&b)).chars().take(20_000).collect();
                    let fence = if code.contains("```") { "~~~~~~" } else { "```" };
                    out.push_str(&format!("**{name}**\n\n{fence}{ext}\n{}\n{fence}\n", code.trim_end()));
                }
                _ => out.push_str(&name),
            }
        }
        out.push_str(&content[last..]);
        Ok(out)
    }

    pub fn knowledge_site(&self, project: &str) -> Result<Value> {
        let s = self.site(project)?;
        let files: Vec<Value> = s.files.into_iter().map(|(path, content)| json!({ "path": path, "content": content })).collect();
        Ok(json!({ "space": s.space, "files": files, "pages": s.pages, "private": s.private, "broken": s.broken, "menu": s.menu }))
    }

    // ---- la collecte : le Space Knowledge se nourrit des harnais, de l'historique et des contrats des autres Spaces

    fn harness(&self, project: &str, s: &Space) -> Result<String> {
        let folder = self.files().space_dir(project, &s.key)?;
        let card = fs::read_to_string(folder.join("SPACE.md")).unwrap_or_default();
        let rules = Regex::new(r"## Objectif et règles\n([\s\S]*?)\n\n## Chiffres").expect("expression fixe").captures(&card)
            .map(|m| Regex::new(r"(?s)<!-- specs:start -->.*?<!-- specs:end -->|<!--.*?-->").expect("expression fixe").replace_all(&m[1], "").trim().to_string()).unwrap_or_default();
        let mut lines = vec![format!("Type : {}", s.kind), String::new()];
        if !rules.is_empty() && !rules.starts_with("(à remplir") {
            lines.extend(["## Objectif et règles".into(), String::new(), rules, String::new()]);
        }
        let mut arts = Vec::new();
        for a in self.store(project, &s.key).in_space()? {
            if !SKIP.is_match(text(&a, "path")) && !self.locked(project, &s.key, false, text(&a, "path"), "")? {
                arts.push(a);
            }
        }
        if !arts.is_empty() {
            lines.extend(["## Fichiers".into(), String::new()]);
            lines.extend(arts.iter().map(|a| format!("- {} : {}", text(a, "path"), if int(a, "stable_version") > 0 { "stable" } else { "brouillon" })));
            lines.push(String::new());
        }
        let mut facts = Vec::new();
        for a in &arts {
            for f in self.facts(text(a, "id"), false)? {
                if text(&f, "status") == "stable" && !self.locked(project, &s.key, false, text(a, "path"), text(&f, "name"))? {
                    facts.push(format!("- **{}** ({}) : {}", text(&f, "name"), text(a, "path"), text(&f, "value")));
                }
            }
        }
        if !facts.is_empty() {
            lines.extend(["## Faits validés".into(), String::new()]);
            lines.extend(facts);
            lines.push(String::new());
        }
        Ok(redact(&lines.join("\n")))
    }

    fn history_page(&self, project: &str, spaces: &[Space], sources: &[Space], own: &str) -> Result<String> {
        let mut hidden: Vec<String> = spaces.iter().filter(|s| !sources.iter().any(|x| x.key == s.key)).map(|s| format!("THREE-{}", s.name)).collect();
        hidden.push(chief(spaces, own));
        let rows = self.db.all("select level, agent_name, task, status, created_at, summary from missions where project_id=? and level in ('two','three') and task is not null order by created_at desc limit 300", [project])?;
        let out: Vec<String> = rows.iter().filter(|m| !hidden.iter().any(|h| h == text(m, "agent_name"))).take(100).map(|m| {
            let task: String = text(m, "task").split_whitespace().collect::<Vec<_>>().join(" ").chars().take(140).collect();
            format!("- {} · {} · {} · {task}", text(m, "created_at").chars().take(10).collect::<String>(), text(m, "agent_name"), text(m, "status"))
        }).collect();
        Ok(if out.is_empty() { "Rien n'a encore été fait dans ce projet.".into() } else { out.join("\n") })
    }

    fn changelog(&self, project: &str, sources: &[Space]) -> Result<String> {
        let rows = self.db.all("select a.space, a.path, v.ts, v.author from artefacts a join artefact_versions v on v.artefact_id=a.id and v.version=a.stable_version where a.project=? and a.deleted=0 and a.stable_version is not null order by v.ts desc limit 300", [project])?;
        let mut out: Vec<String> = Vec::new();
        let mut day = String::new();
        for r in rows {
            let Some(s) = sources.iter().find(|s| s.key == text(&r, "space")) else { continue };
            if SKIP.is_match(text(&r, "path")) || self.locked(project, &s.key, false, text(&r, "path"), "")? {
                continue;
            }
            let date: String = text(&r, "ts").chars().take(10).collect();
            if date != day {
                day = date;
                out.extend([String::new(), format!("### {day}"), String::new()]);
            }
            out.push(format!("- {} : {} est passé en stable ({})", s.name, text(&r, "path"), text(&r, "author")));
        }
        Ok(if out.is_empty() { "Aucun fichier n'est encore stable.".into() } else { out.join("\n").trim().to_string() })
    }

    /// Les routes de la description OpenAPI du projet, si elle existe.
    fn contract(&self, project: &str, sources: &[Space]) -> Result<Option<String>> {
        let openapi = Regex::new(r"(?i)(^|/)openapi[^/]*\.json$").expect("expression fixe");
        for s in sources {
            let folder = self.files().space_dir(project, &s.key)?;
            for e in files::listing(&folder)? {
                let path = e["path"].as_str().unwrap_or_default();
                if e["folder"].as_bool().unwrap_or(false) || !openapi.is_match(path) || SKIP.is_match(path) || self.locked(project, &s.key, false, path, "")? {
                    continue;
                }
                let Ok(spec) = serde_json::from_str::<Value>(&fs::read_to_string(folder.join(path)).unwrap_or_default()) else { continue };
                let rows: Vec<String> = spec["paths"].as_object().into_iter().flatten().flat_map(|(route, ops)| {
                    ops.as_object().into_iter().flatten().filter(|(_, op)| op.is_object()).map(move |(m, op)| format!("| {} | `{route}` | {} |", m.to_uppercase(), op["summary"].as_str().unwrap_or_default()))
                }).collect();
                if !rows.is_empty() {
                    return Ok(Some(format!("Source : {} / {path}\n\n| Méthode | Route | Rôle |\n|---|---|---|\n{}", s.name, rows.join("\n"))));
                }
            }
        }
        Ok(None)
    }

    /// Les pages Tech, Design, Office, Médias et Personnages : les fichiers des Spaces, montrés là où ils sont.
    fn shelved(&self, project: &str, sources: &[Space], own: &Path) -> Result<Vec<(String, String, String)>> {
        let mut items = Vec::new();
        for s in sources {
            let folder = self.files().space_dir(project, &s.key)?;
            let store = self.store(project, &s.key);
            for e in files::listing(&folder).unwrap_or_default() {
                let path = e["path"].as_str().unwrap_or_default();
                if e["folder"] == true || SKIP.is_match(path) {
                    continue;
                }
                let places = shelves::place(&s.kind, path);
                if places.is_empty() || self.locked(project, &s.key, false, path, "")? || store.adopt(path, &folder.join(path))?.is_none() {
                    continue;
                }
                items.extend(places.into_iter().map(|page| (page, shelves::Item { space: s.key.clone(), path: path.to_string() })));
            }
        }
        let mut extra = std::collections::BTreeMap::new();
        if let Some(routes) = self.contract(project, sources)? {
            extra.insert(shelves::CONTRACT, routes);
        }
        let notes: Vec<String> = files::listing(own).unwrap_or_default().iter().filter_map(|e| e["path"].as_str().map(String::from)).collect();
        Ok(shelves::pages(items, extra, &notes))
    }

    /// Appelé quand un travail finit ou qu'un fichier passe en stable. Jamais bloquant pour l'appelant.
    pub fn knowledge_auto(&self, project: &str, agent: &str) {
        if BUSY.get() || agent.starts_with("SIX-") {
            return;
        }
        let run = || -> Result<()> {
            let Some(own) = self.knowledge_space(project)? else { return Ok(()) };
            if agent == chief(&self.project_spaces(project)?.1, &own) {
                return Ok(());
            }
            self.collect(project).map(|_| ())
        };
        BUSY.set(true);
        if let Err(e) = run() {
            eprintln!("mise à jour du Space Knowledge en échec : {e:?}");
        }
        BUSY.set(false);
    }

    /// SIX rassemble, sans modèle, ce que les autres Spaces savent. Les pages restent des brouillons.
    pub fn collect(&self, project: &str) -> Result<Value> {
        let own = self.own_space(project)?;
        let (_, spaces) = self.project_spaces(project)?;
        let chief = chief(&spaces, &own);
        let worker = format!("SIX-{}", chief.strip_prefix("THREE-").unwrap_or(&chief));
        let folder = self.files().space_dir(project, &own)?;
        let mut sources = Vec::new();
        for s in spaces.iter().filter(|s| s.key != own) {
            if !self.space_locked(project, s)? {
                sources.push(s.clone());
            }
        }
        let mut plan: Vec<(String, String, String)> = Vec::new();
        for s in &sources {
            plan.push((page_of(s), s.name.clone(), self.harness(project, s)?));
        }
        plan.push(("Historique.md".into(), "Historique".into(), self.history_page(project, &spaces, &sources, &own)?));
        plan.push(("Changelog.md".into(), "Changelog".into(), self.changelog(project, &sources)?));
        plan.extend(self.shelved(project, &sources, &folder)?);
        // La note d'accueil relie toutes les autres : sans liens, le graphe n'est qu'un nuage de points.
        let mut hidden = self.withheld(project, &spaces, &own)?;
        // Une page rangée par SIX dont la matière a disparu : elle sort de l'accueil et perd son bloc automatique.
        let mut empty: Vec<String> = shelves::fixed().map(String::from).collect();
        for e in files::listing(&folder)? {
            let path = e["path"].as_str().unwrap_or_default();
            // Un Space renommé ou retiré laisse une page derrière lui. Celle d'un Space devenu protégé ne bouge pas.
            let left = (path.starts_with("Spaces/") || path.starts_with("Réseaux et stats/")) && !spaces.iter().any(|s| page_of(s) == path);
            if (path.starts_with(shelves::PEOPLE) || left) && is_page(path) {
                empty.push(path.to_string());
            }
        }
        empty.retain(|x| !plan.iter().any(|p| p.0 == *x) && fs::read_to_string(folder.join(x)).is_ok_and(|t| AUTO.is_match(&t)));
        hidden.extend(empty.iter().filter(|x| !kept(&fs::read_to_string(folder.join(x)).unwrap_or_default())).cloned());
        let planned: Vec<(String, String)> = plan.iter().map(|p| (p.0.clone(), p.1.clone())).collect();
        plan.push((HOME.into(), "Accueil".into(), self.home_links(project, &own, &folder, &planned, &hidden)?));
        // Le texte que chaque page aurait, seulement si elle doit changer.
        let mut todo = Vec::new();
        for (path, heading, body) in &plan {
            let block = format!("{START}\n{}\n{END}", body.trim_end());
            let full = folder.join(path);
            if !full.exists() {
                todo.push((path.clone(), format!("# {heading}\n\n{block}\n")));
                continue;
            }
            let before = fs::read_to_string(&full)?;
            if !AUTO.is_match(&before) {
                continue; // reprise à la main : on n'y touche plus
            }
            let after = AUTO.replace(&before, regex::NoExpand(&block)).into_owned();
            if after != before {
                todo.push((path.clone(), after));
            }
        }
        // Ce qu'une source protégée (ou disparue) avait donné avant : on le retire.
        let mut gone = self.withheld(project, &spaces, &own)?;
        gone.extend(empty);
        gone.sort();
        gone.dedup();
        gone.retain(|p| fs::read_to_string(folder.join(p)).is_ok_and(|t| AUTO.is_match(&t)));
        if todo.is_empty() && gone.is_empty() {
            return Ok(json!({ "space": own, "written": [], "removed": [], "mission": null }));
        }
        // Une mission qui attend déjà la validation est reprise : pas une de plus à chaque passage.
        let task = "Mettre à jour la connaissance du projet";
        let parent = match self.db.one("select id from missions where project_id=? and parent_id is null and task=? and status='waiting' order by created_at desc limit 1", params![project, task])? {
            Some(m) => {
                let id = text(&m, "id").to_string();
                self.status(&id, "doing", false, None)?;
                id
            }
            None => self.create_mission(project, "three", &chief, &chief, task, Some("Toi"), None)?,
        };
        let work = self.create_mission(project, "six", &worker, &chief, "Rassembler les harnais, l'historique et les contrats des Spaces", Some(&chief), Some(&parent))?;
        let done = self.write_pages(&folder, &worker, &work, &todo, &gone);
        let (written, removed) = match done {
            Ok(x) => x,
            Err(e) => {
                self.status(&work, "blocked", true, None)?;
                self.status(&parent, "blocked", true, None)?;
                return Err(e);
            }
        };
        self.event(&work, "done", &worker, None)?;
        self.status(&work, "done", true, Some(&format!("{} page(s) mises à jour, {} retirée(s)", written.len(), removed.len())))?;
        self.event(&parent, "checked", &chief, Some(&format!("{} page(s) rassemblées par {worker}, {} retirée(s)", written.len(), removed.len())))?;
        let summary: String = written.iter().chain(&removed).cloned().collect::<Vec<_>>().join(", ").chars().take(300).collect();
        self.status(&parent, "waiting", false, Some(&summary))?;
        Ok(json!({ "space": own, "written": written, "removed": removed, "mission": parent }))
    }

    /// La liste des notes du Space, en liens, rangées par dossier. Une note protégée n'y figure pas.
    fn home_links(&self, project: &str, own: &str, folder: &Path, planned: &[(String, String)], hidden: &[String]) -> Result<String> {
        let mut notes: std::collections::BTreeMap<String, String> = planned.iter().cloned().collect();
        for e in files::listing(folder)? {
            let path = e["path"].as_str().unwrap_or_default().to_string();
            if e["folder"] != true && is_page(&path) && path != "SPACE.md" && path != HOME {
                notes.insert(path.clone(), title(&path, &fs::read_to_string(folder.join(&path)).unwrap_or_default()));
            }
        }
        let mut groups: std::collections::BTreeMap<String, Vec<String>> = std::collections::BTreeMap::new();
        for (path, heading) in notes {
            if hidden.contains(&path) || self.locked(project, own, false, &path, "")? {
                continue;
            }
            let group = path.rsplit_once('/').map_or(String::new(), |(dir, _)| dir.to_string());
            let text = heading.replace(['[', ']', '|'], " ");
            groups.entry(group).or_default().push(format!("- [[{}|{}]]", &path[..path.len() - 3], text.trim()));
        }
        Ok(groups.into_iter().map(|(g, links)| if g.is_empty() { links.join("\n") } else { format!("## {g}\n\n{}", links.join("\n")) }).collect::<Vec<_>>().join("\n\n"))
    }

    /// La note d'accueil d'un projet qui vient d'être créé.
    pub(crate) fn write_home(&self, project: &str, own: &str, folder: &Path) -> Result<()> {
        let links = self.home_links(project, own, folder, &[], &[])?;
        self.files().save(folder, HOME, format!("# Accueil\n\n{START}\n{links}\n{END}\n").as_bytes())
    }

    fn write_pages(&self, folder: &Path, worker: &str, work: &str, todo: &[(String, String)], gone: &[String]) -> Result<(Vec<String>, Vec<String>)> {
        let files = self.files();
        let (mut written, mut removed) = (Vec::new(), Vec::new());
        for (path, content) in todo {
            files.save_as(folder, path, content.as_bytes(), worker, Some(work))?;
            written.push(path.clone());
        }
        // Retire le bloc automatique : ce qui est écrit à la main reste, une page vide va à la corbeille.
        for path in gone {
            let content = fs::read_to_string(folder.join(path))?;
            let rest = AUTO.replace(&content, "").trim().to_string();
            if !kept(&content) {
                files.trash(folder, path)?;
            } else {
                files.save_as(folder, path, format!("{rest}\n").as_bytes(), worker, Some(work))?;
            }
            removed.push(path.clone());
        }
        Ok((written, removed))
    }

    // ---- la publication

    /// Où la documentation est en ligne.
    pub fn published(&self, project: &str) -> Result<Value> {
        let mut out = self.db.one("select url, ts, pages from docs_sites where project=?", [project])?.unwrap_or_default();
        if let Some(own) = self.db.one("select token, ts from docs_public where project=?", [project])? {
            out.insert("token".into(), own["token"].clone());
            out.insert("acromTs".into(), own["ts"].clone());
        }
        Ok(Value::Object(out))
    }

    /// Met la documentation en ligne, là où la personne l'a choisi. Son geste est la validation : rien ne part seul.
    pub fn publish_docs(&self, project: &str, vercel: bool) -> Result<Value> {
        let own = self.own_space(project)?;
        self.collect(project)?;
        let out = self.site(project)?;
        if out.pages == 0 {
            return Err(refused("Rien à publier : aucun fichier lisible par tous"));
        }
        let (name, spaces) = self.project_spaces(project)?;
        let name = if name.is_empty() { project.to_string() } else { name };
        let chief = chief(&spaces, &own);
        let mission = self.create_mission(project, "three", &chief, "Toi", &format!("Publier la documentation de {name}"), Some("Toi"), None)?;
        let step = if vercel {
            self.deploy_docs(project, &name, &out.files).unwrap_or_else(|e| json!({ "name": "Site (Vercel)", "ok": false, "kind": "site", "detail": match e { Error::Refused(m) | Error::NotFound(m) | Error::Forbidden(m) => m, Error::Missing => "Fichier introuvable".into() } }))
        } else {
            let token = match self.db.one("select token from docs_public where project=?", [project])? {
                Some(r) => text(&r, "token").to_string(),
                None => {
                    let mut bytes = [0u8; 16];
                    getrandom::fill(&mut bytes).map_err(|_| refused("Erreur interne"))?;
                    bytes.iter().map(|b| format!("{b:02x}")).collect()
                }
            };
            let pages: serde_json::Map<String, Value> = out.files.iter().filter(|f| f.0.ends_with(".md")).map(|f| (f.0[..f.0.len() - 3].to_string(), f.1.clone().into())).collect();
            self.db.run("insert into docs_public(project,token,ts,pages) values(?,?,?,?) on conflict(project) do update set token=excluded.token, ts=excluded.ts, pages=excluded.pages",
                params![project, token, now(), json!({ "name": name, "pages": pages, "menu": out.menu }).to_string()])?;
            json!({ "name": "Adresse d'ADES SYSTEM", "ok": true, "kind": "site", "detail": "en ligne", "token": token })
        };
        let ok = step["ok"].as_bool().unwrap_or(false);
        let detail = step["detail"].as_str().unwrap_or_default();
        self.event(&mission, if ok { "published" } else { "blocked" }, &chief, Some(detail))?;
        let summary: String = format!("{detail} {}", step["url"].as_str().unwrap_or_default()).trim().chars().take(300).collect();
        self.status(&mission, if ok { "done" } else { "blocked" }, true, Some(&summary))?;
        if let (true, true, Some(url)) = (vercel, ok, step["url"].as_str()) {
            self.db.run("insert into docs_sites(project,url,ts,pages) values(?,?,?,?) on conflict(project) do update set url=excluded.url, ts=excluded.ts, pages=excluded.pages", params![project, url, now(), out.pages as i64])?;
        }
        let mut step = step;
        step["pages"] = out.pages.into();
        step["private"] = out.private.len().into();
        Ok(step)
    }

    /// Vercel construit le site VitePress à partir de ses sources.
    fn deploy_docs(&self, project: &str, name: &str, pages: &[(String, String)]) -> Result<Value> {
        let files = pages.iter().map(|p| json!({ "file": p.0, "data": p.1 })).collect();
        self.vercel_deploy(project, &format!("{}-docs", crate::one::slug(name)), files, json!({ "framework": "vitepress" }))
    }

    /// La page HTML demandée de la documentation publiée. Le HTML brut du Markdown est échappé, les liens actifs refusés.
    pub fn render_public(&self, token: &str, path: &str) -> Result<Option<String>> {
        let Some(row) = self.db.one("select pages from docs_public where token=?", [token])? else { return Ok(None) };
        let data: Value = serde_json::from_str(text(&row, "pages")).map_err(|_| refused("Documentation illisible"))?;
        let key = path.trim_matches('/');
        let key = key.strip_suffix(".html").unwrap_or(key);
        let Some(source) = data["pages"][if key.is_empty() { "index" } else { key }].as_str() else { return Ok(None) };
        let up = "../".repeat(key.matches('/').count());
        // Les liens de pages partent de la racine : relatifs, ils marchent derrière n'importe quel préfixe.
        let relative = Regex::new(r"\]\(/([^)]*)\)").expect("expression fixe").replace_all(source, |m: &regex::Captures| format!("]({up}{})", &m[1])).into_owned();
        let safe = |url: CowStr<'_>| -> CowStr<'static> {
            let low: String = url.chars().filter(|c| !c.is_whitespace() && !c.is_control()).collect::<String>().to_lowercase();
            let active = ["javascript:", "vbscript:", "file:", "data:"].iter().any(|s| low.starts_with(s)) && !low.starts_with("data:image/");
            if active { "#".into() } else { url.into_string().into() }
        };
        let events = Parser::new_ext(&relative, Options::ENABLE_TABLES).map(|e| match e {
            // Une remarque cachée (les repères de SIX en sont) reste cachée.
            Event::Html(h) | Event::InlineHtml(h) if h.trim().starts_with("<!--") && h.trim().ends_with("-->") => Event::Text(CowStr::Borrowed("")),
            Event::Html(h) | Event::InlineHtml(h) => Event::Text(h),
            Event::Start(Tag::Link { link_type, dest_url, title, id }) => Event::Start(Tag::Link { link_type, dest_url: safe(dest_url), title, id }),
            Event::Start(Tag::Image { link_type, dest_url, title, id }) => Event::Start(Tag::Image { link_type, dest_url: safe(dest_url), title, id }),
            other => other,
        });
        let mut body = String::new();
        pulldown_cmark::html::push_html(&mut body, events);
        fn menu(items: &Value, up: &str) -> String {
            items.as_array().into_iter().flatten().map(|i| {
                let label = escape(i["text"].as_str().unwrap_or_default());
                match i.get("items") {
                    Some(inner) => format!("<b>{label}</b>{}", menu(inner, up)),
                    None => format!("<a href=\"{up}{}\">{label}</a>", quote(i["link"].as_str().unwrap_or_default().trim_start_matches('/'))),
                }
            }).collect()
        }
        let name = escape(data["name"].as_str().unwrap_or_default());
        let home = if up.is_empty() { "./" } else { &up };
        Ok(Some(format!("<!doctype html><html lang=\"fr\"><meta charset=\"utf-8\"><meta name=\"viewport\" content=\"width=device-width\"><title>{name}</title><style>{CSS}</style><nav><a href=\"{home}\"><b>{name}</b></a>{}</nav><main>{body}</main></html>", menu(&data["menu"], &up))))
    }
}

/// Une page garde-t-elle quelque chose une fois son bloc automatique retiré ?
fn kept(content: &str) -> bool {
    let rest = AUTO.replace(content, "").trim().to_string();
    !(rest.is_empty() || (rest.starts_with('#') && !rest.contains('\n')))
}

fn unquote(s: &str) -> String {
    let (b, mut out, mut i) = (s.as_bytes(), Vec::new(), 0);
    while i < b.len() {
        match (b[i], s.get(i + 1..i + 3).and_then(|h| u8::from_str_radix(h, 16).ok())) {
            (b'%', Some(c)) => { out.push(c); i += 3; }
            (c, _) => { out.push(c); i += 1; }
        }
    }
    String::from_utf8_lossy(&out).into_owned()
}

/// JSON lisible, en retrait d'un espace comme le moteur Python.
fn pretty(v: &Value) -> String {
    let mut out = Vec::new();
    let mut ser = serde_json::Serializer::with_formatter(&mut out, serde_json::ser::PrettyFormatter::with_indent(b" "));
    serde::Serialize::serialize(v, &mut ser).expect("JSON en mémoire");
    String::from_utf8(out).expect("JSON en UTF-8")
}

fn escape(s: &str) -> String {
    s.replace('&', "&amp;").replace('<', "&lt;").replace('>', "&gt;").replace('"', "&quot;").replace('\'', "&#x27;")
}

const CSS: &str = "body{margin:0;display:flex;font:16px/1.6 system-ui,sans-serif;color:#222}nav{width:240px;flex:none;padding:20px;border-right:1px solid #ddd;min-height:100vh;box-sizing:border-box}nav a{display:block;color:#444;text-decoration:none;padding:3px 0}nav b{display:block;margin-top:14px}main{max-width:760px;padding:24px 32px}table{border-collapse:collapse}img{max-width:100%;max-height:420px}td,th{border:1px solid #ccc;padding:4px 8px}code{background:#f3f3f3;padding:1px 4px}pre{background:#f3f3f3;padding:10px;overflow:auto}";
