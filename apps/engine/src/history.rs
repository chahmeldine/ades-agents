//! L'Historique : pour chaque tâche, ce qu'elle a coûté et combien de temps elle a pris. Portage de `history.py`.

use crate::{agents::demand, db::{int, now, text, Row}, error::Result, App};
use serde_json::{json, Value};
use std::collections::{HashMap, HashSet};

fn epoch(ts: &str) -> Option<f64> {
    chrono::DateTime::parse_from_rfc3339(ts).ok().map(|t| t.timestamp_millis() as f64 / 1000.0)
}

fn round(x: f64, digits: i32) -> f64 {
    let f = 10f64.powi(digits);
    (x * f).round() / f
}

fn gap(a: &str, b: &str) -> Value {
    match (epoch(a), epoch(b)) {
        (Some(x), Some(y)) => round(y - x, 3).into(),
        _ => Value::Null,
    }
}

fn real(row: &Row, key: &str) -> f64 {
    row.get(key).and_then(Value::as_f64).unwrap_or(0.0)
}

fn sum(rows: &[&Row], key: &str) -> i64 {
    rows.iter().map(|u| int(u, key)).sum()
}

/// Une boucle = une production puis sa vérification. Une vérification sans conclusion garde le même numéro de tentative :
/// c'est donc l'heure de chaque verdict qui sépare les boucles, le numéro ne sert qu'aux anciennes lignes sans heure.
fn attempts(usage: &[Row], events: &[Row]) -> Vec<Value> {
    let verdicts: Vec<&Row> = events.iter().filter(|e| matches!(text(e, "event"), "verification_failed" | "verification_passed" | "verification_inconclusive")).collect();
    let number = |u: &Row| match epoch(text(u, "ts")) {
        Some(at) => 1 + verdicts.iter().take_while(|v| epoch(text(v, "ts")).is_some_and(|end| end < at)).count() as i64,
        None => int(u, "attempt"),
    };
    let worked: Vec<(i64, &Row)> = usage.iter().filter(|u| int(u, "attempt") > 0).map(|u| (number(u), u)).collect();
    let mut numbers: Vec<i64> = worked.iter().map(|w| w.0).collect();
    numbers.sort_unstable();
    numbers.dedup();
    numbers.into_iter().map(|n| {
        let rows: Vec<&Row> = worked.iter().filter(|w| w.0 == n).map(|w| w.1).collect();
        let start = if rows.iter().all(|u| !text(u, "ts").is_empty()) {
            rows.iter().map(|u| epoch(text(u, "ts")).unwrap_or(0.0) - int(u, "ms") as f64 / 1000.0).reduce(f64::min)
        } else {
            None
        };
        let end = rows.iter().map(|u| text(u, "ts")).filter(|t| !t.is_empty()).max();
        let verdict = verdicts.get((n - 1) as usize);
        let seconds = match (start, end.and_then(epoch)) {
            (Some(s), Some(e)) => Value::from(round((e - s).max(0.0), 3)),
            _ => Value::Null,
        };
        let started = start.and_then(|s| chrono::DateTime::from_timestamp_millis((s * 1000.0).round() as i64)).map(|t| t.to_rfc3339_opts(chrono::SecondsFormat::Millis, true));
        let result = verdict.map_or("pending", |v| match text(v, "event") {
            "verification_passed" => "passed",
            "verification_failed" => "refused",
            _ => "inconclusive",
        });
        let reason = verdict.filter(|v| text(v, "event") != "verification_passed").map_or(Value::Null, |v| v["reason"].clone());
        json!({ "n": n, "started_at": started, "ended_at": end, "seconds": seconds, "tokens_in": sum(&rows, "tokens_in"), "tokens_out": sum(&rows, "tokens_out"),
            "tokens": sum(&rows, "tokens_in") + sum(&rows, "tokens_out"), "cost_usd": round(rows.iter().map(|u| real(u, "cost_usd")).sum(), 6), "result": result, "reason": reason })
    }).collect()
}

#[derive(Default, Clone, Copy)]
struct Total {
    tokens_in: i64,
    tokens_out: i64,
    cost: f64,
    missions: i64,
    attempts: i64,
}

fn total(id: &str, seen: &mut HashSet<String>, usage: &HashMap<String, Vec<Row>>, children: &HashMap<String, Vec<String>>) -> Total {
    seen.insert(id.to_string());
    let rows = usage.get(id).map(Vec::as_slice).unwrap_or_default();
    let mut numbers: Vec<i64> = rows.iter().map(|u| int(u, "attempt")).filter(|n| *n > 0).collect();
    numbers.sort_unstable();
    numbers.dedup();
    let mut t = Total { tokens_in: rows.iter().map(|u| int(u, "tokens_in")).sum(), tokens_out: rows.iter().map(|u| int(u, "tokens_out")).sum(), cost: rows.iter().map(|u| real(u, "cost_usd")).sum(), missions: 1, attempts: numbers.len() as i64 };
    for child in children.get(id).into_iter().flatten() {
        if !seen.contains(child) {
            let c = total(child, seen, usage, children);
            t.tokens_in += c.tokens_in;
            t.tokens_out += c.tokens_out;
            t.cost += c.cost;
            t.missions += c.missions;
            t.attempts += c.attempts;
        }
    }
    t
}

