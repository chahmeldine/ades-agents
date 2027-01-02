//! La dictée sur l'ordinateur, comme OpenWhispr : Whisper (whisper.cpp, MIT), sans que la voix en sorte.
//! Le programme et le modèle s'installent la première fois que la personne parle ; versions figées, empreintes vérifiées.

use crate::error::{refused, Result};
use serde_json::{json, Value};
use sha2::{Digest, Sha256};
use std::{fs, io::{Cursor, Read, Write}, path::{Path, PathBuf}, process::{Command, Stdio}, sync::{LazyLock, Mutex}, time::{Duration, Instant}};

const PROGRAMS: &str = "https://github.com/ggml-org/whisper.cpp/releases/download/b5907/";
const PACKAGES: [(&str, &str, &str, &str); 4] = [
    ("windows", "x86_64", "whisper-bin-x64.zip", "ecca07b277d943e9b9f4712856a144b857271a6b333104e511e1988e80db582b"),
    ("windows", "aarch64", "whisper-bin-win-cpu-arm64.zip", "4e522946827dcbc517d3cd7ee8d6cfe760e8143076924ac8513622694aa3ccfd"),
    ("linux", "x86_64", "whisper-bin-ubuntu-x64.tar.gz", "a6199027fe5b4239c84171d2bca4c0ff44ec86a515494d5a39b237b212d429bd"),
    ("linux", "aarch64", "whisper-bin-ubuntu-arm64.tar.gz", "da2e86ac058e1db0281167355428665b82c0d92e4506d186a3894bec55ceefef"),
];
/// « small » : le plus petit modèle qui comprend bien le français (190 Mo).
const MODEL: (&str, &str) = ("https://huggingface.co/ggerganov/whisper.cpp/resolve/main/ggml-small-q5_1.bin", "ae85e4a935d7a567bd102fe55afc16bb595bdb618e11b2fc7591bc08120411bb");
const MODEL_SIZE: u64 = 190_085_487;
/// Les mots d'ADÈS, pour que le modèle les reconnaisse.
const WORDS: &str = "ADES SYSTEM, ONE, TWO, THREE, FOURTH, FIVE, SIX, Space, Vault, Store, widget.";

#[derive(Default)]
struct State {
    state: &'static str,
    percent: u8,
    error: String,
    folder: Option<PathBuf>,
}

static STATE: Mutex<State> = Mutex::new(State { state: "", percent: 0, error: String::new(), folder: None });

fn state() -> std::sync::MutexGuard<'static, State> {
    STATE.lock().unwrap_or_else(|e| e.into_inner())
}

fn package() -> Option<&'static (&'static str, &'static str, &'static str, &'static str)> {
    PACKAGES.iter().find(|p| p.0 == std::env::consts::OS && p.1 == std::env::consts::ARCH)
}

fn program(folder: &Path) -> PathBuf {
    folder.join(if cfg!(windows) { "whisper-cli.exe" } else { "whisper-cli" })
}

pub(crate) fn ready() -> bool {
    state().state == "pret"
}

pub(crate) fn status() -> Value {
    let s = state();
    let ready = s.state == "pret";
    json!({ "configured": ready, "local": ready, "wav": ready, "model": ready.then_some("Whisper small"), "host": null, "offer": package().is_some(), "state": s.state, "percent": s.percent, "error": s.error })
}

/// Déjà installée lors d'un lancement précédent : prête sans rien télécharger.
pub(crate) fn remember(data: &Path) {
    let folder = data.join("outils").join("dictee");
    if program(&folder).is_file() && folder.join("modele.bin").is_file() {
        let mut s = state();
        (s.state, s.percent, s.folder) = ("pret", 100, Some(folder));
    }
}

