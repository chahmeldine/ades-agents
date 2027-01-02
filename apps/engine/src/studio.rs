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
        Err(e) if e.kind() == ErrorKind::NotFound => Err(refused("Le montage demande ffmpeg, qu'ADES SYSTEM n'a pas pu installer : vérifie la connexion puis réessaie.")),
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
    browse(html, &out, &[format!("--print-to-pdf={}", out.display()), "--no-pdf-header-footer".into()])?;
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

/// « file » seulement : un fichier piégé ne peut pas faire lire une adresse du réseau.
fn input(path: &Path) -> Vec<String> {
    vec!["-protocol_whitelist".into(), "file".into(), "-i".into(), path.to_string_lossy().into_owned()]
}

/// Un montage de sons seuls : des clips sonores, ou des pistes sans image.
fn sound_only(spec: &Value) -> bool {
    match spec["clips"].as_array().and_then(|c| c.first()) {
        Some(clip) => SOUNDS.contains(&extension(clip["file"].as_str().unwrap_or_default()).as_str()),
        None => spec["tracks"].as_array().is_some_and(|t| !t.is_empty()),
    }
}

/// Le fichier fabriqué par un montage, quand il ne le dit pas lui-même.
pub(crate) fn montage_out(path: &str, spec: &Value) -> String {
    let stem = path.trim_end_matches(".montage.json");
    spec["out"].as_str().filter(|o| !o.is_empty()).map(str::to_string).unwrap_or_else(|| format!("{stem}.{}", if sound_only(spec) { "mp3" } else { "mp4" }))
}

/// Les réglages de couleur, avec les mêmes nombres que l'écran (timeline.ts, « colours »).
fn colours(clip: &Value) -> String {
    let (sat, warm) = (number(clip, "saturation", 1.0).clamp(0.0, 1.8), number(clip, "warmth", 0.0).clamp(-1.0, 1.0) * 0.2);
    let (contrast, bright) = (number(clip, "contrast", 1.0).clamp(0.0, 2.0), number(clip, "brightness", 1.0).clamp(0.0, 2.0));
    if (sat, warm, contrast, bright) == (1.0, 0.0, 1.0, 1.0) {
        return String::new();
    }
    let gray = [0.213, 0.715, 0.072];
    let mix: Vec<String> = [("r", 1.0 + warm), ("g", 1.0), ("b", 1.0 - warm)].iter().enumerate().flat_map(|(i, (to, tint))| {
        ["r", "g", "b"].iter().enumerate().map(move |(j, from)| format!("{to}{from}={:.4}", (gray[j] * (1.0 - sat) + if i == j { sat } else { 0.0 }) * tint)).collect::<Vec<_>>()
    }).collect();
    let curve = format!("clip(val*{:.4}+{:.2}\\,0\\,255)", contrast * bright, 127.5 * (1.0 - contrast));
    format!(",format=gbrp,colorchannelmixer={},lutrgb=r={curve}:g={curve}:b={curve}", mix.join(":"))
}

/// Accélère ou ralentit le son sans changer sa hauteur ; chaque étape va de 0,5 à 2.
fn tempo(speed: f64) -> String {
    let (mut left, mut out) = (speed, String::new());
    while !(0.5..=2.0).contains(&left) {
        let part = if left > 2.0 { 2.0 } else { 0.5 };
        out.push_str(&format!("atempo={part},"));
        left /= part;
    }
    format!("{out}atempo={left:.4},")
}

fn faded(volume: f64, length: f64, before: f64, after: f64) -> String {
    let mut out = format!("volume={volume}");
    if before > 0.0 {
        out.push_str(&format!(",afade=t=in:curve=tri:d={before:.3}"));
    }
    if after > 0.0 && length > after {
        out.push_str(&format!(",afade=t=out:curve=tri:st={:.3}:d={after:.3}", length - after));
    }
    out
}

