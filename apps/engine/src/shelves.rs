//! Le rangement du Space Knowledge : Tech, Design, Office, Médias, Personnages. Chaque page cite les fichiers des autres
//! Spaces là où ils sont : `{{space:fichier}}` le montre, `[[space:fichier]]` y mène. Rien n'est copié.
//! Une page n'existe que si un Space a de quoi la remplir.

use crate::wiki;
use regex::Regex;
use std::{collections::BTreeMap, sync::LazyLock};

pub const LOGO: &str = "Design/Brand/Logo.md";
pub const IMAGES: &str = "Design/Images.md";
pub const SYSTEM: &str = "Design/Design system/Design-system.md";
pub const ICONS: &str = "Design/Design system/Icônes.md";
pub const PARTS: &str = "Design/Design system/Composants.md";
pub const BOARDS: &str = "Design/Maquettes.md";
pub const FRONT: &str = "Tech/Web/Frontend.md";
pub const BACK: &str = "Tech/Web/Backend.md";
pub const CONTRACT: &str = "Tech/Web/Backend/Contrat-d-interface.md";
pub const ANDROID: &str = "Tech/Mobile/Android.md";
pub const IOS: &str = "Tech/Mobile/iOS.md";
pub const DESKTOP: &str = "Tech/Desktop.md";
pub const LEGAL: &str = "Office/Infos légales.md";
pub const DOCS: &str = "Office/Documents.md";
pub const VIDEOS: &str = "Médias/Vidéos.md";
pub const SOUNDS: &str = "Médias/Sons.md";
pub const MODELS: &str = "Médias/Modèles 3D.md";
pub const PEOPLE: &str = "Personnages/";

/// Les pages fixes : titre, et pages sur lesquelles elles s'appuient.
const PAGES: [(&str, &str, &[&str]); 17] = [
    (LOGO, "Logo", &[]),
    (IMAGES, "Images", &[]),
    (SYSTEM, "Design system", &[LOGO, ICONS, PARTS]),
    (ICONS, "Icônes", &[]),
    (PARTS, "Composants", &[]),
    (BOARDS, "Maquettes", &[SYSTEM, LOGO]),
    (FRONT, "Frontend", &[SYSTEM, PARTS, CONTRACT]),
    (BACK, "Backend", &[CONTRACT]),
    (CONTRACT, "Contrat d'interface", &[]),
    (ANDROID, "Android", &[SYSTEM, CONTRACT]),
    (IOS, "iOS", &[SYSTEM, CONTRACT]),
    (DESKTOP, "Desktop", &[SYSTEM, CONTRACT]),
    (LEGAL, "Infos légales", &[]),
    (DOCS, "Documents", &[]),
    (VIDEOS, "Vidéos", &[SOUNDS]),
    (SOUNDS, "Sons", &[]),
    (MODELS, "Modèles 3D", &[]),
];

/// Les pages d'avant ce rangement : elles ont changé de place.
pub const MOVED: [&str; 2] = ["Design/Charte-de-marque.md", "Interfaces/Contrat-d-interface.md"];

pub fn fixed() -> impl Iterator<Item = &'static str> {
    PAGES.iter().map(|p| p.0).chain(MOVED)
}

fn rule(pattern: &str) -> Regex {
    Regex::new(pattern).expect("expression fixe")
}

static PICTURE: LazyLock<Regex> = LazyLock::new(|| rule(r"\.(png|jpe?g|gif|webp|svg)$"));
static LOGOS: LazyLock<Regex> = LazyLock::new(|| rule(r"(^|[/ ._-])(logos?|logotypes?)([/ ._-]|\d|$)"));
static ICON: LazyLock<Regex> = LazyLock::new(|| rule(r"(^|[/ ._-])(icons?|icônes?|icones?|pictos?|pictogrammes?)([/ ._-]|\d|$)"));
static PERSON: LazyLock<Regex> = LazyLock::new(|| rule(r"(?i)^(?:.*/)?(?:personnages?|characters?|character[ _-]?sheets?)/(.+)$"));
static LAW: LazyLock<Regex> = LazyLock::new(|| rule(r"(^|[/ ._-])(cgv|cgu|kbis|siret|siren|statuts?|contrats?|rgpd|gdpr|mentions|l[ée]ga(l|le|les|ux)|legal|conditions|confidentialit[ée]|privacy|licen[cs]es?|assurances?)([/ ._-]|$)"));
static TESTS: LazyLock<Regex> = LazyLock::new(|| rule(r"(^|/)(tests?|__tests__|spec)/|\.(test|spec)\.\w+$"));

