//! Les fiches des choses réelles : un client, une facture, un devis, une assurance. Une fiche n'est pas un fichier.
//!
//! SIX reconnaît la chose dans un document, sans modèle, et range ses valeurs sous un identifiant stable :
//! `client_north-street-records#adresse`, `facture_2027-001#montant`. Une personne ou un agent peut aussi écrire la fiche
//! elle-même, en JSON (`{"type": "client", …}`) ou en Markdown (`type: client` dans l'en-tête).
//! Ce que chaque document dit est gardé ; la valeur en vigueur s'en déduit : la plus récente gagne.
//! Un document envoyé est figé : il garde ce qu'il disait.

use std::{collections::BTreeMap, fs, path::Path, sync::LazyLock};

use chrono::{Datelike, Duration, NaiveDate};
use regex::Regex;
use rusqlite::params;
use serde_json::{json, Value};

use crate::{db::{int, now, text, Row}, error::Result, ingest, sheets::{slug, Found, FOLDER, SIX}, App};

type Fields = BTreeMap<String, String>;

/// Les types connus et leurs autres noms.
const KINDS: [(&str, &[&str]); 7] = [
    ("client", &["client", "customer"]), ("facture", &["facture", "invoice"]), ("devis", &["devis", "quote", "quotation", "estimate"]),
    ("assurance", &["assurance", "insurance"]), ("contrat", &["contrat", "contract", "agreement"]),
    ("fournisseur", &["fournisseur", "supplier", "vendor"]), ("produit", &["produit", "product"]),
];

/// Un même fact s'écrit de plusieurs façons ; il n'a qu'un nom.
const NAMES: [(&str, &[&str]); 11] = [
    ("nom", &["name", "raison_sociale", "societe", "company", "company_name", "full_name", "nom_complet"]),
    ("adresse", &["address", "adresse_postale", "postal_address", "siege", "siege_social"]),
    ("email", &["e_mail", "mail", "courriel", "adresse_mail", "adresse_email"]),
    ("telephone", &["tel", "phone", "portable", "mobile", "phone_number"]),
    ("date_de_naissance", &["date_of_birth", "birth_date", "birthdate", "birthday", "dob", "ne_le", "nee_le"]),
    ("numero", &["number", "no", "n", "ref", "reference", "invoice_number", "quote_number", "numero_de_facture", "numero_de_devis", "policy_number", "numero_de_contrat"]),
    ("montant", &["total_ttc", "montant_ttc", "montant_total", "total_a_payer", "net_a_payer", "amount_due", "total_due", "total_amount", "amount", "total"]),
    ("date", &["date_d_emission", "date_de_facture", "date_de_facturation", "date_du_devis", "invoice_date", "quote_date", "issue_date", "issued", "issued_on", "emise_le", "emis_le"]),
    ("date_de_fin", &["end_date", "echeance", "date_d_echeance", "due_date", "due", "due_on", "valid_until", "valable_jusqu_au", "expiry_date", "expires", "expires_on", "expiration_date", "date_d_expiration", "date_limite"]),
    ("etat", &["statut", "status", "state"]),
    ("date_envoi", &["date_d_envoi", "envoye_le", "envoyee_le", "sent_on", "sent_at", "date_sent"]),
];

fn rx(pattern: &str) -> Regex {
    Regex::new(pattern).expect("expression fixe")
}

const MONEY: &str = r"(?:[€$£]\s?\d[\d \u{a0}\u{202f}.,]*|\d[\d \u{a0}\u{202f}.,]*\s?(?:€|EUR\b|\$|USD\b|£|GBP\b))";
static MONTHS: [(&str, &str); 12] = [("janvier", "january"), ("fevrier", "february"), ("mars", "march"), ("avril", "april"), ("mai", "may"), ("juin", "june"),
    ("juillet", "july"), ("aout", "august"), ("septembre", "september"), ("octobre", "october"), ("novembre", "november"), ("decembre", "december")];
static ISO: LazyLock<Regex> = LazyLock::new(|| rx(r"\b(\d{4})-(\d{2})-(\d{2})\b"));
static WORDED: LazyLock<Regex> = LazyLock::new(|| rx(r"(?i)\b(\d{1,2})(?:er|st|nd|rd|th)?\s+(\p{L}{3,10})\.?\s+(\d{4})\b"));
static AMERICAN: LazyLock<Regex> = LazyLock::new(|| rx(r"(?i)\b(\p{L}{3,10})\.?\s+(\d{1,2})(?:st|nd|rd|th)?,?\s+(\d{4})\b"));
static SLASHED: LazyLock<Regex> = LazyLock::new(|| rx(r"\b(\d{1,2})[/.](\d{1,2})[/.](\d{4})\b"));
static KIND: LazyLock<Regex> = LazyLock::new(|| rx(r"(?i)\b(?:(facture|invoice)|(devis|quote|quotation|estimate)|(attestation d['’]assurance|contrat d['’]assurance|insurance (?:certificate|policy)|certificate of insurance))\b"));
static NUMBER: LazyLock<Regex> = LazyLock::new(|| rx(r"(?i)\b(?:facture|invoice|devis|quote|quotation|estimate|police|policy)\s*(?:n\s?[°ºo]\.?|no\.?|num[ée]ro|number|#)?\s*:?\s*([A-Z]{0,5}[-/]?\d[\w/-]{2,24}|\d{1,2}\s*$)"));
static FOR: LazyLock<Regex> = LazyLock::new(|| rx(r"(?i)\b(?:facture|invoice|devis|quote|quotation|estimate)\b.{0,40}?\b(?:pour|for)\s+(\S.*)$"));
static TO: LazyLock<Regex> = LazyLock::new(|| rx(r"(?i)^(?:bill(?:ed)? to|invoice to|sold to|prepared for|factur[ée]e? à|adress[ée]e? à|à l['’]attention de|client(?:e)?|customer|destinataire|souscripteur|policy ?holder)\s*(?::\s*|\s+|$)(.*)$"));
static WITHIN: LazyLock<Regex> = LazyLock::new(|| rx(r"(?i)\b(?:valid(?:ity)?|valable|validité|payable|payment|paiement|règlement|due|échéance)\b[^.\n]{0,30}?\b(\d{1,3})\s*(?:jours|days)\b"));
static UNTIL: LazyLock<Regex> = LazyLock::new(|| rx(r"(?i)\b(?:valid until|valable jusqu['’]au|due (?:on|by|date)?|payable (?:by|avant le|le)|pay by|échéance|expires?(?: on)?|expire le|date de fin|end date)\b\s*:?\s*(.{6,40})"));
static STATE: LazyLock<Regex> = LazyLock::new(|| rx(r"(?i)^(?:statut|état|status)\s*:\s*(\p{L}+)"));
static CITES_FILE: LazyLock<Regex> = LazyLock::new(|| rx(r"(?i)\[\[|\]\(|\.(?:pdf|docx?|xlsx?|md|txt|csv|json|pptx?)\b"));
static CITED: LazyLock<Regex> = LazyLock::new(|| rx(r"\{\{[ \t]*(client_[\w-]+)[ \t]*#"));
static PAID: LazyLock<Regex> = LazyLock::new(|| rx(r"(?i)^(?:paid|payée?|réglée?|acquittée?)(?:\s+(?:on|le)\b\s*:?\s*(.{6,30}))?[\s.]*$"));
static TOTAL: LazyLock<Regex> = LazyLock::new(|| rx(&format!(r"(?i)^\W*(net à payer|total (?:à payer|due|to pay|ttc)|montant (?:ttc|total|dû)|amount due|total amount|balance due|total)\b(?:[^€$£]{{0,60}}?[^\d€$£])?({MONEY})\W*$")));
static TOTAL_NAME: LazyLock<Regex> = LazyLock::new(|| rx(r"(?i)^\W*(?:net à payer|total (?:à payer|due|to pay|ttc)|montant (?:ttc|total|dû)|amount due|total amount|balance due|total)\W*$"));
static ONLY_MONEY: LazyLock<Regex> = LazyLock::new(|| rx(&format!(r"^\W*({MONEY})\W*$")));
static STREET: LazyLock<Regex> = LazyLock::new(|| rx(r"(?i)\b(rue|avenue|av\.|boulevard|bd|place|chemin|impasse|allée|quai|route|street|st\.?|road|rd\.?|lane|square|drive|way|court)\b|\b\d{5}\b|\b[A-Z]{1,2}\d[A-Z\d]? ?\d[A-Z]{2}\b"));

