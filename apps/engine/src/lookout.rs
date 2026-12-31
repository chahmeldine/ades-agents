//! Lookout : surveille ce qui a été mis en œuvre et fait remonter les alertes. Portage de `lookout.py` et `providers.py`.
//!
//! Une cible est ce qui a été publié et où le regarder. Son fournisseur dit comment la lire. Tout échange est d'abord
//! inscrit brut au journal. Sans relevé, l'état est « inconnu ». La suite d'une alerte se décide avec la personne.

use std::{io::Read, time::{Duration, Instant}};

use rusqlite::params;
use serde_json::{json, Map, Value};

use crate::{db::{int, now, text, uid, Row}, error::{refused, Result}, llm::Tool, App};

/// Un déploiement prend quelques minutes : ses premiers échecs ne comptent pas.
const GRACE_SECONDS: f64 = 600.0;
/// Échecs de suite avant de parler de panne, lectures en échec avant de dire qu'on ne voit plus rien.
const FAILURES: usize = 2;
const BLIND: usize = 3;
const SLOW_MS: i64 = 3000;
const SLOW_COUNT: usize = 3;
/// Une erreur connue « monte » quand elle a doublé, avec au moins ce nombre d'occurrences en plus.
const RISE: i64 = 10;
const BODY_MAX: usize = 16_384;
const SECRET_HEADERS: [&str; 5] = ["authorization", "cookie", "set-cookie", "proxy-authorization", "x-api-key"];

/// (fournisseur, libellé, ressource « erreur » ?, clé du Vault, minutes entre deux lectures)
const PROVIDERS: [(&str, &str, bool, &str, i64); 3] = [("site", "Contrôle intégré (page)", false, "", 5),
    ("mon", "Contrôle intégré (API)", false, "", 5), ("sentry", "Sentry", true, "SENTRY_AUTH_TOKEN", 5)];

fn provider(kind: &str) -> Option<(&'static str, &'static str, bool, &'static str, i64)> {
    PROVIDERS.iter().find(|p| p.0 == kind).copied()
}

/// Minutes entre deux lectures : le réglage de la cible, sinon celui du fournisseur. 0 : en pause.
fn every(target: &Row) -> i64 {
    target.get("every").and_then(Value::as_i64).unwrap_or_else(|| provider(text(target, "kind")).map_or(0, |p| p.4))
}

/// L'adresse de l'API des erreurs non résolues. L'hôte est choisi dans une liste : la clé ne part que chez Sentry.
pub(crate) fn sentry_url(organization: &str, project: &str, region: &str) -> Result<String> {
    let slug = |s: &str| !s.is_empty() && s.len() <= 64 && !s.starts_with(['-', '_']) && s.chars().all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || "-_".contains(c));
    let host = match region { "" => "sentry.io", "us" => "us.sentry.io", "de" => "de.sentry.io", _ => "" };
    if !slug(organization) || !slug(project) || host.is_empty() {
        return Err(refused("Sentry : « organization » et « project » sont les identifiants courts, « region » vaut us, de ou rien"));
    }
    Ok(format!("https://{host}/api/0/organizations/{organization}/issues/?project={project}&query=is%3Aunresolved&statsPeriod=14d&sort=date&limit=100"))
}

/// Une requête, sans suivre les redirections. Rend l'échange brut.
fn exchange(url: &str, token: Option<&str>) -> (Value, Vec<u8>) {
    let none = |note: String| (json!({ "ok": false, "note": note }), Vec::new());
    let Ok(client) = reqwest::blocking::Client::builder().timeout(Duration::from_secs(60)).redirect(reqwest::redirect::Policy::none()).build() else {
        return none("connexion impossible".into());
    };
    let mut request = client.get(url);
    if let Some(token) = token {
        request = request.bearer_auth(token).header("accept", "application/json");
    }
    let start = Instant::now();
    let Ok(response) = request.send() else { return none("pas de réponse".into()) };
    let status = response.status().as_u16();
    let headers: Map<String, Value> = response.headers().iter().map(|(k, v)| (k.as_str().to_string(), Value::from(v.to_str().unwrap_or_default()))).collect();
    let ms = start.elapsed().as_millis() as i64;
    let mut body = Vec::new();
    let _ = response.take(2_000_000).read_to_end(&mut body);
    let kept = String::from_utf8_lossy(&body[..body.len().min(BODY_MAX)]).into_owned();
    (json!({ "ok": true, "ms": ms, "note": format!("HTTP {status}"), "status": status, "size": body.len(), "headers": headers, "body": kept }), body)
}

