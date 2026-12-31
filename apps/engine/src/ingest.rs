//! L'intégration des fichiers donnés à TWO : ils entrent dans le projet déjà structurés. Portage de `ingest.py`.
//!
//! Quand TWO range un fichier dans un Space, ce module, sans modèle, y repère les valeurs précises (SIREN, SIRET, e-mail,
//! téléphone, adresse web, couleurs) et les enregistre comme facts du fichier. Deux documents qui donnent une valeur
//! différente pour le même fact ne s'écrasent pas : la contradiction est dite à la personne. Et chaque type de Space a
//! les facts qu'on attend de lui : ce qui manque est dit, pour poser les bonnes questions.

use std::{collections::{BTreeMap, BTreeSet}, sync::LazyLock};

use regex::Regex;

use crate::{agents::{canon, Space}, db::text, error::Result, files, App};

static PATTERNS: LazyLock<Vec<(&str, Regex)>> = LazyLock::new(|| {
    [("siren", r"(?i)\bSIREN\b\D{0,12}(\d{3}\s?\d{3}\s?\d{3})(\s?\d)?"), ("siret", r"(?i)\bSIRET\b\D{0,12}(\d{3}\s?\d{3}\s?\d{3}\s?\d{5})\b"),
     ("email", r"\b[\w.+-]+@[\w-]+(?:\.[\w-]+)+\b"), ("telephone", r"(?:\+33\s?|\b0)[1-9](?:[\s.-]?\d{2}){4}\b"),
     ("url", r#"https?://[^\s)>\]"']+"#), ("couleur", r"#[0-9a-fA-F]{6}\b")]
        .into_iter().map(|(name, rx)| (name, Regex::new(rx).expect("expression fixe"))).collect()
});
const MAX_PER_KIND: usize = 5;
/// Un document a légitimement plusieurs de ces valeurs : elles ne se contredisent pas.
static MANY: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"^(resume|email|telephone|url|couleur)(_\d+)?$").expect("expression fixe"));

fn expected(kind: &str) -> &'static [&'static str] {
    match canon(kind) {
        "Office" => &["siren", "email", "telephone"],
        "Design" => &["couleur"],
        "Coding" => &["url"],
        _ => &[],
    }
}

/// Les valeurs précises d'un texte, par nom, sans doublon.
pub(crate) fn values(content: &str) -> Vec<(&'static str, Vec<String>)> {
    PATTERNS.iter().filter_map(|(name, rx)| {
        let mut found: Vec<String> = Vec::new();
        for c in rx.captures_iter(content) {
            // Quatorze chiffres après « SIREN » : c'est un SIRET, pas un SIREN.
            if *name == "siren" && c.get(2).is_some() {
                continue;
            }
            let raw = c.get(1).unwrap_or_else(|| c.get(0).expect("capture entière")).as_str();
            let value = if name.starts_with("sire") { raw.split_whitespace().collect() } else { raw.trim().trim_end_matches(['.', ',', ';']).to_string() };
            if !found.contains(&value) && found.len() < MAX_PER_KIND {
                found.push(value);
            }
        }
        (!found.is_empty()).then_some((*name, found))
    }).collect()
}

fn summary(content: &str) -> String {
    content.lines().map(|l| l.trim().trim_start_matches('#').trim()).find(|l| l.chars().count() >= 3).map(|l| l.chars().take(160).collect()).unwrap_or_default()
}

impl App {
    /// Enregistre les facts repérés dans ces fichiers ; rend une ligne par fichier où une valeur a été vue.
    pub(crate) fn ingest(&self, project: &str, space: &str, paths: &[String], author: &str) -> Result<Vec<String>> {
        let folder = self.files().space_dir(project, space)?;
        let mut lines = Vec::new();
        for path in paths {
            let full = files::inside(&folder, path)?;
            let low = path.to_lowercase();
            let Some(artefact) = self.store(project, space).adopt(path, &full)? else { continue };
            if [".png", ".jpg", ".jpeg", ".gif", ".webp", ".svg", ".acrom"].iter().any(|e| low.ends_with(e)) {
                continue;
            }
            // Illisible : rangé, sans fact.
            let Ok(content) = crate::routes::extract(&full) else { continue };
            let content: String = content.chars().take(240_000).collect();
            let id = text(&artefact, "id").to_string();
            let title = summary(&content);
            if !title.is_empty() {
                let _ = self.set_fact(&id, "resume", &title, author); // un fact fixé à la main reste
            }
            let got = values(&content);
            for (name, found) in &got {
                for (n, value) in found.iter().enumerate() {
                    let fact = if n == 0 { name.to_string() } else { format!("{name}_{}", n + 1) };
                    let _ = self.set_fact(&id, &fact, value, author);
                }
            }
            if !got.is_empty() {
                let seen = got.iter().map(|(k, v)| format!("{k} {}", v.iter().take(2).cloned().collect::<Vec<_>>().join(", "))).collect::<Vec<_>>().join(", ");
                lines.push(format!("{path} : {seen}"));
            }
        }
        Ok(lines)
    }

    /// Les facts en vigueur du projet : (nom, valeur, Space, fichier).
    fn current_facts(&self, project: &str) -> Result<Vec<(String, String, String, String)>> {
        Ok(self.db.all("select f.name, f.value, a.space, a.path from facts f join artefacts a on a.id=f.artefact_id where a.project=? and a.deleted=0 and f.status<>'retired'", [project])?
            .iter().map(|r| (text(r, "name").into(), text(r, "value").into(), text(r, "space").into(), text(r, "path").into())).collect())
    }

    /// Le même fact, deux valeurs : une phrase par contradiction. `reader` : le Space de l'agent qui lit (« » pour TWO).
    pub(crate) fn contradictions(&self, project: &str, reader: &str) -> Result<Vec<String>> {
        let mut by: BTreeMap<String, BTreeMap<String, Vec<String>>> = BTreeMap::new();
        for (name, value, space, path) in self.current_facts(project)? {
            if MANY.is_match(&name) || self.hidden(project, reader, &space, &path, &name)? {
                continue;
            }
            by.entry(name).or_default().entry(value).or_default().push(format!("{space}/{path}"));
        }
        Ok(by.into_iter().filter(|(_, v)| v.len() > 1)
            .map(|(name, v)| format!("{name} = {}", v.iter().map(|(value, at)| format!("« {value} » ({})", at.join(", "))).collect::<Vec<_>>().join(" ou "))).collect())
    }

    /// Les facts attendus d'après les types de Space, qu'aucun fichier ne donne encore.
    pub(crate) fn missing_facts(&self, project: &str, spaces: &[Space]) -> Result<Vec<String>> {
        let have: BTreeSet<String> = self.current_facts(project)?.iter().map(|f| f.0.split('_').next().unwrap_or_default().to_string()).collect();
        let mut out = Vec::new();
        for s in spaces {
            for name in expected(&s.r#type).iter().filter(|n| !have.contains(**n)) {
                let line = format!("{name} (attendu pour « {} »)", s.name);
                if !out.contains(&line) {
                    out.push(line);
                }
            }
        }
        Ok(out)
    }
}