pub(crate) fn kind_of(word: &str) -> Option<&'static str> {
    let word = slug(word);
    KINDS.iter().find(|(_, names)| names.contains(&word.as_str())).map(|k| k.0)
}

/// Vrai pour l'identifiant d'une chose réelle : `client_…`, `facture_…`.
pub(crate) fn is_record(id: &str) -> bool {
    id.split_once('_').is_some_and(|(kind, rest)| !rest.is_empty() && KINDS.iter().any(|k| k.0 == kind))
}

/// Les fiches n'ont pas de place dans l'explorateur : leur chemin est celui de leur JSON caché.
fn place(id: &str) -> String {
    format!("{FOLDER}/{id}.json")
}

fn at_place(path: &str) -> Option<&str> {
    path.strip_prefix(FOLDER)?.strip_prefix('/')?.strip_suffix(".json").filter(|id| is_record(id))
}

fn canonical(name: &str) -> String {
    let name = slug(name);
    NAMES.iter().find(|(n, others)| *n == name || others.contains(&name.as_str())).map_or(name, |n| n.0.to_string())
}

/// Une date écrite, en AAAA-MM-JJ. « 03/04/2027 » ne se devine que dans un document français.
fn date_in(s: &str, french: bool) -> Option<String> {
    let n = |c: &regex::Captures, i: usize| c[i].parse::<u32>().ok();
    let made = |y: u32, m: u32, d: u32| NaiveDate::from_ymd_opt(y as i32, m, d).filter(|d| (1900..2200).contains(&d.year())).map(|d| d.to_string());
    let month = |w: &str| {
        let w = slug(w);
        MONTHS.iter().position(|(fr, en)| *fr == w || *en == w || (w.len() >= 3 && (fr.starts_with(&w) || en.starts_with(&w)))).map(|m| m as u32 + 1)
    };
    if let Some(c) = ISO.captures(s) {
        return made(n(&c, 1)?, n(&c, 2)?, n(&c, 3)?);
    }
    if let Some(found) = WORDED.captures_iter(s).find_map(|c| made(n(&c, 3)?, month(&c[2])?, n(&c, 1)?)) {
        return Some(found);
    }
    if let Some(found) = AMERICAN.captures_iter(s).find_map(|c| made(n(&c, 3)?, month(&c[1])?, n(&c, 2)?)) {
        return Some(found);
    }
    let c = SLASHED.captures(s)?;
    let (a, b, y) = (n(&c, 1)?, n(&c, 2)?, n(&c, 3)?);
    if b > 12 { made(y, a, b) } else if a > 12 || french || a == b { made(y, b, a) } else { None }
}

/// « Sent », « envoyée » : un seul mot pour un état.
fn state(word: &str) -> String {
    let w = slug(word);
    [("brouillon", "brouillon"), ("draft", "brouillon"), ("envoy", "envoyé"), ("sent", "envoyé"), ("emis", "envoyé"), ("issued", "envoyé"), ("paye", "payé"), ("paid", "payé"),
     ("accept", "accepté"), ("sign", "signé"), ("refus", "refusé"), ("declin", "refusé"), ("annul", "annulé"), ("cancel", "annulé")]
        .iter().find(|(start, _)| w.starts_with(start)).map_or_else(|| word.trim().to_string(), |s| s.1.to_string())
}

fn frozen(state: &str) -> bool {
    !state.is_empty() && state != "brouillon"
}

fn tidy(name: &str, value: &str, french: bool) -> String {
    let value = value.trim().trim_matches(['*', '_', '`', '"']).trim();
    if name == "etat" {
        return state(value);
    }
    if name.starts_with("date") {
        return date_in(value, french).unwrap_or_else(|| value.to_string());
    }
    if name == "siren" || name == "siret" {
        return value.split_whitespace().collect();
    }
    value.to_string()
}

/// Ce qu'un document dit d'une chose réelle.
#[derive(Clone, Default, Debug, PartialEq)]
pub(crate) struct Seen {
    pub kind: &'static str,
    pub id: String,
    /// Le client que le document cite par son identifiant : `{{client_x#nom}}`.
    pub cites: Option<String>,
    pub fields: Fields,
    /// Le client, tel que ce document l'écrit.
    pub person: Fields,
}

pub(crate) fn cited(source: &str) -> Option<String> {
    CITED.captures(source).map(|c| c[1].to_string())
}

fn flat(prefix: &str, v: &Value, out: &mut Vec<(String, String)>) {
    let under = |k: &str| if prefix.is_empty() { slug(k) } else { format!("{prefix}_{}", slug(k)) };
    match v {
        Value::Object(o) => o.iter().for_each(|(k, v)| flat(&under(k), v, out)),
        Value::Array(list) if list.iter().all(|x| !x.is_object() && !x.is_array()) => {
            let joined = list.iter().map(|x| x.as_str().map_or_else(|| x.to_string(), str::to_string)).collect::<Vec<_>>().join(", ");
            out.push((prefix.to_string(), joined));
        }
        Value::Array(list) => list.iter().enumerate().for_each(|(n, v)| flat(&under(&(n + 1).to_string()), v, out)),
        Value::Null => {}
        v => out.push((prefix.to_string(), v.as_str().map_or_else(|| v.to_string(), str::to_string))),
    }
}