/// Une page doit répondre sous `limit` ; une API peut n'avoir rien à sa racine (404).
fn check_web(url: &str, limit: u64) -> Value {
    if crate::tools::check_url(url).is_err() {
        return json!({ "ok": false, "note": "adresse refusée" });
    }
    let (mut got, _) = exchange(url, None);
    got["ok"] = Value::from(got["status"].as_u64().is_some_and(|s| s < limit));
    got
}

fn read_sentry(url: &str, token: &str) -> Value {
    if token.is_empty() {
        return json!({ "ok": false, "note": "La clé SENTRY_AUTH_TOKEN n'est pas dans le Vault" });
    }
    let (mut got, body) = exchange(url, Some(token));
    let issues: Option<Vec<Value>> = if got["status"] == 200 { serde_json::from_slice(&body).ok() } else { None };
    let Some(issues) = issues else {
        got["ok"] = false.into();
        return got;
    };
    let number = |v: &Value| v.as_i64().or_else(|| v.as_str().and_then(|s| s.parse().ok())).unwrap_or(0);
    let items: Vec<Value> = issues.iter().filter_map(|i| {
        let id = i["id"].as_str().map(str::to_string).or_else(|| i["id"].as_i64().map(|n| n.to_string()))?;
        let title: String = i["title"].as_str().unwrap_or_default().split_whitespace().collect::<Vec<_>>().join(" ").chars().take(120).collect();
        Some(json!({ "ref": i["shortId"].as_str().unwrap_or(&id), "id": id, "title": title, "level": i["level"].as_str().unwrap_or("unknown"),
            "count": number(&i["count"]), "users": number(&i["userCount"]), "state": i["substatus"].as_str().unwrap_or_default(), "link": i["permalink"].as_str().unwrap_or_default() }))
    }).collect();
    got["note"] = format!("HTTP 200, {} erreur(s) ouverte(s)", items.len()).into();
    got["complete"] = (issues.len() < 100).into();
    got["items"] = items.into();
    got
}

impl App {
    fn age_seconds(&self, ts: &str) -> f64 {
        self.db.one("select (julianday('now') - julianday(?)) * 86400.0 n", [ts]).ok().flatten().and_then(|r| r.get("n").and_then(Value::as_f64)).unwrap_or(f64::MAX)
    }

    /// Met une cible sous surveillance. Une nouvelle mise en œuvre repart avec son délai de grâce.
    pub(crate) fn watch(&self, project: &str, kind: &str, label: &str, url: &str, chat: &str) -> Result<()> {
        self.db.run("insert into lookout_targets(id,project,kind,label,url,chat,since) values(?,?,?,?,?,?,?) on conflict(project,label) do update set kind=excluded.kind, url=excluded.url, chat=excluded.chat, since=excluded.since",
            params![format!("cible_{}", uid()), project, kind, label, url, chat, now()])?;
        Ok(())
    }

    /// Après une publication, Lookout prend le relais : chaque site ou API en ligne est surveillé.
    pub(crate) fn watch_published(&self, project: &str, chat: &str, steps: &[Value]) -> Result<()> {
        for s in steps {
            if let (true, Some(url), Some(kind @ ("site" | "mon"))) = (s["ok"] == true, s["url"].as_str(), s["kind"].as_str()) {
                self.watch(project, kind, s["name"].as_str().unwrap_or(url), url, chat)?;
            }
        }
        Ok(())
    }