/// Les pages où un fichier se retrouve, d'après son Space et son chemin.
pub fn place(kind: &str, path: &str) -> Vec<String> {
    let low = path.to_lowercase();
    let name = low.rsplit('/').next().unwrap_or(&low);
    let ext = name.rsplit_once('.').map_or("", |x| x.1);
    let dir = |names: &[&str]| low.split('/').rev().skip(1).any(|d| names.contains(&d));
    let to = |pages: &[&str]| pages.iter().map(|p| p.to_string()).collect::<Vec<_>>();
    // Les images d'une maquette importée (XD, Figma) ne sont pas des connaissances : il y en a des centaines.
    if low.contains(" (images)/") {
        return Vec::new();
    }
    if matches!(kind, "Design" | "Image" | "3D" | "Office" | "Movie") {
        if let Some(m) = PERSON.captures(path) {
            let who = match m[1].split_once('/') {
                Some((folder, _)) => folder.to_string(),
                None => m[1].rsplit_once('.').map_or(m[1].to_string(), |x| x.0.to_string()),
            };
            let who = rule(r"[^\w '’.-]").replace_all(&who, " ").trim().to_string();
            return if who.is_empty() || ext == "sculta" { Vec::new() } else { vec![format!("{PEOPLE}{who}.md")] };
        }
    }
    let picture = PICTURE.is_match(name);
    if picture && matches!(kind, "Design" | "Image" | "Coding") {
        return if LOGOS.is_match(&low) { to(&[LOGO, SYSTEM]) } else if ICON.is_match(&low) { to(&[ICONS]) } else if kind == "Coding" { Vec::new() } else { to(&[IMAGES]) };
    }
    match kind {
        "Design" => match name {
            "design_system.md" | "design-system.json" | "design-tokens.json" | "tokens.json" => to(&[SYSTEM]),
            _ if ext == "acrom" || name.ends_with(".canvas.json") => to(&[BOARDS]),
            _ => Vec::new(),
        },
        "Coding" => {
            if TESTS.is_match(&low) || name.starts_with("openapi") {
                return Vec::new();
            }
            let part = dir(&["components", "composants", "widgets", "ui"]);
            let mut out = if dir(&["android"]) || matches!(ext, "kt" | "kts") { to(&[ANDROID]) }
                else if dir(&["ios"]) || ext == "swift" { to(&[IOS]) }
                else if ext == "dart" { to(&[ANDROID, IOS]) }
                else if dir(&["desktop", "electron", "src-tauri"]) { to(&[DESKTOP]) }
                else if dir(&["api", "server", "backend", "back"]) || matches!(ext, "py" | "rs" | "go" | "java" | "php" | "rb" | "sql" | "prisma") { to(&[BACK]) }
                else if matches!(ext, "vue" | "tsx" | "jsx" | "svelte" | "html" | "css" | "scss" | "js" | "ts") { to(&[FRONT]) }
                else { Vec::new() };
            if part && matches!(ext, "vue" | "tsx" | "jsx" | "svelte" | "dart" | "swift" | "kt") {
                out = to(&[PARTS]);
            }
            out
        }
        "Office" if matches!(ext, "docx" | "pdf" | "xlsx" | "csv" | "pptx" | "md" | "txt") => to(&[if LAW.is_match(&low) { LEGAL } else { DOCS }]),
        "Movie" if matches!(ext, "mp4" | "webm" | "mov" | "m4v") => to(&[VIDEOS]),
        "Movie" | "Audio" if matches!(ext, "mp3" | "wav" | "ogg" | "m4a" | "flac") => to(&[SOUNDS]),
        "3D" if matches!(ext, "glb" | "gltf" | "obj" | "stl") => to(&[MODELS]),
        _ => Vec::new(),
    }
}

