//! Le contrat de mission : des critères nommés, et qui les vérifie. Portage de `contract.py`.
//! SIX mesure sans modèle ; FIVE juge ce qui ne se mesure pas ; « lookout » reste en attente, jamais un PASS.

use crate::{db::text, error::Result, files, App};
use serde_json::{json, Map, Value};
use sha2::{Digest, Sha256};
use std::{fs, path::Path, sync::LazyLock};

const CHECKS: [(&str, bool); 5] = [("exists", false), ("json", false), ("contains", true), ("absent", true), ("max_bytes", true)];
const KEPT: [(&str, bool); 2] = [("unchanged", false), ("fact", false)];
const MAX_CRITERIA: usize = 20;

/// Les référentiels des missions et des contrôles, tels que Cherif les a écrits : la source des limites et des noms.
static MISSIONS: LazyLock<Value> = LazyLock::new(|| serde_yaml_ng::from_str(include_str!("../referentiel/mission-types.yaml")).expect("mission-types.yaml illisible"));
static CONTROLS: LazyLock<Value> = LazyLock::new(|| serde_yaml_ng::from_str(include_str!("../referentiel/six-tools.yaml")).expect("six-tools.yaml illisible"));

/// Les reprises permises après un refus (limits.max_corrections).
pub fn max_corrections() -> i64 {
    MISSIONS["limits"]["max_corrections"].as_i64().unwrap_or(2)
}

/// La capacité du catalogue qu'un contrôle exécute. Rien pour ceux que le catalogue ne nomme pas.
fn check_ref(kind: &str) -> Option<&'static str> {
    let id = match kind {
        "exists" => "artifact.exists",
        "json" => "artifact.schema",
        "unchanged" => "artifact.integrity",
        "fact" => "fact.equals",
        "references" => "references.resolve",
        _ => return None,
    };
    CONTROLS["capabilities"][id].is_object().then_some(id)
}

/// D'où vient une mission (triggers). Une mission enfant garde l'origine de sa mission parente.
pub fn trigger(level: &str, requester: &str) -> &'static str {
    let name = match (level, requester) {
        (_, "Automatisation") => "planned_objective",
        ("six", _) => "project_obligation",
        ("three", _) => "user_request_three",
        _ => "user_request_two",
    };
    debug_assert!(MISSIONS["triggers"].as_array().is_some_and(|l| l.iter().any(|t| t == name)));
    name
}

/// La famille d'une mission de Space une fois finie, d'après ce qu'elle a fait.
pub fn family(trigger: &str, wrote: bool, created: bool) -> &'static str {
    let name = match (trigger, wrote, created) {
        ("dependency_propagation", _, _) => "propagate_dependency",
        (_, false, _) => "evaluate",
        (_, true, true) => "create_artifact",
        _ => "update_artifact",
    };
    debug_assert!(MISSIONS["families"][name].is_string());
    name
}

fn plain(v: &Value) -> String {
    match v {
        Value::Null => String::new(),
        Value::String(s) => s.clone(),
        other => other.to_string(),
    }
}

fn check_of(id: &str, check: &Value, invariant: bool) -> std::result::Result<Value, String> {
    let kinds: Vec<(&str, bool)> = CHECKS.into_iter().chain(KEPT.into_iter().filter(|_| invariant)).collect();
    let kind = check["type"].as_str().unwrap_or_default();
    let Some((_, needs_value)) = kinds.iter().find(|k| k.0 == kind).filter(|_| !plain(&check["path"]).is_empty()) else {
        return Err(format!("« {id} » : check est {{type, path, value?}}, type parmi {}", kinds.iter().map(|k| k.0).collect::<Vec<_>>().join(", ")));
    };
    if *needs_value && plain(&check["value"]).is_empty() {
        return Err(format!("« {id} » : « {kind} » demande une valeur"));
    }
    if kind == "max_bytes" && plain(&check["value"]).parse::<u64>().is_err() {
        return Err(format!("« {id} » : « max_bytes » demande un nombre d'octets"));
    }
    if kind == "fact" && plain(&check["name"]).is_empty() {
        return Err(format!("« {id} » : « fact » demande le nom du fact"));
    }
    Ok(check.clone())
}