    /// Inscrit un échange au journal. Les en-têtes qui portent un secret sont masqués.
    fn record(&self, target: &Row, source: &str, got: &Value) -> Result<()> {
        let headers: Map<String, Value> = got["headers"].as_object().into_iter().flatten()
            .map(|(k, v)| (k.clone(), if SECRET_HEADERS.contains(&k.to_lowercase().as_str()) { "[masqué]".into() } else { v.clone() })).collect();
        self.db.run("insert into lookout_log(ts,project,target,source,ok,method,url,status,ms,size,headers,body,note) values(?,?,?,?,?,?,?,?,?,?,?,?,?)",
            params![now(), text(target, "project"), text(target, "id"), source, got["ok"] == true, "GET", text(target, "url"), got["status"].as_i64(), got["ms"].as_i64(),
                got["size"].as_i64(), Value::from(headers).to_string(), got["body"].as_str(), got["note"].as_str().unwrap_or_default()])?;
        Ok(())
    }

    /// Le journal filtré, du plus ancien au plus récent. Sans `after` : les dernières lignes. Avec : la suite.
    pub fn lookout_journal(&self, project: &str, query: &str, failures_only: bool, after: i64, limit: i64) -> Result<Vec<Value>> {
        let order = if after > 0 { "asc" } else { "desc" };
        let sql = format!("select * from lookout_log where project=?1 and seq>?2 and (?3=0 or ok=0) and (?4='' or instr(lower(coalesce(url,'')||' '||coalesce(note,'')||' '||coalesce(headers,'')||' '||coalesce(body,'')), lower(?4))>0) order by seq {order} limit ?5");
        let mut rows: Vec<Value> = self.db.all(&sql, params![project, after, failures_only, query, limit.clamp(1, 1000)])?.into_iter().map(|r| {
            let headers: Value = serde_json::from_str(text(&r, "headers")).unwrap_or_else(|_| json!({}));
            let mut r = Value::from(r);
            r["headers"] = headers;
            r
        }).collect();
        if after == 0 {
            rows.reverse();
        }
        Ok(rows)
    }

    fn last_checks(&self, target: &str, since: &str, count: usize, source: &str) -> Result<Vec<Row>> {
        self.db.all("select ok,ms,note,ts from lookout_log where target=? and source=? and ts>=? order by seq desc limit ?", params![target, source, since, count as i64])
    }

    fn open_trigger(&self, target: &Row, cause: &str, summary: &str) -> Result<()> {
        let (id, project) = (text(target, "id"), text(target, "project"));
        if self.db.one("select 1 from lookout_triggers where target=? and cause=? and closed_at is null", [id, cause])?.is_some() {
            return Ok(());
        }
        let trigger = format!("trigger_{}", uid());
        self.db.run("insert into lookout_triggers(id,project,target,cause,summary,ts) values(?,?,?,?,?,?)", params![trigger, project, id, cause, summary, now()])?;
        self.publish_event(crate::styx::Event { project, kind: "lookout.trigger", space: "", to: vec![String::new()], refs: Vec::new(), sender: "Lookout", mission: "",
            data: json!({ "cause": cause, "cible": text(target, "label") }), key: trigger.clone() })?;
        self.say(text(target, "chat"), "Lookout", summary, "event")
    }

    fn close_trigger(&self, target: &Row, cause: &str, said: &str) -> Result<()> {
        let open = self.db.one("select id from lookout_triggers where target=? and cause=? and closed_at is null", [text(target, "id"), cause])?;
        if let Some(open) = open {
            self.db.run("update lookout_triggers set closed_at=? where id=?", params![now(), text(&open, "id")])?;
            self.say(text(target, "chat"), "Lookout", &format!("{} : {said}.", text(target, "label")), "event")?;
        }
        Ok(())
    }