impl App {
    pub fn missions(&self) -> Result<Vec<Value>> {
        let rows = self.db.all("select id,project_id,parent_id,level,agent_name,executor,verifier,requester,task,status,created_at,ended_at,cost_usd,hours,rework_count,trigger,family from missions order by created_at desc", [])?;
        let mut usage: HashMap<String, Vec<Row>> = HashMap::new();
        for mut u in self.db.all("select mission_id,agent,model,tokens_in,tokens_out,tools,cost_usd,ts,attempt,step,ms from mission_usage order by id", [])? {
            let tools: Value = serde_json::from_str(text(&u, "tools")).unwrap_or_else(|_| json!({}));
            let (attempt, ms) = (int(&u, "attempt"), int(&u, "ms"));
            u.insert("tools".into(), tools);
            u.insert("attempt".into(), attempt.into());
            u.insert("ms".into(), ms.into());
            usage.entry(text(&u, "mission_id").to_string()).or_default().push(u);
        }
        let mut events: HashMap<String, Vec<Row>> = HashMap::new();
        for e in self.db.all("select mission_id,ts,event,by_agent,reason from mission_events order by id", [])? {
            events.entry(text(&e, "mission_id").to_string()).or_default().push(e);
        }
        let mut reviews: HashMap<String, Vec<Value>> = HashMap::new();
        for r in self.db.all("select mission,attempt,verdict,reason,ts,criteria from reviews order by id", [])? {
            let criteria: Value = serde_json::from_str(text(&r, "criteria")).unwrap_or_else(|_| json!([]));
            reviews.entry(text(&r, "mission").to_string()).or_default()
                .push(json!({ "attempt": r["attempt"], "verdict": r["verdict"], "reason": r["reason"], "ts": r["ts"], "criteria": criteria }));
        }
        let mut children: HashMap<String, Vec<String>> = HashMap::new();
        for m in &rows {
            if !text(m, "parent_id").is_empty() {
                children.entry(text(m, "parent_id").to_string()).or_default().push(text(m, "id").to_string());
            }
        }
        // Les Spaces où chaque mission a lu un fichier.
        let mut sources: HashMap<String, Vec<String>> = HashMap::new();
        for r in self.db.all("select distinct i.mission, a.space from inputs i join artefacts a on a.id=i.artefact order by a.space", [])? {
            sources.entry(text(&r, "mission").to_string()).or_default().push(text(&r, "space").to_string());
        }
        let at = now();
        Ok(rows.into_iter().take(300).map(|m| {
            let id = text(&m, "id").to_string();
            let ev = events.get(&id).map(Vec::as_slice).unwrap_or_default();
            let us = usage.get(&id).map(Vec::as_slice).unwrap_or_default();
            let touched: Vec<Value> = ev.iter().filter(|e| matches!(text(e, "event"), "wrote" | "read"))
                .map(|e| serde_json::from_str(text(e, "reason")).unwrap_or_else(|_| json!({ "path": e["reason"] }))).collect();
            let t = total(&id, &mut HashSet::new(), &usage, &children);
            let last = |name: &str| ev.iter().rev().find(|e| text(e, "event") == name).map_or(Value::Null, |e| e["ts"].clone());
            let created = text(&m, "created_at").to_string();
            let timeline: Vec<Value> = ev.iter().map(|e| {
                let reason = if matches!(text(e, "event"), "wrote" | "read") { Value::Null } else { text(e, "reason").chars().take(300).collect::<String>().into() };
                json!({ "ts": e["ts"], "event": e["event"], "by": e["by_agent"], "reason": reason, "since_start_s": gap(&created, text(e, "ts")) })
            }).collect();
            let ended = text(&m, "ended_at");
            let mut out = serde_json::Map::new();
            for k in ["id", "project_id", "parent_id", "level", "agent_name", "executor", "verifier", "requester", "status", "created_at", "ended_at", "cost_usd", "hours", "trigger", "family"] {
                out.insert(k.into(), m[k].clone());
            }
            out.insert("task".into(), demand(text(&m, "task")).into());
            out.insert("usage".into(), json!(us));
            out.insert("files".into(), touched.into());
            out.insert("sources".into(), json!(sources.get(&id).cloned().unwrap_or_default()));
            out.insert("attempts".into(), attempts(us, ev).into());
            out.insert("timeline".into(), timeline.into());
            out.insert("reviews".into(), reviews.get(&id).cloned().unwrap_or_default().into());
            let read: Vec<Value> = ev.iter().filter(|e| text(e, "event") == "skill").map(|e| json!({ "agent": e["by_agent"], "id": e["reason"] })).collect();
            out.insert("skills".into(), read.into());
            out.insert("seconds".into(), gap(&created, if ended.is_empty() { &at } else { ended }));
            out.insert("verified_at".into(), last("verification_passed"));
            out.insert("validated_at".into(), last("done"));
            out.insert("answers".into(), ev.iter().filter(|e| text(e, "event") == "answered").count().into());
            out.insert("total".into(), json!({ "tokens_in": t.tokens_in, "tokens_out": t.tokens_out, "cost_usd": round(t.cost, 6), "missions": t.missions, "attempts": t.attempts, "tokens": t.tokens_in + t.tokens_out }));
            Value::from(out)
        }).collect())
    }
}