/// Les pistes de son réunies en un seul fichier, chaque morceau à sa place. Rien s'il n'y a rien à entendre.
fn soundtrack(folder: &Path, spec: &Value, scratch: &Scratch) -> Result<Option<String>> {
    let empty = Vec::new();
    let tracks = spec["tracks"].as_array().unwrap_or(&empty);
    let solo = tracks.iter().any(|t| t["solo"] == true);
    let mut sounds = Vec::new();
    for track in tracks.iter().filter(|t| t["mute"] != true && (!solo || t["solo"] == true)) {
        // Le même partage gauche-droite que le navigateur, pour une piste stéréo.
        let pan = number(track, "pan", 0.0).clamp(-1.0, 1.0);
        let turn = (if pan <= 0.0 { pan + 1.0 } else { pan }) * std::f64::consts::FRAC_PI_2;
        let side = match pan {
            0.0 => String::new(),
            p if p < 0.0 => format!(",pan=stereo|c0=c0+{:.4}*c1|c1={:.4}*c1", turn.cos(), turn.sin()),
            _ => format!(",pan=stereo|c0={:.4}*c0|c1=c1+{:.4}*c0", turn.cos(), turn.sin()),
        };
        for clip in track["clips"].as_array().unwrap_or(&empty) {
            sounds.push((clip, number(track, "volume", 1.0).clamp(0.0, 4.0), side.clone()));
        }
    }
    if sounds.len() > 400 {
        return Err(refused("Un montage a 400 morceaux de son au plus."));
    }
    let mut groups = Vec::new();
    for (g, group) in sounds.chunks(20).enumerate() {
        let (mut args, mut graph, mut heard) = (Vec::new(), String::new(), String::new());
        let mut count = 0;
        for (clip, gain, side) in group {
            let file = clip["file"].as_str().unwrap_or_default();
            if !SOUNDS.contains(&extension(file).as_str()) && !VIDEOS.contains(&extension(file).as_str()) {
                return Err(refused(format!("Ce n'est pas un son : {file}")));
            }
            let source = taken(folder, file)?;
            let from = number(clip, "from", 0.0).max(0.0);
            let to = Some(number(clip, "to", 0.0)).filter(|t| *t > 0.0).or_else(|| probe(&source).map(|p| p.0)).unwrap_or_default();
            let length = to - from;
            if length < 0.005 || !has_sound(&source) {
                continue;
            }
            args.extend(["-ss".into(), format!("{from:.3}"), "-t".into(), format!("{length:.3}")]);
            args.extend(input(&source));
            let back = if clip["reverse"] == true { "areverse," } else { "" };
            let fade = number(clip, "fade", 0.0);
            let level = faded(number(clip, "volume", 1.0).clamp(0.0, 8.0) * gain, length, number(clip, "fadeIn", fade).clamp(0.0, length), number(clip, "fadeOut", fade).clamp(0.0, length));
            graph.push_str(&format!("[{count}:a]aresample=44100,aformat=sample_fmts=fltp:channel_layouts=stereo,{back}{level}{side},adelay={}:all=1[s{count}];", (number(clip, "at", 0.0).max(0.0) * 1000.0).round()));
            heard.push_str(&format!("[s{count}]"));
            count += 1;
        }
        if count == 0 {
            continue;
        }
        let target = scratch.0.join(format!("son-{g:03}.wav")).to_string_lossy().into_owned();
        args.extend(["-filter_complex".into(), format!("{graph}{heard}amix=inputs={count}:duration=longest:normalize=0[a]"), "-map".into(), "[a]".into(), "-c:a".into(), "pcm_f32le".into(), target.clone()]);
        ffmpeg(&args)?;
        groups.push(target);
    }
    if groups.len() < 2 {
        return Ok(groups.pop());
    }
    let target = scratch.0.join("sons.wav").to_string_lossy().into_owned();
    let mut args: Vec<String> = groups.iter().flat_map(|g| ["-i".to_string(), g.clone()]).collect();
    args.extend(["-filter_complex".into(), format!("amix=inputs={}:duration=longest:normalize=0[a]", groups.len()), "-map".into(), "[a]".into(), "-c:a".into(), "pcm_f32le".into(), target.clone()]);
    ffmpeg(&args)?;
    Ok(Some(target))
}

