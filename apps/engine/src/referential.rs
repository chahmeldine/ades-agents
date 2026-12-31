//! Le référentiel des types de Space (`referentiel/space-types.yaml`) : ONE le consulte pour écrire le manifeste d'un projet,
//! le serveur vérifie ce manifeste contre le même fichier. Rien d'inconnu ne passe.

use std::sync::LazyLock;

use regex::Regex;
use serde_json::{json, Map, Value};

static SPACES: LazyLock<Value> = LazyLock::new(|| serde_yaml_ng::from_str(include_str!("../referentiel/space-types.yaml")).expect("space-types.yaml illisible"));

fn types() -> &'static Map<String, Value> {
    SPACES["types"].as_object().expect("types")
}

fn text(v: &Value) -> &str {
    v.as_str().unwrap_or_default()
}

fn items(v: &Value) -> &[Value] {
    v.as_array().map(Vec::as_slice).unwrap_or_default()
}

/// Le type tel que le référentiel l'écrit, depuis son nom ou un ancien nom. Un nom inconnu n'est pas un type.
pub fn canon(name: &str) -> Option<&'static str> {
    let raw = name.trim().to_lowercase();
    let known = |n: &str| types().keys().find(|k| k.to_lowercase() == n).map(String::as_str);
    known(&raw).or_else(|| known(&SPACES["aliases"][raw.as_str()].as_str()?.to_lowercase()))
}

/// Un type qu'on peut créer aujourd'hui : ni inconnu, ni « planned ».
fn buildable(name: &str) -> bool {
    types().get(name).is_some_and(|t| t["status"] != "planned")
}

/// La clé du Space dans l'interface.
pub fn space_key(kind: &str) -> &'static str {
    match kind {
        "Office" => "write",
        "Knowledge" => "knowledge",
        "Coding" => "coding",
        "Design" => "graphic",
        "Image" => "image",
        "3D" => "3d",
        "Movie" => "movie",
        "Audio" => "audio",
        "Communication" => "mail",
        _ => "custom",
    }
}

/// Ce que ONE lit du référentiel avant d'écrire le manifeste.
pub fn catalogue() -> String {
    let mut out = format!("Référentiel des types de Space (version {}). Seuls ces types existent.\n", text(&SPACES["version"]));
    for (name, t) in types().iter().filter(|(n, _)| buildable(n)) {
        let list = |k: &str| items(&t[k]).iter().map(text).collect::<Vec<_>>().join(", ");
        let settings = t["config"].as_object().map(|c| c.keys().cloned().collect::<Vec<_>>().join(", ")).unwrap_or_default();
        out.push_str(&format!("- {name} : {} Exemples : {}. Critères : {}. Quand : {} Réglages (config) : {settings}.\n", text(&t["summary"]), list("examples"), list("creation_criteria"), text(&t["instantiation"]["when"])));
    }
    out
}