/// Une fiche écrite exprès, en JSON ou en Markdown : tout ce qu'elle nomme est un fact.
fn declared(ext: &str, content: &str) -> Option<Seen> {
    let mut pairs = Vec::new();
    if ext == "json" {
        let v: Value = serde_json::from_str(content).ok()?;
        kind_of(v.get("type")?.as_str()?)?;
        flat("", &v, &mut pairs);
    } else {
        let body = content.trim_start_matches('\u{feff}').trim_start().strip_prefix("---")?;
        let (head, rest) = body.split_once("\n---")?;
        let named = |l: &str| -> Option<(String, String)> {
            let (k, v) = l.trim().trim_start_matches(['-', '*', ' ']).split_once(':')?;
            let k = k.trim_matches(['*', '_', ' ']);
            (k.split_whitespace().count() <= 6 && !k.contains(['/', '.', '<', '{']) && !v.trim().is_empty() && !v.starts_with("//")).then(|| (k.to_string(), v.to_string()))
        };
        pairs.extend(head.lines().filter_map(named));
        kind_of(&pairs.iter().find(|(k, _)| slug(k) == "type")?.1)?;
        pairs.extend(rest.lines().filter(|l| !l.starts_with('#') && !l.starts_with('>')).filter_map(named));
    }
    let kind = kind_of(&pairs.iter().find(|(k, _)| slug(k) == "type")?.1)?;
    let mut seen = Seen { kind, ..Seen::default() };
    for (k, v) in pairs.into_iter().take(80) {
        let name = slug(&k);
        if name == "type" || name.is_empty() {
            continue;
        }
        if name == "id" {
            let id = v.trim().trim_matches('"').to_string();
            seen.id = if is_record(&id) { id } else { String::new() };
            continue;
        }
        let of_client = if kind == "client" { None } else if matches!(name.as_str(), "client" | "customer" | "bill_to") { Some("nom") } else { name.strip_prefix("client_").or_else(|| name.strip_prefix("customer_")) };
        let (into, name) = match of_client {
            Some(field) => (&mut seen.person, canonical(field)),
            None => (&mut seen.fields, canonical(&name)),
        };
        let value: String = tidy(&name, &v, true).chars().take(400).collect();
        if !value.is_empty() && !value.contains("{{") {
            into.entry(name).or_insert(value);
        }
    }
    Some(seen)
}

/// Un nom propre, ou rien : « pour la création d'un site » ne nomme personne.
fn proper(s: &str) -> Option<String> {
    let s = s.split([';', '|', '·', '\t', ':']).next()?.trim().trim_end_matches(['.', ',', '-']).trim();
    let first = s.chars().next()?;
    (first.is_uppercase() && (2..=80).contains(&s.chars().count()) && !s.contains("{{") && date_in(&format!("1 {s}"), true).is_none() && !MONTHS.iter().any(|(fr, en)| slug(s).split('_').next().is_some_and(|w| w == *fr || w == *en)))
        .then(|| s.to_string())
}

/// Reconnaît la chose dont parle un document. Ce qui n'est pas écrit clairement n'est pas rempli.
pub(crate) fn recognise(file: &str, content: &str) -> Option<Seen> {
    let name = file.rsplit(['/', '\\']).next().unwrap_or(file);
    let (stem, ext) = name.rsplit_once('.').unwrap_or((name, ""));
    let ext = ext.to_lowercase();
    if ext == "json" || ext == "md" {
        if let Some(seen) = declared(&ext, content) {
            return Some(seen);
        }
    }
    if ext == "json" || ext == "csv" || ext.starts_with("htm") {
        return None;
    }
    let lines: Vec<&str> = content.lines().map(|l| l.trim().trim_start_matches(['#', '|', '-', '>', ' ']).trim_end_matches(['|', ' ']).trim()).collect();
    let full: Vec<(usize, &str)> = lines.iter().copied().enumerate().filter(|(_, l)| !l.is_empty()).collect();
    let plain = |l: &str| l.replace("**", "").replace("__", "");
    // Le mot doit être dans le titre ou le nom du fichier : parler d'une facture n'en fait pas une.
    // Un lien ou un nom de fichier non plus : c'est un sommaire.
    let titled = full.iter().take(6).map(|(_, l)| *l).filter(|l| l.chars().count() <= 90 && !CITES_FILE.is_match(l)).chain([stem]);
    let found = titled.clone().find_map(|l| KIND.captures(l))?;
    let kind = if found.get(1).is_some() { "facture" } else if found.get(2).is_some() { "devis" } else { "assurance" };
    let french = ["facture", "devis", "assurance"].contains(&slug(found.get(0)?.as_str()).split('_').next().unwrap_or_default()) || content.contains("échéance") || content.contains("valable");
    let mut seen = Seen { kind, ..Seen::default() };
    let mut put = |name: &str, value: Option<String>| {
        if let Some(v) = value.filter(|v| !v.is_empty()) {
            seen.fields.entry(name.to_string()).or_insert(v);
        }
    };
    let numbered = |l: &str| NUMBER.captures(l).map(|c| c[1].trim().trim_end_matches(['-', '/']).to_string());
    put("numero", titled.clone().find_map(numbered));
    // Le dernier « total » est le bon ; un « net à payer » passe devant.
    let mut best: Option<(bool, String)> = None;
    for (n, (_, l)) in full.iter().enumerate() {
        let l = plain(l);
        let amount = TOTAL.captures(&l).map(|c| c[2].trim().to_string())
            .or_else(|| TOTAL_NAME.is_match(&l)
                // Un tableau de Word donne une case par ligne : « Total », « 24 », « €2,538 ».
                .then(|| full[n + 1..].iter().take(4).take_while(|(_, x)| x.chars().any(|c| c.is_ascii_digit()) && !x.chars().any(char::is_alphabetic)).find_map(|(_, x)| ONLY_MONEY.captures(x)).map(|c| c[1].trim().to_string())).flatten());
        if let Some(amount) = amount {
            let sure = slug(&l).split("total").next().is_some_and(|b| !b.is_empty()) || ["ttc", "due", "payer", "pay", "amount"].iter().any(|w| slug(&l).split('_').any(|x| x == *w));
            if sure || best.as_ref().is_none_or(|b| !b.0) {
                best = Some((sure, amount));
            }
        }
    }
    put("montant", best.map(|b| b.1));
    for (_, l) in &full {
        let l = plain(l);
        if let Some(c) = STATE.captures(&l) {
            put("etat", Some(state(&c[1])));
        }
        if let Some(c) = PAID.captures(&l) {
            put("etat", Some("payé".into()));
            put("date_paiement", c.get(1).and_then(|d| date_in(d.as_str(), french)));
        }
        put("date_de_fin", UNTIL.captures(&l).and_then(|c| date_in(&c[1], french)));
        if let Some((k, v)) = l.split_once(':') {
            if canonical(k) == "date" {
                put("date", date_in(v, french));
            }
            if canonical(k) == "numero" {
                put("numero", Some(v.trim().to_string()).filter(|v| v.chars().any(|c| c.is_ascii_digit()) && v.chars().count() <= 30));
            }
        }
    }
    let written = full.iter().take(25).map(|(_, l)| plain(l)).find_map(|l| if UNTIL.is_match(&l) || PAID.is_match(&l) { None } else { date_in(&l, french) });
    put("date", written);
    if !seen.fields.contains_key("date_de_fin") {
        let days = full.iter().find_map(|(_, l)| WITHIN.captures(l)?[1].parse::<i64>().ok());
        let start = seen.fields.get("date").and_then(|d| d.parse::<NaiveDate>().ok());
        if let (Some(days), Some(start)) = (days, start) {
            seen.fields.insert("date_de_fin".into(), (start + Duration::days(days)).to_string());
        }
    }
    seen.person = person(&lines, &titled.collect::<Vec<_>>());
    // Ni numéro, ni montant, ni client : le document en parle, il n'en est pas une.
    (seen.fields.contains_key("numero") || seen.fields.contains_key("montant") || !seen.person.is_empty()).then_some(seen)
}