fn parse(raw: &Value, kind: &str) -> std::result::Result<Vec<Value>, String> {
    if raw.is_null() || raw.as_str() == Some("") || raw.as_array().is_some_and(Vec::is_empty) {
        return Ok(Vec::new());
    }
    let list = raw.as_array().filter(|l| l.len() <= MAX_CRITERIA).ok_or(format!("Une liste de {MAX_CRITERIA} critères au plus est attendue"))?;
    let mut out: Vec<Value> = Vec::new();
    for c in list {
        let id = plain(&c["id"]).trim().to_string();
        let requirement = plain(&c["requirement"]);
        if id.is_empty() || requirement.trim().is_empty() {
            return Err("Chaque critère est {id, requirement, check?, phase?}".into());
        }
        let phase = Some(plain(&c["phase"])).filter(|p| !p.is_empty()).unwrap_or_else(|| "release".into());
        if out.iter().any(|x| x["id"] == id.as_str()) {
            return Err(format!("Deux critères portent l'id « {id} »"));
        }
        if !["release", "lookout"].contains(&phase.as_str()) || (phase == "lookout" && kind != "criterion") {
            return Err(format!("« {id} » : phase « release » ou « lookout » (critères seulement)"));
        }
        let check = if !c["check"].is_null() {
            check_of(&id, &c["check"], kind == "invariant")?
        } else if kind.starts_with("state_") {
            return Err(format!("« {id} » : un état se constate, il lui faut un check"));
        } else {
            Value::Null
        };
        out.push(json!({ "id": id, "kind": kind, "requirement": requirement.chars().take(400).collect::<String>(), "phase": phase, "check": check }));
    }
    Ok(out)
}

pub fn everything(p: &Value) -> Vec<Value> {
    [&p["state_a"]["checks"], &p["state_b"]["checks"], &p["invariants"], &p["criteria"]].into_iter().flat_map(|v| v.as_array().cloned().unwrap_or_default()).collect()
}

/// La Prescription d'une mission : état A (constaté), état B (visé), invariants, critères.
pub fn prescribe(args: &Value) -> std::result::Result<Value, String> {
    let mut out = Map::new();
    for name in ["state_a", "state_b"] {
        let raw = &args[name];
        if !raw.is_null() && !raw.is_object() && raw.as_str() != Some("") {
            return Err(format!("« {name} » est {{description?, checks?}}"));
        }
        out.insert(name.into(), json!({ "description": plain(&raw["description"]).chars().take(600).collect::<String>(), "checks": parse(&raw["checks"], name)? }));
    }
    out.insert("invariants".into(), parse(&args["invariants"], "invariant")?.into());
    out.insert("criteria".into(), parse(&args["criteria"], "criterion")?.into());
    let out = Value::from(out);
    let ids: Vec<String> = everything(&out).iter().map(|c| plain(&c["id"])).collect();
    if ids.iter().collect::<std::collections::HashSet<_>>().len() != ids.len() {
        return Err("Chaque identifiant du contrat est unique".into());
    }
    Ok(out)
}

pub fn result(criterion: &Value, verifier: &str, verdict: &str, evidence: &str) -> Value {
    let reference = check_ref(criterion["check"]["type"].as_str().unwrap_or_default());
    json!({ "id": criterion["id"], "check_ref": reference, "kind": criterion["kind"], "requirement": criterion["requirement"], "verifier": verifier, "verdict": verdict, "evidence": evidence.chars().take(400).collect::<String>() })
}

/// La réponse de FIVE. Tout ce qui manque, est inconnu ou sans preuve est INCONCLUSIVE.
pub fn judged(said: Option<&Value>, criteria: &[Value]) -> Vec<Value> {
    let rows = said.and_then(|s| s["criteria"].as_array()).cloned().unwrap_or_default();
    criteria.iter().map(|c| {
        let row = rows.iter().rev().find(|r| plain(&r["id"]) == plain(&c["id"])).cloned().unwrap_or_default();
        let evidence = plain(&row["evidence"]).trim().to_string();
        match row["verdict"].as_str() {
            Some(v @ ("PASS" | "FAIL")) if !evidence.is_empty() => result(c, "FIVE", v, &evidence),
            _ => result(c, "FIVE", "INCONCLUSIVE", if evidence.is_empty() { "aucune preuve citée" } else { &evidence }),
        }
    }).collect()
}

/// FAIL l'emporte, puis INCONCLUSIVE. PENDING ne bloque pas.
pub fn worst<'a>(verdicts: impl Iterator<Item = &'a str>) -> &'static str {
    let all: Vec<&str> = verdicts.collect();
    if all.contains(&"FAIL") { "FAIL" } else if all.contains(&"INCONCLUSIVE") { "INCONCLUSIVE" } else { "PASS" }
}