    fn availability(&self, target: &Row, got: &Value) -> Result<()> {
        let (id, since, label, url) = (text(target, "id"), text(target, "since"), text(target, "label"), text(target, "url"));
        let ok = got["ok"] == true;
        self.record(target, "sonde", got)?;
        if !ok && self.age_seconds(since) < GRACE_SECONDS {
            return Ok(()); // journalisé, mais un déploiement en cours n'est pas une panne
        }
        let down = self.last_checks(id, since, FAILURES, "sonde")?;
        if down.len() == FAILURES && down.iter().all(|c| int(c, "ok") == 0) {
            self.open_trigger(target, "panne", &format!("Panne : {label} ({url}) ne répond pas correctement : {}.", got["note"].as_str().unwrap_or_default()))?;
        }
        if ok {
            self.close_trigger(target, "panne", "de nouveau en ligne")?;
            let slow = self.last_checks(id, since, SLOW_COUNT, "sonde")?;
            if slow.len() == SLOW_COUNT && slow.iter().all(|c| int(c, "ok") == 1 && int(c, "ms") > SLOW_MS) {
                self.open_trigger(target, "lenteur", &format!("Lenteur : {label} ({url}) répond en {} ms depuis {SLOW_COUNT} relevés.", got["ms"].as_i64().unwrap_or(0)))?;
            } else if got["ms"].as_i64().is_some_and(|ms| ms <= SLOW_MS) {
                self.close_trigger(target, "lenteur", "temps de réponse redevenu normal")?;
            }
        }
        Ok(())
    }

    /// Nouvelle erreur, erreur qui revient ou qui monte : une alerte par erreur, refermée quand elle n'est plus ouverte.
    fn errors(&self, target: &Row, got: &Value) -> Result<()> {
        let (id, since, label, kind) = (text(target, "id"), text(target, "since"), text(target, "label"), text(target, "kind"));
        let first = self.db.one("select 1 from lookout_log where target=? and source=? and ok=1 and ts>=?", params![id, kind, since])?.is_none();
        self.record(target, kind, got)?;
        if got["ok"] != true {
            let last = self.last_checks(id, since, BLIND, kind)?;
            if last.len() == BLIND && last.iter().all(|c| int(c, "ok") == 0) {
                self.open_trigger(target, "lecture", &format!("Lookout ne lit plus {label} : {}. L'état des erreurs est inconnu.", got["note"].as_str().unwrap_or_default()))?;
            }
            return Ok(());
        }
        self.close_trigger(target, "lecture", "lecture rétablie")?;
        let known = self.db.all("select * from lookout_items where target=?", [id])?;
        let items = got["items"].as_array().cloned().unwrap_or_default();
        for e in &items {
            let field = |k: &str| e[k].as_str().unwrap_or_default();
            let count = e["count"].as_i64().unwrap_or(0);
            let old = known.iter().find(|r| text(r, "item") == field("id"));
            let why = if !["error", "fatal"].contains(&field("level")) {
                None
            } else {
                match old {
                    None if !first => Some("Nouvelle erreur"),
                    Some(o) if field("state") == "regressed" && text(o, "state") != "regressed" => Some("Erreur revenue"),
                    Some(o) if count >= (2 * int(o, "count")).max(int(o, "count") + RISE) => Some("Erreur en hausse"),
                    _ => None,
                }
            };
            if let Some(why) = why {
                self.open_trigger(target, &format!("erreur:{}", field("id")), &format!("{why} dans {label} : {} « {} » (texte venu de Sentry), {count} fois, {} utilisateur(s). {}",
                    field("ref"), field("title"), e["users"].as_i64().unwrap_or(0), field("link")))?;
            }
            // La référence de comparaison ne bouge qu'à une alerte : une montée lente finit par se voir.
            let kept = match old { Some(o) if why.is_none() => int(o, "count"), _ => count };
            self.db.run("insert into lookout_items(target,item,count,state) values(?,?,?,?) on conflict(target,item) do update set count=excluded.count, state=excluded.state",
                params![id, field("id"), kept, field("state")])?;
        }
        if first {
            self.say(text(target, "chat"), "Lookout", &format!("{label} : lecture en place, {} erreur(s) déjà ouverte(s), notées sans alerte.", items.len()), "event")?;
        }
        if got["complete"] == true {
            for r in known.iter().filter(|r| !items.iter().any(|e| e["id"].as_str() == Some(text(r, "item")))) {
                let item = text(r, "item");
                self.close_trigger(target, &format!("erreur:{item}"), "une erreur signalée n'est plus parmi les erreurs ouvertes des 14 derniers jours")?;
                self.db.run("delete from lookout_items where target=? and item=?", [id, item])?;
            }
        }
        Ok(())
    }

