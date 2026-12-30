//! Les abonnements installés sur cette machine. On interroge l'outil officiel ; on ne lit ni ne stocke jamais ses jetons.
//! Seul son code de sortie est gardé : sa sortie peut contenir l'adresse de la personne.

use serde::Serialize;
use std::{env, ffi::OsString, path::PathBuf, process::Stdio, time::Duration};
use tokio::process::Command;

#[derive(Serialize, Debug, Clone, Copy, PartialEq)]
#[serde(rename_all = "snake_case")]
pub enum State {
    Connected,
    NotConnected,
    NotInstalled,
    /// Installé, mais l'outil n'offre pas de commande pour dire s'il est connecté.
    Unknown,
}

pub struct Tool {
    pub id: &'static str,
    pub name: &'static str,
    pub binary: &'static str,
    /// La commande de l'outil qui répond « suis-je connecté ? » par son code de sortie.
    pub status: Option<&'static [&'static str]>,
}

pub const TOOLS: [Tool; 3] = [
    Tool { id: "claude", name: "Claude Code", binary: "claude", status: Some(&["auth", "status"]) },
    Tool { id: "codex", name: "Codex", binary: "codex", status: Some(&["login", "status"]) },
    Tool { id: "antigravity", name: "Antigravity", binary: "agy", status: None },
];

#[derive(Serialize)]
pub struct Subscription {
    pub id: &'static str,
    pub name: &'static str,
    pub state: State,
}

/// Cherche un programme dans le PATH donné. Sous Windows, les outils installés par npm sont des `.cmd`.
pub fn find(binary: &str, path: &OsString) -> Option<PathBuf> {
    let names: Vec<String> = if cfg!(windows) {
        ["exe", "cmd", "bat"].iter().map(|e| format!("{binary}.{e}")).collect()
    } else {
        vec![binary.to_string()]
    };
    env::split_paths(path)
        .flat_map(|dir| names.iter().map(move |n| dir.join(n)))
        .find(|p| p.is_file())
}

pub async fn state_of(tool: &Tool, path: &OsString) -> State {
    let Some(program) = find(tool.binary, path) else { return State::NotInstalled };
    let Some(args) = tool.status else { return State::Unknown };
    let mut command = Command::new(program);
    #[cfg(windows)]
    command.creation_flags(0x0800_0000); // sans fenêtre noire qui clignote
    let run = command
        .args(args)
        .env("PATH", path)
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .kill_on_drop(true)
        .status();
    match tokio::time::timeout(Duration::from_secs(10), run).await {
        Ok(Ok(s)) if s.success() => State::Connected,
        Ok(Ok(_)) => State::NotConnected,
        _ => State::Unknown,
    }
}

pub async fn detect(path: &OsString) -> Vec<Subscription> {
    let mut out = Vec::new();
    for t in &TOOLS {
        out.push(Subscription { id: t.id, name: t.name, state: state_of(t, path).await });
    }
    out
}

/// Une application lancée par son icône n'hérite pas du PATH du terminal : on le redemande au shell.
pub fn user_path() -> OsString {
    let current = env::var_os("PATH").unwrap_or_default();
    if cfg!(windows) {
        return current;
    }
    let mut dirs: Vec<PathBuf> = Vec::new();
    let shell = env::var("SHELL").unwrap_or_else(|_| "/bin/sh".into());
    // Un shell mal réglé ne doit pas bloquer l'ouverture de l'application : 5 secondes, pas plus.
    let (send, receive) = std::sync::mpsc::channel();
    std::thread::spawn(move || {
        let out = std::process::Command::new(shell)
            .args(["-ilc", "printf '__ADES__%s__ADES__' \"$PATH\""])
            .stdin(Stdio::null())
            .stderr(Stdio::null())
            .output();
        let _ = send.send(out);
    });
    if let Ok(Ok(out)) = receive.recv_timeout(Duration::from_secs(5)) {
        if let Some(found) = String::from_utf8_lossy(&out.stdout).split("__ADES__").nth(1) {
            dirs.extend(env::split_paths(found));
        }
    }
    dirs.extend(env::split_paths(&current));
    if let Some(home) = env::var_os("HOME").map(PathBuf::from) {
        dirs.push(home.join(".local/bin"));
        dirs.push(home.join(".npm-global/bin"));
    }
    dirs.extend(["/opt/homebrew/bin", "/usr/local/bin"].map(PathBuf::from));
    let mut seen = std::collections::HashSet::new();
    dirs.retain(|d| seen.insert(d.clone()));
    env::join_paths(dirs).unwrap_or(current)
}
