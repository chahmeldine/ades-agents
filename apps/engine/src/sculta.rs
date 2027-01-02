//! Sculta (MIT), pour fabriquer les modèles 3D : un script « nom.sculta » donne « nom.glb ». C'est un programme
//! à part, lancé sans accès aux fichiers ni aux variables de la machine. Sa version est figée et son empreinte
//! vérifiée ; il se télécharge dans les données d'ADÈS au premier modèle.
//! Source : https://github.com/wrong-nebula/sculta

use crate::{error::{refused, Result}, files, llm::Tool, tools::{arg, said}, App};
use serde_json::{json, Value};
use sha2::{Digest, Sha256};
use std::{fs, io::{Read, Write}, path::{Path, PathBuf}, process::{Command, Stdio}, sync::Mutex, time::{Duration, Instant}};

const HOST: &str = "https://github.com/wrong-nebula/sculta/releases/download/v0.6.0/";
const VERSION: &str = "0.6.0";
/// (système, processeur, archive, empreinte SHA-256 de l'archive).
const PACKAGES: [(&str, &str, &str, &str); 6] = [
    ("windows", "x86_64", "sculta-windows-x86_64.zip", "0467e5962d864999de5ab58f8b05f6f985e385308d80cd35a3e6652e7548efba"),
    // Windows sur ARM lance les programmes x86-64.
    ("windows", "aarch64", "sculta-windows-x86_64.zip", "0467e5962d864999de5ab58f8b05f6f985e385308d80cd35a3e6652e7548efba"),
    ("macos", "aarch64", "sculta-macos-aarch64.tar.gz", "11931dc683487fd4a494975b23c4d63b44dd5b50ab285766d333528525a4b148"),
    ("macos", "x86_64", "sculta-macos-x86_64.tar.gz", "d705177a11afb075b68c1b2735539dc9437a351119fc536683bd3f4341aebc1a"),
    ("linux", "x86_64", "sculta-linux-x86_64-musl.tar.gz", "60230f20dfc6f1474a45084d6529aa972d3f99ad74d78e13446e5ce0f9fa7345"),
    ("linux", "aarch64", "sculta-linux-aarch64-musl.tar.gz", "2edbd316c7a6b708b5ac2cd50cb06b39f0a119665d3c587fabc2d779fdab9ecf"),
];
const LIMIT: Duration = Duration::from_secs(120);
const SCRIPT_MAX: usize = 200_000;
const MODEL_MAX: u64 = 100_000_000;
/// Ce qu'on peut demander en plus du .glb.
const FORMATS: [&str; 5] = ["stl", "3mf", "step", "obj", "usdz"];
pub(crate) const TOPICS: [&str; 8] = ["patterns", "deform", "curves", "uv", "remesh", "scene", "stdlib", "limits"];

static INSTALL: Mutex<()> = Mutex::new(());

/// Le programme, téléchargé la première fois. Deux demandes en même temps ne le téléchargent qu'une fois.
fn program(data: &Path) -> Result<PathBuf> {
    if let Some(chosen) = std::env::var_os("ADES_SCULTA").filter(|v| !v.is_empty()) {
        return Ok(chosen.into());
    }
    let _one = INSTALL.lock().unwrap_or_else(|e| e.into_inner());
    let folder = data.join("outils");
    let target = folder.join(if cfg!(windows) { format!("sculta-{VERSION}.exe") } else { format!("sculta-{VERSION}") });
    if target.is_file() {
        return Ok(target);
    }
    let (_, _, name, print) = PACKAGES.iter().find(|p| p.0 == std::env::consts::OS && p.1 == std::env::consts::ARCH).ok_or_else(|| refused("Sculta n'existe pas pour ce système."))?;
    let offline = |_| refused("Téléchargement de Sculta impossible : vérifie la connexion, puis réessaie.");
    let client = reqwest::blocking::Client::builder().connect_timeout(Duration::from_secs(20)).timeout(Duration::from_secs(300)).build().map_err(offline)?;
    let reply = client.get(format!("{HOST}{name}")).header("user-agent", "ades").send().and_then(|r| r.error_for_status()).map_err(offline)?;
    let mut bytes = Vec::new();
    reply.take(50_000_000).read_to_end(&mut bytes).map_err(|_| refused("Téléchargement de Sculta interrompu : réessaie."))?;
    unpack(&bytes, print, name.ends_with(".zip"), &folder, &target)?;
    Ok(target)
}

