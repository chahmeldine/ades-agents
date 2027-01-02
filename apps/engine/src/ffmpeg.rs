//! ffmpeg, pour le montage : s'il n'est pas sur la machine, ADÈS le télécharge au lancement, dans ses
//! propres données (aucun droit d'administrateur). La version est figée et son empreinte vérifiée.
//! Source : les paquets « imageio-ffmpeg » publiés sur PyPI.

use crate::error::{refused, Result};
use serde_json::{json, Value};
use sha2::{Digest, Sha256};
use std::{ffi::OsString, fs, io::{Read, Write}, path::{Path, PathBuf}, process::{Command, Stdio}, sync::Mutex, time::Duration};

const HOST: &str = "https://files.pythonhosted.org/packages/";

/// (système, processeur, chemin du paquet, empreinte SHA-256 du paquet).
const PACKAGES: [(&str, &str, &str, &str); 6] = [
    ("windows", "x86_64", "d9/07/73b19acba7237928a8199c5526d9370b842bf51db457c4cbe835d7d2b9cd/imageio_ffmpeg-0.8.2-py3-none-win_amd64.whl", "c5d528e1daa9c17c71d7a600c31e1a0983ca739a20dd014159b2b7431b0b1ea7"),
    ("windows", "aarch64", "7f/d3/577da0f5ad1f7baec1e7c2052bf6a837de4799b634754a36374348da0184/imageio_ffmpeg-0.8.2-py3-none-win_arm64.whl", "bfff5584740caa1e84375f53d3e7dc2dd12051d5c56e3bc3611c76c6e2300c76"),
    ("macos", "aarch64", "dc/4d/6dd3d55215c69761ffcdd5042ac761cc8b70f2777f363e0e7850336523d0/imageio_ffmpeg-0.8.2-py3-none-macosx_12_0_arm64.whl", "113f7c0b6ea4bbc67005ddb0d8b63ed27a35b01c13c79ea9c459442f627aa4f3"),
    ("macos", "x86_64", "9a/ba/3fec33193ac1ac28eb1a096d753955fa1db6cb09affc9eb935f3f6abbb2f/imageio_ffmpeg-0.8.2-py3-none-macosx_10_13_x86_64.whl", "f9cbd6416cf0238f0e94167d91b3326b22d4588eeae1fd788c2e7cac9fc0c7c5"),
    ("linux", "x86_64", "5d/14/3b70aad546d18016d41ab45f41046ea0ab857a9b353fdf12f3f07a7a6f15/imageio_ffmpeg-0.8.2-py3-none-manylinux_2_28_x86_64.whl", "4749aa8d7c46c0c194373e97d0dba0b8cee66cd1c4fcea84a91ac37d46f79dc1"),
    ("linux", "aarch64", "1f/bb/215ed2738b3bc7ecfd2021d6017fcecfdd596615ff2ee4316e04ddd34868/imageio_ffmpeg-0.8.2-py3-none-manylinux_2_28_aarch64.whl", "adc2265a001ea60b92b11898c01e47a4d1f3ff8443d7d5992c8e907dbfe8da92"),
];

#[derive(Default)]
struct State {
    /// Vide tant que rien n'a été demandé ; « installe », « pret » ou « erreur ».
    state: &'static str,
    percent: u8,
    error: String,
    path: Option<PathBuf>,
    folder: Option<PathBuf>,
}

static STATE: Mutex<State> = Mutex::new(State { state: "", percent: 0, error: String::new(), path: None, folder: None });

fn state() -> std::sync::MutexGuard<'static, State> {
    STATE.lock().unwrap_or_else(|e| e.into_inner())
}

/// Le programme à lancer : celui choisi par la personne, celui d'ADÈS, sinon celui de la machine.
pub(crate) fn program() -> OsString {
    std::env::var_os("ADES_FFMPEG").filter(|v| !v.is_empty()).or_else(|| state().path.clone().map(Into::into)).unwrap_or_else(|| "ffmpeg".into())
}

fn works(program: &OsString) -> bool {
    Command::new(program).arg("-version").stdin(Stdio::null()).stdout(Stdio::null()).stderr(Stdio::null()).status().is_ok_and(|s| s.success())
}

pub(crate) fn status() -> Value {
    let s = state();
    json!({ "state": s.state, "percent": s.percent, "error": s.error })
}

/// Au lancement d'ADÈS, et sur « Réessayer » : en arrière-plan, sans bloquer l'application.
pub(crate) fn prepare(data: &Path) {
    {
        let mut s = state();
        if s.state == "installe" || s.state == "pret" {
            return;
        }
        s.folder = Some(data.join("outils"));
        (s.state, s.percent, s.error) = ("installe", 0, String::new());
    }
    std::thread::spawn(install);
}

