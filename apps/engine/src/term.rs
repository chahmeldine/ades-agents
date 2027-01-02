//! Le terminal d'un Space : réservé à la personne, aucun agent n'y a accès. Portage de `human.py`.
//! Les commandes tournent sur la machine, avec un environnement réduit, sans aucun secret.

use crate::error::{refused, Result};
use regex::Regex;
use serde_json::{json, Value};
use std::{collections::HashMap, io::Read, path::{Path, PathBuf}, process::{Command, Stdio}, sync::{atomic::{AtomicBool, Ordering}, Arc, LazyLock, Mutex}};

const ENV: [&str; 15] = ["PATH", "Path", "PATHEXT", "SystemRoot", "SystemDrive", "ComSpec", "TEMP", "TMP", "APPDATA", "LOCALAPPDATA", "USERPROFILE", "HOME", "ProgramFiles", "ProgramData", "LANG"];

#[derive(Default)]
struct Term {
    cwd: PathBuf,
    /// Déjà posé dans son dossier de départ.
    placed: bool,
    output: String,
    pid: Option<u32>,
    /// Une commande en sandbox : lever ce drapeau l'arrête.
    sandbox: Option<Arc<AtomicBool>>,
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

/// Un terminal neuf démarre dans ce dossier du Space ; un terminal déjà ouvert reste où il est.
pub fn start(key: &str, folder: &Path, from: &str) -> Result<()> {
    let root = root_of(folder)?;
    let held = term(key, &root);
    let mut t = lock(&held);
    if !from.is_empty() && !t.placed {
        if let Some(at) = dunce::canonicalize(crate::files::inside(folder, from)?).ok().filter(|at| at.starts_with(&root) && at.is_dir()) {
            t.cwd = at;
        }
    }
    t.placed = true;
    Ok(())
}

pub fn state(key: &str, folder: &Path) -> Result<Value> {
    let root = root_of(folder)?;
    let held = term(key, &root);
    let t = lock(&held);
    Ok(json!({ "output": t.output, "running": t.pid.is_some() || t.sandbox.is_some(), "cwd": crate::files::relative(&root, &t.cwd) }))
}

pub fn exec(key: &str, folder: &Path, command: &str) -> Result<()> {
    let root = root_of(folder)?;
    let held = term(key, &root);
    let mut t = lock(&held);
    if t.pid.is_some() || t.sandbox.is_some() {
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
    // Sandbox demandée : la commande y tourne, et jamais de repli sur la machine si elle échoue.
    if let Some(config) = crate::tartaros::Config::from_env() {
        add(&mut t, "[sandbox Tartaros]\n");
        let cancel = Arc::new(AtomicBool::new(false));
        t.sandbox = Some(cancel.clone());
        let cwd = crate::files::relative(&root, &t.cwd);
        drop(t);
        let command = command.to_string();
        std::thread::spawn(move || sandboxed(config, &root, &cwd, &command, &cancel, &held));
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

/// La même commande, dans une sandbox Tartaros ; les changements sont ensuite reportés dans le Space.
fn sandboxed(config: crate::tartaros::Config, root: &Path, cwd: &str, command: &str, cancel: &Arc<AtomicBool>, held: &Shared) {
    let done = crate::tartaros::run(&config, root, cwd, command, cancel, &mut |text| add(&mut lock(held), text));
    let message = match done {
        Ok(out) if !cancel.load(Ordering::SeqCst) => {
            let refused = crate::tartaros::apply(root, &out);
            let mut said = String::new();
            if !refused.is_empty() {
                said = format!("Non reporté dans le Space (changé entre-temps ou lien) : {}\n", refused.iter().take(20).cloned().collect::<Vec<_>>().join(", "));
            }
            match out.code {
                Some(0) | None => said,
                Some(code) => format!("{said}(code {code})\n"),
            }
        }
        _ if cancel.load(Ordering::SeqCst) => "Arrêté : rien n'a été reporté dans le Space\n".into(),
        Err(e) => format!("Sandbox Tartaros : {e}\n"),
        Ok(_) => String::new(),
    };
    let mut t = lock(held);
    add(&mut t, &message);
    t.sandbox = None;
}

/// Arrête la commande et tout ce qu'elle a lancé.
pub fn stop(key: &str) {
    let Some(held) = lock(&TERMS).get(key).cloned() else { return };
    if let Some(cancel) = &lock(&held).sandbox {
        cancel.store(true, Ordering::SeqCst);
        return;
    }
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
