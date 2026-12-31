//! Couper une vidéo. Le travail est fait par ffmpeg, s'il est installé sur la machine (ou ADES_FFMPEG).

use crate::{error::{refused, Result}, files, App};
use serde_json::{json, Value};
use std::{ffi::OsString, io::ErrorKind, process::{Command, Stdio}};

impl App {
    /// Écrit « nom-extrait.ext » à côté de la vidéo ; l'originale n'est pas touchée.
    pub(crate) fn cut_video(&self, project: &str, space: &str, path: &str, from: f64, to: f64, mute: bool) -> Result<Value> {
        let folder = self.files().space_dir(project, space)?;
        let source = files::inside(&folder, path)?;
        let (stem, ext) = path.rsplit_once('.').ok_or_else(|| refused("Ce fichier n'est pas une vidéo."))?;
        let ext = ext.to_lowercase();
        if !["mp4", "webm", "mov", "m4v"].contains(&ext.as_str()) || !source.is_file() {
            return Err(refused("Ce fichier n'est pas une vidéo."));
        }
        if !(from >= 0.0 && to > from + 0.05 && to < 86_400.0) {
            return Err(refused("Choisis un début avant la fin."));
        }
        let name = (1..1000)
            .map(|n| if n == 1 { format!("{stem}-extrait.{ext}") } else { format!("{stem}-extrait-{n}.{ext}") })
            .find(|p| files::inside(&folder, p).is_ok_and(|full| !full.exists()))
            .ok_or_else(|| refused("Trop d'extraits de cette vidéo."))?;
        let out = std::env::temp_dir().join(format!("ades-{}.{ext}", crate::db::uid()));
        let program = std::env::var_os("ADES_FFMPEG").filter(|v| !v.is_empty()).unwrap_or_else(|| OsString::from("ffmpeg"));
        let mut command = Command::new(program);
        // « file » seulement : un fichier piégé ne peut pas faire lire une adresse du réseau.
        command.args(["-nostdin", "-v", "error", "-y", "-protocol_whitelist", "file", "-ss", &format!("{from:.3}"), "-i"]).arg(&source).args(["-t", &format!("{:.3}", to - from)]);
        if mute {
            command.arg("-an");
        }
        let status = command.arg(&out).stdin(Stdio::null()).stdout(Stdio::null()).stderr(Stdio::null()).status();
        let status = status.map_err(|e| refused(if e.kind() == ErrorKind::NotFound { "Pour couper une vidéo, installe ffmpeg (ffmpeg.org) puis relance ADÈS." } else { "ffmpeg ne démarre pas." }))?;
        let bytes = std::fs::read(&out);
        let _ = std::fs::remove_file(&out);
        match bytes {
            Ok(bytes) if status.success() && !bytes.is_empty() => {
                self.files().save(&folder, &name, &bytes)?;
                Ok(json!({ "path": name }))
            }
            _ => Err(refused("Cette vidéo n'a pas pu être coupée.")),
        }
    }
}
