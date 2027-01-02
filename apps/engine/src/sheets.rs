//! Les fiches : ce que SIX lit dans chaque document, sans modèle, et range à côté dans un JSON caché.
//!
//! Un fichier `offre.md` a sa fiche `.ades/offre.md.json` : son identifiant, sa version et ses facts, chacun avec un
//! identifiant stable (`art_x#prix`). Le document reste la source ; la fiche s'efface et se refait. Un agent, un autre
//! Space ou un document retrouve une valeur par cet identifiant, sans passer par un agent.
//! Quand une valeur change, ce qui la recopie mot pour mot est corrigé ici, sans token ; le reste va à une mission.

use std::{collections::{BTreeMap, HashMap, HashSet}, fs, path::Path, sync::LazyLock};

use chrono::{DateTime, Duration, Utc};
use regex::Regex;
use rusqlite::params;
use serde_json::{json, Value};

use crate::{artefacts::HUMAN, db::{int, now, text, Row}, error::Result, files, ingest, plans::Context, reactive::DELETED, records, App};

/// L'outil déterministe : pas un agent, pas de modèle.
pub(crate) const SIX: &str = "SIX";
pub(crate) const FOLDER: &str = ".ades";
/// Change quand SIX apprend à lire autre chose : tous les documents sont alors relus une fois.
const READER: &str = "2:";
const MAX_LABELS: usize = 40;
const MAX_BYTES: u64 = 8_000_000;
/// On laisse la personne finir sa phrase avant de relire le document.
const QUIET: i64 = 15;
/// Un document déposé dans le dossier depuis Windows est trouvé à ce rythme.
const RECOUNT: std::time::Duration = std::time::Duration::from_secs(60);
/// Par passage : la première lecture d'un gros projet se fait en plusieurs fois.
const PER_ROUND: usize = 150;

static MANY: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"^(email|telephone|url|couleur)(_\d+)?$").expect("expression fixe"));
static COLOR: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"#[0-9a-fA-F]{6}\b").expect("expression fixe"));
static DOCUMENT: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"(?i)\.(md|txt|docx|pdf|pptx|xlsx|csv)$").expect("expression fixe"));
static MEDIA: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"(?i)\.(mp4|webm|mov|m4v|mp3|wav|m4a|ogg|flac|aac)$").expect("expression fixe"));
static WRITTEN: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"(?i)\.(md|txt|html?|csv|svg|css|json|vue|jsx?|tsx?|py)$").expect("expression fixe"));

fn many(name: &str) -> bool {
    MANY.is_match(name)
}

/// « Prix de vente » → `prix_de_vente` : le nom marche dans un renvoi `{{fichier#nom}}`.
pub(crate) fn slug(label: &str) -> String {
    let mut out = String::new();
    for c in label.trim().to_lowercase().chars() {
        let plain = match c {
            'à' | 'â' | 'ä' | 'á' | 'ã' => "a",
            'é' | 'è' | 'ê' | 'ë' => "e",
            'î' | 'ï' | 'í' => "i",
            'ô' | 'ö' | 'ó' | 'õ' => "o",
            'ù' | 'û' | 'ü' | 'ú' => "u",
            'ç' => "c",
            'ñ' => "n",
            'œ' => "oe",
            'æ' => "ae",
            c if c.is_ascii_alphanumeric() => {
                out.push(c);
                continue;
            }
            _ => "_",
        };
        if plain != "_" || !(out.is_empty() || out.ends_with('_')) {
            out.push_str(plain);
        }
    }
    out.trim_matches('_').chars().take(60).collect()
}

