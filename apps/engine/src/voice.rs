//! La voix : du son au texte, avec le modèle de reconnaissance choisi par l'administrateur. Portage de `voice.py`.
//! ACROM_STT_URL (format de transcription d'OpenAI), ACROM_STT_MODEL, ACROM_STT_KEY, ACROM_STT_LANG.
//! Sans adresse, Whisper sur l'ordinateur (`whisper.rs`) ; le temps qu'il s'installe, la dictée du navigateur.

use crate::error::{refused, Result};
use reqwest::blocking::multipart::{Form, Part};
use serde_json::{json, Value};
use std::{net::{IpAddr, ToSocketAddrs}, time::Duration};

const MAX_AUDIO: usize = 25_000_000;

fn var(name: &str) -> String {
    std::env::var(name).unwrap_or_default().trim().to_string()
}

fn is_local(host: &str) -> bool {
    let host = host.trim_start_matches('[').trim_end_matches(']');
    if host == "localhost" {
        return true;
    }
    let near = |ip: IpAddr| match ip {
        IpAddr::V4(v) => v.is_loopback() || v.is_private(),
        IpAddr::V6(v) => v.is_loopback() || v.is_unique_local(),
    };
    match host.parse::<IpAddr>() {
        Ok(ip) => near(ip),
        Err(_) => (host, 0).to_socket_addrs().ok().and_then(|mut a| a.next()).is_some_and(|a| near(a.ip())),
    }
}

fn base() -> String {
    var("ACROM_STT_URL").trim_end_matches('/').to_string()
}

fn model() -> String {
    Some(var("ACROM_STT_MODEL")).filter(|m| !m.is_empty()).unwrap_or_else(|| "whisper-1".into())
}

/// Ce que la page doit savoir pour choisir entre le modèle du serveur et la dictée du navigateur.
pub fn status() -> Value {
    let base = base();
    let Ok(url) = reqwest::Url::parse(&base) else { return crate::whisper::status() };
    let host = url.host_str().unwrap_or_default();
    let named = url.port().map_or_else(|| host.to_string(), |p| format!("{host}:{p}"));
    json!({ "configured": true, "local": is_local(host), "model": model(), "host": named })
}

pub fn transcribe(audio: Vec<u8>, mime: &str) -> Result<String> {
    let base = base();
    if base.is_empty() && crate::whisper::ready() {
        return crate::whisper::transcribe(&audio);
    }
    if base.is_empty() {
        return Err(refused("Aucun modèle de reconnaissance vocale n'est configuré (ACROM_STT_URL)"));
    }
    if audio.is_empty() {
        return Err(refused("Son vide"));
    }
    if audio.len() > MAX_AUDIO {
        return Err(refused("Enregistrement trop long"));
    }
    let url = reqwest::Url::parse(&base).ok().filter(|u| matches!(u.scheme(), "http" | "https") && u.host_str().is_some())
        .ok_or_else(|| refused("ACROM_STT_URL doit être une adresse http(s)"))?;
    // Jamais de redirection (elle pourrait envoyer le son ailleurs) ; en local, les réglages de proxy sont ignorés.
    let mut client = reqwest::blocking::Client::builder().timeout(Duration::from_secs(90)).redirect(reqwest::redirect::Policy::none());
    if is_local(url.host_str().unwrap_or_default()) {
        client = client.no_proxy();
    }
    let kind = mime.split('/').next_back().filter(|k| !k.is_empty()).unwrap_or("webm");
    let part = Part::bytes(audio).file_name(format!("voix.{kind}")).mime_str(mime).map_err(|_| refused("Format de son inconnu"))?;
    let mut form = Form::new().text("model", model()).text("response_format", "json").part("file", part);
    let language = std::env::var("ACROM_STT_LANG").unwrap_or_else(|_| "fr".into());
    if !language.is_empty() {
        form = form.text("language", language);
    }
    let mut request = client.build().map_err(|e| refused(e.to_string()))?.post(format!("{base}/audio/transcriptions")).multipart(form);
    let key = var("ACROM_STT_KEY");
    if !key.is_empty() {
        request = request.bearer_auth(key);
    }
    let response = request.send().map_err(|_| refused("Le modèle de reconnaissance ne répond pas"))?;
    let status = response.status().as_u16();
    if status != 200 {
        return Err(refused(format!("Le modèle de reconnaissance a refusé le son (code {status})")));
    }
    let body = response.text().unwrap_or_default();
    Ok(serde_json::from_str::<Value>(&body).ok().map_or_else(|| body.trim().to_string(), |v| v["text"].as_str().unwrap_or_default().trim().to_string()))
}