/// (verdict, preuve) d'un contrôle sans modèle. Impossible à mesurer : INCONCLUSIVE.
pub fn measure(folder: &Path, check: &Value) -> (&'static str, String) {
    let (kind, path, value) = (plain(&check["type"]), plain(&check["path"]), plain(&check["value"]));
    let impossible = |e: String| ("INCONCLUSIVE", format!("{path} : mesure impossible ({e})"));
    let full = match files::inside(folder, &path) {
        Ok(f) => f,
        Err(e) => return impossible(format!("{e:?}")),
    };
    if !full.is_file() {
        return ("FAIL", format!("{path} : fichier absent"));
    }
    match kind.as_str() {
        "exists" => ("PASS", format!("{path} : présent")),
        "max_bytes" => match fs::metadata(&full) {
            Ok(m) => (if m.len() <= value.parse().unwrap_or(0) { "PASS" } else { "FAIL" }, format!("{path} : {} octets (au plus {value})", m.len())),
            Err(e) => impossible(e.to_string()),
        },
        _ => {
            let content = match crate::routes::extract(&full) {
                Ok(c) => c,
                Err(e) => return impossible(format!("{e:?}")),
            };
            if kind == "json" {
                return match serde_json::from_str::<Value>(&content) {
                    Ok(_) => ("PASS", format!("{path} : JSON lisible")),
                    Err(e) => ("FAIL", format!("{path} : JSON illisible ({e})")),
                };
            }
            let found = content.contains(&value);
            let short: String = value.chars().take(80).collect();
            (if found == (kind == "contains") { "PASS" } else { "FAIL" }, format!("{path} : « {short} » {}", if found { "trouvé" } else { "non trouvé" }))
        }
    }
}

impl App {
    /// Ce qu'un invariant « unchanged » ou « fact » compare : l'empreinte du fichier, ou la valeur du fact.
    fn observed(&self, project: &str, space: &str, folder: &Path, check: &Value) -> Result<Option<String>> {
        let Ok(full) = files::inside(folder, &plain(&check["path"])) else { return Ok(None) };
        if check["type"] == "unchanged" {
            return Ok(fs::read(full).ok().map(|b| Sha256::digest(b).iter().map(|x| format!("{x:02x}")).collect()));
        }
        let path = files::relative(&dunce::canonicalize(folder)?, &full);
        let Some(a) = self.store(project, space).find(&path)? else { return Ok(None) };
        Ok(self.facts(text(&a, "id"), false)?.iter().find(|f| text(f, "name") == plain(&check["name"])).map(|f| json!([f["value"], f["proposal"]]).to_string()))
    }

    /// Avant toute production : l'état A est-il vrai, les invariants tiennent-ils ?
    pub fn baseline(&self, project: &str, space: &str, folder: &Path, p: &Value) -> std::result::Result<Value, String> {
        let (mut before, mut wrong) = (Map::new(), Vec::new());
        let checked = p["state_a"]["checks"].as_array().cloned().unwrap_or_default().into_iter()
            .chain(p["invariants"].as_array().cloned().unwrap_or_default().into_iter().filter(|i| !i["check"].is_null()));
        for c in checked {
            let check = &c["check"];
            if KEPT.iter().any(|k| check["type"] == k.0) {
                let value = self.observed(project, space, folder, check).map_err(|e| format!("{e:?}"))?;
                if value.is_none() {
                    wrong.push(format!("{} : rien à conserver dans {}", plain(&c["id"]), plain(&check["path"])));
                }
                before.insert(plain(&c["id"]), value.map_or(Value::Null, Value::from));
            } else {
                let (verdict, evidence) = measure(folder, check);
                if verdict != "PASS" {
                    wrong.push(format!("{} : {evidence}", plain(&c["id"])));
                }
            }
        }
        if !wrong.is_empty() {
            let detail: String = wrong.join("; ").chars().take(400).collect();
            return Err(format!("Le point de départ (état A, invariants) n'est pas celui du contrat : {detail}. Relis les fichiers et corrige, ou demande à la personne."));
        }
        Ok(before.into())
    }

    /// Ce que SIX mesure après production : état B, invariants, critères à contrôle.
    pub fn measured(&self, project: &str, space: &str, folder: &Path, p: &Value, before: &Value) -> Result<Vec<Value>> {
        let mut out = Vec::new();
        let list = |v: &Value| v.as_array().cloned().unwrap_or_default();
        let checked = list(&p["state_b"]["checks"]).into_iter().chain(list(&p["invariants"])).chain(list(&p["criteria"]).into_iter().filter(|c| c["phase"] == "release"));
        for c in checked {
            let check = &c["check"];
            if check.is_null() {
                continue;
            }
            if KEPT.iter().any(|k| check["type"] == k.0) {
                let same = self.observed(project, space, folder, check)?.map_or(Value::Null, Value::from) == before[plain(&c["id"]).as_str()];
                let mut what = plain(&check["path"]);
                if check["type"] == "fact" {
                    what = format!("{what}#{}", plain(&check["name"]));
                }
                out.push(result(&c, "SIX", if same { "PASS" } else { "FAIL" }, &format!("{what} : {}", if same { "inchangé" } else { "a changé" })));
            } else {
                let (verdict, evidence) = measure(folder, check);
                out.push(result(&c, "SIX", verdict, &evidence));
            }
        }
        Ok(out)
    }
}