/// Sort le programme de l'archive, seulement si son empreinte est celle attendue.
fn unpack(bytes: &[u8], print: &str, zipped: bool, folder: &Path, target: &Path) -> Result<()> {
    let got: String = Sha256::digest(bytes).iter().map(|b| format!("{b:02x}")).collect();
    if got != print {
        return Err(refused("L'archive de Sculta reçue n'est pas celle attendue : rien n'est installé."));
    }
    let broken = || refused("Archive de Sculta illisible.");
    let mut program = Vec::new();
    if zipped {
        let mut zip = zip::ZipArchive::new(std::io::Cursor::new(bytes)).map_err(|_| broken())?;
        zip.by_name("sculta.exe").map_err(|_| broken())?.take(60_000_000).read_to_end(&mut program).map_err(|_| broken())?;
    } else {
        for entry in tar::Archive::new(flate2::read::GzDecoder::new(bytes)).entries().map_err(|_| broken())? {
            let entry = entry.map_err(|_| broken())?;
            if entry.path().is_ok_and(|p| p.file_name().is_some_and(|n| n == "sculta")) {
                entry.take(60_000_000).read_to_end(&mut program).map_err(|_| broken())?;
                break;
            }
        }
    }
    if program.is_empty() {
        return Err(broken());
    }
    fs::create_dir_all(folder)?;
    let part = target.with_extension("part");
    fs::write(&part, program)?;
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        fs::set_permissions(&part, fs::Permissions::from_mode(0o755))?;
    }
    fs::rename(part, target)?;
    Ok(())
}

/// Lance Sculta dans un dossier vide, sans les variables de la machine. Rend (réussi, ce qu'il dit).
fn launch(program: &Path, dir: &Path, args: &[&str], script: &str) -> Result<(bool, String)> {
    let mut command = Command::new(program);
    command.args(args).current_dir(dir).env_clear().stdin(Stdio::piped()).stdout(Stdio::piped()).stderr(Stdio::piped());
    if let Some(root) = std::env::var_os("SYSTEMROOT") {
        command.env("SYSTEMROOT", root); // Windows en a besoin pour démarrer un programme
    }
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        command.creation_flags(0x0800_0000); // pas de fenêtre noire
    }
    let mut child = command.spawn().map_err(|_| refused("Sculta ne démarre pas."))?;
    let (mut input, script) = (child.stdin.take(), script.to_string());
    std::thread::spawn(move || { if let Some(i) = input.as_mut() { let _ = i.write_all(script.as_bytes()); } });
    fn listen(pipe: impl Read + Send + 'static) -> std::thread::JoinHandle<String> {
        std::thread::spawn(move || {
            let (mut pipe, mut out) = (pipe, Vec::new());
            let _ = pipe.by_ref().take(200_000).read_to_end(&mut out);
            let _ = std::io::copy(&mut pipe, &mut std::io::sink());
            String::from_utf8_lossy(&out).into_owned()
        })
    }
    let (out, err) = (child.stdout.take().map(listen), child.stderr.take().map(listen));
    let started = Instant::now();
    let ok = loop {
        if let Some(status) = child.try_wait()? {
            break status.success();
        }
        if started.elapsed() > LIMIT {
            let _ = child.kill();
            let _ = child.wait();
            return Err(refused("Ce modèle est trop long à fabriquer : simplifie-le."));
        }
        std::thread::sleep(Duration::from_millis(15));
    };
    let said = [out, err].into_iter().flatten().filter_map(|t| t.join().ok()).collect::<Vec<_>>().join("\n");
    Ok((ok, said.trim().chars().take(8000).collect()))
}

/// Mesure un modèle déjà écrit : dimensions, volume, trous, défauts. Le fichier est copié dans un dossier à part.
fn measure(data: &Path, full: &Path) -> Result<String> {
    let ext = crate::studio::extension(&full.to_string_lossy());
    if !["glb", "gltf", "stl", "obj", "3mf", "usdz"].contains(&ext.as_str()) {
        return Err(refused("Seuls les modèles .glb, .gltf, .stl, .obj, .3mf et .usdz se mesurent."));
    }
    if fs::metadata(full).map_err(|_| refused("Fichier introuvable"))?.len() > MODEL_MAX {
        return Err(refused("Ce modèle est trop lourd."));
    }
    let program = program(data)?;
    let dir = std::env::temp_dir().join(format!("ades-sculta-{}", crate::db::uid()));
    fs::create_dir_all(&dir)?;
    let name = format!("modele.{ext}");
    let said = fs::copy(full, dir.join(&name)).map_err(|_| refused("Fichier illisible")).and_then(|_| launch(&program, &dir, &["inspect", "--unit", "mm", &name], ""));
    let _ = fs::remove_dir_all(dir);
    let (ok, said) = said?;
    if !ok {
        return Err(refused(said));
    }
    let unit = if ["stl", "obj"].contains(&ext.as_str()) { "Ce format n'a pas d'unité : les nombres sont ceux du fichier." } else { "Mesures en millimètres." };
    Ok(format!("{unit}\nWT=ok : fermé. NM et B : arêtes en défaut. bore : trou. Une ligne en retrait par partie.\n{said}"))
}

