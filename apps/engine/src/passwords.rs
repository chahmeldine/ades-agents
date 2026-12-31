//! « Importer mes mots de passe » : la personne choisit un navigateur, ses identifiants arrivent dans le Vault.
//! Aucune valeur ne revient à l'écran ni à un agent, et seul l'écran local peut le demander.
//! Linux et macOS : on lit la base du navigateur avec la clé que le système donne à la personne (sur macOS,
//! le trousseau lui demande son accord). Windows et Firefox : on ne contourne rien ; la personne exporte
//! elle-même, ADÈS importe le fichier puis le supprime.

use crate::{db::text, error::{refused, Result}, App};
use cbc::cipher::{block_padding::Pkcs7, BlockDecryptMut, KeyIvInit};
use serde_json::{json, Value};
use std::{path::{Path, PathBuf}, process::Command, time::{Duration, SystemTime}};

/// (identifiant, nom, dossier Linux, dossier macOS, dossier Windows, service du trousseau)
const CHROMIUM: [(&str, &str, &str, &str, &str, &str); 4] = [
    ("chrome", "Google Chrome", ".config/google-chrome", "Library/Application Support/Google/Chrome", "AppData/Local/Google/Chrome/User Data", "Chrome"),
    ("chromium", "Chromium", ".config/chromium", "Library/Application Support/Chromium", "AppData/Local/Chromium/User Data", "Chromium"),
    ("brave", "Brave", ".config/BraveSoftware/Brave-Browser", "Library/Application Support/BraveSoftware/Brave-Browser", "AppData/Local/BraveSoftware/Brave-Browser/User Data", "Brave"),
    ("edge", "Microsoft Edge", ".config/microsoft-edge", "Library/Application Support/Microsoft Edge", "AppData/Local/Microsoft/Edge/User Data", "Microsoft Edge"),
];
const FIREFOX: [&str; 3] = [".mozilla/firefox", "Library/Application Support/Firefox/Profiles", "AppData/Roaming/Mozilla/Firefox/Profiles"];

struct Login {
    url: String,
    user: String,
    password: String,
}

fn home() -> Option<PathBuf> {
    std::env::var_os("ADES_BROWSER_HOME").or_else(|| std::env::var_os("HOME")).or_else(|| std::env::var_os("USERPROFILE")).map(PathBuf::from)
}

fn databases(root: &Path) -> Vec<PathBuf> {
    let mut found: Vec<PathBuf> = std::fs::read_dir(root)
        .into_iter()
        .flatten()
        .flatten()
        .filter(|e| { let n = e.file_name().to_string_lossy().into_owned(); n == "Default" || n.starts_with("Profile ") })
        .map(|e| e.path().join("Login Data"))
        .filter(|p| p.is_file())
        .collect();
    found.sort();
    found
}

fn folder(home: &Path, linux: &str, mac: &str, windows: &str) -> PathBuf {
    home.join(if cfg!(target_os = "macos") { mac } else if cfg!(windows) { windows } else { linux })
}

/// Les navigateurs présents. `direct` : ADÈS sait les lire ; sinon l'import passe par le fichier exporté.
pub(crate) fn browsers() -> Vec<Value> {
    let Some(home) = home() else { return Vec::new() };
    let mut out: Vec<Value> = CHROMIUM
        .iter()
        .filter(|b| !databases(&folder(&home, b.2, b.3, b.4)).is_empty())
        .map(|b| json!({ "id": b.0, "name": b.1, "direct": !cfg!(windows) }))
        .collect();
    if folder(&home, FIREFOX[0], FIREFOX[1], FIREFOX[2]).is_dir() {
        out.push(json!({ "id": "firefox", "name": "Firefox", "direct": false }));
    }
    out
}

fn said(command: &str, args: &[&str]) -> Option<String> {
    let out = Command::new(command).args(args).output().ok().filter(|o| o.status.success())?;
    Some(String::from_utf8_lossy(&out.stdout).trim_end_matches('\n').to_string()).filter(|s| !s.is_empty())
}

fn key(password: &str, rounds: u32) -> [u8; 16] {
    let mut key = [0u8; 16];
    pbkdf2::pbkdf2_hmac::<sha1::Sha1>(password.as_bytes(), b"saltysalt", rounds, &mut key);
    key
}

/// Les clés possibles pour ce navigateur, selon le préfixe de la valeur chiffrée.
fn keys(id: &str, service: &str) -> Vec<(&'static [u8], [u8; 16])> {
    if cfg!(target_os = "macos") {
        let secret = said("security", &["find-generic-password", "-w", "-s", &format!("{service} Safe Storage")]);
        return secret.map(|s| vec![(b"v10".as_slice(), key(&s, 1003))]).unwrap_or_default();
    }
    let mut out = vec![(b"v10".as_slice(), key("peanuts", 1))];
    let application = if id == "edge" { "chromium" } else { id };
    if let Some(secret) = said("secret-tool", &["lookup", "application", application]) {
        out.push((b"v11".as_slice(), key(&secret, 1)));
    }
    out
}

