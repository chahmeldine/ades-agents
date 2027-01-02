//! Importer des mails déjà sur l'ordinateur : les dossiers de Thunderbird, ou un fichier « .eml » / « .mbox ».
//! On lit les fichiers de mails de Thunderbird, jamais ses mots de passe, et rien n'y est modifié.
//! Seul un geste de la personne à l'écran le demande ; elle choisit les dossiers.

use crate::{db::text, error::{refused, Result}, mail, App};
use base64::Engine as _;
use serde_json::{json, Value};
use std::{collections::HashMap, io::{Read, Seek, SeekFrom}, path::{Path, PathBuf}};

/// Les derniers mails de chaque dossier.
const LAST: usize = 200;
/// Un dossier peut peser plusieurs Go : on n'en lit que la fin.
const TAIL: u64 = 96_000_000;
const SKIP: [&str; 9] = ["trash", "junk", "drafts", "templates", "unsent messages", "corbeille", "spam", "indésirables", "brouillons"];

fn root() -> Option<PathBuf> {
    if let Some(forced) = std::env::var_os("ADES_THUNDERBIRD") {
        return Some(forced.into());
    }
    let home = PathBuf::from(std::env::var_os("HOME").or_else(|| std::env::var_os("USERPROFILE"))?);
    let places: &[&str] = if cfg!(windows) {
        &["AppData/Roaming/Thunderbird/Profiles"]
    } else if cfg!(target_os = "macos") {
        &["Library/Thunderbird/Profiles"]
    } else {
        &[".thunderbird", "snap/thunderbird/common/.thunderbird", ".var/app/org.mozilla.Thunderbird/.thunderbird"]
    };
    places.iter().map(|p| home.join(p)).find(|p| p.is_dir())
}

/// Les noms IMAP sont en UTF-7 modifié : « envoy&AOk-s » se lit « envoyés ».
fn readable(name: &str) -> String {
    static CODE: std::sync::LazyLock<regex::Regex> = std::sync::LazyLock::new(|| regex::Regex::new(r"&([A-Za-z0-9+,]*)-").expect("expression fixe"));
    CODE.replace_all(name, |c: &regex::Captures| {
        if c[1].is_empty() {
            return "&".to_string();
        }
        let bytes = base64::engine::general_purpose::STANDARD_NO_PAD.decode(c[1].replace(',', "/")).or_else(|_| base64::engine::GeneralPurpose::new(&base64::alphabet::STANDARD, base64::engine::GeneralPurposeConfig::new().with_decode_allow_trailing_bits(true).with_decode_padding_mode(base64::engine::DecodePaddingMode::Indifferent)).decode(c[1].replace(',', "/")));
        bytes.map(|b| String::from_utf16_lossy(&b.as_chunks::<2>().0.iter().map(|p| u16::from_be_bytes(*p)).collect::<Vec<_>>())).unwrap_or_else(|_| c[0].to_string())
    }).into_owned()
}

fn is_sent(name: &str) -> bool {
    let n = name.to_lowercase();
    n.starts_with("sent") || n.contains("envoyé")
}

