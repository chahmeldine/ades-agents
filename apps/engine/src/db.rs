//! SQLite. Même fichier et même schéma que le moteur Python : les données existantes restent lisibles.

use crate::error::Result;
use rusqlite::{types::ValueRef, Connection, Params};
use serde_json::{Map, Value};
use std::{path::Path, sync::{Mutex, MutexGuard}};

const SCHEMA: &str = include_str!("schema.sql");

pub struct Db(Mutex<Connection>);

pub type Row = Map<String, Value>;

impl Db {
    pub fn open(data: &Path) -> Result<Db> {
        std::fs::create_dir_all(data)?;
        let conn = Connection::open(data.join("acrom.db"))?;
        conn.busy_timeout(std::time::Duration::from_secs(5))?;
        conn.execute_batch(SCHEMA)?;
        upgrade(&conn)?;
        Ok(Db(Mutex::new(conn)))
    }

    fn conn(&self) -> MutexGuard<'_, Connection> {
        self.0.lock().unwrap_or_else(|e| e.into_inner())
    }

    pub fn run(&self, sql: &str, params: impl Params) -> Result<()> {
        self.conn().execute(sql, params)?;
        Ok(())
    }

    pub fn all(&self, sql: &str, params: impl Params) -> Result<Vec<Row>> {
        let conn = self.conn();
        let mut statement = conn.prepare(sql)?;
        let names: Vec<String> = statement.column_names().map(str::to_string).collect();
        let mut rows = statement.query(params)?;
        let mut out = Vec::new();
        while let Some(row) = rows.next()? {
            let mut map = Row::new();
            for (i, name) in names.iter().enumerate() {
                let value = match row.get_ref(i)? {
                    ValueRef::Null => Value::Null,
                    ValueRef::Integer(n) => Value::from(n),
                    ValueRef::Real(x) => Value::from(x),
                    ValueRef::Text(t) => Value::from(String::from_utf8_lossy(t).into_owned()),
                    ValueRef::Blob(_) => Value::Null,
                };
                map.insert(name.clone(), value);
            }
            out.push(map);
        }
        Ok(out)
    }

    pub fn one(&self, sql: &str, params: impl Params) -> Result<Option<Row>> {
        Ok(self.all(sql, params)?.into_iter().next())
    }
}

/// Les colonnes ajoutées après coup : une base créée par une ancienne version doit les recevoir.
fn upgrade(conn: &Connection) -> Result<()> {
    let columns = |table: &str| -> Result<Vec<String>> {
        let mut s = conn.prepare(&format!("pragma table_info({table})"))?;
        let names = s.query_map([], |r| r.get::<_, String>("name"))?.collect::<std::result::Result<_, _>>()?;
        Ok(names)
    };
    let missions = columns("missions")?;
    for col in ["trigger", "family"] {
        if !missions.iter().any(|c| c == col) {
            conn.execute(&format!("alter table missions add column {col} text"), [])?;
        }
    }
    let usage = columns("mission_usage")?;
    for (col, kind) in [("ts", "text"), ("attempt", "integer default 0"), ("step", "text"), ("ms", "integer default 0")] {
        if !usage.iter().any(|c| c == col) {
            conn.execute(&format!("alter table mission_usage add column {col} {kind}"), [])?;
        }
    }
    if !columns("facts")?.iter().any(|c| c == "status") {
        for col in ["status text default 'en-cours'", "confirmed_by text", "proposal text", "proposal_by text", "note text"] {
            conn.execute(&format!("alter table facts add column {col}"), [])?;
        }
        conn.execute("update facts set status='stable', confirmed_by=author where human=1", [])?;
    }
    Ok(())
}

pub fn now() -> String {
    chrono::Utc::now().to_rfc3339_opts(chrono::SecondsFormat::Millis, true)
}

pub fn uid() -> String {
    let mut bytes = [0u8; 4];
    getrandom::fill(&mut bytes).expect("aléa du système indisponible");
    bytes.iter().map(|b| format!("{b:02x}")).collect()
}

/// Le texte d'une colonne ; vide si elle est nulle.
pub fn text<'a>(row: &'a Row, key: &str) -> &'a str {
    row.get(key).and_then(Value::as_str).unwrap_or_default()
}

pub fn int(row: &Row, key: &str) -> i64 {
    row.get(key).and_then(Value::as_i64).unwrap_or_default()
}