fn install() {
    let folder = state().folder.clone().unwrap_or_default();
    let target = folder.join(if cfg!(windows) { "ffmpeg.exe" } else { "ffmpeg" });
    let found = if works(&program()) {
        Ok(None)
    } else if works(&target.clone().into_os_string()) {
        Ok(Some(target))
    } else {
        download(&folder, &target).map(|()| Some(target))
    };
    let mut s = state();
    match found {
        Ok(path) => (s.state, s.percent, s.path) = ("pret", 100, path),
        Err(e) => (s.state, s.error) = ("erreur", crate::tools::said(e)),
    }
}

fn download(folder: &Path, target: &Path) -> Result<()> {
    let (_, _, path, print) = PACKAGES.iter().find(|p| p.0 == std::env::consts::OS && p.1 == std::env::consts::ARCH).ok_or_else(|| refused("Pas de ffmpeg prêt pour ce système : installe-le depuis ffmpeg.org."))?;
    let offline = || refused("Téléchargement de ffmpeg impossible : vérifie la connexion, puis réessaie.");
    let client = reqwest::blocking::Client::builder().connect_timeout(Duration::from_secs(20)).timeout(Duration::from_secs(1800)).build().map_err(|_| offline())?;
    let mut reply = client.get(format!("{HOST}{path}")).send().and_then(|r| r.error_for_status()).map_err(|_| offline())?;
    let total = reply.content_length().unwrap_or(70_000_000).max(1);
    let (mut bytes, mut chunk) = (Vec::new(), vec![0; 256 * 1024]);
    loop {
        let read = reply.read(&mut chunk).map_err(|_| offline())?;
        if read == 0 {
            break;
        }
        bytes.extend_from_slice(&chunk[..read]);
        if bytes.len() > 200_000_000 {
            return Err(offline());
        }
        state().percent = (bytes.len() as u64 * 95 / total).min(95) as u8;
    }
    unpack(&bytes, print, folder, target)
}

/// Sort ffmpeg du paquet, seulement si son empreinte est celle attendue.
fn unpack(bytes: &[u8], print: &str, folder: &Path, target: &Path) -> Result<()> {
    let got: String = Sha256::digest(bytes).iter().map(|b| format!("{b:02x}")).collect();
    if got != print {
        return Err(refused("Le paquet ffmpeg reçu n'est pas celui attendu : rien n'est installé."));
    }
    let broken = |_| refused("Paquet ffmpeg illisible.");
    let mut zip = zip::ZipArchive::new(std::io::Cursor::new(bytes)).map_err(broken)?;
    let name = (0..zip.len()).find_map(|i| zip.by_index(i).ok().and_then(|f| f.name().ok().filter(|n| n.starts_with("imageio_ffmpeg/binaries/ffmpeg-")).map(|n| n.to_string()))).ok_or_else(|| refused("Paquet ffmpeg illisible."))?;
    fs::create_dir_all(folder)?;
    let part = target.with_extension("part");
    let mut file = fs::File::create(&part)?;
    std::io::copy(&mut zip.by_name(&name).map_err(broken)?.take(400_000_000), &mut file)?;
    file.flush()?;
    drop(file);
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        fs::set_permissions(&part, fs::Permissions::from_mode(0o755))?;
    }
    fs::rename(part, target)?;
    Ok(())
}

pub(crate) fn installing() -> bool {
    state().state == "installe"
}

/// Un montage demandé pendant l'installation l'attend ; après un échec, on retente une fois.
pub(crate) fn wait() {
    let retry = {
        let s = state();
        s.state == "erreur"
    };
    if retry {
        let data = state().folder.as_ref().and_then(|f| f.parent().map(Path::to_path_buf));
        if let Some(data) = data {
            prepare(&data);
        }
    }
    let started = std::time::Instant::now();
    while state().state == "installe" && started.elapsed() < Duration::from_secs(900) {
        std::thread::sleep(Duration::from_millis(500));
    }
}

#[cfg(test)]
mod tests {
    use sha2::{Digest, Sha256};
    use std::io::Write;

    #[test]
    fn seul_un_paquet_a_la_bonne_empreinte_est_installe() {
        let mut zip = zip::ZipWriter::new(std::io::Cursor::new(Vec::new()));
        zip.start_file("imageio_ffmpeg/binaries/ffmpeg-essai", zip::write::SimpleFileOptions::default()).unwrap();
        zip.write_all(b"programme").unwrap();
        let bytes = zip.finish().unwrap().into_inner();
        let folder = std::env::temp_dir().join(format!("ades-ffmpeg-{}", crate::db::uid()));
        let target = folder.join("ffmpeg");
        assert!(super::unpack(&bytes, &"0".repeat(64), &folder, &target).is_err() && !target.exists());
        let print: String = Sha256::digest(&bytes).iter().map(|b| format!("{b:02x}")).collect();
        super::unpack(&bytes, &print, &folder, &target).unwrap();
        assert_eq!(std::fs::read(&target).unwrap(), b"programme");
        let _ = std::fs::remove_dir_all(folder);
        assert!(super::PACKAGES.iter().all(|p| p.3.len() == 64));
    }
}