/// Le client : le bloc qui suit « Facturé à », sinon le nom dans le titre. Les coordonnées ailleurs sont celles de l'émetteur.
fn person(lines: &[&str], titles: &[&str]) -> Fields {
    let mut out = Fields::new();
    let clean = |l: &str| l.replace("**", "").replace("__", "").trim().to_string();
    let block = lines.iter().enumerate().take(60).find_map(|(n, l)| {
        let l = clean(l);
        let same = TO.captures(&l)?[1].trim().to_string();
        // « Client » seul, ou « Client : X » ; « Client heureux de… » n'est pas une étiquette.
        (same.is_empty() || l.contains(':') || !l.to_lowercase().starts_with("c")).then_some((n, same))
    });
    if let Some((n, same)) = block {
        let mut rest: Vec<String> = Vec::new();
        let mut blank = 0;
        for l in &lines[n + 1..] {
            let l = clean(l);
            blank = if l.is_empty() { blank + 1 } else { 0 };
            if blank > 1 || rest.len() >= 6 || KIND.is_match(&l) || TOTAL.is_match(&l) || l.contains('|') {
                break;
            }
            if !l.is_empty() {
                rest.push(l);
            }
        }
        let name = if same.is_empty() { (!rest.is_empty()).then(|| rest.remove(0)) } else { Some(same) };
        if let Some(name) = name.as_deref().and_then(proper) {
            out.insert("nom".into(), name);
            let text = rest.join("\n");
            for (kind, values) in ingest::values(&text) {
                if kind != "url" && kind != "couleur" {
                    out.insert(kind.into(), values[0].clone());
                }
            }
            let mut address: Vec<String> = Vec::new();
            for l in &rest {
                let (k, v) = l.split_once(':').map_or(("", l.as_str()), |(k, v)| (k.trim(), v.trim()));
                if canonical(k) == "adresse" || (k.is_empty() && STREET.is_match(l) && !l.contains('@') && ingest::values(l).is_empty() && !l.contains(['€', '$', '£'])) {
                    address.push(v.trim_end_matches(',').to_string());
                } else if canonical(k) == "date_de_naissance" {
                    out.insert("date_de_naissance".into(), tidy("date_de_naissance", v, true));
                } else if !address.is_empty() {
                    break;
                }
            }
            if !address.is_empty() {
                out.insert("adresse".into(), address.join(", "));
            }
        }
    }
    if out.is_empty() {
        if let Some(name) = titles.iter().find_map(|t| proper(&FOR.captures(t)?[1])) {
            out.insert("nom".into(), name);
        }
    }
    out
}

/// « envoi:art_x » (un message l'a emporté) et « dit:art_x » (la personne l'a confirmé) parlent du document `art_x`.
fn bare(doc: &str) -> &str {
    doc.split_once(':').map_or(doc, |d| d.1)
}

/// Une valeur et le document qui la donne.
struct Given {
    value: String,
    doc: String,
}

fn fields_of(r: &Row, column: &str) -> Fields {
    serde_json::from_str(text(r, column)).unwrap_or_default()
}

impl App {
    fn records_where(&self, clause: &str, value: &str) -> Result<Vec<Row>> {
        self.db.all(&format!("select * from records where {clause}=? order by at, seen, doc"), [value])
    }

    /// Les valeurs en vigueur : la plus récente gagne. Un brouillon complète, il ne remplace pas.
    fn current(&self, thing: &str) -> Result<BTreeMap<String, Vec<Given>>> {
        let mut all: BTreeMap<String, Vec<(bool, String, String, Given)>> = BTreeMap::new();
        let mut add = |r: &Row, fields: Fields, draft: bool| {
            for (name, value) in fields {
                let at = if name == "etat" || name == "date_envoi" { text(r, "seen") } else { text(r, "at") };
                all.entry(name).or_default().push((!draft, at.to_string(), text(r, "seen").to_string(), Given { value, doc: text(r, "doc").to_string() }));
            }
        };
        for r in self.records_where("thing", thing)? {
            add(&r, fields_of(&r, "fields"), false);
        }
        for r in self.records_where("client", thing)? {
            let draft = fields_of(&r, "fields").get("etat").is_some_and(|e| e == "brouillon");
            add(&r, fields_of(&r, "person"), draft);
        }
        Ok(all.into_iter().map(|(name, mut list)| {
            list.sort_by(|a, b| (b.0, &b.1, &b.2).cmp(&(a.0, &a.1, &a.2)));
            (name, list.into_iter().map(|x| x.3).collect())
        }).collect())
    }

    fn thing_rows(&self, project: &str, kind: &str) -> Result<Vec<Row>> {
        self.db.all("select * from artefacts where project=? and type=? and deleted=0 and path like '.ades/%' order by created_at", params![project, kind])
    }

    /// Crée la fiche vide. Un identifiant pris par une autre chose reçoit un numéro.
    fn new_thing(&self, project: &str, space: &str, kind: &str, key: &str) -> Result<String> {
        let key = slug(key).replace('_', "-");
        let base = format!("{kind}_{}", if key.is_empty() { crate::db::uid() } else { key });
        for n in 1.. {
            let id = if n == 1 { base.clone() } else { format!("{base}-{n}") };
            match self.db.one("select project,deleted from artefacts where id=?", [&id])? {
                None => {
                    self.db.run("insert into artefacts(id,project,space,path,type,version,created_at) values(?,?,?,?,?,1,?)", params![id, project, space, place(&id), kind, now()])?;
                    return Ok(id);
                }
                Some(a) if text(&a, "project") == project && int(&a, "deleted") != 0 => {
                    self.db.run("update artefacts set deleted=0, space=? where id=?", params![space, id])?;
                    return Ok(id);
                }
                Some(_) => {}
            }
        }
        unreachable!("la boucle n'a pas de fin")
    }

