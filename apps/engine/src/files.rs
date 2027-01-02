//! Un Space est un vrai dossier : `<workspace>/<Projet>/<Space>/`, avec un SPACE.md qui le décrit.
//! Rien n'est effacé : la suppression déplace vers la corbeille. Portage de `files.py`.

use crate::{artefacts::{Store, HUMAN}, db::Db, error::{refused, Result}};
use regex::Regex;
use serde_json::{json, Map, Value};
use std::{fs, io::Read, path::{Component, Path, PathBuf}, sync::{LazyLock, Mutex}, time::UNIX_EPOCH};

fn rx(pattern: &str) -> Regex {
    Regex::new(pattern).expect("expression fixe")
}

/// Le « projet » réservé aux documents de tout le compte.
pub const ACCOUNT: &str = "compte-ades";

pub static ID: LazyLock<Regex> = LazyLock::new(|| rx(r"^[A-Za-z0-9_~-]{1,40}$"));
pub static IGNORED: LazyLock<Regex> = LazyLock::new(|| rx(r"(?i)(^|/)(node_modules|\.git|\.nuxt|\.output|\.vercel|\.originaux|\.ades|dist|__pycache__|\.venv)(/|$)|(^|/)(\.env[^/]*|env_variables\.json)$"));
pub static SENSITIVE: LazyLock<Regex> = LazyLock::new(|| rx(r"(?i)(^|/)(\.env[^/]*|\.git|\.ades|\.ssh|\.aws|\.vercel|env_variables\.json)(/|$)"));
static ZIP_SECRET: LazyLock<Regex> = LazyLock::new(|| rx(r"(?i)(^|/)(\.mcp\.json|id_rsa|id_ed25519|secrets?\.(json|ya?ml)|[^/]*\.(pem|key|p12|pfx|age))$|(^|/)(__MACOSX|\.DS_Store)"));
/// Le registre des dossiers est un fichier : deux écritures à la fois se marcheraient dessus.
static REGISTRY: Mutex<()> = Mutex::new(());

pub struct Files<'a> {
    pub db: &'a Db,
    pub data: &'a Path,
    pub workspace: &'a Path,
}

/// Résout `..` et les liens symboliques, même pour un chemin qui n'existe pas encore.
fn resolve(path: &Path) -> Result<PathBuf> {
    let mut out = PathBuf::new();
    for part in path.components() {
        match part {
            Component::CurDir => {}
            Component::ParentDir => {
                out.pop();
            }
            other => {
                out.push(other);
                if let Ok(meta) = fs::symlink_metadata(&out) {
                    if meta.file_type().is_symlink() {
                        // Un lien cassé pourrait mener n'importe où à la création : refusé.
                        out = dunce::canonicalize(&out).map_err(|_| refused("Chemin refusé : lien cassé"))?;
                    }
                }
            }
        }
    }
    Ok(dunce::canonicalize(&out).unwrap_or(out))
}

/// Jamais listé ni synchronisé : dépendances, secrets, fichiers système.
pub fn private(path: &str) -> bool {
    IGNORED.is_match(path) || SENSITIVE.is_match(path) || ZIP_SECRET.is_match(path)
}

pub fn relative(root: &Path, full: &Path) -> String {
    full.strip_prefix(root).unwrap_or(full).components().map(|c| c.as_os_str().to_string_lossy()).collect::<Vec<_>>().join("/")
}

/// Chemin à l'intérieur du Space, jamais en dehors (liens symboliques compris).
pub fn inside(folder: &Path, p: &str) -> Result<PathBuf> {
    let denied = || refused(format!("Chemin refusé : {p}"));
    let drive = p.as_bytes().first().is_some_and(u8::is_ascii_alphabetic) && p.as_bytes().get(1) == Some(&b':');
    if p.is_empty() || p.contains('\0') || drive {
        return Err(denied());
    }
    let root = resolve(folder)?;
    let full = resolve(&root.join(p))?;
    if full == root || !full.starts_with(&root) || SENSITIVE.is_match(&relative(&root, &full)) {
        return Err(denied());
    }
    Ok(full)
}