/// Les valeurs qu'un document nomme lui-même : en-tête, tableau à deux colonnes, ligne « Prix : 129 € ».
/// Un nom donné deux fois avec deux valeurs est ambigu : il n'est pas retenu.
fn labelled(content: &str, table: bool) -> Vec<(String, String)> {
    let mut found: Vec<(String, String)> = Vec::new();
    let mut unsure = HashSet::new();
    let mut add = |label: &str, value: &str| {
        let bare = |s: &str| s.trim().trim_matches(['*', '_', '`', '"']).trim().to_string();
        let (label, value) = (bare(label), bare(value));
        let name = slug(&label);
        if name.is_empty() || name.starts_with("sire") || many(&name) || name == "resume" || value.is_empty() || value.contains("{{")
            || label.chars().count() > 40 || label.split_whitespace().count() > 6 || value.chars().count() > 120 || !label.chars().any(char::is_alphabetic) {
            return;
        }
        match found.iter().find(|(n, _)| *n == name) {
            Some((_, v)) if *v != value => {
                unsure.insert(name);
            }
            Some(_) => {}
            None => found.push((name, value)),
        }
    };
    let lines: Vec<&str> = content.lines().collect();
    let cells = |l: &str| -> Vec<String> { l.trim().trim_start_matches('|').trim_end_matches('|').split('|').map(|c| c.trim().to_string()).collect() };
    let ruler = |l: &str| l.contains("--") && l.chars().all(|c| "|-: \t".contains(c));
    let (mut header, mut code) = (lines.first().is_some_and(|l| l.trim() == "---"), false);
    for (n, line) in lines.iter().enumerate() {
        let l = line.trim();
        if header {
            if n > 0 && l == "---" {
                header = false;
            } else if let Some((k, v)) = l.split_once(':') {
                add(k, v);
            }
            continue;
        }
        if l.starts_with("```") {
            code = !code;
        }
        if code || l.is_empty() || l.starts_with('#') || l.starts_with('>') {
            continue;
        }
        if l.starts_with('|') || (table && l.contains(" | ")) {
            let row = cells(l);
            if row.len() == 2 && !ruler(l) && !lines.get(n + 1).is_some_and(|next| ruler(next)) {
                add(&row[0], &row[1]);
            }
            continue;
        }
        let l = l.trim_start_matches(['-', '+', '•']).trim_start();
        let l = l.strip_prefix("* ").unwrap_or(l);
        let Some((k, v)) = l.split_once(':') else { continue };
        let marked = k.starts_with("**") || k.starts_with("__");
        // « Rendez-vous à 10:30 » et « https://… » ne nomment rien.
        let spaced = v.starts_with([' ', '\u{a0}', '*', '_']);
        if spaced && !k.trim_end().ends_with(|c: char| c.is_ascii_digit()) && !k.contains(['.', ',', ';', '?', '!', '(', '<', '{', '[', '/', '|']) && (marked || v.chars().any(|c| c.is_ascii_digit() || "@#".contains(c))) {
            add(k, v);
        }
    }
    found.retain(|(n, _)| !unsure.contains(n));
    found.truncate(MAX_LABELS);
    found
}

/// Ce qu'un modèle 3D `.glb` dit de lui-même.
fn model3d(full: &Path) -> Option<Vec<(String, String)>> {
    let bytes = fs::read(full).ok()?;
    let size = u32::from_le_bytes(bytes.get(12..16)?.try_into().ok()?) as usize;
    if bytes.get(..4)? != b"glTF" {
        return None;
    }
    let doc: Value = serde_json::from_slice(bytes.get(20..20usize.checked_add(size)?)?).ok()?;
    let parts = doc["meshes"].as_array()?.iter().flat_map(|m| m["primitives"].as_array().into_iter().flatten());
    let corners: u64 = parts.map(|p| {
        let used = p["indices"].as_u64().or_else(|| p["attributes"]["POSITION"].as_u64());
        used.and_then(|i| doc["accessors"][i as usize]["count"].as_u64()).unwrap_or(0)
    }).sum();
    Some(vec![("triangles".into(), (corners / 3).to_string()), ("materiaux".into(), doc["materials"].as_array().map_or(0, Vec::len).to_string())])
}

/// Ce que SIX trouve dans un fichier. `None` : rien à lire ici, les facts déjà là ne bougent pas.
pub(crate) struct Found {
    pub named: Vec<(String, String)>,
    /// Les valeurs qu'un document peut avoir en plusieurs exemplaires ; vrai si la liste est entière.
    pub kinds: BTreeMap<&'static str, (Vec<String>, bool)>,
    /// La chose réelle dont parle le document : une facture, un client.
    pub record: Option<records::Seen>,
}