/// Ce que Sculta a fabriqué : les fichiers (extension, contenu) et son rapport.
pub(crate) struct Made {
    pub(crate) files: Vec<(String, Vec<u8>)>,
    pub(crate) report: String,
}

/// Le rapport et les modèles d'un script, ou l'erreur de Sculta telle quelle : elle dit la ligne.
fn build(data: &Path, script: &str, formats: &[String]) -> Result<Made> {
    if script.trim().is_empty() {
        return Err(refused("Ce script est vide."));
    }
    if script.len() > SCRIPT_MAX {
        return Err(refused("Ce script est trop long."));
    }
    if let Some(f) = formats.iter().find(|f| !FORMATS.contains(&f.as_str())) {
        return Err(refused(format!("Format « {f} » non géré. Formats possibles en plus du .glb : {}.", FORMATS.join(", "))));
    }
    let program = program(data)?;
    let dir = std::env::temp_dir().join(format!("ades-sculta-{}", crate::db::uid()));
    fs::create_dir_all(&dir)?;
    let made = (|| {
        let (mut files, mut report) = (Vec::new(), String::new());
        for format in std::iter::once("glb").chain(formats.iter().map(String::as_str)) {
            let name = format!("modele.{format}");
            let (ok, said) = launch(&program, &dir, &["eval", "--no-fs", "--scene", "--critique", "--out", &name, "-"], script)?;
            if !ok {
                return Err(refused(if said.is_empty() { "Sculta n'a pas pu fabriquer ce modèle.".into() } else { said }));
            }
            let path = dir.join(&name);
            if fs::metadata(&path).map_or(0, |m| m.len()) > MODEL_MAX {
                return Err(refused("Ce modèle est trop lourd : simplifie-le."));
            }
            files.push((format.to_string(), fs::read(&path).map_err(|_| refused("Sculta n'a pas rendu de modèle."))?));
            if report.is_empty() {
                report = said;
            }
        }
        Ok(Made { files, report })
    })();
    let _ = fs::remove_dir_all(dir);
    made
}

impl App {
    pub(crate) fn sculta(&self, script: &str, formats: &[String]) -> Result<Made> {
        build(&self.data, script, formats)
    }

    /// L'outil de mesure, en lecture seule : pour qui fabrique comme pour qui vérifie.
    pub(crate) fn measure_tool<'a>(&'a self, folder: &'a Path) -> Tool<'a> {
        Tool::new("inspect_model", "Mesure un modèle 3D du Space (.glb, .gltf, .stl, .obj, .3mf, .usdz), sur le fichier lui-même : dimensions, volume, parties, trous et leur diamètre, épaisseur, maillage fermé ou non.", &[("path", "texte")], move |a| {
            files::inside(folder, &arg(a, "path")).and_then(|full| measure(&self.data, &full)).map_err(said)
        })
    }

    /// La notice du langage ; « topic » vide donne la page principale.
    pub(crate) fn sculta_spec(&self, topic: &str) -> Result<String> {
        if !topic.is_empty() && !TOPICS.contains(&topic) {
            return Err(refused(format!("Sujets possibles : {}.", TOPICS.join(", "))));
        }
        let args: &[&str] = if topic.is_empty() { &["spec"] } else { &["spec", "--topic", topic] };
        Ok(launch(&program(&self.data)?, &std::env::temp_dir(), args, "")?.1)
    }