/// Vérifie une valeur contre sa définition ; rend la valeur retenue et note chaque écart.
fn check(rule: &Value, value: &Value, at: &str, errors: &mut Vec<String>) -> Value {
    let mut wrong = |what: &str| errors.push(format!("{at} : {what}"));
    match text(&rule["type"]) {
        "string" => {
            let Some(s) = value.as_str() else { wrong("texte attendu"); return Value::Null };
            if rule["max"].as_u64().is_some_and(|m| s.chars().count() as u64 > m) {
                wrong(&format!("{} caractères au maximum", rule["max"]));
            }
            if let Some(pattern) = rule["pattern"].as_str() {
                if !Regex::new(pattern).is_ok_and(|r| r.is_match(s)) {
                    wrong(&format!("format attendu {pattern}"));
                }
            }
        }
        "integer" | "number" => {
            let Some(n) = value.as_f64() else { wrong("nombre attendu"); return Value::Null };
            if rule["type"] == "integer" && !value.is_i64() && !value.is_u64() {
                wrong("nombre entier attendu");
            }
            if rule["min"].as_f64().is_some_and(|m| n < m) || rule["gt"].as_f64().is_some_and(|m| n <= m) || rule["max"].as_f64().is_some_and(|m| n > m) {
                wrong("hors limites");
            }
        }
        "boolean" => {
            if !value.is_boolean() {
                wrong("vrai ou faux attendu");
            }
        }
        "enum" => {
            if !items(&rule["values"]).contains(value) {
                wrong(&format!("une des valeurs {}", rule["values"]));
            }
        }
        "list" => {
            let Some(list) = value.as_array() else { wrong("liste attendue"); return Value::Null };
            if rule["max_items"].as_u64().is_some_and(|m| list.len() as u64 > m) {
                wrong(&format!("{} éléments au maximum", rule["max_items"]));
            }
            return list.iter().enumerate().map(|(i, v)| check(&rule["items"], v, &format!("{at}[{i}]"), errors)).collect::<Vec<_>>().into();
        }
        "map" => {
            let Some(map) = value.as_object() else { wrong("objet attendu"); return Value::Null };
            if rule["max_items"].as_u64().is_some_and(|m| map.len() as u64 > m) {
                wrong(&format!("{} entrées au maximum", rule["max_items"]));
            }
            return Value::Object(map.iter().map(|(k, v)| {
                check(&rule["keys"], &json!(k), &format!("{at}.{k}"), errors);
                (k.clone(), check(&rule["values"], v, &format!("{at}.{k}"), errors))
            }).collect());
        }
        "object" => {
            if !value.is_object() {
                wrong("objet attendu");
                return Value::Null;
            }
            if rule["open"] == true {
                return value.clone();
            }
            return Value::Object(fields(&rule["fields"], value, at, errors));
        }
        other => wrong(&format!("type « {other} » non pris en charge")),
    }
    value.clone()
}

/// Vérifie un objet champ par champ : champ inconnu refusé, obligatoire exigé, défaut et valeur imposée appliqués.
fn fields(rules: &Value, value: &Value, at: &str, errors: &mut Vec<String>) -> Map<String, Value> {
    let empty = Map::new();
    let rules = rules.as_object().unwrap_or(&empty);
    let given = value.as_object().unwrap_or(&empty);
    for key in given.keys().filter(|k| !rules.contains_key(*k)) {
        errors.push(format!("{at}.{key} : champ inconnu"));
    }
    let mut out = Map::new();
    for (name, rule) in rules {
        let path = format!("{at}.{name}");
        match given.get(name).filter(|v| !v.is_null()) {
            Some(v) => {
                let kept = check(rule, v, &path, errors);
                if rule["fixed"] == true && *v != rule["default"] {
                    errors.push(format!("{path} : valeur imposée {}", rule["default"]));
                }
                out.insert(name.clone(), kept);
            }
            None if rule.get("default").is_some() => {
                out.insert(name.clone(), rule["default"].clone());
            }
            None if rule["required"] == true => errors.push(format!("{path} : obligatoire")),
            None => {}
        }
    }
    out
}

/// Les ressources d'un Space : sorte permise par son type, parent présent et de la bonne sorte.
fn resources(kind: &Value, space: &Value, at: &str, errors: &mut Vec<String>) {
    let given = items(&space["resources"]);
    for r in given {
        let (sort, name) = (text(&r["kind"]), text(&r["name"]));
        let Some(rule) = items(&kind["resources"]).iter().find(|k| text(&k["kind"]) == sort) else {
            errors.push(format!("{at} : la ressource « {sort} » n'existe pas pour ce type"));
            continue;
        };
        let Some(parent) = r["parent"].as_str() else { continue };
        let allowed = |k: &str| k == text(&rule["parent"]) || (rule["nested"] == true && k == sort);
        if !given.iter().any(|p| text(&p["name"]) == parent && allowed(text(&p["kind"]))) {
            errors.push(format!("{at} : « {name} » a un parent absent ou interdit (« {parent} »)"));
        }
    }
}

