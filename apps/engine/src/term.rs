//! Le terminal d'un Space : réservé à la personne, aucun agent n'y a accès. Portage de `human.py`.
//! Les commandes tournent sur la machine, avec un environnement réduit, sans aucun secret.

use crate::error::{refused, Result};
use regex::Regex;
use serde_json::{json, Value};
use std::{collections::HashMap, io::Read, path::{Path, PathBuf}, process::{Command, Stdio}, sync::{Arc, LazyLock, Mutex}};

const ENV: [&str; 15] = ["PATH", "Path", "PATHEXT", "SystemRoot", "SystemDrive", "ComSpec", "TEMP", "TMP", "APPDATA", "LOCALAPPDATA", "USERPROFILE", "HOME", "ProgramFiles", "ProgramData", "LANG"];

#[derive(Default)]
struct Term {
    cwd: PathBuf,
    output: String,
    pid: Option<u32>,
}

type Shared = Arc<Mutex<Term>>;

static TERMS: LazyLock<Mutex<HashMap<String, Shared>>> = LazyLock::new(Mutex::default);

fn lock<T>(m: &Mutex<T>) -> std::sync::MutexGuard<'_, T> {
    m.lock().unwrap_or_else(|e| e.into_inner())
}

fn add(t: &mut Term, text: &str) {
    let ansi = Regex::new(r"\x1b\[[0-9;?]*[A-Za-z]").expect("expression fixe");
    t.output.push_str(&ansi.replace_all(text, ""));
    let extra = t.output.chars().count().saturating_sub(100_000);
    if extra > 0 {
        t.output = t.output.chars().skip(extra).collect();
    }
}

fn term(key: &str, root: &Path) -> Shared {
    let mut terms = lock(&TERMS);
    let held = terms.entry(key.into()).or_default().clone();
    let mut t = lock(&held);
    if !t.cwd.starts_with(root) {
        *t = Term { cwd: root.into(), ..Term::default() };
    }
    drop(t);
    held
}

fn root_of(folder: &Path) -> Result<PathBuf> {
    Ok(dunce::canonicalize(folder)?)
}

pub fn state(key: &str, folder: &Path) -> Result<Value> {
    let root = root_of(folder)?;
    let held = term(key, &root);
    let t = lock(&held);
    Ok(json!({ "output": t.output, "running": t.pid.is_some(), "cwd": crate::files::relative(&root, &t.cwd) }))
}

pub fn exec(key: &str, folder: &Path, command: &str) -> Result<()> {
    let root = root_of(folder)?;
    let held = term(key, &root);
    let mut t = lock(&held);
    if t.pid.is_some() {
        return Err(refused("Une commande tourne déjà : arrête-la d'abord"));
    }
    add(&mut t, &format!("\n> {command}\n"));
    if command == "clear" || command == "cls" {
        t.output.clear();
        return Ok(());
    }
    if let Some(m) = Regex::new(r"^cd(?:\s+(.*))?$").expect("expression fixe").captures(command.trim()) {
        let wanted = m.get(1).map_or("", |w| w.as_str()).trim_matches(['"', '\'']);
        match dunce::canonicalize(if wanted.is_empty() { root.clone() } else { t.cwd.join(wanted) }) {
            Ok(target) if target.starts_with(&root) && target.is_dir() => t.cwd = target,
            _ => add(&mut t, "Dossier introuvable dans ce Space\n"),
        }
        return Ok(());
    }
    // Une sandbox demandée mais pas encore portée : jamais de repli sur la machine.
    if std::env::var("ADES_SANDBOX_KEY").is_ok_and(|v| !v.is_empty()) {
        add(&mut t, "La sandbox Tartaros n'est pas encore disponible dans cette version : rien n'a été lancé.\n");
        return Ok(());
    }
    let mut process = if cfg!(windows) {
        let mut c = Command::new("powershell.exe");
        c.args(["-NoProfile", "-NonInteractive", "-Command", &format!("[Console]::OutputEncoding=[Text.Encoding]::UTF8; {command}")]);
        c
    } else {
        let mut c = Command::new("/bin/sh");
        c.args(["-c", &format!("exec 2>&1\n{command}")]);
        c
    };
    process.current_dir(&t.cwd).env_clear().stdin(Stdio::null()).stdout(Stdio::piped()).stderr(Stdio::piped());
    for name in ENV {
        if let Some(value) = std::env::var_os(name) {
            process.env(name, value);
        }
    }
    #[cfg(windows)]
    std::os::windows::process::CommandExt::creation_flags(&mut process, 0x0800_0000);
    #[cfg(unix)]
    std::os::unix::process::CommandExt::process_group(&mut process, 0);
    let mut child = process.spawn()?;
    t.pid = Some(child.id());
    drop(t);
    let pump = |mut from: Box<dyn Read + Send>, to: Shared| std::thread::spawn(move || {
        let mut chunk = [0u8; 4096];
        while let Ok(n) = from.read(&mut chunk) {
            if n == 0 {
                break;
            }
            add(&mut lock(&to), &String::from_utf8_lossy(&chunk[..n]));
        }
    });
    let readers = [child.stdout.take().map(|o| pump(Box::new(o), held.clone())), child.stderr.take().map(|o| pump(Box::new(o), held.clone()))];
    std::thread::spawn(move || {
        for reader in readers.into_iter().flatten() {
            let _ = reader.join();
        }
        let code = child.wait().ok().and_then(|s| s.code());
        let mut t = lock(&held);
        if code != Some(0) {
            add(&mut t, &format!("(code {})\n", code.map_or_else(|| "-9".into(), |c| c.to_string())));
        }
        t.pid = None;
    });
    Ok(())
}

/// Arrête la commande et tout ce qu'elle a lancé.
pub fn stop(key: &str) {
    let Some(held) = lock(&TERMS).get(key).cloned() else { return };
    let Some(pid) = lock(&held).pid else { return };
    let mut kill = if cfg!(windows) {
        let mut c = Command::new("taskkill");
        c.args(["/pid", &pid.to_string(), "/T", "/F"]);
        c
    } else {
        let mut c = Command::new("kill");
        c.args(["-9", "--", &format!("-{pid}")]);
        c
    };
    let _ = kill.stdout(Stdio::null()).stderr(Stdio::null()).status();
}