    /// Le client que ce document désigne : (identifiant sûr, même nom mais rien ne le prouve).
    fn match_client(&self, project: &str, who: &Fields) -> Result<(Option<String>, Option<String>)> {
        let same = |a: &Fields, k: &str| matches!((a.get(k), who.get(k)), (Some(x), Some(y)) if x.to_lowercase() == y.to_lowercase());
        let differ = |a: &Fields, k: &str| matches!((a.get(k), who.get(k)), (Some(x), Some(y)) if x != y);
        let siren = |f: &Fields| f.get("siren").cloned().or_else(|| f.get("siret").map(|s| s.chars().take(9).collect::<String>()));
        let mut named = None;
        for row in self.thing_rows(project, "client")? {
            let id = text(&row, "id").to_string();
            let mut said: Vec<Fields> = self.records_where("client", &id)?.iter().map(|r| fields_of(r, "person")).collect();
            said.extend(self.records_where("thing", &id)?.iter().map(|r| fields_of(r, "fields")));
            let (ours, theirs) = (siren(who), said.iter().find_map(siren));
            if ours.is_some() && theirs.is_some() {
                if ours == theirs {
                    return Ok((Some(id), None));
                }
                continue;
            }
            if said.iter().any(|f| same(f, "email")) {
                return Ok((Some(id), None));
            }
            let name = |f: &Fields| f.get("nom").map(|n| slug(n));
            if name(who).is_some() && said.iter().any(|f| name(f) == name(who)) && !said.iter().any(|f| differ(f, "date_de_naissance")) {
                named = named.or(Some(id));
            }
        }
        Ok((None, named))
    }

    /// La même facture en Word et en PDF est une seule facture ; le même numéro chez deux fournisseurs en fait deux.
    fn match_thing(&self, project: &str, doc: &str, seen: &Seen) -> Result<Option<String>> {
        let key = |f: &Fields| f.get(if f.contains_key("numero") { "numero" } else { "nom" }).map(|v| slug(v));
        let Some(wanted) = key(&seen.fields) else { return Ok(None) };
        for row in self.thing_rows(project, seen.kind)? {
            let id = text(&row, "id").to_string();
            let others: Vec<Row> = self.records_where("thing", &id)?.into_iter().filter(|r| text(r, "doc") != doc && !text(r, "doc").contains(':')).collect();
            let agrees = |r: &Row| {
                let (f, p) = (fields_of(r, "fields"), fields_of(r, "person"));
                let ok = |a: Option<&String>, b: Option<&String>| !matches!((a, b), (Some(a), Some(b)) if slug(a) != slug(b));
                key(&f).as_deref() == Some(&wanted) && ok(f.get("montant"), seen.fields.get("montant")) && ok(p.get("nom"), seen.person.get("nom"))
            };
            if !others.is_empty() && others.iter().all(agrees) {
                return Ok(Some(id));
            }
        }
        Ok(None)
    }

    /// Range ce qu'un document dit d'une chose réelle. `None` : il n'en parle pas, ou plus.
    pub(crate) fn file_record(&self, project: &str, a: &Row, seen: Option<Seen>) -> Result<()> {
        let (doc, space, when) = (text(a, "id"), text(a, "space"), text(a, "v_ts"));
        let before = self.db.one("select * from records where doc=?", [doc])?;
        let Some(seen) = seen else {
            let Some(old) = before else { return Ok(()) };
            return self.drop_record(&old);
        };
        let old = before.as_ref().map_or("", |r| text(r, "thing"));
        let alone = !old.is_empty() && old.split('_').next() == Some(seen.kind)
            && !self.records_where("thing", old)?.iter().any(|r| text(r, "doc") != doc && !text(r, "doc").contains(':'));
        let named = (!seen.id.is_empty()).then(|| self.db.one("select 1 from artefacts where id=? and project=? and deleted=0", params![seen.id, project])).transpose()?.flatten().is_some();
        let sure = if named { Some(seen.id.clone()) } else if alone { Some(old.to_string()) } else if seen.kind == "client" {
            let (sure, same) = self.match_client(project, &seen.fields)?;
            sure.or(same) // écrite exprès : elle parle bien du client de ce nom
        } else { self.match_thing(project, doc, &seen)? };
        let thing = match sure {
            Some(id) => id,
            None => {
                let file = text(a, "path").rsplit('/').next().unwrap_or_default();
                let key = ["numero", "nom"].iter().find_map(|k| seen.fields.get(*k)).or(seen.person.get("nom")).cloned().unwrap_or_else(|| file.rsplit_once('.').map_or(file, |f| f.0).to_string());
                self.new_thing(project, space, seen.kind, &key)?
            }
        };
        let (mut client, mut maybe) = (before.as_ref().map_or(String::new(), |r| text(r, "client").to_string()), None);
        let was = before.as_ref().map(|r| fields_of(r, "person")).unwrap_or_default();
        let cited = match &seen.cites {
            Some(id) => self.db.one("select id from artefacts where id=? and project=? and deleted=0", params![id, project])?.map(|r| text(&r, "id").to_string()),
            None => None,
        };
        if let Some(id) = cited {
            client = id;
        } else if seen.person.is_empty() {
            client.clear();
        } else if client.is_empty() || was.get("nom").map(|n| slug(n)) != seen.person.get("nom").map(|n| slug(n)) {
            let (sure, same) = self.match_client(project, &seen.person)?;
            client = match (sure, same) {
                (Some(id), _) => id,
                (None, Some(id)) => {
                    maybe = Some(id);
                    String::new()
                }
                (None, None) => self.new_thing(project, space, "client", seen.person.get("nom").or(seen.person.get("email")).map_or("", String::as_str))?,
            };
        }
        let at = seen.fields.get("date").filter(|d| seen.kind != "client" && d.parse::<NaiveDate>().is_ok()).cloned().unwrap_or_else(|| when.chars().take(10).collect());
        let json = |f: &Fields| serde_json::to_string(f).unwrap_or_default();
        self.db.run("insert into records(doc,project,thing,client,at,seen,fields,person) values(?,?,?,?,?,?,?,?) on conflict(doc) do update set thing=excluded.thing, client=excluded.client, at=excluded.at, seen=excluded.seen, fields=excluded.fields, person=excluded.person",
            params![doc, project, thing, client, at, when, json(&seen.fields), json(&seen.person)])?;
        for gone in before.iter().flat_map(|r| [text(r, "thing"), text(r, "client")]).filter(|t| !t.is_empty() && *t != thing && *t != client) {
            self.settle_record(gone)?;
        }
        if !client.is_empty() {
            self.settle_record(&client)?;
        }
        self.settle_record(&thing)?;
        if let Some(known) = maybe {
            self.ask_same(project, &thing, &known)?;
        }
        Ok(())
    }