/// Le manifeste `{project, spaces}` vérifié et complété (défauts, Knowledge créé d'office), ou la liste des écarts.
pub fn manifest(value: &Value) -> Result<Value, Vec<String>> {
    let mut errors = Vec::new();
    for key in value.as_object().map(|o| o.keys().filter(|k| !["project", "spaces"].contains(&k.as_str())).collect::<Vec<_>>()).unwrap_or_default() {
        errors.push(format!("{key} : champ inconnu"));
    }
    let project = fields(&SPACES["project"], &value["project"], "project", &mut errors);
    let mut spaces = Vec::new();
    for (i, space) in items(&value["spaces"]).iter().enumerate() {
        let at = format!("spaces[{i}]");
        let Some(name) = canon(text(&space["type"])) else {
            errors.push(format!("{at} : type « {} » inconnu", text(&space["type"])));
            continue;
        };
        if !buildable(name) {
            errors.push(format!("{at} : le type « {name} » n'est pas encore disponible"));
            continue;
        }
        let kind = &types()[name];
        let mut rules = SPACES["common"].as_object().cloned().unwrap_or_default();
        rules.insert("config".into(), json!({ "type": "object", "fields": kind["config"] }));
        let mut given = space.as_object().cloned().unwrap_or_default();
        given.remove("type");
        if given.get("config").is_none_or(Value::is_null) {
            given.insert("config".into(), json!({}));
        }
        let mut kept = fields(&Value::Object(rules), &Value::Object(given), &at, &mut errors);
        resources(kind, space, &at, &mut errors);
        for a in items(&space["artifact_types"]).iter().filter(|a| !items(&kind["artifact_types"]).contains(a)) {
            errors.push(format!("{at} : production « {} » non permise pour {name}", text(a)));
        }
        kept.insert("type".into(), name.into());
        spaces.push(Value::Object(kept));
    }
    // Les types uniques et obligatoires (Knowledge) : créés d'office s'ils manquent, refusés en double.
    for unique in items(&SPACES["limits"]["one_per_project"]).iter().map(text) {
        match spaces.iter().filter(|s| s["type"] == unique).count() {
            0 => spaces.push(json!({ "type": unique, "name": types()[unique]["default_name"], "objective": types()[unique]["summary"], "config": {} })),
            1 => {}
            _ => errors.push(format!("spaces : un seul Space {unique} par projet")),
        }
    }
    let limit = &SPACES["limits"]["spaces_per_project"];
    if (spaces.len() as u64) < limit["min"].as_u64().unwrap_or(1) || spaces.len() as u64 > limit["max"].as_u64().unwrap_or(12) {
        errors.push(format!("spaces : entre {} et {} Spaces", limit["min"], limit["max"]));
    }
    let mut names: Vec<String> = spaces.iter().map(|s| text(&s["name"]).trim().to_lowercase()).collect();
    names.sort();
    if names.windows(2).any(|w| w[0] == w[1]) {
        errors.push("spaces : deux Spaces portent le même nom".into());
    }
    if errors.is_empty() {
        Ok(json!({ "project": project, "spaces": spaces }))
    } else {
        Err(errors)
    }
}

// ---- la fiche projet : ce que ONE doit savoir avant de créer (referentiel/fiche-projet.yaml)

static SHEET: LazyLock<Value> = LazyLock::new(|| serde_yaml_ng::from_str(include_str!("../referentiel/fiche-projet.yaml")).expect("fiche-projet.yaml illisible"));

fn label_of(need: &str) -> &str {
    SHEET["besoins"][need].as_str().unwrap_or(need)
}