/// Un titre ou une image posés sur la vidéo, dessinés par le navigateur comme à l'écran.
fn layer(folder: &Path, layer: &Value, width: u32, height: u32) -> Result<Vec<u8>> {
    let (x, y) = (number(layer, "x", 0.5).clamp(-1.0, 2.0) * 100.0, number(layer, "y", 0.5).clamp(-1.0, 2.0) * 100.0);
    let size = number(layer, "size", 0.07).clamp(0.005, 3.0);
    let place = format!("position:absolute;left:{x:.3}%;top:{y:.3}%;transform:translate(-50%,-50%);");
    let body = match layer["file"].as_str().filter(|f| !f.is_empty()) {
        Some(file) => {
            let ext = extension(file);
            if !PICTURES.contains(&ext.as_str()) {
                return Err(refused(format!("Ce n'est pas une image : {file}")));
            }
            let data = base64::engine::general_purpose::STANDARD.encode(fs::read(taken(folder, file)?)?);
            format!("<img style=\"{place}width:{:.2}px\" src=\"data:image/{};base64,{data}\">", size * f64::from(width), if ext == "jpg" { "jpeg" } else { &ext })
        }
        None => {
            let colour = layer["color"].as_str().filter(|c| regex::Regex::new("^#[0-9a-fA-F]{3,8}$").expect("expression fixe").is_match(c)).unwrap_or("#ffffff");
            let font = match layer["font"].as_str() { Some("serif") => "serif", Some("monospace") => "monospace", _ => "sans-serif" };
            let back = if layer["box"] == true { "background:rgba(0,0,0,.55);" } else { "" };
            format!("<div style=\"{place}width:max-content;max-width:90%;text-align:center;white-space:pre-wrap;font:700 {:.2}px/1.2 {font};color:{colour};{back}padding:.3em .7em;border-radius:.3em\">{}</div>", size * f64::from(height), escape(layer["text"].as_str().unwrap_or_default()))
        }
    };
    shot(&sealed(folder, &body, &format!("html,body{{margin:0;background:transparent;overflow:hidden;width:{width}px;height:{height}px}}"))?, width, height)
}