    /// La personne a modifié « nom.sculta » : « nom.glb » est refait à côté. Un autre format s'écrit de la même façon.
    pub(crate) fn run_sculta(&self, project: &str, space: &str, path: &str, format: &str) -> Result<Value> {
        let folder = self.files().space_dir(project, space)?;
        let stem = path.strip_suffix(".sculta").ok_or_else(|| refused("Ce fichier n'est pas un script Sculta."))?;
        let script = fs::read_to_string(files::inside(&folder, path)?).map_err(|_| refused("Script introuvable."))?;
        let more: Vec<String> = Some(format).filter(|f| !f.is_empty() && *f != "glb").map(str::to_string).into_iter().collect();
        let made = self.sculta(&script, &more)?;
        let (ext, bytes) = made.files.last().ok_or_else(|| refused("Sculta n'a pas rendu de modèle."))?;
        let out = format!("{stem}.{ext}");
        self.files().save_as(&folder, &out, bytes, "Sculta", None)?;
        Ok(json!({ "path": out }))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn seule_l_archive_attendue_est_installee() {
        let folder = std::env::temp_dir().join(format!("ades-sculta-{}", crate::db::uid()));
        let target = folder.join("sculta");
        let print = |b: &[u8]| Sha256::digest(b).iter().map(|b| format!("{b:02x}")).collect::<String>();
        let mut zip = zip::ZipWriter::new(std::io::Cursor::new(Vec::new()));
        zip.start_file("sculta.exe", zip::write::SimpleFileOptions::default()).unwrap();
        zip.write_all(b"programme").unwrap();
        let zipped = zip.finish().unwrap().into_inner();
        assert!(unpack(&zipped, &"0".repeat(64), true, &folder, &target).is_err() && !target.exists());
        unpack(&zipped, &print(&zipped), true, &folder, &target).unwrap();
        assert_eq!(fs::read(&target).unwrap(), b"programme");
        let mut tar = tar::Builder::new(flate2::write::GzEncoder::new(Vec::new(), flate2::Compression::fast()));
        let mut head = tar::Header::new_gnu();
        head.set_size(5);
        head.set_cksum();
        tar.append_data(&mut head, "sculta", &b"autre"[..]).unwrap();
        let tarred = tar.into_inner().unwrap().finish().unwrap();
        unpack(&tarred, &print(&tarred), false, &folder, &target).unwrap();
        assert_eq!(fs::read(&target).unwrap(), b"autre");
        let _ = fs::remove_dir_all(folder);
        assert!(PACKAGES.iter().all(|p| p.3.len() == 64));
    }

    /// Avec le vrai programme, quand ADES_SCULTA le désigne (sinon rien n'est vérifié : pas de téléchargement dans les tests).
    #[test]
    fn un_script_donne_un_modele_sans_lire_le_disque() {
        if std::env::var_os("ADES_SCULTA").is_none() {
            return;
        }
        let d = std::env::temp_dir().join(format!("ades-sculta-{}", crate::db::uid()));
        fs::create_dir_all(&d).unwrap();
        let app = App::new(d.clone(), d.join("workspace"), std::ffi::OsString::new()).unwrap();
        let made = app.sculta("a = box(1, 1, 1)", &["stl".into()]).unwrap();
        assert!(made.files[0].1.starts_with(b"glTF") && made.files[1].0 == "stl" && made.report.contains("parts=1"));
        let wrong = |s: &str| said(app.sculta(s, &[]).err().unwrap());
        assert!(wrong("a = box(1,1,1) | cutt(cyl(1,2))").contains("line 1"));
        fs::write(d.join("x.stl"), &made.files[1].1).unwrap();
        assert!(wrong(&format!("a = load({:?})", d.join("x.stl").to_string_lossy().replace('\\', "/"))).contains("disabled"));
        assert!(app.sculta_spec("").unwrap().contains("box(") && app.sculta_spec("../x").is_err());
        let folder = app.files().space_dir("p", "3d").unwrap();
        app.files().save(&folder, "Pot.sculta", b"pot = cyl(1, 2)").unwrap();
        assert_eq!(app.run_sculta("p", "3d", "Pot.sculta", "").unwrap()["path"], "Pot.glb");
        assert_eq!(app.run_sculta("p", "3d", "Pot.sculta", "3mf").unwrap()["path"], "Pot.3mf");
        assert!(app.run_sculta("p", "3d", "Pot.sculta", "exe").is_err());
        assert!(fs::read(folder.join("Pot.glb")).unwrap().starts_with(b"glTF"));
        app.files().save(&folder, "Plaque.glb", &app.sculta("units(\"mm\")\nplaque = box(60, 40, 5) | cut(cyl(11, 20))", &[]).unwrap().files[0].1).unwrap();
        let seen = measure(&app.data, &folder.join("Plaque.glb")).unwrap();
        assert!(seen.contains("size=[60.00,40.00,5.00]") && seen.contains("d=22.000"), "{seen}");
        assert!(measure(&app.data, &folder.join("Pot.sculta")).is_err());
        let _ = fs::remove_dir_all(d);
    }
}