/// Une valeur recevable pour ce champ : ni vide, ni trop courte, ni un « à préciser ».
fn accept(field: &Value, value: &Value) -> Option<Value> {
    let min = field["min"].as_u64().unwrap_or(0) as usize;
    let max = field["max"].as_u64().unwrap_or(2000) as usize;
    let real = |s: &str| {
        let s = s.trim();
        let low = s.to_lowercase();
        (!s.is_empty() && !["?", "...", "à préciser", "a preciser", "à renseigner", "inconnu", "non précisé", "non renseigné", "n/a"].contains(&low.as_str())).then(|| s.chars().take(max).collect::<String>())
    };
    match field["type"].as_str() {
        Some("needs") => {
            let mut known: Vec<&str> = items(value).iter().map(text).filter(|n| SHEET["besoins"].get(*n).is_some()).collect();
            known.dedup();
            (!known.is_empty()).then(|| json!(known))
        }
        Some("list") => {
            let kept: Vec<String> = items(value).iter().filter_map(|v| real(text(v))).take(30).collect();
            (kept.len() >= min.max(1)).then(|| json!(kept))
        }
        _ => real(value.as_str()?).filter(|s| s.chars().count() >= min).map(Value::from),
    }
}

fn fields_of_sheet() -> &'static [Value] {
    items(&SHEET["fields"])
}

/// Applique des propositions à la fiche. Seuls les champs connus et recevables passent ; ce que la personne a écrit à la main reste.
pub fn merge(current: &Value, updates: &Value) -> Value {
    let mut out = Map::new();
    for field in fields_of_sheet() {
        let id = text(&field["id"]);
        let keep = |v: &Value| accept(field, &v["value"]).map(|value| json!({ "value": value, "source": v["source"].as_str().unwrap_or("toi") }));
        let old = keep(&current[id]);
        let new = keep(&updates[id]).filter(|_| old.as_ref().is_none_or(|o| o["source"] != "main"));
        if let Some(v) = new.or(old) {
            out.insert(id.into(), v);
        }
    }
    Value::Object(out)
}

/// Ce que la personne écrit elle-même : verrouillé ; vide, le champ redevient à remplir.
pub fn edit(current: &Value, id: &str, value: &Value) -> Value {
    let mut out = merge(current, &Value::Null);
    let Some(field) = fields_of_sheet().iter().find(|f| f["id"] == id) else { return out };
    let map = out.as_object_mut().expect("objet");
    match accept(field, value) {
        Some(v) => map.insert(id.into(), json!({ "value": v, "source": "main" })),
        None => map.remove(id),
    };
    out
}

pub fn needs(sheet: &Value) -> Vec<String> {
    items(&sheet["livrables"]["value"]).iter().map(|v| text(v).to_string()).collect()
}

fn shown(value: &Value) -> String {
    match value.as_array() {
        Some(list) => list.iter().map(|v| label_of(text(v))).collect::<Vec<_>>().join(", "),
        None => text(value).to_string(),
    }
}

/// La fiche telle que l'écran la montre : les champs qui comptent pour ce projet, et ceux qui manquent.
pub fn view(sheet: &Value) -> Value {
    let wanted = needs(sheet);
    let mut fields = Vec::new();
    let mut missing = Vec::new();
    for field in fields_of_sheet() {
        let id = text(&field["id"]);
        let required = field["required"] == true || items(&field["when"]).iter().any(|w| wanted.iter().any(|n| n == text(w)));
        let value = accept(field, &sheet[id]["value"]);
        if !required && value.is_none() {
            continue;
        }
        if value.is_none() {
            missing.push(json!({ "id": id, "label": field["label"], "ask": field["ask"] }));
        }
        let mut row = json!({ "id": id, "label": field["label"], "ask": field["ask"], "type": field["type"].as_str().unwrap_or("text"),
            "filled": value.is_some(), "text": value.as_ref().map(shown).unwrap_or_default(), "value": value.unwrap_or(Value::Null), "source": sheet[id]["source"] });
        if field["type"] == "needs" {
            row["options"] = SHEET["besoins"].as_object().into_iter().flatten().filter(|(k, _)| types().values().any(|t| t["status"] != "planned" && items(&t["creation_criteria"]).iter().any(|c| text(c) == *k))).map(|(k, v)| json!({ "id": k, "label": v })).collect();
        }
        fields.push(row);
    }
    let filled = fields.len() - missing.len();
    json!({ "sheet": sheet, "fields": fields, "missing": missing, "filled": filled, "total": fields.len(), "ready": missing.is_empty() })
}