pub(crate) fn read(full: &Path) -> Option<Found> {
    let ext = full.extension()?.to_string_lossy().to_lowercase();
    let size = full.metadata().ok()?.len();
    let mut out = Found { named: Vec::new(), kinds: BTreeMap::new(), record: None };
    match ext.as_str() {
        "png" | "jpg" | "jpeg" | "gif" | "webp" => {
            let (w, h) = image::image_dimensions(full).ok()?;
            out.named.push(("dimensions".into(), format!("{w}x{h}")));
        }
        "mp4" | "webm" | "mov" | "m4v" | "mp3" | "wav" | "m4a" | "ogg" | "flac" | "aac" => {
            let (seconds, sound, size) = crate::studio::probe(full)?;
            out.named.push(("duree".into(), format!("{seconds:.1} s")));
            if !size.is_empty() {
                out.named.push(("dimensions".into(), size));
                out.named.push(("son".into(), if sound { "oui" } else { "non" }.into()));
            }
        }
        "glb" => out.named = model3d(full)?,
        "acrom" if size <= MAX_BYTES => {
            let content = fs::read_to_string(full).ok()?;
            let mut colors: Vec<String> = Vec::new();
            for m in COLOR.find_iter(&content) {
                let c = m.as_str().to_lowercase();
                if !colors.contains(&c) {
                    colors.push(c);
                }
            }
            // Au-delà, ce n'est plus une palette.
            if colors.len() <= 12 && !colors.is_empty() {
                out.kinds.insert("couleur", (colors, true));
            }
        }
        "md" | "txt" | "html" | "htm" | "docx" | "pdf" | "pptx" | "xlsx" | "csv" if size <= MAX_BYTES => {
            let content: String = crate::routes::extract(full).ok()?.chars().take(240_000).collect();
            out.record = records::recognise(&full.to_string_lossy(), &content);
            let title = ingest::summary(&content);
            if !title.is_empty() && !ext.starts_with("htm") {
                out.named.push(("resume".into(), title));
            }
            for (name, values) in ingest::values(&content) {
                if name.starts_with("sire") {
                    out.named.extend(values.into_iter().enumerate().map(|(n, v)| (ingest::numbered(name, n), v)));
                } else if name != "url" || !ext.starts_with("htm") {
                    let whole = values.len() < ingest::MAX_PER_KIND;
                    out.kinds.insert(name, (values, whole));
                }
            }
            if !ext.starts_with("htm") && ext != "csv" {
                out.named.extend(labelled(&content, ext == "xlsx"));
            }
        }
        "json" if size <= 200_000 => {
            out.record = Some(records::recognise(&full.to_string_lossy(), &fs::read_to_string(full).ok()?)?);
            out.named = out.record.as_ref().map(records::json_values).unwrap_or_default();
        }
        _ => return None,
    }
    Some(out)
}

fn edge(c: Option<char>, digit: bool) -> bool {
    c.is_none_or(|c| !c.is_alphanumeric() && c != '_' && !(digit && ".,".contains(c)))
}

/// Les places où `old` figure en entier : « 129 € » n'est pas dans « 1129 € ».
fn places(source: &str, old: &str) -> Vec<usize> {
    source.match_indices(old).filter(|(at, _)| {
        let (before, after) = (source[..*at].chars().next_back(), source[at + old.len()..].chars().next());
        let next = source[at + old.len()..].chars().nth(1);
        // Un point ou une virgule finit la phrase, sauf suivi d'un chiffre.
        let after_ok = edge(after, false) && !(after.is_some_and(|c| ".,".contains(c)) && next.is_some_and(|c| c.is_ascii_digit()));
        edge(before, old.starts_with(|c: char| c.is_ascii_digit())) && after_ok
    }).map(|(at, _)| at).collect()
}

/// Une valeur assez précise pour être remplacée sans relire la phrase : « 129 € », « #7B6EF6 », « Atelier Luciole ».
fn precise(value: &str) -> bool {
    let n = value.chars().count();
    (n >= 3 && value.chars().any(|c| c.is_ascii_digit()) && value.chars().any(|c| !c.is_ascii_digit())) || (n >= 5 && value.chars().any(|c| c.is_ascii_digit() || c == '@')) || (n >= 8 && value.contains(' '))
}

enum Fate {
    /// Le document est déjà juste : il cite la valeur, ou ne la contient pas.
    Fine,
    /// La nouvelle valeur remplace l'ancienne, mot pour mot.
    Swap(String, usize),
    /// Une image, un son : la personne décide, rien n'est relancé.
    Wait,
    /// Il faut comprendre la phrase : une mission.
    Agent,
}

impl App {
    /// Tous les projets ouverts au moins une fois sur cet ordinateur, sauf ceux que la personne a retirés.
    pub(crate) fn all_sheets(&self) -> Result<()> {
        let gone = self.saved_state()["pGone"].as_array().cloned().unwrap_or_default();
        let projects: std::collections::BTreeSet<String> = self.files().registry().keys().filter_map(|k| Some(k.split_once('|')?.0.to_string())).collect();
        for p in projects.iter().filter(|p| !gone.iter().any(|g| g == p.as_str())) {
            if let Err(e) = self.sheets(p, false) {
                eprintln!("fiches : {e:?}");
            }
        }
        Ok(())
    }