fn open(value: &[u8], keys: &[(&[u8], [u8; 16])]) -> Option<String> {
    let (_, k) = keys.iter().find(|(prefix, _)| value.starts_with(prefix))?;
    let clear = cbc::Decryptor::<aes::Aes128>::new(k.into(), &[b' '; 16].into()).decrypt_padded_vec_mut::<Pkcs7>(&value[3..]).ok()?;
    String::from_utf8(clear).ok()
}

/// Rend les identifiants lisibles et le nombre de ceux qui ne le sont pas.
fn read(database: &Path, keys: &[(&[u8], [u8; 16])]) -> Result<(Vec<Login>, usize)> {
    // Le navigateur ouvert verrouille sa base : on en lit une copie, aussitôt effacée.
    let copy = std::env::temp_dir().join(format!("ades-{}", crate::db::uid()));
    std::fs::copy(database, &copy).map_err(|_| refused("Base du navigateur illisible."))?;
    let out = (|| -> rusqlite::Result<(Vec<Login>, usize)> {
        let db = rusqlite::Connection::open_with_flags(&copy, rusqlite::OpenFlags::SQLITE_OPEN_READ_ONLY)?;
        let mut query = db.prepare("select origin_url, username_value, password_value from logins where blacklisted_by_user = 0")?;
        let rows = query.query_map([], |r| Ok((r.get::<_, String>(0)?, r.get::<_, String>(1)?, r.get::<_, Vec<u8>>(2)?)))?;
        let (mut logins, mut unread) = (Vec::new(), 0);
        for row in rows {
            let (url, user, value) = row?;
            if url.is_empty() || user.is_empty() || value.is_empty() {
                continue;
            }
            match open(&value, keys) {
                Some(password) => logins.push(Login { url, user, password }),
                None => unread += 1,
            }
        }
        Ok((logins, unread))
    })();
    let _ = std::fs::remove_file(&copy);
    out.map_err(|_| refused("Base du navigateur illisible."))
}

fn parse_csv(text: &str) -> Option<Vec<Login>> {
    let mut reader = csv::ReaderBuilder::new().flexible(true).from_reader(text.trim_start_matches('\u{feff}').as_bytes());
    let names: Vec<String> = reader.headers().ok()?.iter().map(|h| h.trim().to_lowercase()).collect();
    let column = |wanted: &[&str]| names.iter().position(|n| wanted.contains(&n.as_str()));
    let (url, user, pass) = (column(&["url", "origin", "website"])?, column(&["username", "user"])?, column(&["password"])?);
    Some(
        reader
            .records()
            .flatten()
            .filter_map(|r| {
                let get = |i: usize| r.get(i).unwrap_or_default().to_string();
                Some(Login { url: get(url).trim().to_string(), user: get(user).trim().to_string(), password: get(pass) })
                    .filter(|l| !l.url.is_empty() && !l.user.is_empty() && !l.password.is_empty())
            })
            .collect(),
    )
}

/// Le fichier de mots de passe exporté dans les dernières minutes, dans les Téléchargements.
fn exported() -> Option<(PathBuf, Vec<Login>)> {
    let folders = match std::env::var_os("ADES_DOWNLOADS") {
        Some(d) => vec![PathBuf::from(d)],
        None => ["Downloads", "Téléchargements"].iter().filter_map(|d| home().map(|h| h.join(d))).collect(),
    };
    let mut files: Vec<(SystemTime, PathBuf)> = folders
        .iter()
        .flat_map(|d| std::fs::read_dir(d).into_iter().flatten().flatten())
        .filter(|e| e.path().extension().is_some_and(|x| x.eq_ignore_ascii_case("csv")))
        .filter_map(|e| Some((e.metadata().ok().filter(|m| m.is_file() && m.len() < 5_000_000)?.modified().ok()?, e.path())))
        .filter(|(at, _)| at.elapsed().map_or(true, |age| age < Duration::from_secs(900)))
        .collect();
    files.sort();
    files.into_iter().rev().find_map(|(_, path)| {
        let logins = parse_csv(&std::fs::read_to_string(&path).ok()?)?;
        Some((path, logins))
    })
}