pub fn listing(folder: &Path) -> Result<Vec<Value>> {
    fn walk(root: &Path, base: &Path, out: &mut Vec<Value>) -> Result<()> {
        let mut entries: Vec<_> = fs::read_dir(base)?.collect::<std::io::Result<_>>()?;
        entries.sort_by_key(|e| e.file_name());
        for e in entries {
            let path = relative(root, &e.path());
            if e.file_type()?.is_symlink() || IGNORED.is_match(&path) || out.len() >= 3000 {
                continue;
            }
            let meta = e.metadata()?;
            let at = meta.modified().ok().and_then(|t| t.duration_since(UNIX_EPOCH).ok()).map_or(0.0, |d| d.as_nanos() as f64 / 1e6);
            out.push(json!({ "path": path, "folder": meta.is_dir(), "size": meta.len(), "at": at }));
            if meta.is_dir() {
                walk(root, &e.path(), out)?;
            }
        }
        Ok(())
    }
    let mut out = Vec::new();
    walk(folder, folder, &mut out)?;
    Ok(out)
}

/// Ne remplace jamais un fichier existant : « nom (2).ext ».
pub fn free_path(folder: &Path, p: &str) -> Result<String> {
    let name_start = p.rfind('/').map_or(0, |i| i + 1);
    let cut = match p.rfind('.') {
        Some(dot) if dot > name_start => dot,
        _ => p.len(),
    };
    let mut candidate = p.to_string();
    let mut n = 2;
    while inside(folder, &candidate)?.exists() {
        candidate = format!("{} ({n}){}", &p[..cut], &p[cut..]);
        n += 1;
    }
    Ok(candidate)
}

fn clean(name: &str) -> String {
    let spaced: String = name.chars().map(|c| if r#"\/:*?"<>|"#.contains(c) || c < ' ' { ' ' } else { c }).collect();
    let joined = spaced.split_whitespace().collect::<Vec<_>>().join(" ");
    let cut: String = joined.trim_matches(['.', ' ']).chars().take(60).collect();
    if cut.is_empty() { "Sans nom".into() } else { cut }
}

static CANVAS: LazyLock<Regex> = LazyLock::new(|| rx(r"(?i)(\.acrom|\.canvas\.json)$"));

/// Lit un canevas ; l'ancien format (un seul plan de travail) devient une planche au nom du fichier.
fn read_plan(base: &Path, name: &str) -> Option<Value> {
    let mut plan: Value = serde_json::from_slice(&fs::read(base.join(name)).ok()?).ok()?;
    let object = plan.as_object_mut()?;
    let mut nodes = object.get("nodes").and_then(Value::as_array).cloned().unwrap_or_default();
    if !object.get("boards").and_then(Value::as_bool).unwrap_or(false) {
        let size = |k: &str| object.get(k).and_then(Value::as_f64).filter(|v| *v != 0.0).map_or(json!(1080), |_| object[k].clone());
        let fill = object.get("bg").and_then(Value::as_str).filter(|c| !c.is_empty()).unwrap_or("#ffffff").to_string();
        nodes.insert(0, json!({ "id": "board", "type": "frame", "name": CANVAS.replace(name, ""), "x": 0, "y": 0, "w": size("w"), "h": size("h"), "fill": fill }));
    }
    object.insert("boards".into(), json!(true));
    object.insert("nodes".into(), Value::Array(nodes));
    if !object.get("seen").is_some_and(Value::is_array) {
        object.insert("seen".into(), json!([]));
    }
    Some(plan)
}

fn str_of<'a>(m: &'a Value, key: &str) -> &'a str {
    m.get(key).and_then(Value::as_str).unwrap_or_default()
}