/// L'adresse de chaque compte, d'après les réglages du profil : dossier du compte -> identifiant.
fn accounts(profile: &Path) -> HashMap<String, String> {
    static PREF: std::sync::LazyLock<regex::Regex> = std::sync::LazyLock::new(|| regex::Regex::new(r#"user_pref\("mail\.server\.(server\d+)\.(directory-rel|userName)", "([^"]*)"\);"#).expect("expression fixe"));
    let prefs = std::fs::read_to_string(profile.join("prefs.js")).unwrap_or_default();
    let (mut folders, mut users) = (HashMap::new(), HashMap::new());
    for c in PREF.captures_iter(&prefs) {
        if &c[2] == "userName" { users.insert(c[1].to_string(), c[3].to_string()); } else { folders.insert(c[1].to_string(), c[3].trim_start_matches("[ProfD]").to_string()); }
    }
    folders.into_iter().filter_map(|(server, folder)| Some((folder, users.get(&server)?.clone()))).collect()
}

struct Folder {
    id: String,
    account: String,
    name: String,
    path: PathBuf,
    size: u64,
}

fn walk(dir: &Path, prefix: &str, out: &mut Vec<(String, PathBuf, u64)>, depth: usize) {
    for entry in std::fs::read_dir(dir).into_iter().flatten().flatten() {
        let (path, file) = (entry.path(), entry.file_name().to_string_lossy().into_owned());
        let Ok(kind) = entry.file_type() else { continue };
        if kind.is_dir() && depth < 6 {
            if let Some(name) = file.strip_suffix(".sbd") {
                let name = readable(name);
                walk(&path, &if name.starts_with('[') { prefix.to_string() } else { format!("{prefix}{name} / ") }, out, depth + 1);
            }
        } else if kind.is_file() && dir.join(format!("{file}.msf")).is_file() {
            // Un dossier de mails a toujours son index « .msf » à côté de lui.
            let (name, size) = (readable(&file), entry.metadata().map_or(0, |m| m.len()));
            if size > 0 && !SKIP.contains(&name.to_lowercase().as_str()) {
                out.push((format!("{prefix}{}", match name.to_lowercase().as_str() { "inbox" => "Boîte de réception", "sent" => "Envoyés", "archives" => "Archives", _ => &name }), path, size));
            }
        }
    }
}

fn folders(root: &Path) -> Vec<Folder> {
    let mut out = Vec::new();
    for profile in std::fs::read_dir(root).into_iter().flatten().flatten().map(|e| e.path()).filter(|p| p.is_dir()) {
        let known = accounts(&profile);
        for kind in ["ImapMail", "Mail"] {
            for account in std::fs::read_dir(profile.join(kind)).into_iter().flatten().flatten().filter(|e| e.path().is_dir()) {
                let dir = account.file_name().to_string_lossy().into_owned();
                let label = known.get(&format!("{kind}/{dir}")).filter(|u| !u.is_empty() && *u != "nobody").cloned().unwrap_or_else(|| dir.clone());
                let mut found = Vec::new();
                walk(&account.path(), "", &mut found, 0);
                out.extend(found.into_iter().map(|(name, path, size)| Folder { id: path.strip_prefix(root).unwrap_or(&path).to_string_lossy().replace('\\', "/"), account: label.clone(), name, path, size }));
            }
        }
    }
    out.sort_by_key(|f| (f.account.clone(), f.name != "Boîte de réception", !is_sent(f.name.rsplit(" / ").next().unwrap_or("")), f.name.clone()));
    out
}

/// Découpe un fichier mbox. `cut` : on a pris la lecture en route, le premier morceau est incomplet.
fn split(bytes: &[u8], cut: bool) -> Vec<&[u8]> {
    let (mut starts, mut at) = (Vec::new(), 0);
    let mut blank = true;
    while at < bytes.len() {
        let end = bytes[at..].iter().position(|b| *b == b'\n').map_or(bytes.len(), |n| at + n + 1);
        let line = &bytes[at..end];
        if line.starts_with(b"From - ") || (blank && line.starts_with(b"From ")) {
            starts.push((at, end));
        }
        blank = line.iter().all(u8::is_ascii_whitespace);
        at = end;
    }
    if cut && starts.first().is_some_and(|s| s.0 == 0) {
        starts.remove(0);
    }
    starts.iter().enumerate().map(|(n, (_, body))| &bytes[*body..starts.get(n + 1).map_or(bytes.len(), |next| next.0)]).collect()
}

/// Thunderbird garde un message supprimé jusqu'au compactage : il est marqué, on le laisse.
fn deleted(message: &[u8]) -> bool {
    String::from_utf8_lossy(&message[..message.len().min(400)]).lines().find_map(|l| l.strip_prefix("X-Mozilla-Status: ").and_then(|v| u32::from_str_radix(v.trim(), 16).ok())).is_some_and(|s| s & 8 != 0)
}

impl App {
    /// Range des messages bruts dans le Space. Ceux qui y sont déjà restent seuls, et aucun ne déclenche d'automatisation.
    fn keep_mails(&self, project: &str, space: &str, messages: &[&[u8]], sent: bool) -> Result<usize> {
        let folder = self.files().space_dir(project, space)?;
        let dir = if sent { mail::SENT } else { mail::INBOX };
        let mut known: Vec<String> = std::fs::read_dir(folder.join(dir)).into_iter().flatten().flatten().map(|e| e.file_name().to_string_lossy().into_owned()).collect();
        let rules = self.db.all("select id from automations where project=? and space=?", [project, space])?;
        let mut added = 0;
        for raw in messages {
            let Some((name, content)) = mail::imported(raw, sent) else { continue };
            let mark = name.rsplit_once(" (").map_or(name.clone(), |(_, m)| format!("({m}"));
            if known.iter().any(|n| n.ends_with(&mark)) {
                continue;
            }
            let path = format!("{dir}/{name}");
            for rule in &rules {
                self.db.run("insert or ignore into automation_seen values(?,?)", [text(rule, "id"), &path])?;
            }
            self.files().save(&folder, &path, content.as_bytes())?;
            known.push(name);
            added += 1;
        }
        Ok(added)
    }

    pub(crate) fn thunderbird_folders(&self) -> Value {
        let list = root().map(|r| folders(&r)).unwrap_or_default();
        json!({ "folders": list.iter().map(|f| json!({ "id": f.id, "account": f.account, "name": f.name, "size": f.size })).collect::<Vec<_>>() })
    }

    pub(crate) fn thunderbird_import(&self, project: &str, space: &str, ids: &[String]) -> Result<Value> {
        let root = root().ok_or_else(|| refused("Thunderbird introuvable sur cet ordinateur."))?;
        let mut added = 0;
        // Seuls les dossiers de la liste : un identifiant ne mène jamais ailleurs.
        for f in folders(&root).iter().filter(|f| ids.contains(&f.id)) {
            let unreadable = || refused(format!("« {} » est illisible.", f.name));
            let mut file = std::fs::File::open(&f.path).map_err(|_| unreadable())?;
            let from = f.size.saturating_sub(TAIL);
            file.seek(SeekFrom::Start(from)).map_err(|_| unreadable())?;
            let mut bytes = Vec::new();
            file.take(TAIL + 1_000_000).read_to_end(&mut bytes).map_err(|_| unreadable())?;
            let all = split(&bytes, from > 0);
            let mut last: Vec<&[u8]> = all.into_iter().rev().filter(|m| !deleted(m)).take(LAST).collect();
            last.reverse();
            added += self.keep_mails(project, space, &last, is_sent(f.name.rsplit(" / ").next().unwrap_or("")))?;
        }
        Ok(json!({ "added": added }))
    }

    /// Un fichier choisi à l'écran : un message « .eml », ou un dossier entier « .mbox ».
    pub(crate) fn mail_file(&self, project: &str, space: &str, bytes: &[u8]) -> Result<Value> {
        let messages = if bytes.starts_with(b"From ") { split(bytes, false) } else { vec![bytes] };
        let skip = messages.len().saturating_sub(LAST);
        let added = self.keep_mails(project, space, &messages[skip..], false)?;
        Ok(json!({ "added": added }))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const BOX: &str = "From - Tue Dec 29 10:00:00 2026\r\nX-Mozilla-Status: 0001\r\nMessage-ID: <1@x>\r\nFrom: Lea <lea@exemple.example>\r\nTo: moi@exemple.example\r\nSubject: Devis\r\nDate: Tue, 29 Dec 2026 10:00:00 +0100\r\n\r\nBonjour,\r\n>From ici tout va bien.\r\n\r\nFrom - Tue Dec 29 11:00:00 2026\r\nX-Mozilla-Status: 0009\r\nMessage-ID: <2@x>\r\nFrom: a@b.example\r\nSubject: Jete\r\n\r\nx\r\n\r\nFrom - Wed Dec 30 11:00:00 2026\r\nX-Mozilla-Status: 0001\r\nMessage-ID: <3@x>\r\nFrom: Max <max@exemple.example>\r\nTo: Lea <lea@exemple.example>\r\nSubject: Suite\r\nDate: Wed, 30 Dec 2026 11:00:00 +0100\r\n\r\nVoici.\r\n";

    #[test]
    fn un_dossier_se_decoupe_sans_les_messages_supprimes() {
        let all = split(BOX.as_bytes(), false);
        assert_eq!((all.len(), all.iter().filter(|m| deleted(m)).count()), (3, 1));
        assert_eq!(split(&BOX.as_bytes()[10..], true).len(), 2);
        assert_eq!(readable("Messages envoy&AOk-s"), "Messages envoyés");
        assert_eq!(readable("A &- B"), "A & B");
    }

    #[test]
    fn un_import_ne_double_rien_et_ne_declenche_rien() {
        let d = std::env::temp_dir().join(format!("ades-tb-{}", crate::db::uid()));
        std::fs::create_dir_all(&d).unwrap();
        let app = App::new(d.clone(), d.join("workspace"), std::ffi::OsString::new()).unwrap();
        app.db.run("insert into automations(id,project,project_name,space,space_name,space_type,specs,trigger,filter,minutes,instruction,enabled,last_run) values('r1','p','P','mail','Mail','Communication','','mail','',5,'réponds',1,0)", []).unwrap();
        assert_eq!(app.mail_file("p", "mail", BOX.as_bytes()).unwrap()["added"], 3);
        assert_eq!(app.mail_file("p", "mail", BOX.as_bytes()).unwrap()["added"], 0);
        let seen = app.db.all("select path from automation_seen where rule='r1'", []).unwrap();
        assert_eq!(seen.len(), 3);
        let one = split(BOX.as_bytes(), false)[2];
        app.keep_mails("p", "mail", &[one], true).unwrap();
        let list = app.mail_list("p", "mail").unwrap();
        let sent = list["messages"].as_array().unwrap().iter().find(|m| m["folder"] == "Envoyés").unwrap().clone();
        assert_eq!((sent["who"].as_str(), sent["subject"].as_str(), sent["preview"].as_str()), (Some("lea@exemple.example"), Some("Suite"), Some("Voici.")));
    }

    #[test]
    fn les_dossiers_de_thunderbird_se_listent() {
        let root = std::env::temp_dir().join(format!("ades-tb-{}", crate::db::uid()));
        let account = root.join("abc.default/ImapMail/imap.exemple.example");
        std::fs::create_dir_all(account.join("[Gmail].sbd")).unwrap();
        for (name, body) in [("INBOX", BOX), ("INBOX.msf", "x"), ("Trash", BOX), ("Trash.msf", "x"), ("Vide", ""), ("Vide.msf", "x"), ("[Gmail].sbd/Messages envoy&AOk-s", BOX), ("[Gmail].sbd/Messages envoy&AOk-s.msf", "x"), ("filterlog.html", "x")] {
            std::fs::write(account.join(name), body).unwrap();
        }
        std::fs::write(root.join("abc.default/prefs.js"), "user_pref(\"mail.server.server1.directory-rel\", \"[ProfD]ImapMail/imap.exemple.example\");\nuser_pref(\"mail.server.server1.userName\", \"moi@exemple.example\");\n").unwrap();
        let got: Vec<(String, String)> = folders(&root).into_iter().map(|f| (f.account, f.name)).collect();
        let _ = std::fs::remove_dir_all(&root);
        assert_eq!(got, [("moi@exemple.example".to_string(), "Boîte de réception".to_string()), ("moi@exemple.example".to_string(), "Messages envoyés".to_string())]);
    }
}
