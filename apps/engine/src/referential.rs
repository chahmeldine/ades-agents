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

/// Le nom que le référentiel donne à un type quand personne n'en a choisi un.
pub fn default_name(kind: &str) -> &'static str {
    types().get(kind).and_then(|t| t["default_name"].as_str()).unwrap_or("Space")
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

/// La valeur d'une clé n'entre jamais dans la fiche : seul son nom.
static SECRET: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"(sk-[A-Za-z0-9_-]{16,}|gh[pousr]_[A-Za-z0-9]{20,}|github_pat_[A-Za-z0-9_]{20,}|AKIA[0-9A-Z]{16}|AIza[0-9A-Za-z_-]{30,}|xox[abprs]-[A-Za-z0-9-]{10,}|-----BEGIN [A-Z ]*PRIVATE KEY)").expect("expression fixe"));

/// La définition d'un champ en JSON Schema : la même pour le serveur et pour le formulaire.
pub fn field_schema(field: &Value) -> Value {
    let mut one = Map::new();
    one.insert("type".into(), "string".into());
    for (from, to) in [("min", "minLength"), ("max", "maxLength"), ("pattern", "pattern"), ("format", "description")] {
        if let Some(v) = field.get(from) {
            one.insert(to.into(), v.clone());
        }
    }
    match field["type"].as_str() {
        Some("choice") => {
            one.insert("enum".into(), field["options"].clone());
            Value::Object(one)
        }
        Some("needs") => json!({ "type": "array", "minItems": 1, "uniqueItems": true, "items": { "enum": SHEET["besoins"].as_object().map(|b| b.keys().collect::<Vec<_>>()) } }),
        Some("list") => json!({ "type": "array", "minItems": field["min"].as_u64().unwrap_or(1).max(1), "maxItems": 30, "items": { "type": "string" } }),
        _ => Value::Object(one),
    }
}

/// Le champ existe-t-il, et cette valeur est-elle recevable ? Sinon, ce qu'il faut écrire.
pub fn refusal(id: &str, value: &Value) -> Option<String> {
    let field = fields_of_sheet().iter().find(|f| f["id"] == id)?;
    let empty = value.is_null() || value.as_str().is_some_and(|s| s.trim().is_empty()) || value.as_array().is_some_and(Vec::is_empty);
    (!empty && accept(field, value).is_none()).then(|| format!("« {} » : valeur refusée. Attendu : {}.", text(&field["label"]),
        field["format"].as_str().map(str::to_string).unwrap_or_else(|| match field["min"].as_u64() {
            Some(n) => format!("une réponse d'au moins {n} caractères"),
            None => "une vraie réponse, sans secret".into(),
        })))
}

/// Ce que vaut une information selon d'où elle vient.
pub fn status_of(source: &str) -> &'static str {
    match source {
        "document" | "lien" | "recherche" => "trouvé",
        "ONE" => "conseillé",
        _ => "dit",
    }
}