pub(crate) fn prepare(data: &Path) {
    let folder = data.join("outils").join("dictee");
    {
        let mut s = state();
        if s.state == "installe" || s.state == "pret" || package().is_none() {
            return;
        }
        (s.state, s.percent, s.error) = ("installe", 0, String::new());
    }
    std::thread::spawn(move || {
        let done = install(&folder);
        let mut s = state();
        match done {
            Ok(()) => (s.state, s.percent, s.folder) = ("pret", 100, Some(folder)),
            Err(e) => (s.state, s.error) = ("erreur", crate::tools::said(e)),
        }
    });
}

fn hex(hash: Sha256) -> String {
    hash.finalize().iter().map(|b| format!("{b:02x}")).collect()
}

fn install(folder: &Path) -> Result<()> {
    let (_, _, name, print) = package().ok_or_else(|| refused("La dictée locale n'existe pas encore pour ce système."))?;
    let offline = || refused("Installation de la dictée impossible : vérifie la connexion, puis réessaie.");
    fs::create_dir_all(folder)?;
    let client = reqwest::blocking::Client::builder().connect_timeout(Duration::from_secs(20)).timeout(Duration::from_secs(3600)).build().map_err(|_| offline())?;
    let get = |url: &str| client.get(url).header("user-agent", "ades").send().and_then(|r| r.error_for_status()).map_err(|_| offline());
    if !program(folder).is_file() {
        let mut bytes = Vec::new();
        get(&format!("{PROGRAMS}{name}"))?.take(60_000_000).read_to_end(&mut bytes).map_err(|_| offline())?;
        unpack(&bytes, print, name.ends_with(".zip"), folder)?;
    }
    let (target, part) = (folder.join("modele.bin"), folder.join("modele.part"));
    if target.is_file() {
        return Ok(());
    }
    // Une connexion lente ou coupée reprend où elle en était, même après un redémarrage.
    let (mut hash, mut chunk, mut total) = (Sha256::new(), vec![0; 256 * 1024], 0u64);
    if let Ok(mut before) = fs::File::open(&part) {
        loop {
            let read = before.read(&mut chunk)?;
            if read == 0 {
                break;
            }
            hash.update(&chunk[..read]);
            total += read as u64;
        }
    }
    let mut reply = client.get(MODEL.0).header("user-agent", "ades").header("range", format!("bytes={total}-")).send().map_err(|_| offline())?;
    if reply.status().as_u16() != 206 {
        (hash, total) = (Sha256::new(), 0);
        if !reply.status().is_success() {
            reply = get(MODEL.0)?;
        }
    }
    let mut file = fs::OpenOptions::new().create(true).write(true).truncate(total == 0).append(total > 0).open(&part)?;
    loop {
        let read = reply.read(&mut chunk).map_err(|_| offline())?;
        if read == 0 {
            break;
        }
        total += read as u64;
        if total > MODEL_SIZE {
            break;
        }
        hash.update(&chunk[..read]);
        file.write_all(&chunk[..read])?;
        state().percent = (total * 99 / MODEL_SIZE) as u8;
    }
    file.flush()?;
    drop(file);
    if total < MODEL_SIZE {
        return Err(offline());
    }
    if total != MODEL_SIZE || hex(hash) != MODEL.1 {
        let _ = fs::remove_file(&part);
        return Err(refused("Le modèle de dictée reçu n'est pas celui attendu : rien n'est installé."));
    }
    fs::rename(part, target)?;
    Ok(())
}