impl Files<'_> {
    pub(crate) fn registry(&self) -> Map<String, Value> {
        fs::read_to_string(self.data.join("spaces.json")).ok()
            .and_then(|t| serde_json::from_str(&t).ok()).unwrap_or_default()
    }

    /// À quel Space appartient ce dossier.
    fn space_of(&self, folder: &Path) -> Result<Option<(String, String)>> {
        let here = resolve(folder)?;
        for (key, rel) in self.registry() {
            if resolve(&self.workspace.join(rel.as_str().unwrap_or_default()))? == here {
                return Ok(key.split_once('|').map(|(p, s)| (p.to_string(), s.to_string())));
            }
        }
        let own = resolve(&self.data.join("files"))?;
        let parts: Vec<String> = here.strip_prefix(own).map(|r| r.iter().map(|c| c.to_string_lossy().into_owned()).collect()).unwrap_or_default();
        Ok(match parts.as_slice() {
            [p, s] if ID.is_match(p) && ID.is_match(s) => Some((p.clone(), s.clone())),
            _ => None,
        })
    }

    pub fn space_dir(&self, project: &str, space: &str) -> Result<PathBuf> {
        if !ID.is_match(project) || !ID.is_match(space) {
            return Err(refused("Space inconnu"));
        }
        if (project, space) == (ACCOUNT, "skills") {
            let dir = self.data.join("skills");
            fs::create_dir_all(&dir)?;
            return Ok(dir);
        }
        // Tant que le Space n'a pas de nom, ses fichiers restent dans les données de l'application.
        let dir = match self.registry().get(&format!("{project}|{space}")).and_then(Value::as_str) {
            Some(known) => self.workspace.join(known),
            None => self.data.join("files").join(project).join(space),
        };
        fs::create_dir_all(&dir)?;
        Ok(dir)
    }

    pub fn save(&self, folder: &Path, p: &str, bytes: &[u8]) -> Result<()> {
        self.save_as(folder, p, bytes, HUMAN, None)
    }

    /// Écrit au nom d'un agent, dans le cadre d'une mission.
    pub fn save_as(&self, folder: &Path, p: &str, bytes: &[u8], author: &str, mission: Option<&str>) -> Result<()> {
        let full = inside(folder, p)?;
        if let Some(parent) = full.parent() {
            fs::create_dir_all(parent)?;
        }
        match self.space_of(folder)? {
            Some((project, space)) => {
                let path = relative(&resolve(folder)?, &full);
                let store = Store { db: self.db, data: self.data, project: &project, space: &space };
                store.record_write(&path, &full, author, mission, || fs::write(&full, bytes))
            }
            None => Ok(fs::write(full, bytes)?),
        }
    }

    pub fn rename(&self, folder: &Path, src: &str, dst: &str) -> Result<()> {
        let target = inside(folder, dst)?;
        if target.exists() {
            return Err(refused("Ce nom existe déjà"));
        }
        if let Some(parent) = target.parent() {
            fs::create_dir_all(parent)?;
        }
        fs::rename(inside(folder, src)?, &target)?;
        if let Some((project, space)) = self.space_of(folder)? {
            Store { db: self.db, data: self.data, project: &project, space: &space }.record_move(src, dst)?;
            // Les étiquettes suivent le fichier ou le dossier.
            self.db.run("update or replace labels set path = ?4 || substr(path, length(?3) + 1) where project=?1 and space=?2 and (path=?3 or substr(path, 1, length(?3) + 1) = ?3 || '/')", [&project, &space, src, dst])?;
        }
        Ok(())
    }

    /// Un dossier = un seul plan : ses autres canevas y deviennent des planches, côte à côte.
    /// Les fichiers d'origine sont gardés dans `.originaux`. Renvoie le plan à ouvrir, ou "" s'il n'y en a pas.
    pub fn gather(&self, folder: &Path, sub: &str) -> Result<String> {
        const MAIN: &str = "maquette.acrom";
        let base = if sub.is_empty() { folder.to_path_buf() } else { inside(folder, sub)? };
        let rel = |name: &str| if sub.is_empty() { name.to_string() } else { format!("{sub}/{name}") };
        let mut names = Vec::new();
        for e in fs::read_dir(&base)? {
            let e = e?;
            let name = e.file_name().to_string_lossy().into_owned();
            if e.file_type()?.is_file() && CANVAS.is_match(&name) {
                names.push(name);
            }
        }
        names.sort();
        if names.len() < 2 {
            return Ok(names.first().map(|n| rel(n)).unwrap_or_default());
        }
        let has_main = names.iter().any(|n| n == MAIN);
        let mut all = match has_main {
            true => read_plan(&base, MAIN).ok_or_else(|| refused("Plan illisible : maquette.acrom"))?,
            false => json!({ "w": 1080, "h": 1080, "bg": "#ffffff", "boards": true, "nodes": [], "seen": [] }),
        };
        let stamp = std::time::SystemTime::now().duration_since(UNIX_EPOCH).map_or(0, |d| d.as_millis());
        let number = |n: &Value, k: &str| n[k].as_f64().unwrap_or(0.0);
        let mut merged = Vec::new();
        for (k, name) in names.iter().filter(|n| *n != MAIN).enumerate() {
            let Some(plan) = read_plan(&base, name) else { continue }; // illisible : laissé en place
            let nodes = plan["nodes"].as_array().cloned().unwrap_or_default();
            let target = all["nodes"].as_array_mut().ok_or_else(|| refused("Plan illisible"))?;
            let right = target.iter().map(|n| number(n, "x") + number(n, "w") + 120.0).fold(0.0, f64::max);
            let left = nodes.iter().map(|n| number(n, "x")).fold(0.0, f64::min);
            let ids: std::collections::HashMap<String, String> = nodes.iter().enumerate().map(|(i, n)| (str_of(n, "id").to_string(), format!("{stamp:x}-{k}-{i}"))).collect();
            for mut n in nodes {
                let x = number(&n, "x") - left + right;
                // Les coordonnées entières le restent.
                n["x"] = if x.fract() == 0.0 { json!(x as i64) } else { json!(x) };
                for key in ["id", "link"] {
                    if let Some(new) = n[key].as_str().and_then(|old| ids.get(old)) {
                        n[key] = json!(new);
                    }
                }
                target.push(n);
            }
            if let (Some(seen), Some(more)) = (all["seen"].as_array_mut(), plan["seen"].as_array()) {
                seen.extend(more.iter().cloned());
            }
            merged.push(name.clone());
        }
        self.save(folder, &rel(MAIN), format!("{all:#}").as_bytes())?;
        let originals = base.join(".originaux");
        fs::create_dir_all(&originals)?;
        for name in merged {
            fs::rename(base.join(&name), originals.join(format!("{stamp}-{name}")))?;
            if let Some((project, space)) = self.space_of(folder)? {
                Store { db: self.db, data: self.data, project: &project, space: &space }.record_trash(&rel(&name))?;
            }
        }
        Ok(rel(MAIN))
    }

    pub fn trash(&self, folder: &Path, p: &str) -> Result<()> {
        let full = inside(folder, p)?;
        if !full.exists() {
            return Err(crate::error::Error::Missing);
        }
        let nanos = std::time::SystemTime::now().duration_since(UNIX_EPOCH).map_or(0, |d| d.as_nanos());
        let bin = self.workspace.join(".corbeille").join(nanos.to_string());
        fs::create_dir_all(&bin)?;
        let name = full.file_name().ok_or_else(|| refused("Chemin refusé"))?;
        move_tree(&full, &bin.join(name))?;
        if let Some((project, space)) = self.space_of(folder)? {
            Store { db: self.db, data: self.data, project: &project, space: &space }.record_trash(p)?;
            self.db.run("delete from labels where project=?1 and space=?2 and (path=?3 or substr(path, 1, length(?3) + 1) = ?3 || '/')", [&project, &space, p])?;
        }
        Ok(())
    }

    /// Crée (ou renomme) le dossier du Space et met à jour son SPACE.md.
    pub fn ensure_space(&self, m: &Value) -> Result<PathBuf> {
        let (project, space) = (str_of(m, "project"), str_of(m, "space"));
        if !ID.is_match(project) || !ID.is_match(space) {
            return Err(refused("Space inconnu"));
        }
        let _lock = REGISTRY.lock().unwrap_or_else(|e| e.into_inner());
        let mut registry = self.registry();
        let key = format!("{project}|{space}");
        let project_folder = clean(Some(str_of(m, "projectName")).filter(|s| !s.is_empty()).unwrap_or(project));
        let name = clean(Some(str_of(m, "spaceName")).filter(|s| !s.is_empty()).unwrap_or(space));
        let mut folder = format!("{project_folder}/{name}");
        let mut n = 2;
        // Deux Spaces de même nom ne partagent pas un dossier.
        while registry.iter().any(|(k, v)| *k != key && v.as_str().unwrap_or_default().replace('\\', "/").to_lowercase() == folder.to_lowercase()) {
            folder = format!("{project_folder}/{name} ({n})");
            n += 1;
        }
        let dir = self.workspace.join(&folder);
        let previous = registry.get(&key).and_then(Value::as_str).map(|r| self.workspace.join(r));
        if let Some(previous) = &previous {
            if *previous != dir && previous.exists() && !dir.exists() {
                fs::create_dir_all(self.workspace.join(&project_folder))?;
                fs::rename(previous, &dir)?;
            }
        }
        if !dir.exists() {
            fs::create_dir_all(&dir)?;
            let old = self.data.join("files").join(project).join(space); // ancien emplacement : copié, pas déplacé
            if previous.is_none() && old.exists() {
                copy_tree(&old, &dir)?;
            }
        }
        if registry.get(&key).and_then(Value::as_str).unwrap_or_default().replace('\\', "/") != folder {
            registry.insert(key, Value::from(folder.clone()));
            fs::create_dir_all(self.data)?;
            fs::write(self.data.join("spaces.json"), serde_json::to_vec_pretty(&registry).map_err(std::io::Error::from)?)?;
        }
        self.write_project_files(&self.workspace.join(&project_folder), m)?;
        self.write_space_file(&dir, m)?;
        Ok(dir)
    }

    fn write_project_files(&self, root: &Path, m: &Value) -> Result<()> {
        let once = |path: PathBuf, text: String| -> Result<()> {
            if !path.exists() {
                if let Some(parent) = path.parent() {
                    fs::create_dir_all(parent)?;
                }
                fs::write(path, text)?;
            }
            Ok(())
        };
        let items = |key: &str| m.get(key).and_then(Value::as_array).cloned().unwrap_or_default();
        if let Some(brief) = m.get("brief").and_then(Value::as_str) {
            let spaces = items("spaces").iter().map(|s| format!("- {} ({})", str_of(s, "name"), str_of(s, "type"))).collect::<Vec<_>>().join("\n");
            once(root.join("BRIEF.md"), format!("# {}\n\n{brief}\n\n## Spaces\n{spaces}\n", str_of(m, "projectName")))?;
        }
        for a in items("agents") {
            let name = str_of(&a, "name");
            once(root.join("agents").join(format!("{}.md", clean(name))), format!("# {name}\nSpace : {}\n\n## Rôle\n{}\n", str_of(&a, "space"), str_of(&a, "role")))?;
        }
        Ok(())
    }

    fn write_space_file(&self, folder: &Path, m: &Value) -> Result<()> {
        let file = folder.join("SPACE.md");
        let before = fs::read_to_string(&file).unwrap_or_default();
        // Tout ce qui est sous « ## Notes » appartient à la personne et aux agents : jamais réécrit.
        let notes = before.find("\n## Notes").map_or("\n## Notes\n", |i| &before[i..]);
        let files: Vec<Value> = listing(folder)?.into_iter().filter(|e| e["folder"] == false && e["path"] != "SPACE.md").collect();
        let missions = self.db.all(
            "select agent_name, task, status, created_at from missions where project_id=? and task is not null and (agent_name=? or agent_name=?) order by created_at desc limit 10",
            rusqlite::params![str_of(m, "project"), format!("THREE-{}", str_of(m, "spaceName")), format!("THREE-{}", str_of(m, "type"))])?;
        let last = files.iter().filter_map(|e| e["at"].as_f64()).fold(0.0, f64::max);
        let fields = m.get("fields").filter(|f| f.as_object().is_some_and(|o| !o.is_empty())).cloned().or_else(|| saved_specs(folder));
        let specs = str_of(m, "specs");
        let mut kept = String::new();
        if m.get("fields").is_none_or(Value::is_null) {
            if let Some(found) = rx(r"## Objectif et règles\n([\s\S]*?)\n\n## Chiffres").captures(&before) {
                kept = rx(r"<!-- specs:(.*?) -->").replace_all(&found[1], "").trim().to_string();
            }
        }
        let body = [specs, kept.as_str()].into_iter().find(|s| !s.is_empty()).unwrap_or("(à remplir dans l'onglet Specs)");
        let tag = fields.map_or(String::new(), |f| format!("\n<!-- specs:{} -->", f.to_string().replace("-->", "→")));
        let when = chrono::DateTime::from_timestamp_millis(last as i64).filter(|_| last > 0.0)
            .map_or("aucune".into(), |t| t.with_timezone(&chrono::Local).format("%d/%m/%Y %H:%M:%S").to_string());
        let journal = missions.iter().map(|x| {
            use crate::db::text as t;
            let created: String = t(x, "created_at").chars().take(16).collect();
            let task: String = t(x, "task").split_whitespace().collect::<Vec<_>>().join(" ").chars().take(100).collect();
            format!("- {} · {} · {} · {task}", created.replace('T', " "), t(x, "agent_name"), t(x, "status"))
        }).collect::<Vec<_>>().join("\n");
        let journal = if journal.is_empty() { "(rien encore)".to_string() } else { journal };
        let out = format!("# {}\nProjet : {} · Type : {}\n\n## Objectif et règles\n{body}{tag}\n\n## Chiffres\n- Fichiers : {}\n- Dernière modification : {when}\n- Missions récentes : {}\n\n## Journal\n{journal}\n{notes}",
            str_of(m, "spaceName"), str_of(m, "projectName"), str_of(m, "type"), files.len(), missions.len());
        if out != before {
            fs::write(file, out)?;
        }
        Ok(())
    }

    pub fn unzip_into(&self, folder: &Path, zip_name: &str, data: &[u8]) -> Result<(String, usize, usize)> {
        let base = rx(r"(?i)\.zip$").replace(zip_name, "").into_owned();
        let base = rx(r#"[:*?"<>|\\/]"#).replace_all(&base, "_").into_owned();
        let root = free_path(folder, &format!("imports/{}", if base.is_empty() { "import" } else { &base }))?;
        let bad = rx(r#"[:*?"<>|]"#);
        let (mut files, mut skipped, mut total) = (0usize, 0usize, 0u64);
        let mut archive = zip::ZipArchive::new(std::io::Cursor::new(data)).map_err(|_| refused("Archive illisible"))?;
        for i in 0..archive.len() {
            let entry = archive.by_index(i).map_err(|_| refused("Archive illisible"))?;
            if entry.is_dir() {
                continue;
            }
            let name = entry.name().map_err(|_| refused("Archive illisible"))?.split(['\\', '/']).filter(|s| !matches!(*s, "" | "." | "..")).map(|s| bad.replace_all(s, "_").into_owned()).collect::<Vec<_>>().join("/");
            if name.is_empty() || IGNORED.is_match(&name) || ZIP_SECRET.is_match(&name) || entry.size() > 25_000_000 || files >= 600 || total + entry.size() > 200_000_000 {
                skipped += 1;
                continue;
            }
            // La taille annoncée peut mentir (archive piégée) : la lecture est bornée aussi.
            let mut bytes = Vec::new();
            entry.take(25_000_001).read_to_end(&mut bytes)?;
            if bytes.len() > 25_000_000 {
                skipped += 1;
                continue;
            }
            self.save(folder, &format!("{root}/{name}"), &bytes)?;
            files += 1;
            total += bytes.len() as u64;
        }
        Ok((root, files, skipped))
    }
}

pub fn saved_specs(folder: &Path) -> Option<Value> {
    let text = fs::read_to_string(folder.join("SPACE.md")).ok()?;
    let found = rx(r"<!-- specs:(.*?) -->").captures(&text)?;
    serde_json::from_str(&found[1]).ok()
}

fn copy_tree(from: &Path, to: &Path) -> std::io::Result<()> {
    if from.is_dir() {
        fs::create_dir_all(to)?;
        for e in fs::read_dir(from)? {
            let e = e?;
            if !e.file_type()?.is_symlink() {
                copy_tree(&e.path(), &to.join(e.file_name()))?;
            }
        }
    } else {
        fs::copy(from, to)?;
    }
    Ok(())
}

/// Déplace, même d'un disque à l'autre.
fn move_tree(from: &Path, to: &Path) -> std::io::Result<()> {
    if fs::rename(from, to).is_ok() {
        return Ok(());
    }
    copy_tree(from, to)?;
    if from.is_dir() { fs::remove_dir_all(from) } else { fs::remove_file(from) }
}