/// Fabrique le montage décrit : des plans à la suite (vidéos, images ou sons), des titres et images posés
/// dessus, des pistes de son, une musique de fond.
pub(crate) fn render_montage(folder: &Path, spec: &Value, out: &str) -> Result<Vec<u8>> {
    let empty = Vec::new();
    let clips = spec["clips"].as_array().unwrap_or(&empty);
    if clips.len() > 100 || (clips.is_empty() && !sound_only(spec)) {
        return Err(refused("Un montage a de 1 à 100 clips."));
    }
    let ext = extension(out);
    let sound_only = SOUNDS.contains(&ext.as_str());
    if !sound_only && (ext != "mp4" || clips.is_empty()) {
        return Err(refused("Sortie attendue : .mp4, .mp3, .wav ou .m4a."));
    }
    let (width, height) = spec["size"].as_str().and_then(|s| s.split_once('x')).and_then(|(w, h)| Some((w.parse::<u32>().ok()?, h.parse::<u32>().ok()?))).filter(|(w, h)| (64..=3840).contains(w) && (64..=3840).contains(h)).unwrap_or((1280, 720));
    let (width, height) = (width & !1, height & !1);
    let scratch = Scratch::new()?;
    let part = |name: String| scratch.0.join(name).to_string_lossy().into_owned();
    let s = |v: &str| v.to_string();
    let encode = || ["-c:v", "libx264", "-preset", "veryfast", "-pix_fmt", "yuv420p", "-c:a", "aac", "-ar", "44100", "-ac", "2"].map(String::from);
    let (mut parts, mut lengths): (Vec<(String, f64)>, Vec<f64>) = Default::default();
    // Le vide laissé avant un plan : du noir et du silence, ajoutés au début de son morceau.
    let void = |clip: &Value| Some(number(clip, "gap", 0.0).clamp(0.0, 600.0)).filter(|g| *g > 0.02).unwrap_or(0.0);
    for (i, clip) in clips.iter().enumerate() {
        let file = clip["file"].as_str().unwrap_or_default();
        let kind = extension(file);
        let source = taken(folder, file)?;
        let picture = PICTURES.contains(&kind.as_str());
        if !picture && !VIDEOS.contains(&kind.as_str()) && !SOUNDS.contains(&kind.as_str()) {
            return Err(refused(format!("Format non géré : {file}")));
        }
        let sound_clip = SOUNDS.contains(&kind.as_str());
        if sound_clip != sound_only && !(sound_only && VIDEOS.contains(&kind.as_str())) {
            return Err(refused(format!("{file} ne convient pas à ce montage : des sons pour un son, des images et vidéos pour une vidéo (la musique va dans « music »).")));
        }
        let from = number(clip, "from", 0.0).max(0.0);
        let to = Some(number(clip, "to", 0.0)).filter(|t| *t > from).or_else(|| probe(&source).map(|p| p.0)).unwrap_or_default();
        let speed = if picture { 1.0 } else { number(clip, "speed", 1.0).clamp(0.25, 4.0) };
        let length = if picture { number(clip, "seconds", 3.0).clamp(0.2, 600.0) } else { (to - from) / speed };
        if length < 0.03 {
            return Err(refused(format!("Le plan {} ({file}) n'a pas de durée.", i + 1)));
        }
        let fade = number(clip, "fade", 0.0);
        let (before, after) = (number(clip, "fadeIn", fade).clamp(0.0, 5.0).min(length), number(clip, "fadeOut", fade).clamp(0.0, 5.0).min(length));
        let mut args = Vec::new();
        if picture {
            args.extend([s("-loop"), s("1")]);
        } else if from > 0.0 {
            args.extend([s("-ss"), format!("{from:.3}")]);
        }
        args.extend(input(&source));
        let audio = format!("{}{}", if speed == 1.0 { String::new() } else { tempo(speed) }, faded(number(clip, "volume", 1.0).clamp(0.0, 4.0), length, before, after));
        let gap = void(clip);
        let audio = if gap > 0.0 { format!("{audio},adelay={:.0}:all=1", gap * 1000.0) } else { audio };
        let target = part(format!("{i:03}.{}", if sound_only { "wav" } else { "mp4" }));
        if sound_only {
            args.extend([s("-t"), format!("{:.3}", length + gap), s("-vn"), s("-af"), audio, s("-ar"), s("44100"), s("-ac"), s("2"), target.clone()]);
        } else {
            // Une piste son existe toujours : muette pour une image ou un clip coupé.
            let silent = picture || clip["mute"] == true || !has_sound(&source);
            let mut inputs = 1;
            if silent {
                args.extend([s("-f"), s("lavfi"), s("-i"), s("anullsrc=r=44100:cl=stereo")]);
                inputs += 1;
            }
            let (zoom, turn) = (number(clip, "zoom", 1.0).clamp(0.05, 4.0), number(clip, "rotate", 0.0) % 360.0);
            let (x, y) = (number(clip, "x", 0.0).clamp(-2.0, 2.0), number(clip, "y", 0.0).clamp(-2.0, 2.0));
            let mut video = format!("[0:v]setpts=(PTS-STARTPTS)/{speed},scale={width}:{height}:force_original_aspect_ratio=decrease{}", colours(clip));
            if clip["flip"] == true {
                video.push_str(",hflip");
            }
            let blur = number(clip, "blur", 0.0).clamp(0.0, 20.0);
            if blur > 0.0 {
                video.push_str(&format!(",gblur=sigma={:.2}", blur * f64::from(height) / 100.0));
            }
            if (zoom, turn, x, y) == (1.0, 0.0, 0.0, 0.0) {
                video.push_str(&format!(",pad={width}:{height}:(ow-iw)/2:(oh-ih)/2"));
            } else {
                video.push_str(&format!(",scale=ceil(iw*{zoom:.4}):ceil(ih*{zoom:.4}),format=rgba"));
                if turn != 0.0 {
                    let angle = turn.to_radians();
                    video.push_str(&format!(",rotate={angle:.5}:ow=rotw({angle:.5}):oh=roth({angle:.5}):c=none"));
                }
                video.push_str(&format!("[fg];color=c=black:s={width}x{height}:r=30[bg];[bg][fg]overlay=(W-w)/2+{:.2}:(H-h)/2+{:.2}:shortest=1", x * f64::from(width), y * f64::from(height)));
            }
            video.push_str(",setsar=1,fps=30");
            let title = clip["text"].as_str().unwrap_or_default().trim();
            if !title.is_empty() {
                let html = sealed(folder, &format!("<div><span>{}</span></div>", escape(title)), &format!("html,body{{margin:0;background:transparent}}div{{width:{width}px;height:{height}px;display:flex;align-items:flex-end;justify-content:center}}span{{margin:0 0 {}px;max-width:80%;text-align:center;font:700 {}px sans-serif;color:#fff;background:rgba(0,0,0,.55);padding:.3em .7em;border-radius:.3em}}", height / 12, height / 18))?;
                let card = part(format!("{i:03}.png"));
                fs::write(&card, shot(&html, width, height)?)?;
                args.extend([s("-i"), card]);
                video.push_str(&format!("[base];[base][{inputs}:v]overlay=0:0"));
            }
            if before > 0.0 {
                video.push_str(&format!(",fade=t=in:d={before}"));
            }
            if after > 0.0 && length > after {
                video.push_str(&format!(",fade=t=out:st={:.3}:d={after}", length - after));
            }
            // La dernière image est tenue si la vidéo finit un peu avant son son : chaque plan a la durée prévue.
            video.push_str(&format!(",tpad=start_duration={gap:.3}:stop_mode=clone:stop_duration=1,format=yuv420p[v]"));
            args.extend([s("-filter_complex"), video, s("-map"), s("[v]"), s("-map"), if silent { s("1:a") } else { s("0:a") }, s("-af"), format!("{audio},apad"), s("-t"), format!("{:.3}", length + gap)]);
            args.extend(encode());
            args.push(target.clone());
        }
        ffmpeg(&args)?;
        parts.push((target, length + gap));
        lengths.push(length);
    }

    // Les plans mis bout à bout, avec leurs transitions.
    let mut joined = part(format!("joint.{}", if sound_only { "wav" } else { "mp4" }));
    let cross = |i: usize| match clips.get(i).map(|c| &c["transition"]) {
        Some(t) if i > 0 && !sound_only && t.is_object() && void(&clips[i]) == 0.0 => number(t, "seconds", 0.5).clamp(0.0, 5.0).min(lengths[i] / 2.0).min(lengths[i - 1] / 2.0),
        _ => 0.0,
    };
    if parts.is_empty() {
        joined = soundtrack(folder, spec, &scratch)?.ok_or_else(|| refused("Il n'y a aucun son à entendre dans ce montage."))?;
    } else if (1..parts.len()).any(|i| cross(i) > 0.0) {
        const KINDS: [&str; 4] = ["fade", "wipeleft", "slideleft", "circleopen"];
        let args: Vec<String> = parts.iter().flat_map(|(p, _)| [s("-i"), p.clone()]).collect();
        let mut graph = String::from("[0:v]fps=30,settb=AVTB[v0];[0:a]anull[a0]");
        let mut total = parts[0].1;
        for i in 1..parts.len() {
            let (over, last) = (cross(i), i - 1);
            graph.push_str(&format!(";[{i}:v]fps=30,settb=AVTB[n{i}]"));
            if over > 0.0 {
                let kind = clips[i]["transition"]["type"].as_str().filter(|k| KINDS.contains(k)).unwrap_or("fade");
                graph.push_str(&format!(";[v{last}][n{i}]xfade=transition={kind}:duration={over:.3}:offset={:.3},fps=30,settb=AVTB[v{i}];[a{last}][{i}:a]acrossfade=d={over:.3}[a{i}]", total - over));
            } else {
                graph.push_str(&format!(";[v{last}][a{last}][n{i}][{i}:a]concat=n=2:v=1:a=1[w{i}][a{i}];[w{i}]fps=30,settb=AVTB[v{i}]"));
            }
            total += parts[i].1 - over;
        }
        let mut args = args;
        args.extend([s("-filter_complex"), graph, s("-map"), format!("[v{}]", parts.len() - 1), s("-map"), format!("[a{}]", parts.len() - 1)]);
        args.extend(encode());
        args.push(joined.clone());
        ffmpeg(&args)?;
    } else {
        let listing = part("liste.txt".into());
        fs::write(&listing, parts.iter().map(|(p, _)| format!("file '{p}'\n")).collect::<String>())?;
        ffmpeg(&[s("-f"), s("concat"), s("-safe"), s("0"), s("-i"), listing, s("-c"), s("copy"), joined.clone()])?;
    }

    // Titres et images posés dessus.
    let layers = spec["layers"].as_array().filter(|_| !sound_only).unwrap_or(&empty);
    if layers.len() > 60 {
        return Err(refused("Un montage a 60 titres et images posées au plus."));
    }
    if !layers.is_empty() {
        let (mut args, mut graph, mut last) = (vec![s("-i"), joined], String::new(), s("0:v"));
        for (i, l) in layers.iter().enumerate() {
            let (at, length) = (number(l, "at", 0.0).max(0.0), number(l, "seconds", 3.0).clamp(0.1, 3600.0));
            let card = part(format!("titre-{i:03}.png"));
            fs::write(&card, layer(folder, l, width, height)?)?;
            args.extend([s("-loop"), s("1"), s("-framerate"), s("30"), s("-t"), format!("{length:.3}"), s("-i"), card]);
            let fade = number(l, "fade", 0.0).clamp(0.0, length / 2.0);
            let soft = if fade > 0.0 { format!("fade=t=in:d={fade:.3}:alpha=1,fade=t=out:st={:.3}:d={fade:.3}:alpha=1,", length - fade) } else { String::new() };
            graph.push_str(&format!("[{}:v]format=rgba,{soft}setpts=PTS-STARTPTS+{at:.3}/TB[l{i}];[{last}][l{i}]overlay=0:0:eof_action=pass:enable='between(t,{at:.3},{:.3})'[o{i}];", i + 1, at + length));
            last = format!("o{i}");
        }
        joined = part("titres.mp4".into());
        args.extend([s("-filter_complex"), graph.trim_end_matches(';').into(), s("-map"), format!("[{last}]"), s("-map"), s("0:a"), s("-c:v"), s("libx264"), s("-preset"), s("veryfast"), s("-pix_fmt"), s("yuv420p"), s("-c:a"), s("copy"), joined.clone()]);
        ffmpeg(&args)?;
    }

    let target = part(format!("final.{ext}"));
    let mut args = vec![s("-i"), joined.clone()];
    let (mut graph, mut heard, mut inputs) = (String::new(), s("[0:a]"), 1);
    if let Some(sounds) = if parts.is_empty() { None } else { soundtrack(folder, spec, &scratch)? } {
        args.extend([s("-i"), sounds]);
        heard.push_str("[1:a]");
        inputs += 1;
    }
    if let Some(music) = spec["music"]["file"].as_str().filter(|f| !f.is_empty()) {
        args.extend([s("-stream_loop"), s("-1")]);
        args.extend(input(&taken(folder, music)?));
        graph = format!("[{inputs}:a]volume={}[m];", number(&spec["music"], "volume", 0.35).clamp(0.0, 4.0));
        heard.push_str("[m]");
        inputs += 1;
    }
    if inputs == 1 {
        if !sound_only {
            return Ok(fs::read(joined)?);
        }
        ffmpeg(&[s("-i"), joined, target.clone()])?;
        return Ok(fs::read(target)?);
    }
    args.extend([s("-filter_complex"), format!("{graph}{heard}amix=inputs={inputs}:duration={}:normalize=0[a]", if sound_only && spec["music"]["file"].is_null() { "longest" } else { "first" })]);
    if !sound_only {
        args.extend([s("-map"), s("0:v"), s("-c:v"), s("copy"), s("-c:a"), s("aac")]);
    }
    args.extend([s("-map"), s("[a]"), target.clone()]);
    ffmpeg(&args)?;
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
    /// Le montage d'un fichier « nom.montage.json », écrit à côté de lui.
    pub(crate) fn run_montage(&self, project: &str, space: &str, path: &str) -> Result<Value> {
        let folder = self.files().space_dir(project, space)?;
        if !path.ends_with(".montage.json") {
            return Err(refused("Ce fichier n'est pas un montage."));
        }
        let text = fs::read_to_string(files::inside(&folder, path)?).map_err(|_| refused("Montage introuvable."))?;
        let spec: Value = serde_json::from_str(&text).map_err(|_| refused("Ce montage est illisible."))?;
        let out = montage_out(path, &spec);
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