/// Sort le programme et ses bibliothèques, à plat, seulement si l'archive est celle attendue. Le programme est écrit en dernier.
fn unpack(bytes: &[u8], print: &str, zipped: bool, folder: &Path) -> Result<()> {
    let mut hash = Sha256::new();
    hash.update(bytes);
    if hex(hash) != print {
        return Err(refused("Le programme de dictée reçu n'est pas celui attendu : rien n'est installé."));
    }
    let broken = || refused("Archive de la dictée illisible.");
    let useful = |name: &str| name.starts_with("whisper-cli") || ((name.starts_with("ggml") || name.starts_with("whisper")) && name.ends_with(".dll")) || ((name.starts_with("libggml") || name.starts_with("libwhisper")) && name.contains(".so"));
    let mut files: Vec<(String, Vec<u8>)> = Vec::new();
    if zipped {
        let mut zip = zip::ZipArchive::new(Cursor::new(bytes)).map_err(|_| broken())?;
        for i in 0..zip.len() {
            let mut f = zip.by_index(i).map_err(|_| broken())?;
            let name = f.name().map_err(|_| broken())?.rsplit('/').next().unwrap_or_default().to_string();
            if useful(&name) {
                let mut content = Vec::new();
                f.read_to_end(&mut content).map_err(|_| broken())?;
                files.push((name, content));
            }
        }
    } else {
        let mut links = Vec::new();
        for entry in tar::Archive::new(flate2::read::GzDecoder::new(bytes)).entries().map_err(|_| broken())? {
            let mut entry = entry.map_err(|_| broken())?;
            let name = entry.path().map_err(|_| broken())?.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default();
            if !useful(&name) {
                continue;
            }
            if let Ok(Some(to)) = entry.link_name() {
                links.push((name, to.to_string_lossy().into_owned()));
                continue;
            }
            let mut content = Vec::new();
            entry.read_to_end(&mut content).map_err(|_| broken())?;
            files.push((name, content));
        }
        // Les liens de l'archive deviennent des copies ; un lien peut mener à un autre.
        for _ in 0..3 {
            for (name, to) in &links {
                if !files.iter().any(|f| f.0 == *name) {
                    if let Some(content) = files.iter().find(|f| f.0 == *to).map(|f| f.1.clone()) {
                        files.push((name.clone(), content));
                    }
                }
            }
        }
    }
    files.sort_by_key(|f| f.0.starts_with("whisper-cli"));
    if !files.last().is_some_and(|f| f.0.starts_with("whisper-cli")) {
        return Err(broken());
    }
    fs::create_dir_all(folder)?;
    for (name, content) in files {
        let path = folder.join(name);
        fs::write(&path, content)?;
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            fs::set_permissions(&path, fs::Permissions::from_mode(0o755))?;
        }
    }
    Ok(())
}

/// Du son (WAV 16 kHz) au texte. Le fichier de son est effacé aussitôt.
pub(crate) fn transcribe(wav: &[u8]) -> Result<String> {
    if wav.len() < 1000 || !wav.starts_with(b"RIFF") {
        return Err(refused("Son illisible"));
    }
    let folder = state().folder.clone().ok_or_else(|| refused("La dictée n'est pas installée"))?;
    let sound = folder.join(format!("voix-{}.wav", crate::db::uid()));
    fs::write(&sound, wav)?;
    let heard = run(&folder, &sound, wav.len() as f64 / 32_000.0);
    let _ = fs::remove_file(&sound);
    Ok(tidy(&heard?))
}

fn run(folder: &Path, sound: &Path, seconds: f64) -> Result<String> {
    let threads = std::thread::available_parallelism().map_or(4, |n| n.get() / 2).clamp(2, 8).to_string();
    let mut command = Command::new(program(folder));
    command.current_dir(folder).arg("-m").arg(folder.join("modele.bin")).arg("-f").arg(sound).args(["-l", "fr", "-nt", "-np", "-t", &threads, "--prompt", WORDS]);
    if seconds < 25.0 {
        // Une phrase courte n'a pas besoin de la fenêtre de 30 secondes : deux fois plus rapide.
        command.args(["-ac", &((seconds * 50.0) as u32 + 64).clamp(768, 1500).to_string()]);
    }
    #[cfg(unix)]
    command.env("LD_LIBRARY_PATH", folder);
    #[cfg(windows)]
    std::os::windows::process::CommandExt::creation_flags(&mut command, 0x0800_0000);
    let mut child = command.stdin(Stdio::null()).stdout(Stdio::piped()).stderr(Stdio::null()).spawn().map_err(|_| refused("La dictée ne démarre pas sur cet ordinateur"))?;
    let mut out = child.stdout.take().expect("sortie demandée");
    let reader = std::thread::spawn(move || { let mut text = Vec::new(); let _ = out.read_to_end(&mut text); String::from_utf8_lossy(&text).into_owned() });
    let (start, limit) = (Instant::now(), Duration::from_secs(60 + seconds as u64 * 2));
    let status = loop {
        if let Some(status) = child.try_wait()? {
            break status;
        }
        if start.elapsed() > limit {
            let _ = child.kill();
            let _ = child.wait();
            return Err(refused("La dictée a pris trop de temps"));
        }
        std::thread::sleep(Duration::from_millis(20));
    };
    let text = reader.join().unwrap_or_default();
    if !status.success() {
        return Err(refused("La dictée n'a pas compris ce son"));
    }
    Ok(text)
}