    /// Le même nom ne prouve rien : la question est posée une fois, la réponse se donne dans « À revoir ».
    fn ask_same(&self, project: &str, thing: &str, known: &str) -> Result<()> {
        let open = self.db.one("select proposal from facts where artefact_id=? and name='client'", [thing])?;
        if open.as_ref().is_none_or(|f| text(f, "proposal") == known) {
            return Ok(());
        }
        self.db.run("update facts set proposal=?, proposal_by=? where artefact_id=? and name='client'", params![known, SIX, thing])?;
        let Some((name, _)) = self.known_spaces(project)? else { return Ok(()) };
        let said = format!("{} porte le même nom qu'un client déjà connu : {}. Est-ce la même personne ? Réponds dans « À revoir ».", self.title(thing)?, self.title(known)?);
        self.say(&crate::agents::chat_key(project, ""), &format!("TWO-{name}"), &said, "message")
    }

    /// La personne a répondu : c'est le même client (`same`), ou un autre.
    pub(crate) fn link_client(&self, thing: &str, same: Option<&str>) -> Result<()> {
        let Some(a) = self.artefact(thing)?.filter(|_| is_record(thing)) else { return Ok(()) };
        if let Some(name) = same.filter(|s| !is_record(s)) {
            // Un agent a lu le nom, la personne l'a confirmé.
            let Some(doc) = self.records_where("thing", thing)?.into_iter().find(|r| !text(r, "doc").contains(':')) else { return Ok(()) };
            let who = Fields::from([("nom".to_string(), name.to_string())]);
            let (sure, known) = self.match_client(text(&a, "project"), &who)?;
            let client = match sure.or(known) { Some(id) => id, None => self.new_thing(text(&a, "project"), text(&a, "space"), "client", name)? };
            self.db.run("insert or replace into records(doc,project,thing,client,at,seen,fields,person) values(?,?,?,?,?,?,'{}',?)",
                params![format!("dit:{}", text(&doc, "doc")), text(&a, "project"), thing, client, text(&doc, "at"), now(), serde_json::to_string(&who).unwrap_or_default()])?;
            self.db.run("update facts set author=? where artefact_id=? and name='client'", params![SIX, thing])?;
            self.settle_record(&client)?;
            return self.settle_record(thing);
        }
        let open: Vec<Row> = self.records_where("thing", thing)?.into_iter().filter(|r| text(r, "client").is_empty() && !fields_of(r, "person").is_empty()).collect();
        let Some(first) = open.first() else { return Ok(()) };
        let client = match same {
            Some(id) => id.to_string(),
            None => self.new_thing(text(&a, "project"), text(&a, "space"), "client", fields_of(first, "person").get("nom").map_or("", String::as_str))?,
        };
        for r in &open {
            self.db.run("update records set client=? where doc=?", params![client, text(r, "doc")])?;
        }
        self.settle_record(&client)?;
        self.settle_record(thing)
    }

    pub(crate) fn drop_record(&self, r: &Row) -> Result<()> {
        let doc = text(r, "doc");
        self.db.run("delete from records where doc in (?,?)", params![doc, format!("dit:{doc}")])?;
        for t in [text(r, "thing"), text(r, "client")].into_iter().filter(|t| !t.is_empty()) {
            self.settle_record(t)?;
        }
        Ok(())
    }

    pub(crate) fn forget_document(&self, doc: &str) -> Result<()> {
        match self.db.one("select * from records where doc=?", [doc])? {
            Some(r) => self.drop_record(&r),
            None => Ok(()),
        }
    }

    /// Recalcule la fiche à partir de ce que disent ses documents, puis l'écrit.
    fn settle_record(&self, thing: &str) -> Result<()> {
        let Some(a) = self.artefact(thing)? else { return Ok(()) };
        let (project, space) = (text(&a, "project"), text(&a, "space"));
        let folder = self.files().space_dir(project, space)?;
        let rows = self.records_where("thing", thing)?;
        if rows.iter().all(|r| text(r, "doc").contains(':')) && self.records_where("client", thing)?.is_empty() {
            self.db.run("update artefacts set deleted=1 where id=?", [thing])?;
            let _ = fs::remove_file(folder.join(place(thing)));
            return Ok(());
        }
        let mut named: Vec<(String, String)> = self.current(thing)?.into_iter().map(|(n, g)| (n, g[0].value.clone())).collect();
        if let Some(r) = rows.iter().rev().find(|r| !fields_of(r, "person").is_empty()) {
            let who = fields_of(r, "person");
            // Ce que le document écrit du client, puis le client lui-même.
            named.extend(who.iter().map(|(n, v)| (format!("client_{n}"), v.clone())));
            named.push(("client".into(), if text(r, "client").is_empty() { who.get("nom").cloned().unwrap_or_default() } else { text(r, "client").into() }));
        }
        let old: BTreeMap<String, String> = self.facts(thing, false)?.iter().map(|f| (text(f, "name").to_string(), text(f, "value").to_string())).collect();
        self.absorb(thing, Found { named, kinds: BTreeMap::new(), record: None })?;
        for f in self.facts(thing, false)? {
            let (name, new) = (text(&f, "name"), text(&f, "value"));
            if let Some(before) = old.get(name).filter(|v| *v != new) {
                self.tell_drafts(project, thing, name, before, new)?;
            }
        }
        self.write_record(thing)
    }

    /// Un brouillon qui recopie l'ancienne valeur du client est à corriger. Ce qui est parti, ou dont on ignore l'état, ne bouge pas.
    fn tell_drafts(&self, project: &str, client: &str, name: &str, old: &str, new: &str) -> Result<()> {
        for r in self.records_where("client", client)? {
            let doc = text(&r, "doc");
            let draft = self.db.one("select 1 from facts where artefact_id=? and name='etat' and value='brouillon'", [text(&r, "thing")])?.is_some();
            if draft && fields_of(&r, "person").get(name).is_some_and(|v| v == old) && self.db.one("select 1 from stale where artefact=? and cause=? and fact=? and resolved is null", params![doc, client, name])?.is_none() {
                self.db.run("insert into stale(project,artefact,cause,fact,old,new,via,direct,ts) values(?,?,?,?,?,?,'',1,?)", params![project, doc, client, name, old, new, now()])?;
                let mut person = fields_of(&r, "person");
                person.insert(name.into(), new.into());
                self.db.run("update records set person=? where doc=?", params![serde_json::to_string(&person).unwrap_or_default(), doc])?;
                self.settle_record(text(&r, "thing"))?;
            }
        }
        Ok(())
    }