    /// Relit ce qui a changé dans un projet et met les fiches à jour. `hurry` : sans attendre la fin de la frappe.
    pub(crate) fn sheets(&self, project: &str, hurry: bool) -> Result<()> {
        // Une seule relecture à la fois : deux passages en même temps croiraient deux fois au même changement.
        let mut counted = self.reading.lock().unwrap_or_else(|e| e.into_inner());
        if counted.get(project).is_none_or(|t| t.elapsed() > RECOUNT) {
            counted.insert(project.to_string(), std::time::Instant::now());
            self.count_documents(project)?;
        }
        let settled = (Utc::now() - Duration::seconds(QUIET)).to_rfc3339_opts(chrono::SecondsFormat::Millis, true);
        let rows = self.db.all("select a.*, v.hash, v.author v_author, v.ts v_ts, s.hash s_hash, s.path s_path, s.mark s_mark, s.seen s_seen,
              a.version||'|'||coalesce(a.stable_version,0)||'|'||coalesce((select count(*)||max(ts)||sum(length(coalesce(proposal,'')))||group_concat(status) from facts where artefact_id=a.id),'')
              ||'|'||coalesce((select count(*) from protection p where p.project=a.project and p.space=a.space and p.r=1),0) now_mark
            from artefacts a left join artefact_versions v on v.artefact_id=a.id and v.version=a.version left join sheets s on s.artefact=a.id
            where a.project=? and a.path not like '.ades/%' and ((a.deleted=0 and a.version>0) or s.artefact is not null) order by a.created_at", [project])?;
        let mut done = 0;
        for mut a in rows {
            let id = &text(&a, "id").to_string();
            let Ok(folder) = self.files().space_dir(project, text(&a, "space")) else { continue };
            if int(&a, "deleted") != 0 {
                let _ = fs::remove_file(sheet_path(&folder, text(&a, "s_path")));
                self.db.run("delete from sheets where artefact=?", [id])?;
                self.forget_document(id)?;
                continue;
            }
            // Changé hors d'ADÈS : la date du fichier le dit, son contenu le confirme.
            let full = files::inside(&folder, text(&a, "path")).ok().filter(|f| (DOCUMENT.is_match(text(&a, "path")) || text(&a, "path").ends_with(".json")) && f.is_file());
            let at = full.as_ref().and_then(|f| f.metadata().ok()?.modified().ok());
            let seen = at.and_then(|t| t.duration_since(std::time::UNIX_EPOCH).ok()).map_or(String::new(), |d| d.as_millis().to_string());
            if let Some(full) = full.filter(|_| seen != text(&a, "s_seen") && at.and_then(|t| t.elapsed().ok()).is_some_and(|d| d.as_secs() >= 5)) {
                if self.store(project, text(&a, "space")).catch_up(&a, text(&a, "hash"), &full)? {
                    let now_at = self.db.one("select v.hash, v.ts v_ts, a.version from artefacts a join artefact_versions v on v.artefact_id=a.id and v.version=a.version where a.id=?", [id])?;
                    if let Some(n) = now_at {
                        a.extend(n);
                    }
                } else {
                    self.db.run("update sheets set seen=? where artefact=?", params![seen, id])?;
                }
            }
            let moved = !text(&a, "s_path").is_empty() && text(&a, "s_path") != text(&a, "path");
            let read_as = format!("{READER}{}", text(&a, "hash"));
            let fresh = read_as != text(&a, "s_hash");
            if !fresh && !moved && text(&a, "now_mark") == text(&a, "s_mark") {
                continue;
            }
            if fresh && !hurry && text(&a, "v_author") == HUMAN && text(&a, "v_ts") > settled.as_str() {
                continue;
            }
            if fresh && MEDIA.is_match(text(&a, "path")) && crate::ffmpeg::installing() {
                continue; // ffmpeg s'installe encore : au prochain passage
            }
            if done >= PER_ROUND {
                break;
            }
            done += 1;
            if fresh {
                if let Some(found) = files::inside(&folder, text(&a, "path")).ok().filter(|f| f.is_file()).and_then(|f| read(&f)) {
                    let mut found = found;
                    let mut record = found.record.take();
                    let source = files::inside(&folder, text(&a, "path")).ok().filter(|_| text(&a, "path").ends_with(".md") || text(&a, "path").ends_with(".txt")).and_then(|f| fs::read_to_string(f).ok()).filter(|t| t.contains("{{"));
                    if let Some(source) = &source {
                        // Une facture écrite avec des renvois se lit avec les valeurs du jour.
                        record = records::recognise(text(&a, "path"), &self.render(project, text(&a, "space"), source)?.0).map(|r| records::Seen { cites: records::cited(source), ..r });
                    }
                    self.absorb(id, found)?;
                    self.file_record(project, &a, record)?;
                    if let Some(source) = source.filter(|_| self.sent(id).unwrap_or(false)) {
                        // Partie : elle porte désormais ses valeurs en toutes lettres.
                        if let Some(out) = self.written_out(project, text(&a, "space"), text(&a, "path"), source.as_bytes())? {
                            self.files().save_as(&folder, text(&a, "path"), out.as_bytes(), SIX, None)?;
                        }
                    }
                }
            }
            if moved {
                let _ = fs::remove_file(sheet_path(&folder, text(&a, "s_path")));
            }
            self.write_sheet(&folder, id)?;
            // La marque est relue : la lecture vient de changer les facts, et elle seule doit être tenue pour vue.
            let mark = self.db.one("select a.version||'|'||coalesce(a.stable_version,0)||'|'||coalesce((select count(*)||max(ts)||sum(length(coalesce(proposal,'')))||group_concat(status) from facts where artefact_id=a.id),'')
              ||'|'||coalesce((select count(*) from protection p where p.project=a.project and p.space=a.space and p.r=1),0) m from artefacts a where id=?", [id])?;
            self.db.run("insert into sheets values(?,?,?,?,?) on conflict(artefact) do update set hash=excluded.hash, path=excluded.path, mark=excluded.mark, seen=excluded.seen",
                params![id, read_as, text(&a, "path"), mark.as_ref().map_or("", |m| text(m, "m")), seen])?;
        }
        Ok(())
    }

    /// Les documents déjà dans les dossiers deviennent des artefacts. Le code d'un dépôt n'est pas recensé.
    fn count_documents(&self, project: &str) -> Result<()> {
        // Le registre des dossiers connaît un Space dès qu'il est ouvert, avant tout message à un agent.
        for key in self.files().registry().keys().filter_map(|k| k.split_once('|').filter(|(p, _)| *p == project).map(|(_, s)| s)) {
            let folder = self.files().space_dir(project, key)?;
            if key.split('~').next() == Some("coding") || folder.join(".git").exists() {
                continue;
            }
            let store = self.store(project, key);
            let docs = files::listing(&folder)?;
            for e in docs.iter().filter(|e| e["folder"] != true && e["size"].as_u64().is_some_and(|n| n <= MAX_BYTES)).take(500) {
                let path = e["path"].as_str().unwrap_or_default();
                if DOCUMENT.is_match(path) || path.ends_with(".acrom") || (path.ends_with(".json") && records::is_declared(&files::inside(&folder, path)?)) {
                    store.adopt(path, &files::inside(&folder, path)?)?;
                }
            }
        }
        Ok(())
    }

    fn write_sheet(&self, folder: &Path, id: &str) -> Result<()> {
        let Some(a) = self.artefact(id)? else { return Ok(()) };
        let (project, space, path) = (text(&a, "project"), text(&a, "space"), text(&a, "path"));
        let mut facts = Vec::new();
        for f in self.facts(id, false)? {
            let name = text(&f, "name");
            // Un fact protégé en lecture garde son nom, jamais sa valeur : la fiche est un simple fichier.
            let secret = self.locked(project, space, false, path, name)?;
            let from = if int(&f, "human") != 0 { "person" } else if text(&f, "author") == SIX { "document" } else { "agent" };
            facts.push(if secret { json!({ "id": format!("{id}#{name}"), "name": name, "protected": true }) }
                else { json!({ "id": format!("{id}#{name}"), "name": name, "value": f["value"], "status": f["status"], "from": from, "at": f["ts"] }) });
        }
        let sheet = json!({ "id": id, "file": path, "type": a["type"], "version": a["version"], "stable_version": a["stable_version"], "facts": facts });
        let target = sheet_path(folder, path);
        if let Some(parent) = target.parent() {
            fs::create_dir_all(parent)?;
        }
        ignored_by_git(folder);
        Ok(fs::write(target, format!("{sheet:#}"))?)
    }

    /// Les facts d'un document deviennent ceux qu'on vient d'y lire. Ce qu'une personne a fixé ne bouge pas.
    pub(crate) fn absorb(&self, id: &str, found: Found) -> Result<()> {
        let old: HashMap<String, Row> = self.facts(id, true)?.into_iter().map(|f| (text(&f, "name").to_string(), f)).collect();
        let ours = |f: &Row| text(f, "author") == SIX && text(f, "status") != "retired";
        let mut wanted = found.named;
        for (kind, (values, _)) in found.kinds {
            // Chaque valeur déjà connue garde son nom, même si l'ordre change dans le document.
            let known: Vec<(&String, &str)> = old.iter().filter(|(n, f)| many(n) && n.split('_').next() == Some(kind) && ours(f)).map(|(n, f)| (n, text(f, "value"))).collect();
            let mut free = (0..).map(|n| ingest::numbered(kind, n)).filter(|n| !known.iter().any(|(k, v)| *k == n && values.iter().any(|x| x == v)));
            for v in &values {
                let name = known.iter().find(|(_, k)| k == v).map(|(n, _)| (*n).clone());
                wanted.push((name.unwrap_or_else(|| free.next().unwrap_or_default()), v.clone()));
            }
        }
        for (name, value) in &wanted {
            match old.get(name) {
                Some(f) if int(f, "human") != 0 || text(f, "status") == "retired" => {}
                Some(f) if text(f, "value") == value => {
                    if text(f, "status") != "stable" && text(f, "author") != SIX {
                        self.db.run("update facts set author=? where artefact_id=? and name=?", params![SIX, id, name])?;
                    }
                }
                // Confirmé à part par quelqu'un : la nouvelle valeur est proposée, pas imposée.
                Some(f) if text(f, "status") == "stable" && text(f, "author") != SIX => self.set_fact(id, name, value, SIX)?,
                before => {
                    self.db.run("insert into facts(artefact_id,name,value,author,human,ts,status) values(?,?,?,?,0,?,'en-cours') on conflict(artefact_id,name) do update set value=excluded.value, author=excluded.author, human=0, ts=excluded.ts, status=excluded.status, confirmed_by=null, proposal=null, proposal_by=null",
                        params![id, name, value, SIX, now()])?;
                    self.db.run("insert into fact_history(artefact_id,name,value,author,ts) values(?,?,?,?,?)", params![id, name, value, SIX, now()])?;
                    // Le titre résume, il ne commande rien.
                    if let Some(f) = before.filter(|_| name != "resume") {
                        self.fact_changed(id, name, text(f, "value"), value)?;
                    }
                }
            }
        }
        for (name, f) in old.iter().filter(|(n, f)| ours(f) && !wanted.iter().any(|(w, _)| w == *n)) {
            self.db.run("delete from facts where artefact_id=? and name=?", params![id, name])?;
            if name != "resume" {
                self.fact_changed(id, name, text(f, "value"), DELETED)?;
            }
        }
        Ok(())
    }

    /// Un fact par son identifiant (`art_x#prix`), ou tous ceux qui portent ce nom. Ce que `reader` n'a pas le droit de lire n'existe pas pour lui.
    pub(crate) fn fact_by_id(&self, project: &str, reader: &str, wanted: &str) -> Result<Vec<Value>> {
        self.sheets(project, true)?;
        let wanted = wanted.trim();
        // Par le nom de la chose : « North Street Records#adresse », ou toute sa fiche.
        let (thing, field) = wanted.split_once('#').unwrap_or((wanted, ""));
        let things = if thing.starts_with("art_") { Vec::new() } else { self.find_records(project, thing)? };
        let whole = !things.is_empty();
        let mut rows = Vec::new();
        for id in &things {
            rows.extend(self.db.all("select f.*, a.space, a.path, a.version from facts f join artefacts a on a.id=f.artefact_id where a.id=? and f.status<>'retired' and (?='' or f.name=?) order by f.name", params![id, field, slug(field)])?);
        }
        let rows = if whole { rows } else { match wanted.split_once('#') {
            Some((id, name)) => self.db.all("select f.*, a.space, a.path, a.version from facts f join artefacts a on a.id=f.artefact_id where a.project=? and a.deleted=0 and f.status<>'retired' and a.id=? and f.name=?", params![project, id, name])?,
            None => self.db.all("select f.*, a.space, a.path, a.version from facts f join artefacts a on a.id=f.artefact_id where a.project=? and a.deleted=0 and f.status<>'retired' and f.name=? order by f.status='stable' desc, a.space, a.path limit 30", params![project, slug(wanted)])?,
        } };
        let mut out = Vec::new();
        for f in rows {
            let (space, path, name) = (text(&f, "space"), text(&f, "path"), text(&f, "name"));
            if self.hidden(project, reader, space, path, name)? {
                continue;
            }
            self.record_read(text(&f, "artefact_id"), int(&f, "version"), Some(name))?;
            out.push(json!({ "id": format!("{}#{name}", text(&f, "artefact_id")), "name": name, "value": f["value"], "status": f["status"], "space": space, "file": if records::is_record(text(&f, "artefact_id")) { self.title(text(&f, "artefact_id"))? } else { path.to_string() } }));
        }
        Ok(out)
    }

    fn fate(&self, project: &str, stale: &Row) -> Result<Fate> {
        let (cause, fact, old, new) = (text(stale, "cause"), text(stale, "fact"), text(stale, "old"), text(stale, "new"));
        let (Some(a), false) = (self.artefact(text(stale, "artefact"))?, fact.is_empty() || old.is_empty()) else { return Ok(Fate::Agent) };
        let last = self.db.one("select author from fact_history where artefact_id=? and name=? order by id desc limit 1", params![cause, fact])?;
        let ours = last.as_ref().is_some_and(|l| text(l, "author") == SIX);
        if int(stale, "direct") == 0 {
            // De proche en proche : si le document du milieu change vraiment, sa propre relecture le dira.
            return Ok(if ours { Fate::Fine } else { Fate::Agent });
        }
        if self.sent(text(&a, "id"))? {
            return Ok(Fate::Fine); // parti : il garde ce qu'il disait
        }
        let (space, path) = (text(&a, "space"), text(&a, "path"));
        let Some(full) = files::inside(&self.files().space_dir(project, space)?, path).ok().filter(|f| f.is_file()) else { return Ok(Fate::Agent) };
        if !WRITTEN.is_match(path) && !path.ends_with(".acrom") {
            let readable = ["docx", "pdf", "pptx", "xlsx"].iter().any(|e| path.to_lowercase().ends_with(e));
            return Ok(match crate::routes::extract(&full) {
                Ok(t) if readable && ours && places(&t, old).is_empty() => Fate::Fine,
                _ if readable || !ours => Fate::Agent,
                _ => Fate::Wait,
            });
        }
        let Ok(source) = fs::read_to_string(&full) else { return Ok(Fate::Agent) };
        let at = places(&source, old);
        if at.is_empty() {
            let name = self.db.one("select path from artefacts where id=?", [cause])?.map(|c| text(&c, "path").to_string()).unwrap_or_default();
            let base = name.rsplit('/').next().unwrap_or_default();
            let cites = new != DELETED && self.db.one("select 1 from refs where artefact=? and fact=? and source_path in (?,?,?)", params![text(&a, "id"), fact, name, base, cause])?.is_some();
            return Ok(if ours || cites { Fate::Fine } else { Fate::Agent });
        }
        let current = self.db.one("select value from facts where artefact_id=? and name=? and status<>'retired'", params![cause, fact])?;
        // La même valeur sous deux noms (prix et livraison à 9 €) : impossible de savoir laquelle est recopiée.
        let twins = self.facts(cause, false)?.iter().any(|f| text(f, "name") != fact && !many(text(f, "name")) && text(f, "name") != "resume" && text(f, "value") == old);
        let awkward = (path.ends_with(".json") || path.ends_with(".acrom")) && (old.contains(['"', '\\']) || new.contains(['"', '\\']));
        if many(fact) || twins || awkward || !precise(old) || current.is_none_or(|c| text(&c, "value") != new) || self.locked(project, space, true, path, "")? {
            return Ok(Fate::Agent);
        }
        let (mut out, mut last) = (String::with_capacity(source.len()), 0);
        for p in &at {
            out.push_str(&source[last..*p]);
            out.push_str(new);
            last = p + old.len();
        }
        out.push_str(&source[last..]);
        Ok(Fate::Swap(out, at.len()))
    }

    /// Avant toute mission : ce qui se corrige sans comprendre est corrigé ici. Rend ce qui reste à confier à un agent.
    pub(crate) fn without_model(&self, ctx: &Context, pending: Vec<Row>, at: DateTime<Utc>) -> Result<Vec<Row>> {
        let project = &ctx.project;
        let (mut left, mut lines) = (Vec::new(), Vec::new());
        // Les valeurs nommées d'abord : une fois le prix corrigé, rien d'autre n'est à redire dans ce fichier.
        let mut pending = pending;
        pending.sort_by_key(|r| many(text(r, "fact")));
        for r in pending {
            let (row, id) = (int(&r, "id"), text(&r, "artefact"));
            match self.fate(project, &r)? {
                Fate::Fine => self.db.run("update stale set resolved=? where id=?", params![now(), row])?,
                Fate::Wait => self.db.run("insert or ignore into stale_planned values(?,?,'',?)", params![row, id, at.to_rfc3339()])?,
                Fate::Agent => left.push(r),
                Fate::Swap(content, n) => {
                    let Some(a) = self.artefact(id)? else { continue };
                    let (space, path) = (text(&a, "space"), text(&a, "path"));
                    // Enregistrer un fichier clôt tout ce qui l'attendait : les autres causes restent ouvertes.
                    let others = self.db.all("select id from stale where artefact=? and resolved is null and id<>?", params![id, row])?;
                    self.files().save_as(&self.files().space_dir(project, space)?, path, content.as_bytes(), SIX, None)?;
                    for o in others {
                        self.db.run("update stale set resolved=null where id=?", [int(&o, "id")])?;
                    }
                    self.db.run("update inputs set value=?, ts=? where artefact=? and fact=? and mission=(select mission_id from artefacts where id=?)", params![text(&r, "new"), now(), text(&r, "cause"), text(&r, "fact"), id])?;
                    let name = ctx.spaces.iter().find(|s| s.key == space).map_or(space, |s| s.name.as_str());
                    let line = format!("- {path} ({name}) : « {} » → « {} »{}", text(&r, "old"), text(&r, "new"), if n > 1 { format!(", {n} fois") } else { String::new() });
                    lines.push(line);
                }
            }
        }
        if !lines.is_empty() {
            let two = format!("TWO-{}", ctx.project_name);
            let mission = self.create_mission(project, "two", &two, "Automatisation", &format!("Reporter une valeur dans {} fichier(s)", lines.len()), None, None)?;
            self.db.run("update missions set trigger='dependency_propagation' where id=?", [&mission])?;
            let said = format!("Une valeur a changé. Elle est reportée sans modèle, donc sans token :\n{}", lines.join("\n"));
            self.status(&mission, "done", true, Some(&said))?;
            self.event(&mission, "done", SIX, None)?;
            self.say(&ctx.key, &two, &said, "message")?;
        }
        Ok(left)
    }
}

fn sheet_path(folder: &Path, path: &str) -> std::path::PathBuf {
    folder.join(FOLDER).join(format!("{path}.json"))
}

/// Dans un dépôt, les fiches restent sur l'ordinateur : elles se refont partout.
pub(crate) fn ignored_by_git(folder: &Path) {
    let info = folder.join(".git").join("info");
    if !info.is_dir() {
        return;
    }
    let file = info.join("exclude");
    let known = fs::read_to_string(&file).unwrap_or_default();
    if !known.lines().any(|l| l.trim() == "/.ades/") {
        let _ = fs::write(file, format!("{}{}/.ades/\n", known, if known.is_empty() || known.ends_with('\n') { "" } else { "\n" }));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn un_document_nomme_ses_valeurs() {
        let got = labelled("---\nclient: Atelier Luciole\n---\n# Offre\n**Prix :** 129 €\n- Délai de livraison : 3 jours\nRendez-vous à 10:30\nNote : à relire\nhttps://ades.test/a\n\n| Poste | Montant |\n|---|---|\n| Total général | 4 200 € |\n\n```\nport: 80\n```\nStock : 4\nStock : 5", false);
        let want = [("client", "Atelier Luciole"), ("prix", "129 €"), ("delai_de_livraison", "3 jours"), ("total_general", "4 200 €")];
        assert_eq!(got, want.map(|(a, b)| (a.to_string(), b.to_string())));
    }

    #[test]
    fn une_valeur_se_remplace_entiere() {
        assert_eq!(places("129 € puis 1129 €, 129 €.", "129 €").len(), 2);
        assert_eq!(places("2,50 € et 12,50 €", "2,50 €").len(), 1);
        assert!(places("v1.20", "1.2").is_empty() && places("#7B6EF6AA", "#7B6EF6").is_empty());
        assert!(precise("129 €") && precise("#7B6EF6") && precise("Atelier Luciole") && !precise("bleu") && !precise("12"));
    }
}