/// Retire ce que personne n'a dit (bruits, hésitations, phrases inventées sur un silence) et rend leur nom aux agents.
pub(crate) fn tidy(text: &str) -> String {
    use regex::Regex;
    static RULES: LazyLock<Vec<(Regex, &str)>> = LazyLock::new(|| [
        (r"\[[^\]]*\]|\([^)]*\)|\*[^*]*\*", ""),
        (r"(?i)^\W*(sous-titr(es|age) (réalisés?|faits?|par)\b|merci d'avoir regardé).*$", ""),
        (r"(?i)(^|[\s,.])(?:euh+|heu+|hum+)\b[\s,.]*", "$1"),
        (r"(?i)^\s*e[,.]\s+", ""),
        (r"(?i)\b(à|dis à|demande à|avec|voir) (?:tout|tou|toux|tu|two)( d'| de |[,.!?]|$)", "$1 TWO$2"),
        (r"(?i)\b(à|avec|voir) (?:tri|trie|tris|tree|three|free)\b", "$1 THREE"),
        (r"(?i)\b(à|avec|voir) (?:one|wan|ouane)\b", "$1 ONE"),
        (r"(?i)\b(?:hadès|hades|adès|ades)\b", "ADES SYSTEM"),
        (r"\s+", " "),
    ].into_iter().map(|(r, to)| (Regex::new(r).expect("expression fixe"), to)).collect());
    let mut out = text.to_string();
    for (rule, to) in RULES.iter() {
        out = rule.replace_all(&out, *to).into_owned();
    }
    let out = out.trim();
    let mut letters = out.chars();
    letters.next().map(|c| c.to_uppercase().collect::<String>() + letters.as_str()).unwrap_or_default()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn la_dictee_rend_leur_nom_aux_agents() {
        assert_eq!(tidy(" E. demande à tout d'ouvrir le space coding, puis dit à tri de vérifier le site.\n"), "Demande à TWO d'ouvrir le space coding, puis dit à THREE de vérifier le site.");
        assert_eq!(tidy("Euh, je pense à tout le monde, heu, demain."), "Je pense à tout le monde, demain.");
        assert_eq!(tidy("[Musique]"), "");
        assert_eq!(tidy("Sous-titres réalisés par la communauté d'Amara.org"), "");
    }

    #[test]
    fn seule_l_archive_attendue_s_installe() {
        let mut zip = zip::ZipWriter::new(Cursor::new(Vec::new()));
        for name in ["Release/whisper-cli.exe", "Release/ggml.dll", "Release/SDL2.dll"] {
            zip.start_file(name, zip::write::SimpleFileOptions::default()).unwrap();
            zip.write_all(b"x").unwrap();
        }
        let bytes = zip.finish().unwrap().into_inner();
        let folder = std::env::temp_dir().join(format!("ades-dictee-{}", crate::db::uid()));
        assert!(unpack(&bytes, &"0".repeat(64), true, &folder).is_err() && !folder.exists());
        let mut hash = Sha256::new();
        hash.update(&bytes);
        unpack(&bytes, &hex(hash), true, &folder).unwrap();
        assert!(folder.join("whisper-cli.exe").is_file() && folder.join("ggml.dll").is_file() && !folder.join("SDL2.dll").exists());
        let _ = fs::remove_dir_all(folder);
    }
}