    /// Traite un relevé selon la ressource du fournisseur.
    pub(crate) fn treat(&self, target: &Row, got: &Value) -> Result<()> {
        if provider(text(target, "kind")).is_some_and(|p| p.2) { self.errors(target, got) } else { self.availability(target, got) }
    }

    /// Vrai quand l'intervalle est écoulé. Un fournisseur qui demande d'attendre (429, Retry-After) est écouté.
    fn due(&self, target: &Row) -> Result<bool> {
        let Some(last) = self.db.one("select ts,status,headers from lookout_log where target=? order by seq desc limit 1", [text(target, "id")])? else { return Ok(true) };
        if text(&last, "ts") < text(target, "since") {
            return Ok(true);
        }
        let mut wait = every(target) * 60;
        if int(&last, "status") == 429 {
            let headers: Value = serde_json::from_str(text(&last, "headers")).unwrap_or_default();
            wait = wait.max(headers["retry-after"].as_str().and_then(|s| s.parse::<i64>().ok()).map_or(3600, |n| n.min(86_400)));
        }
        Ok(self.age_seconds(text(&last, "ts")) >= (wait - 5) as f64) // la boucle ne tombe pas à la seconde près
    }

    /// Relève les cibles dues, chacune à part : une cible muette ne retarde pas les autres.
    pub(crate) fn run_checks(&self) -> Result<()> {
        let days: i64 = std::env::var("ACROM_LOOKOUT_DAYS").ok().and_then(|v| v.parse().ok()).unwrap_or(30);
        self.db.run("delete from lookout_log where julianday('now') - julianday(ts) > ?", [days])?;
        let mut targets = Vec::new();
        for t in self.db.all("select * from lookout_targets", [])? {
            if every(&t) > 0 && provider(text(&t, "kind")).is_some() && self.due(&t)? {
                targets.push(t);
            }
        }
        std::thread::scope(|scope| {
            for t in &targets {
                scope.spawn(move || {
                    let kind = text(t, "kind");
                    let got = match kind {
                        "sentry" => read_sentry(text(t, "url"), &self.project_secret(text(t, "project"), "SENTRY_AUTH_TOKEN").unwrap_or_default()),
                        _ => check_web(text(t, "url"), if kind == "site" { 400 } else { 500 }),
                    };
                    if let Err(e) = self.treat(t, &got) {
                        eprintln!("relevé Lookout impossible : {} : {e:?}", text(t, "label"));
                    }
                });
            }
        });
        Ok(())
    }

    pub(crate) fn lookout_status(&self, project: &str) -> Result<Vec<Value>> {
        let mut out = Vec::new();
        for t in self.db.all("select * from lookout_targets where project=? order by label", [project])? {
            let errors = provider(text(&t, "kind")).is_some_and(|p| p.2);
            let last = self.last_checks(text(&t, "id"), text(&t, "since"), 1, if errors { text(&t, "kind") } else { "sonde" })?.into_iter().next();
            let state = match &last {
                _ if every(&t) == 0 => "en pause",
                None => "inconnu",
                Some(l) if int(l, "ok") == 1 => if errors { "lu" } else { "en ligne" },
                Some(_) => "en échec",
            };
            let mut t = Value::from(t);
            t["state"] = state.into();
            t["last"] = last.map_or(Value::Null, Value::from);
            out.push(t);
        }
        Ok(out)
    }

    fn set_every(&self, project: &str, label: &str, minutes: i64) -> Result<()> {
        if !(0..=10_080).contains(&minutes) {
            return Err(refused("La fréquence va de 1 minute à 7 jours ; 0 met en pause"));
        }
        if self.db.one("select 1 from lookout_targets where project=? and label=?", [project, label])?.is_none() {
            return Err(refused(format!("Aucune cible « {label} »")));
        }
        self.db.run("update lookout_targets set every=? where project=? and label=?", params![minutes, project, label])?;
        Ok(())
    }