/// La définition des champs, telle que ONE la lit pour remplir la fiche.
pub fn questionnaire() -> String {
    let fields = fields_of_sheet().iter().map(|f| {
        let shape = match f["type"].as_str() {
            Some("needs") => " (liste d'identifiants de besoins)",
            Some("list") => " (liste de textes)",
            _ => "",
        };
        format!("- {} : {}{shape}. {}", text(&f["id"]), text(&f["label"]), text(&f["ask"]))
    }).collect::<Vec<_>>().join("\n");
    let needs = SHEET["besoins"].as_object().into_iter().flatten().map(|(k, v)| format!("{k} = {}", text(v))).collect::<Vec<_>>().join(", ");
    format!("Champs de la fiche :\n{fields}\nBesoins possibles : {needs}")
}

/// La fiche validée, en lignes `[clé, libellé, texte, onglet]` : le référentiel du projet.
pub fn brief_rows(sheet: &Value) -> Vec<Value> {
    fields_of_sheet().iter().filter_map(|f| {
        let value = accept(f, &sheet[text(&f["id"])]["value"])?;
        let shown = match value.as_array() {
            Some(list) if f["type"] == "list" => list.iter().map(|v| format!("- {}", text(v))).collect::<Vec<_>>().join("\n"),
            _ => shown(&value),
        };
        Some(json!([f["brief"].as_str().unwrap_or_else(|| text(&f["id"])), f["label"], shown, f["tab"]]))
    }).collect()
}

/// Les Spaces suivent les besoins de la fiche : aucun besoin sans Space, aucun Space sans besoin ni livrable.
pub fn covers(manifest: &Value, wanted: &[String]) -> Vec<String> {
    let serves = |kind: &str, need: &str| types().get(kind).is_some_and(|t| items(&t["creation_criteria"]).iter().any(|c| text(c) == need));
    let spaces = items(&manifest["spaces"]);
    let mut errors: Vec<String> = wanted.iter().filter(|n| !spaces.iter().any(|s| serves(text(&s["type"]), n))).map(|n| format!("le besoin « {} » ({n}) n'a aucun Space", label_of(n))).collect();
    for space in spaces.iter().filter(|s| s["type"] != "Knowledge") {
        let name = text(&space["name"]);
        if !wanted.iter().any(|n| serves(text(&space["type"]), n)) {
            errors.push(format!("le Space « {name} » ({}) ne répond à aucun besoin de la fiche", text(&space["type"])));
        }
        if items(&space["deliverables"]).is_empty() {
            errors.push(format!("le Space « {name} » n'a aucun livrable (deliverables)"));
        }
    }
    errors
}

/// Le référentiel d'un projet (fiche validée, corrections à la main comprises), tel que ses agents le lisent.
pub fn harness(state: &Value, project: &str) -> String {
    let Some(rows) = items(&state["pNew"]).iter().find(|p| p["id"] == project).map(|p| items(&p["brief"])) else { return String::new() };
    let lines = rows.iter().filter_map(|r| {
        let key = r[0].as_str()?;
        let now = state["brTxt"][format!("{project}:{key}")].as_str().unwrap_or_else(|| text(&r[2]));
        Some(format!("- {} : {}", text(&r[1]), now.replace('\n', " ; ")))
    }).collect::<Vec<_>>();
    if lines.is_empty() {
        return String::new();
    }
    format!("\n\nRéférentiel du projet, validé par la personne : respecte-le.\n{}", lines.join("\n"))
}