/// Un fichier d'un autre Space, à montrer ou à relier.
pub struct Item {
    pub space: String,
    pub path: String,
}

/// Ce qui se montre dans la page ; le reste y figure par un lien.
fn shown(page: &str, path: &str) -> bool {
    let low = path.to_lowercase();
    PICTURE.is_match(&low) || (page == PARTS && !low.ends_with(".html")) || (page == SYSTEM && low.ends_with(".md"))
}

fn link(i: &Item) -> String {
    let name = i.path.rsplit('/').next().unwrap_or(&i.path);
    format!("[[{}:{}|{}]]", i.space, i.path, name)
}

/// Les pages à écrire : chemin, titre, contenu. `extra` : ce qu'une page sait déjà dire (les routes du contrat d'interface).
pub fn pages(items: Vec<(String, Item)>, extra: BTreeMap<&str, String>, notes: &[String]) -> Vec<(String, String, String)> {
    let mut by: BTreeMap<String, Vec<Item>> = BTreeMap::new();
    for (page, item) in items {
        by.entry(page).or_default().push(item);
    }
    for page in extra.keys() {
        by.entry(page.to_string()).or_default();
    }
    // Le design system rassemble ses morceaux, même quand personne n'a encore écrit sa fiche.
    if [LOGO, ICONS, PARTS].iter().any(|p| by.contains_key(*p)) {
        by.entry(SYSTEM.into()).or_default();
    }
    let there: Vec<String> = by.keys().cloned().collect();
    by.iter().map(|(page, list)| {
        let fixed = PAGES.iter().find(|p| p.0 == page);
        let title = fixed.map_or_else(|| page[PEOPLE.len()..page.len() - 3].to_string(), |p| p.1.to_string());
        let mut blocks = Vec::new();
        if let Some(text) = extra.get(page.as_str()) {
            blocks.push(text.clone());
        }
        let (see, go): (Vec<&Item>, Vec<&Item>) = list.iter().partition(|i| shown(page, &i.path) && wiki::citable(&i.path));
        const MANY: usize = 60;
        // Des images côte à côte : elles sont dans le même paragraphe. Un texte ou du code a le sien.
        let (pictures, texts): (Vec<&Item>, Vec<&Item>) = see.iter().take(MANY).partition(|i| PICTURE.is_match(&i.path.to_lowercase()));
        let cite = |i: &&Item| format!("{{{{{}:{}}}}}", i.space, i.path);
        blocks.extend(texts.iter().map(cite));
        if !pictures.is_empty() {
            blocks.push(pictures.iter().map(cite).collect::<Vec<_>>().join(" "));
        }
        let links: Vec<String> = see.iter().skip(MANY).chain(go.iter()).filter(|i| wiki::linkable(&i.path)).map(|i| link(i)).collect();
        if !links.is_empty() {
            let mut lines: Vec<String> = links.iter().take(MANY).map(|l| format!("- {l}")).collect();
            if links.len() > MANY {
                lines.push(format!("- et {} autres", links.len() - MANY));
            }
            blocks.push(format!("## Fichiers\n\n{}", lines.join("\n")));
        }
        let mut rests: Vec<String> = fixed.map_or(&[] as &[&str], |p| p.2).iter().filter(|p| there.iter().any(|t| t == *p))
            .filter_map(|p| PAGES.iter().find(|x| x.0 == *p)).map(|p| format!("- [[{}|{}]]", &p.0[..p.0.len() - 3], p.1)).collect();
        if [FRONT, BACK, ANDROID, IOS, DESKTOP].contains(&page.as_str()) && notes.iter().any(|n| n == "STACK.md") {
            rests.push("- [[STACK|Choix techniques]]".into());
        }
        if page == VIDEOS {
            rests.extend(there.iter().filter(|t| t.starts_with(PEOPLE)).map(|t| format!("- [[{}|{}]]", &t[..t.len() - 3], &t[PEOPLE.len()..t.len() - 3])));
        }
        if !rests.is_empty() {
            blocks.push(format!("## {}\n\n{}", if page == SYSTEM { "Contient" } else { "S'appuie sur" }, rests.join("\n")));
        }
        (page.clone(), title, blocks.join("\n\n"))
    }).collect()
}