    /// Le JSON caché de la fiche : chaque valeur, son identifiant et le document d'où elle vient.
    pub(crate) fn write_record(&self, thing: &str) -> Result<()> {
        let Some(a) = self.artefact(thing)? else { return Ok(()) };
        let (project, space, path) = (text(&a, "project"), text(&a, "space"), text(&a, "path"));
        let source = self.sources(thing)?;
        let mut facts = Vec::new();
        for f in self.facts(thing, false)? {
            let name = text(&f, "name");
            facts.push(if self.hidden(project, "", space, path, name)? { json!({ "id": format!("{thing}#{name}"), "name": name, "protected": true }) }
                else { json!({ "id": format!("{thing}#{name}"), "name": name, "value": f["value"], "status": f["status"], "at": f["ts"], "source": source.get(name) }) });
        }
        let folder = self.files().space_dir(project, space)?;
        fs::create_dir_all(folder.join(FOLDER))?;
        crate::sheets::ignored_by_git(&folder);
        Ok(fs::write(folder.join(path), format!("{:#}", json!({ "id": thing, "type": a["type"], "facts": facts })))?)
    }

    /// Le document qui donne chaque valeur en vigueur : « Space/chemin ».
    fn sources(&self, thing: &str) -> Result<BTreeMap<String, String>> {
        let mut out = BTreeMap::new();
        for (name, given) in self.current(thing)? {
            let doc = bare(&given[0].doc).to_string();
            if let Some(d) = self.artefact(&doc)? {
                out.insert(name, format!("{}/{}", text(&d, "space"), text(&d, "path")));
            }
        }
        Ok(out)
    }

    /// Une valeur n'est lisible que si l'un des documents qui la donnent l'est. `None` : ce n'est pas une fiche.
    pub(crate) fn record_hidden(&self, project: &str, reader: &str, path: &str, fact: &str) -> Result<Option<bool>> {
        let Some(thing) = at_place(path) else { return Ok(None) };
        let (field, whole) = (fact.strip_prefix("client_").unwrap_or(fact), fact.is_empty() || fact == "client" || fact.starts_with("client_"));
        let current = self.current(thing)?;
        let mut docs: Vec<String> = Vec::new();
        if whole {
            for r in self.records_where("thing", thing)?.iter().chain(&self.records_where("client", thing)?) {
                docs.push(text(r, "doc").into());
            }
        } else if let Some(given) = current.get(field) {
            docs.extend(given.iter().filter(|g| g.value == given[0].value).map(|g| g.doc.clone()));
        }
        for doc in &docs {
            if let Some(d) = self.artefact(bare(doc))? {
                if !self.hidden(project, reader, text(&d, "space"), text(&d, "path"), "")? {
                    return Ok(Some(false));
                }
            }
        }
        // Écrite par un agent sur la fiche : elle suit la fiche.
        Ok(Some(if docs.is_empty() && !whole { self.record_hidden(project, reader, path, "")?.unwrap_or(true) } else { true }))
    }

    /// « Client North Street Records », « Facture 2027-001 ».
    pub(crate) fn title(&self, thing: &str) -> Result<String> {
        let facts = self.facts(thing, false)?;
        let value = |n: &str| facts.iter().find(|f| text(f, "name") == n).map(|f| text(f, "value").to_string());
        let (kind, rest) = thing.split_once('_').unwrap_or((thing, ""));
        let name = value("numero").or_else(|| value("nom")).or_else(|| value("client_nom")).unwrap_or_else(|| rest.replace('-', " "));
        let mut first = kind.chars();
        Ok(format!("{}{} {name}", first.next().map(|c| c.to_uppercase().to_string()).unwrap_or_default(), first.as_str()))
    }

    /// Ce document est parti (envoyé, payé, signé…) : ce qu'il dit ne change plus.
    pub(crate) fn sent(&self, doc: &str) -> Result<bool> {
        Ok(self.db.one("select f.value from records r join facts f on f.artefact_id=r.thing and f.name='etat' where r.doc=?", [doc])?.is_some_and(|f| frozen(text(&f, "value"))))
    }

    /// Une facture ou un devis écrit avec des renvois : son texte avec les valeurs du jour, s'il en a.
    pub(crate) fn written_out(&self, project: &str, space: &str, path: &str, bytes: &[u8]) -> Result<Option<String>> {
        let written = [".md", ".txt", ".json"].iter().any(|e| path.ends_with(e));
        let Some(source) = std::str::from_utf8(bytes).ok().filter(|s| written && s.contains("{{")) else { return Ok(None) };
        if recognise(path, source).is_none() {
            return Ok(None);
        }
        Ok(Some(self.render(project, space, source)?.0).filter(|t| t != source))
    }

    /// Un message est parti avec ces fichiers : la facture jointe prend l'état « envoyé » et sa date.
    pub(crate) fn mark_sent(&self, project: &str, space: &str, paths: &[String]) -> Result<()> {
        self.sheets(project, true)?;
        for path in paths {
            let Some(a) = self.store(project, space).find(path)? else { continue };
            let Some(r) = self.db.one("select thing from records where doc=?", [text(&a, "id")])? else { continue };
            let (thing, ts) = (text(&r, "thing"), now());
            let fields = json!({ "etat": "envoyé", "date_envoi": chrono::Local::now().format("%Y-%m-%d %H:%M").to_string() }).to_string();
            self.db.run("insert into records(doc,project,thing,client,at,seen,fields,person) values(?,?,?,'',?,?,?,'{}') on conflict(doc) do nothing", params![format!("envoi:{}", text(&a, "id")), project, thing, ts, ts, fields])?;
            self.settle_record(thing)?;
        }
        Ok(())
    }

    /// Les choses dont parle un document, pour l'écran : la facture, puis son client.
    pub(crate) fn records_of(&self, doc: &str) -> Result<Vec<Value>> {
        let Some(r) = self.db.one("select * from records where doc=?", [doc])? else { return Ok(Vec::new()) };
        let mut out = Vec::new();
        for id in [text(&r, "thing"), text(&r, "client")].into_iter().filter(|t| !t.is_empty()) {
            let source = self.sources(id)?;
            let facts: Vec<Value> = self.facts(id, false)?.into_iter().filter(|f| !text(f, "name").starts_with("client_")).map(|mut f| {
                f.insert("source".into(), json!(source.get(text(&f, "name"))));
                json!(f)
            }).collect();
            out.push(json!({ "id": id, "title": self.title(id)?, "facts": facts }));
        }
        Ok(out)
    }

    /// Les fiches qu'un nom désigne : « North Street Records », « 2027-001 », `client_…`.
    pub(crate) fn find_records(&self, project: &str, wanted: &str) -> Result<Vec<String>> {
        let low = slug(wanted);
        if low.is_empty() {
            return Ok(Vec::new());
        }
        let rows = self.db.all("select id from artefacts where project=? and deleted=0 and path like '.ades/%' order by id", [project])?;
        if let Some(r) = rows.iter().find(|r| text(r, "id") == wanted.trim()) {
            return Ok(vec![text(r, "id").to_string()]);
        }
        let mut out = Vec::new();
        for id in rows.iter().map(|r| text(r, "id")) {
            if slug(&self.title(id)?).split_once('_').is_some_and(|(kind, name)| name == low || format!("{kind}_{name}") == low) {
                out.push(id.to_string());
            }
        }
        Ok(out)
    }

