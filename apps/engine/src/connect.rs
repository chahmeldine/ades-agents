//! ADÈS Connect : ouvrir son ADÈS depuis un téléphone. Le moteur reste sur la machine ; un tunnel
//! Cloudflare sortant (ou une adresse à soi, ADES_PUBLIC_HOST) l'atteint. Un appareil entre avec un code à usage
//! unique (QR code), puis seulement après approbation sur l'ordinateur ; sa clé se retire à tout moment.
//! Le chiffrement s'arrête chez Cloudflare : ce n'est pas un chiffrement de bout en bout.

use crate::{db::{now, text}, error::{refused, Result}, secret, App};
use axum::http::{header, HeaderMap, Method};
use serde_json::{json, Value};
use sha2::{Digest, Sha256};
use std::{io::{BufRead, BufReader}, process::{Child, Command, Stdio}, sync::{atomic::Ordering, mpsc}, time::{Duration, Instant}};

const CODE_LIFE: Duration = Duration::from_secs(300);

#[derive(Default)]
pub(crate) struct Link {
    host: Option<String>,
    child: Option<Child>,
    code: Option<(String, Instant)>,
    /// Appareils en attente d'approbation : (identifiant, nom, clé, arrivée).
    pending: Vec<(String, String, String, Instant)>,
}

impl Link {
    fn close(&mut self) {
        if let Some(mut child) = self.child.take() {
            let _ = child.kill();
            let _ = child.wait();
        }
        self.host = None;
        self.code = None;
        self.pending.clear();
    }
}

impl Drop for Link {
    fn drop(&mut self) {
        self.close();
    }
}

fn hash(key: &str) -> String {
    Sha256::digest(key.as_bytes()).iter().map(|b| format!("{b:02x}")).collect()
}

/// Ouvre le tunnel rapide de Cloudflare et rend son nom d'hôte.
fn tunnel(port: u16) -> Result<(Child, String)> {
    let program = std::env::var_os("ADES_CLOUDFLARED").filter(|v| !v.is_empty()).unwrap_or_else(|| "cloudflared".into());
    let mut child = Command::new(program)
        .args(["tunnel", "--no-autoupdate", "--url", &format!("http://127.0.0.1:{port}")])
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::piped())
        .spawn()
        .map_err(|_| refused("Pour ouvrir ADES SYSTEM depuis un téléphone, installe cloudflared (developers.cloudflare.com) puis réessaie."))?;
    let log = child.stderr.take().ok_or_else(|| refused("Tunnel impossible"))?;
    let (found, wait) = mpsc::channel();
    std::thread::spawn(move || {
        let address = regex::Regex::new(r"https://([a-z0-9-]+\.trycloudflare\.com)").expect("expression fixe");
        // Le journal est lu jusqu'au bout : sinon le tunnel se bloque quand le tampon est plein.
        for line in BufReader::new(log).lines().map_while(std::result::Result::ok) {
            if let Some(hit) = address.captures(&line).filter(|c| &c[1] != "api.trycloudflare.com") {
                let _ = found.send(hit[1].to_string());
            }
        }
    });
    match wait.recv_timeout(Duration::from_secs(40)) {
        Ok(host) => Ok((child, host)),
        Err(_) => {
            let _ = child.kill();
            let _ = child.wait();
            Err(refused("Le tunnel Cloudflare ne s'est pas ouvert. Vérifie la connexion internet."))
        }
    }
}

/// Une requête venue d'ailleurs : par le tunnel, ou pour un autre nom que cette machine.
pub(crate) fn remote(headers: &HeaderMap, local_host: bool) -> bool {
    headers.contains_key("cf-connecting-ip") || !local_host
}

/// Ce qu'un appareil distant approuvé peut faire. Le Vault, le terminal, l'envoi, la mise en ligne
/// et la suppression restent sur l'ordinateur : une liste fermée, tout le reste est refusé.
pub(crate) fn permitted(method: &Method, path: &str) -> bool {
    if matches!(*method, Method::GET | Method::HEAD) {
        return !["/api/vault", "/api/ui/term", "/api/ui/connect", "/api/tools", "/api/ui/cloud", "/ouvrir/"].iter().any(|p| path.starts_with(p));
    }
    ["/api/ui/chat", "/api/ui/write", "/api/ui/upload", "/api/ui/onebot/say"].contains(&path)
}

