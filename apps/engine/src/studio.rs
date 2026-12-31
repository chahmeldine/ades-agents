//! Fabrication de médias, pour la personne comme pour les agents : retouche d'image, composition
//! (HTML ou SVG rendu en image ou en PDF) et montage vidéo ou son. Un montage est un fichier
//! « nom.montage.json » que la personne et l'agent modifient tous les deux.

use crate::{error::{refused, Result}, files, App};
use base64::Engine as _;
use image::{imageops, DynamicImage, ImageFormat};
use serde_json::{json, Value};
use std::{fs, io::Cursor, io::ErrorKind, path::{Path, PathBuf}, process::{Command, Stdio}, time::{Duration, Instant}};

const PICTURES: [&str; 5] = ["png", "jpg", "jpeg", "webp", "gif"];
const SOUNDS: [&str; 6] = ["mp3", "wav", "m4a", "ogg", "flac", "aac"];
const VIDEOS: [&str; 4] = ["mp4", "webm", "mov", "m4v"];

pub(crate) fn extension(path: &str) -> String {
    path.rsplit_once('.').map(|(_, e)| e.to_lowercase()).unwrap_or_default()
}

/// Dossier de travail, effacé à la sortie.
struct Scratch(PathBuf);
impl Scratch {
    fn new() -> Result<Scratch> {
        let dir = std::env::temp_dir().join(format!("ades-{}", crate::db::uid()));
        fs::create_dir_all(&dir)?;
        Ok(Scratch(dir))
    }
}
impl Drop for Scratch {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

/// Lance un programme, arrêté s'il dépasse le temps donné.
fn run(command: &mut Command, limit: Duration) -> std::io::Result<bool> {
    let mut child = command.stdin(Stdio::null()).stdout(Stdio::null()).stderr(Stdio::null()).spawn()?;
    let started = Instant::now();
    loop {
        if let Some(status) = child.try_wait()? {
            return Ok(status.success());
        }
        if started.elapsed() > limit {
            let _ = child.kill();
            let _ = child.wait();
            return Ok(false);
        }
        std::thread::sleep(Duration::from_millis(100));
    }
}

fn ffmpeg(args: &[String]) -> Result<()> {
    crate::ffmpeg::wait();
    let mut command = Command::new(crate::ffmpeg::program());
    command.args(["-nostdin", "-v", "error", "-y"]).args(args);
    match run(&mut command, Duration::from_secs(900)) {
        Ok(true) => Ok(()),
        Ok(false) => Err(refused("Ce montage n'a pas pu être fabriqué (fichier abîmé ou format non géré).")),
        Err(e) if e.kind() == ErrorKind::NotFound => Err(refused("Le montage demande ffmpeg, qu'ADÈS n'a pas pu installer : vérifie la connexion puis réessaie.")),
        Err(_) => Err(refused("ffmpeg ne démarre pas.")),
    }
}

/// Le HTML rendu n'a ni script, ni réseau, ni accès aux fichiers : les images du Space y sont recopiées.
pub(crate) fn sealed(folder: &Path, html: &str, style: &str) -> Result<String> {
    let low = html.to_lowercase();
    if low.contains("http-equiv") {
        return Err(refused("Balise « http-equiv » refusée."));
    }
    let source = regex::Regex::new(r#"(?i)(src|href)=["']([^"':]+\.(png|jpe?g|webp|gif|svg))["']"#).expect("expression fixe");
    let body = source.replace_all(html, |c: &regex::Captures| {
        let data = files::inside(folder, &c[2]).ok().and_then(|p| fs::read(p).ok());
        let kind = match c[3].to_lowercase().as_str() { "svg" => "svg+xml".to_string(), "jpg" => "jpeg".into(), other => other.into() };
        match data {
            Some(bytes) => format!("{}=\"data:image/{kind};base64,{}\"", &c[1], base64::engine::general_purpose::STANDARD.encode(bytes)),
            None => format!("{}=\"\"", &c[1]),
        }
    });
    Ok(format!("<!doctype html><meta charset=\"utf-8\"><meta http-equiv=\"Content-Security-Policy\" content=\"default-src 'none'; img-src data:; style-src 'unsafe-inline'; font-src data:\"><style>{style}</style>{body}"))
}

/// Chrome ou Edge, sans fenêtre : une page devient une image ou un PDF.
fn browse(html: &str, out: &Path, args: &[String]) -> Result<()> {
    let binary = crate::browser::find().ok_or_else(|| refused("Il faut Chrome, Edge ou Chromium sur cette machine."))?;
    let scratch = Scratch::new()?;
    let page = scratch.0.join("page.html");
    fs::write(&page, html)?;
    let mut command = Command::new(binary);
    command.args(["--headless=new", "--disable-extensions", "--no-first-run", "--hide-scrollbars", "--disable-background-networking"])
        .arg(format!("--user-data-dir={}", scratch.0.join("profil").display()));
    #[cfg(unix)]
    if Command::new("id").arg("-u").output().is_ok_and(|o| o.stdout.starts_with(b"0\n")) {
        command.arg("--no-sandbox");
    }
    command.args(args).arg(format!("file://{}", page.display()));
    let done = run(&mut command, Duration::from_secs(60)).map_err(|_| refused("Le navigateur ne démarre pas."))?;
    if done && out.is_file() { Ok(()) } else { Err(refused("La page n'a pas pu être rendue.")) }
}

pub(crate) fn shot(html: &str, width: u32, height: u32) -> Result<Vec<u8>> {
    let scratch = Scratch::new()?;
    let out = scratch.0.join("page.png");
    browse(html, &out, &[format!("--screenshot={}", out.display()), format!("--window-size={width},{height}"), "--default-background-color=00000000".into()])?;
    Ok(fs::read(out)?)
}

pub(crate) fn pdf(html: &str) -> Result<Vec<u8>> {
    let scratch = Scratch::new()?;
    let out = scratch.0.join("page.pdf");
    // Sans crénage ni ligatures : sous macOS et Linux, le texte du PDF se relisait sinon « D ev is ».
    let html = format!("{html}<style>*{{font-kerning:none;font-variant-ligatures:none;text-rendering:geometricPrecision}}</style>");
    browse(&html, &out, &[format!("--print-to-pdf={}", out.display()), "--no-pdf-header-footer".into()])?;
    Ok(fs::read(out)?)
}

fn number(v: &Value, key: &str, or: f64) -> f64 {
    v[key].as_f64().or_else(|| v[key].as_str().and_then(|s| s.parse().ok())).unwrap_or(or)
}

fn retouch(folder: &Path, mut image: DynamicImage, op: &Value) -> Result<DynamicImage> {
    let size = |key: &str, or: u32| (number(op, key, f64::from(or)).round() as i64).clamp(1, 8000) as u32;
    Ok(match op["op"].as_str().unwrap_or_default() {
        "resize" => image.resize(size("width", image.width()), size("height", image.height()), imageops::FilterType::Lanczos3),
        "crop" => {
            let (x, y) = (number(op, "x", 0.0).max(0.0) as u32, number(op, "y", 0.0).max(0.0) as u32);
            if x >= image.width() || y >= image.height() {
                return Err(refused("Recadrage hors de l'image."));
            }
            image.crop_imm(x, y, size("width", image.width() - x).min(image.width() - x), size("height", image.height() - y).min(image.height() - y))
        }
        "rotate" => match number(op, "degrees", 90.0) as i64 {
            90 => image.rotate90(),
            180 => image.rotate180(),
            270 | -90 => image.rotate270(),
            _ => return Err(refused("Rotation de 90, 180 ou 270 degrés.")),
        },
        "flip" => if op["axis"] == "v" { image.flipv() } else { image.fliph() },
        "brightness" => image.brighten(number(op, "value", 0.0).clamp(-255.0, 255.0) as i32),
        "contrast" => image.adjust_contrast(number(op, "value", 0.0).clamp(-100.0, 100.0) as f32),
        "gray" => image.grayscale(),
        "blur" => image.blur(number(op, "value", 2.0).clamp(0.1, 40.0) as f32),
        "overlay" => {
            let over = open(folder, op["file"].as_str().unwrap_or_default())?;
            let over = if op["width"].is_null() { over } else { over.resize(size("width", over.width()), 8000, imageops::FilterType::Lanczos3) };
            imageops::overlay(&mut image, &over, number(op, "x", 0.0) as i64, number(op, "y", 0.0) as i64);
            image
        }
        _ => return Err(refused("Retouche inconnue : resize, crop, rotate, flip, brightness, contrast, gray, blur, overlay.")),
    })
}

fn open(folder: &Path, path: &str) -> Result<DynamicImage> {
    let bytes = fs::read(files::inside(folder, path)?).map_err(|_| refused(format!("Image introuvable : {path}")))?;
    let mut reader = image::ImageReader::new(Cursor::new(bytes)).with_guessed_format()?;
    let mut limits = image::Limits::default();
    limits.max_alloc = Some(300_000_000);
    reader.limits(limits);
    reader.decode().map_err(|_| refused(format!("Image illisible : {path}")))
}

/// Une suite de retouches, écrite dans « out ». L'originale n'est pas touchée si « out » diffère.
pub(crate) fn edit_image(folder: &Path, path: &str, out: &str, ops: &[Value]) -> Result<Vec<u8>> {
    let mut image = open(folder, path)?;
    for op in ops.iter().take(40) {
        image = retouch(folder, image, op)?;
    }
    let format = ImageFormat::from_path(out).ok().filter(|_| PICTURES.contains(&extension(out).as_str())).ok_or_else(|| refused("Sortie attendue : .png, .jpg, .webp ou .gif."))?;
    let image = if format == ImageFormat::Jpeg { DynamicImage::ImageRgb8(image.to_rgb8()) } else { image };
    let mut bytes = Cursor::new(Vec::new());
    image.write_to(&mut bytes, format).map_err(|_| refused("Image impossible à écrire."))?;
    Ok(bytes.into_inner())
}

fn escape(s: &str) -> String {
    s.replace('&', "&amp;").replace('<', "&lt;").replace('>', "&gt;")
}

fn taken(folder: &Path, wanted: &str) -> Result<PathBuf> {
    let full = files::inside(folder, wanted)?;
    if full.is_file() { Ok(full) } else { Err(refused(format!("Fichier introuvable : {wanted}"))) }
}

/// Fabrique le montage décrit : des clips mis bout à bout (vidéos, images ou sons), titres, fondus, musique.
pub(crate) fn render_montage(folder: &Path, spec: &Value, out: &str) -> Result<Vec<u8>> {
    let clips = spec["clips"].as_array().filter(|c| !c.is_empty() && c.len() <= 100).ok_or_else(|| refused("Un montage a de 1 à 100 clips."))?;
    let ext = extension(out);
    let sound_only = SOUNDS.contains(&ext.as_str());
    if !sound_only && ext != "mp4" {
        return Err(refused("Sortie attendue : .mp4, .mp3, .wav ou .m4a."));
    }
    let (width, height) = spec["size"].as_str().and_then(|s| s.split_once('x')).and_then(|(w, h)| Some((w.parse::<u32>().ok()?, h.parse::<u32>().ok()?))).filter(|(w, h)| (64..=3840).contains(w) && (64..=3840).contains(h)).unwrap_or((1280, 720));
    let (width, height) = (width & !1, height & !1);
    let scratch = Scratch::new()?;
    let part = |name: String| scratch.0.join(name).to_string_lossy().into_owned();
    let mut list = String::new();
    let s = |v: &str| v.to_string();
    // « file » seulement : un fichier piégé ne peut pas faire lire une adresse du réseau.
    let input = |path: &Path| vec![s("-protocol_whitelist"), s("file"), s("-i"), path.to_string_lossy().into_owned()];
    for (i, clip) in clips.iter().enumerate() {
        let file = clip["file"].as_str().unwrap_or_default();
        let kind = extension(file);
        let source = taken(folder, file)?;
        let from = number(clip, "from", 0.0).max(0.0);
        let to = number(clip, "to", 0.0);
        let picture = PICTURES.contains(&kind.as_str());
        if !picture && !VIDEOS.contains(&kind.as_str()) && !SOUNDS.contains(&kind.as_str()) {
            return Err(refused(format!("Format non géré : {file}")));
        }
        let sound_clip = SOUNDS.contains(&kind.as_str());
        if sound_clip != sound_only && !(sound_only && VIDEOS.contains(&kind.as_str())) {
            return Err(refused(format!("{file} ne convient pas à ce montage : des sons pour un son, des images et vidéos pour une vidéo (la musique va dans « music »).")));
        }
        let volume = number(clip, "volume", 1.0).clamp(0.0, 4.0);
        let fade = number(clip, "fade", 0.0).clamp(0.0, 5.0);
        let length = if picture { number(clip, "seconds", 3.0).clamp(0.2, 600.0) } else if to > from { to - from } else { 0.0 };
        let mut args = Vec::new();
        if from > 0.0 && !picture {
            args.extend([s("-ss"), format!("{from:.3}")]);
        }
        if picture {
            args.extend([s("-loop"), s("1")]);
        }
        args.extend(input(&source));
        let mut audio = format!("volume={volume}");
        if fade > 0.0 {
            audio.push_str(&format!(",afade=t=in:d={fade}"));
            if length > fade {
                audio.push_str(&format!(",afade=t=out:st={:.3}:d={fade}", length - fade));
            }
        }
        let target = part(format!("{i:03}.{}", if sound_only { "wav" } else { "mp4" }));
        if sound_only {
            if length > 0.0 {
                args.extend([s("-t"), format!("{length:.3}")]);
            }
            args.extend([s("-vn"), s("-af"), audio, s("-ar"), s("44100"), s("-ac"), s("2"), target.clone()]);
        } else {
            // Une piste son existe toujours : muette pour une image ou un clip coupé.
            let silent = picture || clip["mute"] == true || !has_sound(&source);
            let mut inputs = 1;
            if silent {
                args.extend([s("-f"), s("lavfi"), s("-i"), s("anullsrc=r=44100:cl=stereo")]);
                inputs += 1;
            }
            let mut video = format!("[0:v]scale={width}:{height}:force_original_aspect_ratio=decrease,pad={width}:{height}:(ow-iw)/2:(oh-ih)/2,setsar=1,fps=30");
            let title = clip["text"].as_str().unwrap_or_default().trim();
            if !title.is_empty() {
                let html = sealed(folder, &format!("<div><span>{}</span></div>", escape(title)), &format!("html,body{{margin:0;background:transparent}}div{{width:{width}px;height:{height}px;display:flex;align-items:flex-end;justify-content:center}}span{{margin:0 0 {}px;max-width:80%;text-align:center;font:700 {}px sans-serif;color:#fff;background:rgba(0,0,0,.55);padding:.3em .7em;border-radius:.3em}}", height / 12, height / 18))?;
                let card = part(format!("{i:03}.png"));
                fs::write(&card, shot(&html, width, height)?)?;
                args.extend([s("-i"), card]);
                video.push_str(&format!("[base];[base][{inputs}:v]overlay=0:0"));
            }
            if fade > 0.0 {
                video.push_str(&format!(",fade=t=in:d={fade}"));
                if length > fade {
                    video.push_str(&format!(",fade=t=out:st={:.3}:d={fade}", length - fade));
                }
            }
            video.push_str(",format=yuv420p[v]");
            args.extend([s("-filter_complex"), video, s("-map"), s("[v]"), s("-map"), if silent { s("1:a") } else { s("0:a") }, s("-af"), audio]);
            if length > 0.0 {
                args.extend([s("-t"), format!("{length:.3}")]);
            } else {
                args.push(s("-shortest"));
            }
            args.extend([s("-c:v"), s("libx264"), s("-preset"), s("veryfast"), s("-c:a"), s("aac"), s("-ar"), s("44100"), s("-ac"), s("2"), target.clone()]);
        }
        ffmpeg(&args)?;
        list.push_str(&format!("file '{target}'\n"));
    }
    let listing = part("liste.txt".into());
    fs::write(&listing, list)?;
    let joined = part(format!("joint.{}", if sound_only { "wav" } else { "mp4" }));
    ffmpeg(&[s("-f"), s("concat"), s("-safe"), s("0"), s("-i"), listing, s("-c"), s("copy"), joined.clone()])?;
    let target = part(format!("final.{ext}"));
    match spec["music"]["file"].as_str().filter(|f| !f.is_empty()) {
        Some(music) => {
            let volume = number(&spec["music"], "volume", 0.35).clamp(0.0, 4.0);
            let mut args = vec![s("-i"), joined, s("-stream_loop"), s("-1")];
            args.extend(input(&taken(folder, music)?));
            args.extend([s("-filter_complex"), format!("[1:a]volume={volume}[m];[0:a][m]amix=inputs=2:duration=first:normalize=0[a]")]);
            if sound_only {
                args.extend([s("-map"), s("[a]"), target.clone()]);
            } else {
                args.extend([s("-map"), s("0:v"), s("-map"), s("[a]"), s("-c:v"), s("copy"), s("-c:a"), s("aac"), target.clone()]);
            }
            ffmpeg(&args)?;
        }
        None if sound_only => ffmpeg(&[s("-i"), joined, target.clone()])?,
        None => {
            fs::copy(&joined, &target)?;
        }
    }
    Ok(fs::read(target)?)
}

fn has_sound(path: &Path) -> bool {
    probe(path).is_some_and(|p| p.1)
}

/// (durée en secondes, a du son, dimensions) d'une vidéo ou d'un son, lus dans ce qu'en dit ffmpeg.
pub(crate) fn probe(path: &Path) -> Option<(f64, bool, String)> {
    crate::ffmpeg::wait();
    let out = Command::new(crate::ffmpeg::program()).args(["-nostdin", "-hide_banner", "-protocol_whitelist", "file", "-i"]).arg(path).stdin(Stdio::null()).output().ok()?;
    described(&String::from_utf8_lossy(&out.stderr))
}

fn described(text: &str) -> Option<(f64, bool, String)> {
    let mut lines = text.lines().map(str::trim_start).skip_while(|l| !l.starts_with("Input #0"));
    lines.next()?;
    let (mut seconds, mut sound, mut size) = (0.0, false, String::new());
    for line in lines {
        if let Some(rest) = line.strip_prefix("Duration: ") {
            seconds = rest.split(',').next().unwrap_or_default().split(':').try_fold(0.0, |total, part| part.parse::<f64>().ok().map(|n| total * 60.0 + n)).unwrap_or(0.0);
        } else if line.starts_with("Stream #") && line.contains("Audio: ") {
            sound = true;
        } else if let Some((_, video)) = line.split_once("Video: ").filter(|_| line.starts_with("Stream #") && size.is_empty()) {
            size = video.split([',', ' ']).find(|w| w.split_once('x').is_some_and(|(a, b)| a.parse::<u32>().is_ok_and(|n| n > 0) && b.parse::<u32>().is_ok())).unwrap_or_default().to_string();
        }
    }
    Some((seconds, sound, size))
}

impl App {
    /// Un extrait d'une vidéo, écrit à côté d'elle ; l'originale n'est pas touchée.
    pub(crate) fn cut_video(&self, project: &str, space: &str, path: &str, from: f64, to: f64, mute: bool) -> Result<Value> {
        let folder = self.files().space_dir(project, space)?;
        let (stem, ext) = path.rsplit_once('.').filter(|(_, e)| VIDEOS.contains(&e.to_lowercase().as_str())).ok_or_else(|| refused("Ce fichier n'est pas une vidéo."))?;
        if !(from >= 0.0 && to > from + 0.05 && to < 86_400.0) {
            return Err(refused("Choisis un début avant la fin."));
        }
        let size = probe(&files::inside(&folder, path)?).map(|p| p.2).unwrap_or_default();
        let name = (1..1000)
            .map(|n| if n == 1 { format!("{stem}-extrait.mp4") } else { format!("{stem}-extrait-{n}.mp4") })
            .find(|p| files::inside(&folder, p).is_ok_and(|full| !full.exists()))
            .ok_or_else(|| refused(format!("Trop d'extraits de cette vidéo ({ext}).")))?;
        let spec = json!({ "size": size, "clips": [{ "file": path, "from": from, "to": to, "mute": mute }] });
        let bytes = render_montage(&folder, &spec, &name)?;
        self.files().save(&folder, &name, &bytes)?;
        Ok(json!({ "path": name }))
    }

    /// Le montage d'un fichier « nom.montage.json », écrit à côté de lui.
    pub(crate) fn run_montage(&self, project: &str, space: &str, path: &str) -> Result<Value> {
        let folder = self.files().space_dir(project, space)?;
        let stem = path.strip_suffix(".montage.json").ok_or_else(|| refused("Ce fichier n'est pas un montage."))?;
        let text = fs::read_to_string(files::inside(&folder, path)?).map_err(|_| refused("Montage introuvable."))?;
        let spec: Value = serde_json::from_str(&text).map_err(|_| refused("Ce montage est illisible."))?;
        let sound = spec["clips"][0]["file"].as_str().is_some_and(|f| SOUNDS.contains(&extension(f).as_str()));
        let base = stem.rsplit('/').next().unwrap_or(stem);
        let out = spec["out"].as_str().filter(|o| !o.is_empty()).map(str::to_string).unwrap_or_else(|| format!("{}{base}.{}", &stem[..stem.len() - base.len()], if sound { "mp3" } else { "mp4" }));
        let bytes = render_montage(&folder, &spec, &out)?;
        self.files().save_as(&folder, &out, &bytes, "Montage", None)?;
        Ok(json!({ "path": out }))
    }
}

#[cfg(test)]
mod tests {
    #[test]
    fn la_duree_le_son_et_la_taille_se_lisent() {
        let said = "Input #0, mov,mp4, from 'a.mp4':\n  Duration: 00:01:02.50, start: 0.0\n  Stream #0:0[0x1](und): Video: h264 (High) (avc1 / 0x31637661), yuv420p, 640x360 [SAR 1:1], 25 fps\n  Stream #0:1: Audio: aac (LC), 44100 Hz\nAt least one output file must be specified";
        assert_eq!(super::described(said), Some((62.5, true, "640x360".to_string())));
        assert_eq!(super::described("a.mp4: Invalid data found when processing input"), None);
    }

    #[test]
    fn une_retouche_recadre_et_tourne_sans_toucher_l_original() {
        let folder = std::env::temp_dir().join(format!("ades-test-{}", crate::db::uid()));
        std::fs::create_dir_all(&folder).unwrap();
        image::RgbImage::new(40, 20).save(folder.join("a.png")).unwrap();
        let ops = [serde_json::json!({ "op": "crop", "x": 0, "y": 0, "width": 30, "height": 10 }), serde_json::json!({ "op": "rotate", "degrees": 90 })];
        let out = super::edit_image(&folder, "a.png", "b.png", &ops).unwrap();
        let got = image::load_from_memory(&out).unwrap();
        assert_eq!((got.width(), got.height()), (10, 30));
        assert_eq!(image::open(folder.join("a.png")).unwrap().width(), 40);
        assert!(super::sealed(&folder, "<meta HTTP-EQUIV=refresh>", "").is_err());
        assert!(super::sealed(&folder, "<img src=\"a.png\">", "").unwrap().contains("data:image/png;base64,"));
        let _ = std::fs::remove_dir_all(folder);
    }
}