/// Une valeur recevable pour ce champ : ni vide, ni trop courte, ni un « à préciser ».
fn accept(field: &Value, value: &Value) -> Option<Value> {
    let min = field["min"].as_u64().unwrap_or(0) as usize;
    let max = field["max"].as_u64().unwrap_or(2000) as usize;
    let real = |s: &str| {
        let s = s.trim();
        if SECRET.is_match(s) {
            return None;
        }
        let low = s.to_lowercase();
        let shaped = field["pattern"].as_str().is_none_or(|p| Regex::new(p).is_ok_and(|r| r.is_match(s)));
        (shaped && !s.is_empty() && !["?", "...", "à préciser", "a preciser", "à renseigner", "inconnu", "non précisé", "non renseigné", "n/a"].contains(&low.as_str())).then(|| s.chars().take(max).collect::<String>())
    };
    match field["type"].as_str() {
        Some("choice") => {
            let said = value.as_str()?.trim().to_lowercase();
            items(&field["options"]).iter().find(|o| text(o).to_lowercase() == said).cloned()
        }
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

/// Niveau 1 : obligatoire pour créer (toujours, ou selon une réponse précédente).
fn essential(field: &Value, sheet: &Value) -> bool {
    field["required"] == true || field["si"]["champ"].as_str().is_some_and(|c| sheet[c]["value"] == field["si"]["vaut"])
}

/// Le champ concerne-t-il ce projet ?
fn relevant(field: &Value, wanted: &[String]) -> bool {
    if field.get("si").is_some() {
        return false;
    }
    let when = items(&field["when"]);
    when.is_empty() || when.iter().any(|w| wanted.iter().any(|n| n == text(w)))
}

/// Les Spaces d'un projet, calculés depuis ses besoins : un type par besoin (`creation_criteria`), Knowledge toujours.
/// Le modèle n'en ajoute ni n'en retire : il les nomme et écrit leurs objectifs.
pub fn planned_spaces(wanted: &[String]) -> Vec<(&'static str, Vec<String>)> {
    let mut out: Vec<(&'static str, Vec<String>)> = Vec::new();
    for need in wanted {
        let Some((name, _)) = types().iter().find(|(n, t)| buildable(n) && items(&t["creation_criteria"]).iter().any(|c| text(c) == need.as_str())) else { continue };
        match out.iter_mut().find(|(t, _)| *t == name.as_str()) {
            Some((_, served)) => served.push(label_of(need).to_string()),
            None => out.push((name, vec![label_of(need).to_string()])),
        }
    }
    for unique in items(&SPACES["limits"]["one_per_project"]).iter().filter_map(|u| canon(text(u))) {
        if !out.iter().any(|(t, _)| *t == unique) {
            out.push((unique, Vec::new()));
        }
    }
    out
}

/// Les Spaces du manifeste remis à la liste calculée : ce que le modèle a écrit pour un type est gardé,
/// un type oublié reçoit les valeurs du référentiel, un type en trop disparaît.
pub fn impose(given: &Value, wanted: &[String]) -> Value {
    planned_spaces(wanted).into_iter().map(|(name, served)| {
        let mut space = items(given).iter().find(|s| canon(text(&s["type"])) == Some(name)).cloned()
            .unwrap_or_else(|| json!({ "name": types()[name]["default_name"], "objective": types()[name]["summary"] }));
        space["type"] = name.into();
        if !served.is_empty() && items(&space["deliverables"]).is_empty() {
            space["deliverables"] = json!(served);
        }
        space
    }).collect()
}

/// La fiche telle que l'écran la montre : le minimum pour créer, puis ce qui peut attendre.
pub fn view(sheet: &Value) -> Value {
    let wanted = needs(sheet);
    let mut fields = Vec::new();
    let mut missing = Vec::new();
    let (mut total, mut later) = (0, 0);
    for field in fields_of_sheet() {
        let id = text(&field["id"]);
        let level = if essential(field, sheet) { 1 } else { 2 };
        let value = accept(field, &sheet[id]["value"]);
        if level == 2 && !relevant(field, &wanted) && value.is_none() {
            continue;
        }
        if level == 1 {
            total += 1;
            if value.is_none() {
                missing.push(json!({ "id": id, "label": field["label"], "ask": field["ask"] }));
            }
        } else if value.is_none() {
            later += 1;
        }
        let mut row = json!({ "schema": field_schema(field), "id": id, "label": field["label"], "ask": field["ask"], "type": field["type"].as_str().unwrap_or("text"), "level": level, "sert": field["sert"],
            "filled": value.is_some(), "text": value.as_ref().map(shown).unwrap_or_default(), "value": value.unwrap_or(Value::Null), "source": sheet[id]["source"] });
        if field["type"] == "choice" {
            row["options"] = items(&field["options"]).iter().map(|o| json!({ "id": o, "label": o })).collect();
        }
        if field["type"] == "needs" {
            row["options"] = SHEET["besoins"].as_object().into_iter().flatten().filter(|(k, _)| types().values().any(|t| t["status"] != "planned" && items(&t["creation_criteria"]).iter().any(|c| text(c) == *k))).map(|(k, v)| json!({ "id": k, "label": v })).collect();
        }
        fields.push(row);
    }
    let filled = total - missing.len();
    let spaces: Vec<Value> = if wanted.is_empty() { Vec::new() } else {
        planned_spaces(&wanted).into_iter().map(|(name, served)| json!({ "type": name, "name": types()[name]["default_name"], "summary": types()[name]["summary"], "needs": served })).collect()
    };
    json!({ "spaces": spaces, "sheet": sheet, "fields": fields, "missing": missing, "filled": filled, "total": total, "later": later, "ready": missing.is_empty() })
}

/// La définition des champs, telle que ONE la lit pour remplir la fiche.
pub fn questionnaire() -> String {
    let fields = fields_of_sheet().iter().map(|f| {
        let shape = match f["type"].as_str() {
            Some("needs") => " (liste d'identifiants de besoins)",
            Some("list") => " (liste de textes)",
            Some("choice") => " (une des valeurs proposées, exactement)",
            _ => "",
        };
        format!("- {} : {}{shape}. {}", text(&f["id"]), text(&f["label"]), text(&f["ask"]))
    }).collect::<Vec<_>>().join("\n");
    let needs = SHEET["besoins"].as_object().into_iter().flatten().map(|(k, v)| format!("{k} = {}", text(v))).collect::<Vec<_>>().join(", ");
    format!("Champs de la fiche :\n{fields}\nBesoins possibles : {needs}")
}

/// Ce qu'on écrit à la place d'une information pas encore donnée.
pub const PENDING: &str = "À compléter";

/// La fiche en lignes `[clé, libellé, texte, onglet, à quoi ça sert]`. Avec `pending`, les informations qui pourront être données plus tard aussi.
pub fn brief_rows(sheet: &Value, pending: bool) -> Vec<Value> {
    let wanted = needs(sheet);
    fields_of_sheet().iter().filter_map(|f| {
        let value = accept(f, &sheet[text(&f["id"])]["value"]);
        let said = match value {
            Some(value) => match value.as_array() {
                Some(list) if f["type"] == "list" => list.iter().map(|v| format!("- {}", text(v))).collect::<Vec<_>>().join("\n"),
                _ => shown(&value),
            },
            None if pending && f["required"] != true && relevant(f, &wanted) => PENDING.to_string(),
            None => return None,
        };
        Some(json!([f["brief"].as_str().unwrap_or_else(|| text(&f["id"])), f["label"], said, f["tab"], f["sert"], sheet[text(&f["id"])]["source"]]))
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

/// Une ligne de la fiche d'un projet créé, telle qu'elle vaut aujourd'hui.
struct Line {
    key: String,
    label: String,
    now: String,
    sert: String,
    /// D'où vient la valeur de départ, tant qu'elle n'a pas changé.
    from: String,
}

/// Ce que la personne a écrit à la main prime ; puis ce que TWO a appris ; puis la fiche de départ.
fn lines(state: &Value, learned: &Map<String, Value>, project: &str) -> Vec<Line> {
    let rows = items(&state["pNew"]).iter().find(|p| p["id"] == project).map(|p| items(&p["brief"])).unwrap_or_default();
    rows.iter().filter_map(|r| {
        let key = r[0].as_str()?;
        let at = format!("{project}:{key}");
        let typed = state["brTxt"][&at].as_str();
        let by_hand = typed.filter(|v| state["brAuto"][&at].as_str() != Some(v));
        let now = by_hand.or_else(|| learned.get(key).and_then(Value::as_str)).or(typed).unwrap_or_else(|| text(&r[2]));
        let from = if now == text(&r[2]) { text(&r[5]).into() } else { String::new() };
        Some(Line { key: key.into(), label: text(&r[1]).into(), now: now.into(), sert: text(&r[4]).into(), from })
    }).collect()
}

/// « Prudent » : la personne valide chaque travail avant qu'il soit stable. Appliqué par le moteur, pas laissé à l'agent.
pub fn cautious(state: &Value, learned: &Map<String, Value>, project: &str) -> bool {
    lines(state, learned, project).iter().any(|l| l.key == "autonomie" && l.now.trim().eq_ignore_ascii_case("prudent"))
}

/// Le référentiel d'un projet, tel que ses agents le lisent.
pub fn harness(state: &Value, learned: &Map<String, Value>, project: &str) -> String {
    let (unknown, known): (Vec<Line>, Vec<Line>) = lines(state, learned, project).into_iter().partition(|l| l.now == PENDING);
    let mut out = String::new();
    if !known.is_empty() {
        let said = known.iter().map(|l| {
            let how = match status_of(&l.from) {
                "trouvé" => " (trouvé dans un document ou par recherche, accepté)",
                "conseillé" => " (choix conseillé par ONE, accepté)",
                _ => "",
            };
            format!("- {} : {}{how}", l.label, l.now.replace('\n', " ; "))
        }).collect::<Vec<_>>().join("\n");
        out.push_str(&format!("\n\nRéférentiel du projet, validé par la personne : respecte-le.\n{said}"));
    }
    if !unknown.is_empty() {
        let asked = unknown.iter().map(|l| format!("- {} (pour {})", l.label, l.sert)).collect::<Vec<_>>().join("\n");
        out.push_str(&format!("\n\nPas encore renseigné. N'invente rien ; demande-le à la personne seulement quand la mission en a besoin :\n{asked}"));
    }
    out
}

fn field_key(field: &Value) -> &str {
    field["brief"].as_str().unwrap_or_else(|| text(&field["id"]))
}

/// Une information qui manque encore, et la question à poser.
pub struct Question {
    pub field: String,
    pub key: String,
    pub ask: String,
    pub sert: String,
}

pub fn open_questions(state: &Value, learned: &Map<String, Value>, project: &str) -> Vec<Question> {
    lines(state, learned, project).into_iter().filter(|l| l.now == PENDING).filter_map(|l| {
        let field = fields_of_sheet().iter().find(|f| field_key(f) == l.key)?;
        Some(Question { field: text(&field["id"]).into(), key: l.key, ask: text(&field["ask"]).into(), sert: l.sert })
    }).collect()
}

/// `(clé, libellé, texte)` d'une information donnée après la création, vérifiée comme à la création. Sans valeur : écartée.
pub fn record(id: &str, value: Option<&str>) -> Option<(String, String, String)> {
    let field = fields_of_sheet().iter().find(|f| f["id"] == id)?;
    let said = match value {
        None => String::new(),
        Some(v) => {
            let given = match field["type"].as_str() {
                Some("needs") => return None, // les Spaces en découlent : la personne les ajoute elle-même
                Some("list") => json!(v.split(['\n', ';']).map(str::trim).collect::<Vec<_>>()),
                _ => v.into(),
            };
            let kept = accept(field, &given)?;
            match kept.as_array() {
                Some(list) => list.iter().map(|x| format!("- {}", text(x))).collect::<Vec<_>>().join("\n"),
                None => shown(&kept),
            }
        }
    };
    Some((field_key(field).into(), text(&field["label"]).into(), said))
}

// ---- la recherche : le site et la société de la personne

/// Les pages du même site qui disent qui il est, depuis sa page d'accueil.
pub fn about_pages(html: &str, base: &reqwest::Url) -> Vec<String> {
    let link = Regex::new(r#"(?i)href\s*=\s*["']([^"'#]+)"#).expect("expression fixe");
    let wanted = Regex::new(r"(?i)(about|propos|qui-sommes|entreprise|societe|contact|mention|legal|service|offre|produit|tarif|pricing)").expect("expression fixe");
    let mut out: Vec<String> = Vec::new();
    for found in link.captures_iter(html) {
        let Ok(url) = base.join(&found[1]) else { continue };
        let asset = [".css", ".js", ".png", ".jpg", ".svg", ".ico", ".woff2"].iter().any(|e| url.path().to_lowercase().ends_with(e));
        if url.scheme() == "https" && url.host_str() == base.host_str() && url.path() != base.path() && !asset && wanted.is_match(url.path()) && !out.contains(&url.to_string()) {
            out.push(url.to_string());
        }
        if out.len() == 4 {
            break;
        }
    }
    out
}

/// L'adresse officielle qui répond sur une société française (annuaire des entreprises de l'État, sans clé).
pub fn company_url(name: &str) -> Option<reqwest::Url> {
    let name = name.trim();
    if name.chars().count() < 3 || ["aucun", "aucune", "non", "pas encore"].contains(&name.to_lowercase().as_str()) {
        return None;
    }
    reqwest::Url::parse_with_params("https://recherche-entreprises.api.gouv.fr/search", &[("q", name), ("per_page", "3")]).ok()
}

/// L'adresse d'un site tel que la personne l'écrit (« monsite.fr »).
pub fn site_url(said: &str) -> Option<String> {
    let word = said.split_whitespace().find(|w| w.contains('.'))?.trim_end_matches(['.', ',', ';', ')']);
    let rest = word.trim_start_matches("http://").trim_start_matches("https://");
    (rest.len() > 3 && !rest.starts_with('.') && !rest.contains('@')).then(|| format!("https://{rest}"))
}