impl App {
    fn linking(&self) -> std::sync::MutexGuard<'_, Link> {
        self.link.lock().unwrap_or_else(|e| e.into_inner())
    }

    /// Vrai si le nom demandé est celui du tunnel ouvert.
    pub(crate) fn linked_host(&self, host: &str) -> bool {
        self.linking().host.as_deref() == Some(host)
    }

    pub(crate) fn known_device(&self, headers: &HeaderMap) -> bool {
        headers.get_all(header::COOKIE).iter().filter_map(|v| v.to_str().ok()).flat_map(|v| v.split(';'))
            .filter_map(|c| c.trim().strip_prefix("ades_device="))
            .any(|key| self.db.all("select id from devices where hash=?", [hash(key)]).is_ok_and(|rows| !rows.is_empty()))
    }

    /// Ouvre l'accès et donne un nouveau code, à montrer en QR code.
    pub(crate) fn connect_start(&self) -> Result<Value> {
        let known = self.linking().host.clone();
        let host = match known {
            Some(host) => host,
            None => {
                let (child, host) = match std::env::var("ADES_PUBLIC_HOST").ok().filter(|v| !v.is_empty()) {
                    Some(host) => (None, host),
                    None => tunnel(self.port.load(Ordering::SeqCst)).map(|(c, h)| (Some(c), h))?,
                };
                let mut link = self.linking();
                link.child = child;
                link.host = Some(host.clone());
                host
            }
        };
        let code = secret()?;
        self.linking().code = Some((code.clone(), Instant::now()));
        let url = format!("https://{host}/appareil#{code}");
        let qr = qrcode::QrCode::new(url.as_bytes()).map_err(|_| refused("QR code impossible"))?;
        Ok(json!({ "url": url, "qr": qr.render::<qrcode::render::svg::Color>().min_dimensions(220, 220).build(), "seconds": CODE_LIFE.as_secs() }))
    }

    pub(crate) fn connect_status(&self) -> Result<Value> {
        let (host, pending) = {
            let mut link = self.linking();
            link.pending.retain(|p| p.3.elapsed() < CODE_LIFE);
            (link.host.clone(), link.pending.iter().map(|p| json!({ "id": p.0, "name": p.1 })).collect::<Vec<_>>())
        };
        let devices: Vec<Value> = self.db.all("select id,name,at from devices order by at", [])?.iter().map(|d| json!({ "id": text(d, "id"), "name": text(d, "name"), "at": text(d, "at") })).collect();
        Ok(json!({ "host": host, "pending": pending, "devices": devices }))
    }

    pub(crate) fn connect_stop(&self) {
        self.linking().close();
    }

    /// Le téléphone présente le code du QR : il attend alors l'approbation. Le code ne sert qu'une fois.
    pub(crate) fn connect_join(&self, code: &str, name: &str) -> Result<Value> {
        let key = secret()?;
        let mut link = self.linking();
        if !link.code.as_ref().is_some_and(|(c, at)| c == code && at.elapsed() < CODE_LIFE) {
            return Err(refused("Ce code ne marche plus. Demande un nouveau QR code sur l'ordinateur."));
        }
        link.code = None;
        let name: String = name.chars().filter(|c| !c.is_control()).take(40).collect();
        let name = if name.trim().is_empty() { "Appareil".to_string() } else { name.trim().to_string() };
        link.pending.push((crate::db::uid(), name, key.clone(), Instant::now()));
        Ok(json!({ "key": key }))
    }

    /// Décision prise sur l'ordinateur.
    pub(crate) fn connect_approve(&self, id: &str, ok: bool) -> Result<Value> {
        let found = {
            let mut link = self.linking();
            let at = link.pending.iter().position(|p| p.0 == id).ok_or_else(|| refused("Demande expirée"))?;
            link.pending.remove(at)
        };
        if ok {
            self.db.run("insert into devices(id,name,hash,at) values(?,?,?,?)", [&found.0, &found.1, &hash(&found.2), &now()])?;
        }
        self.connect_status()
    }

    pub(crate) fn connect_revoke(&self, id: &str) -> Result<Value> {
        self.db.run("delete from devices where id=?", [id])?;
        self.connect_status()
    }

    /// « ok » une fois approuvé, « wait » tant que l'ordinateur n'a pas répondu.
    pub(crate) fn connect_wait(&self, key: &str) -> Result<&'static str> {
        if !self.db.all("select id from devices where hash=?", [hash(key)])?.is_empty() {
            return Ok("ok");
        }
        if self.linking().pending.iter().any(|p| p.2 == key) {
            return Ok("wait");
        }
        Err(refused("Refusé sur l'ordinateur, ou demande expirée."))
    }
}

/// La page que voit le téléphone avant d'être approuvé.
pub(crate) const PAGE: &str = r#"<!doctype html><html lang="fr"><meta charset="utf-8"><meta name="viewport" content="width=device-width,initial-scale=1"><title>ADES SYSTEM</title>
<style>body{margin:0;min-height:100vh;display:grid;place-items:center;background:#0B0A12;color:#E8E6F5;font:16px system-ui}main{width:min(320px,90vw);display:grid;gap:12px;text-align:center}input,button{font:inherit;border:0;border-radius:10px;padding:13px}input{background:#1C1A2E;color:inherit}button{background:#7B6EF6;color:#0B0A12;font-weight:700}</style>
<main><h1>ADES SYSTEM</h1><p id="s">Donne un nom à cet appareil.</p><input id="n" placeholder="Mon téléphone" maxlength="40"><button id="b">Demander l'accès</button></main>
<script>
const code=location.hash.slice(1),s=document.getElementById('s'),b=document.getElementById('b'),n=document.getElementById('n');
history.replaceState(null,'',location.pathname);
const post=(u,d)=>fetch(u,{method:'POST',headers:{'content-type':'application/json'},body:JSON.stringify(d)}).then(async r=>{const j=await r.json();if(!r.ok)throw new Error(j.message);return j});
b.onclick=async()=>{b.disabled=true;try{const{key}=await post('/api/appareil/join',{code,name:n.value});s.textContent="Approuve cet appareil sur l'ordinateur.";n.hidden=b.hidden=true;
const t=setInterval(async()=>{try{const r=await post('/api/appareil/wait',{key});if(r.state==='ok'){clearInterval(t);location.replace('/')}}catch(e){clearInterval(t);s.textContent=e.message}},2000)}catch(e){s.textContent=e.message;b.disabled=false}};
</script>"#;