fn key_name(url: &str) -> String {
    let host = reqwest::Url::parse(url).ok().and_then(|u| u.host_str().map(str::to_string)).unwrap_or_else(|| url.to_string());
    let name: String = host.trim_start_matches("www.").chars().map(|c| if c.is_ascii_alphanumeric() { c.to_ascii_uppercase() } else { '_' }).collect();
    format!("NAV_{}", name.trim_matches('_')).chars().take(56).collect()
}

impl App {
    fn keep(&self, logins: Vec<Login>) -> Result<usize> {
        let mut known: std::collections::HashMap<String, (String, String)> = self
            .db
            .all("select key,url,username from vault_logins where project = ''", [])?
            .iter()
            .map(|r| (text(r, "key").to_string(), (text(r, "url").to_string(), text(r, "username").to_string())))
            .collect();
        let vault = self.vault()?;
        let mut saved = 0;
        for l in logins {
            if l.password.len() > 4000 || l.url.len() > 300 || l.user.len() > 200 {
                continue;
            }
            let base = key_name(&l.url);
            let who = (l.url.clone(), l.user.clone());
            let Some(name) = (1..200).map(|n| if n == 1 { base.clone() } else { format!("{base}_{n}") }).find(|k| known.get(k).is_none_or(|w| *w == who)) else { continue };
            vault.put(&name, &l.password, None)?;
            let label: String = base.trim_start_matches("NAV_").to_lowercase().replace('_', ".");
            self.set_login("", &name, &label, &l.url, &l.user)?;
            known.insert(name, who);
            saved += 1;
        }
        self.forget_access();
        self.audit("Vault", &format!("{saved} mots de passe du navigateur importés"), true)?;
        Ok(saved)
    }

    /// Import direct d'un navigateur installé.
    pub(crate) fn import_browser(&self, id: &str) -> Result<Value> {
        let b = CHROMIUM.iter().find(|b| b.0 == id && !cfg!(windows)).ok_or_else(|| refused("Ce navigateur s'importe par son fichier exporté."))?;
        let home = home().ok_or_else(|| refused("Dossier personnel introuvable."))?;
        let keys = keys(b.0, b.5);
        let (mut logins, mut unread) = (Vec::new(), 0);
        for database in databases(&folder(&home, b.2, b.3, b.4)) {
            let (more, missed) = read(&database, &keys)?;
            logins.extend(more);
            unread += missed;
        }
        if logins.is_empty() && unread > 0 {
            return Err(refused("Le système n'a pas donné la clé de ce navigateur. Exporte le fichier de mots de passe à la place."));
        }
        let saved = self.keep(logins)?;
        Ok(json!({ "saved": saved, "unread": unread }))
    }

    /// Import du fichier que la personne vient d'exporter ; le fichier est supprimé ensuite.
    pub(crate) fn import_exported(&self) -> Result<Value> {
        let (path, logins) = exported().ok_or_else(|| refused("Aucun export récent dans Téléchargements. Exporte tes mots de passe en CSV, puis réessaie."))?;
        let saved = self.keep(logins)?;
        let deleted = std::fs::remove_file(&path).is_ok();
        Ok(json!({ "saved": saved, "unread": 0, "file": path.file_name().map(|n| n.to_string_lossy()), "deleted": deleted }))
    }
}

#[cfg(test)]
mod tests {
    use cbc::cipher::{block_padding::Pkcs7, BlockEncryptMut, KeyIvInit};

    #[test]
    fn la_base_d_un_navigateur_se_lit_et_un_export_se_reconnait() {
        let file = std::env::temp_dir().join(format!("ades-test-{}", crate::db::uid()));
        let key = super::key("peanuts", 1);
        let mut value = b"v10".to_vec();
        value.extend(cbc::Encryptor::<aes::Aes128>::new(&key.into(), &[b' '; 16].into()).encrypt_padded_vec_mut::<Pkcs7>(b"essai-123"));
        let db = rusqlite::Connection::open(&file).unwrap();
        db.execute_batch("create table logins(origin_url text, username_value text, password_value blob, blacklisted_by_user int)").unwrap();
        db.execute("insert into logins values('https://www.example.org/login','moi',?1,0)", [&value]).unwrap();
        db.execute("insert into logins values('https://autre.example','moi',x'76313100',0)", []).unwrap();
        drop(db);
        let (logins, unread) = super::read(&file, &[(b"v10".as_slice(), key)]).unwrap();
        let _ = std::fs::remove_file(&file);
        assert_eq!((logins.len(), logins[0].password.as_str(), unread), (1, "essai-123", 1));
        assert_eq!(super::key_name(&logins[0].url), "NAV_EXAMPLE_ORG");
        assert_eq!(super::parse_csv("name,url,username,password\nx,https://a.fr,me,p\n").unwrap().len(), 1);
        assert!(super::parse_csv("date,montant\n1,2\n").is_none());
    }
}