    /// Ce que SIX n'a pas su lire dans une facture ou un devis, et que personne n'a encore été chargé de lire.
    pub(crate) fn incomplete_records(&self, project: &str) -> Result<Vec<Incomplete>> {
        let mut out = Vec::new();
        for r in self.db.all("select r.doc, r.thing, a.space, a.path from records r join artefacts a on a.id=r.doc where r.project=? and r.asked=0 and (r.thing like 'facture_%' or r.thing like 'devis_%') order by r.seen", [project])? {
            let thing = text(&r, "thing");
            let have = self.facts(thing, false)?;
            let lacks: Vec<&str> = ["numero", "date", "montant", "client"].into_iter()
                .filter(|n| !have.iter().any(|f| text(f, "name") == *n) && !(*n == "numero" && thing.starts_with("devis"))).collect();
            if !lacks.is_empty() {
                out.push(Incomplete { doc: text(&r, "doc").into(), thing: thing.into(), space: text(&r, "space").into(), path: text(&r, "path").into(), lacks: lacks.join(", ") });
            }
        }
        Ok(out)
    }

    /// Un agent complète la fiche d'un document de son Space : la valeur reste à confirmer.
    pub(crate) fn record_in(&self, project: &str, space: &str, thing: &str) -> Result<bool> {
        Ok(self.db.one("select 1 from records r join artefacts a on a.id=r.doc where r.thing=? and a.project=? and a.space=? and a.deleted=0", params![thing, project, space])?.is_some())
    }
}

pub(crate) struct Incomplete {
    pub doc: String,
    pub thing: String,
    pub space: String,
    pub path: String,
    pub lacks: String,
}

/// Une fiche écrite exprès, reconnue sans la lire deux fois.
pub(crate) fn is_declared(full: &Path) -> bool {
    full.metadata().is_ok_and(|m| m.len() <= 200_000) && fs::read_to_string(full).is_ok_and(|t| declared("json", &t).is_some())
}

/// Les valeurs d'une fiche JSON, pour le fichier lui-même.
pub(crate) fn json_values(seen: &Seen) -> Vec<(String, String)> {
    seen.fields.iter().map(|(n, v)| (n.clone(), v.clone())).chain(seen.person.iter().map(|(n, v)| (format!("client_{n}"), v.clone()))).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn got(f: &Fields) -> Vec<(&str, &str)> {
        f.iter().map(|(a, b)| (a.as_str(), b.as_str())).collect()
    }

    #[test]
    fn une_facture_dit_ses_valeurs_et_son_client() {
        let s = recognise("Facture.pdf", "Atelier Luciole\ncontact@luciole.test\n\nFacture n° 2027-014\nDate : 3 février 2027\n\nFacturé à\nNorth Street Records\n12 rue du Port\n29200 Brest\nlea@north.test\n\nLampe Halo | 2 | 208 €\nTotal HT | 208 €\nTotal TTC | 249,60 €\n\nPaiement sous 30 jours").unwrap();
        assert_eq!(s.kind, "facture");
        assert_eq!(got(&s.fields), [("date", "2027-02-03"), ("date_de_fin", "2027-03-05"), ("montant", "249,60 €"), ("numero", "2027-014")]);
        assert_eq!(got(&s.person), [("adresse", "12 rue du Port, 29200 Brest"), ("email", "lea@north.test"), ("nom", "North Street Records")]);
    }

    #[test]
    fn un_devis_en_anglais() {
        let s = recognise("Quote North Street Records.docx", "Quote for North Street Records\n2 January 2027 · valid for 30 days\nModel | Pairs | Shop price | Total\nHalo | 12 | €104 | €1,248\nTotal | 24 | €2,538 | \nDelivery").unwrap();
        assert_eq!((s.kind, s.fields["montant"].as_str(), s.fields["date_de_fin"].as_str(), s.person["nom"].as_str()), ("devis", "€2,538", "2027-02-01", "North Street Records"));
    }

    #[test]
    fn un_tableau_de_word_et_une_facture_payee() {
        let s = recognise("Devis.docx", "Quote for North Street Records\n\nModel\n\nTotal\n\nHalo\n\n12\n\n€1,248\n\nTotal\n\n24\n\n€2,538\n\nDelivery").unwrap();
        assert_eq!(s.fields["montant"], "€2,538");
        let s = recognise("Invoice 2027-001.pdf", "Invoice 2027-001\nPriya Raman · 1 × Tide · €159\nPaid on 1 January 2027").unwrap();
        assert_eq!(got(&s.fields), [("date_paiement", "2027-01-01"), ("etat", "payé"), ("numero", "2027-001")], "la date de paiement n'est pas celle de la facture");
    }

    #[test]
    fn parler_de_factures_n_en_fait_pas_une() {
        assert!(recognise("note.md", "# Réunion\nIl faut envoyer la facture à Léa.").is_none());
        assert!(recognise("guide.md", "# Comment écrire une facture\nMets toujours la date.").is_none());
        assert!(recognise("package.json", r#"{"type":"module","name":"x"}"#).is_none());
        assert!(recognise("Documents.md", "# Documents\n\n- [[office:Invoice 2027-001.pdf|Invoice 2027-001.pdf]]\n- [Devis 12](devis.md)").is_none(), "un sommaire n'est pas une facture");
        let s = recognise("devis.md", "# Devis pour la création d'un site\nTotal : 900 €").unwrap();
        assert!(s.person.is_empty(), "aucun client inventé");
    }

    #[test]
    fn une_fiche_s_ecrit_en_json_ou_en_markdown() {
        let md = recognise("lea.md", "---\ntype: client\nnom: Léa Morel\n---\n# Léa\n- Date de naissance : 4 mai 1990\n- Email : lea@north.test").unwrap();
        let js = recognise("lea.json", r#"{"type":"customer","name":"Léa Morel","date_of_birth":"1990-05-04","email":"lea@north.test"}"#).unwrap();
        assert_eq!(md, js);
        let f = recognise("f.json", r#"{"type":"invoice","number":"2027-9","client":{"name":"Léa Morel"},"end_date":"2027-03-01","status":"sent"}"#).unwrap();
        assert_eq!((f.fields["date_de_fin"].as_str(), f.fields["etat"].as_str(), f.person["nom"].as_str()), ("2027-03-01", "envoyé", "Léa Morel"));
        let a = recognise("rc.md", "---\ntype: assurance\n---\nAssureur : Mutuelle du Port\nEnd date : 31/12/2027").unwrap();
        assert_eq!((a.kind, a.fields["date_de_fin"].as_str()), ("assurance", "2027-12-31"));
    }
}