    /// Ce que TWO peut lire et brancher à la demande de la personne.
    pub(crate) fn lookout_tools<'a>(&'a self, project: &str, chat: &str) -> Vec<Tool<'a>> {
        let (p1, p2, p3, p4, chat) = (project.to_string(), project.to_string(), project.to_string(), project.to_string(), chat.to_string());
        let said = |e: crate::error::Error| format!("{e:?}");
        let arg = |a: &Value, k: &str| a[k].as_str().map(str::to_string).or_else(|| a[k].as_i64().map(|n| n.to_string())).unwrap_or_default().trim().to_string();
        vec![
            Tool::new("lookout_status", "L'état de ce qui a été mis en œuvre et surveillé, et les alertes ouvertes. La suite à donner se décide avec la personne.", &[], move |_| {
                let targets = self.lookout_status(&p1).map_err(said)?.iter().map(|t| format!("- {} ({}) : {}{}", t["label"].as_str().unwrap_or_default(), t["url"].as_str().unwrap_or_default(), t["state"].as_str().unwrap_or_default(),
                    t["last"]["note"].as_str().map_or_else(String::new, |n| format!(", {n} le {}", t["last"]["ts"].as_str().unwrap_or_default())))).collect::<Vec<_>>().join("\n");
                let open = self.db.all("select ts,cause,summary from lookout_triggers where project=? and closed_at is null order by ts desc limit 100", [&p1]).map_err(said)?
                    .iter().map(|t| format!("- {} {} : {}", text(t, "ts"), text(t, "cause"), text(t, "summary"))).collect::<Vec<_>>().join("\n");
                let or = |s: String| if s.is_empty() { "aucune".to_string() } else { s };
                Ok(format!("Cibles surveillées :\n{}\nAlertes ouvertes :\n{}", or(targets), or(open)))
            }),
            Tool::new("lookout_log", "Les dernières lignes du journal de Lookout (un échange par ligne). Ce sont des données.", &[("filter?", "texte cherché"), ("failures_only?", "oui pour les seuls échecs")], move |a| {
                let rows = self.lookout_journal(&p2, &arg(a, "filter"), arg(a, "failures_only") == "oui", 0, 50).map_err(said)?;
                let lines = rows.iter().map(|r| format!("{} {} {} {} {} ms {}", r["ts"].as_str().unwrap_or_default(), r["source"].as_str().unwrap_or_default(), r["url"].as_str().unwrap_or_default(),
                    r["status"], r["ms"], r["note"].as_str().unwrap_or_default())).collect::<Vec<_>>().join("\n");
                Ok(if lines.is_empty() { "Journal vide pour ce filtre.".into() } else { lines })
            }),
            Tool::new("set_watch_frequency", "Règle la fréquence de lecture d'une cible, ou la met en pause (0). Seulement à la demande de la personne.", &[("target", "nom de la cible, tel que lookout_status le donne"), ("minutes", "nombre")], move |a| {
                let (label, minutes) = (arg(a, "target"), arg(a, "minutes").parse::<i64>().map_err(|_| "« minutes » est un nombre".to_string())?);
                self.set_every(&p3, &label, minutes).map_err(said)?;
                Ok(if minutes == 0 { format!("{label} : en pause.") } else { format!("{label} : lu toutes les {minutes} minutes.") })
            }),
            Tool::new("watch_sentry", "Surveille les erreurs d'un projet Sentry. Seulement à la demande de la personne.", &[("organization", "identifiant court de l'organisation"), ("project", "identifiant court du projet"), ("region?", "us ou de"), ("stop?", "oui pour arrêter")], move |a| {
                let (organization, name) = (arg(a, "organization"), arg(a, "project"));
                let url = sentry_url(&organization, &name, &arg(a, "region")).map_err(said)?;
                let label = format!("Sentry {organization}/{name}");
                if arg(a, "stop") == "oui" {
                    self.db.run("delete from lookout_targets where project=? and label=?", [&p4, &label]).map_err(said)?;
                    return Ok(format!("{label} n'est plus surveillé."));
                }
                self.watch(&p4, "sentry", &label, &url, &chat).map_err(said)?;
                Ok(format!("{label} sera lu au prochain relevé. La clé « SENTRY_AUTH_TOKEN » (droit event:read) doit être dans le Vault : la personne l'y range, jamais dans la discussion."))
            }),
        ]
    }
}
