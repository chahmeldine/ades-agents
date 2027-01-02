//! Le vrai navigateur du widget : Chrome ou Edge de la machine, affiché dans ADÈS et conduit par la personne
//! comme par l'agent qui pilote. Mêmes règles que le navigateur des agents : ni fichiers de la machine, ni interface
//! d'ADÈS, et un champ de mot de passe n'est ni lu ni rempli par un agent.

use crate::{browser::{allowed, Browser}, error::{refused, Result}, App};
use serde::Deserialize;
use serde_json::{json, Value};
use std::{collections::HashMap, io::ErrorKind, sync::{mpsc, Arc, Condvar, Mutex}, time::{Duration, Instant}};
use tungstenite::{stream::MaybeTlsStream, Message};

/// Sans personne devant, le navigateur se ferme.
const IDLE: Duration = Duration::from_secs(300);

/// Une page qui ouvrirait un onglet reste dans le widget, qui n'en a qu'un.
const ONE_TAB: &str = r#"(() => {
  addEventListener("click", (e) => { const a = e.composedPath().find((x) => x.tagName === "A"); if (a && a.target && a.target !== "_self") a.target = "_self"; }, true);
  window.open = (u) => { if (u) location.href = u; return null; };
})()"#;

/// Ce qui se voit et se touche, avec sa place. Un champ de mot de passe est annoncé, jamais lu.
const LOOK: &str = r#"(() => {
  const WANTED = "a[href],button,input,textarea,select,summary,[role=button],[role=link],[role=menuitem],[role=option],[role=tab],[role=checkbox],[role=radio],[role=switch],[role=combobox],[contenteditable=true],[contenteditable=''],[onclick]";
  const list = [], far = [], W = innerWidth, H = innerHeight;
  const text = (t, n) => (t || "").trim().replace(/\s+/g, " ").slice(0, n);
  const top = (x, y) => { let e = document.elementFromPoint(x, y); while (e?.shadowRoot) { const d = e.shadowRoot.elementFromPoint(x, y); if (!d || d === e) break; e = d; } return e; };
  const within = (a, b) => { for (let e = b; e; e = e.parentNode || e.host) if (e === a) return true; return false; };
  const walk = (root) => { for (const e of root.querySelectorAll("*")) {
    if (e.shadowRoot) walk(e.shadowRoot);
    if (list.length >= 150) return;
    if (!e.matches(WANTED) && !(getComputedStyle(e).cursor === "pointer" && e.parentElement && getComputedStyle(e.parentElement).cursor !== "pointer")) continue;
    if (e.disabled || e.type === "hidden") continue;
    const r = e.getBoundingClientRect(), x = r.left + r.width / 2, y = r.top + r.height / 2;
    if (r.width < 3 || r.height < 3 || getComputedStyle(e).visibility === "hidden") continue;
    // Plus bas ou plus haut dans la page : listé aussi, le geste fera défiler jusqu'à lui.
    if (y < 0 || y > H) { if (far.length < 150 && x >= 0 && x <= W && y + scrollY >= 0) far.push(e); continue; }
    if (x < 0 || x > W) continue;
    const at = top(x, y); if (!at || !(within(e, at) || within(at, e) || [...(e.labels || [])].some((l) => within(l, at)))) continue;
    list.push(e);
  } };
  walk(document);
  list.push(...far.slice(0, 150 - list.length));
  // Le nom d'un champ : son étiquette, sans le contenu du champ lui-même.
  const named = (l) => { if (!l) return ""; const w = document.createTreeWalker(l, NodeFilter.SHOW_TEXT); let out = ""; while (w.nextNode()) if (!w.currentNode.parentElement.closest("select,textarea,button,script,style")) out += " " + w.currentNode.nodeValue; return out.trim(); };
  window.__ades = list;
  const items = list.map((e, id) => {
    const r = e.getBoundingClientRect(), tag = e.tagName, type = (e.type || "").toLowerCase(), form = e.form || e.closest?.("form");
    const secret = type === "password" || /one-time|password|cc-/.test(e.autocomplete || "");
    const kind = secret ? "champ secret" : tag === "SELECT" ? "liste" : tag === "TEXTAREA" ? "champ" : e.isContentEditable ? "document" : tag === "INPUT" ? (["checkbox", "radio"].includes(type) ? "case" : ["submit", "button", "image", "reset"].includes(type) ? "bouton" : type === "file" ? "fichier" : "champ") : tag === "A" ? "lien" : "bouton";
    const label = text(e.getAttribute("aria-label") || named(e.labels?.[0]) || e.placeholder || (kind === "bouton" && tag === "INPUT" ? e.value : "") || e.innerText || e.title || e.querySelector?.("img")?.alt || e.name || "", 90);
    const value = secret ? "" : tag === "SELECT" ? text(e.selectedOptions[0]?.text, 80) + " (choix : " + [...e.options].map((o) => text(o.text, 40)).join(", ").slice(0, 500) + ")" : kind === "case" ? (e.checked ? "cochée" : "décochée") : kind === "champ" ? text(e.value, 600) : kind === "document" ? text(e.innerText, 1200) : "";
    const free = !form || form.matches("[role=search]") || [...form.elements].every((f) => ["search", "submit", "button", "hidden", "image"].includes(f.type) || /^(q|query|s|search|recherche)$/i.test(f.name || ""));
    const sends = !!form && !free && (tag === "BUTTON" || tag === "INPUT") && (type === "submit" || type === "image");
    return { id, kind: kind + (r.top + r.height / 2 > H ? " (plus bas)" : r.top + r.height / 2 < 0 ? " (plus haut)" : ""), label, value, x: r.left + r.width / 2, y: r.top + r.height / 2, sends, free };
  });
  const more = document.documentElement.scrollHeight - scrollY - H;
  return { url: location.href, title: document.title, text: (document.body?.innerText || "").slice(0, 5000), more: more > 40, items };
})()"#;

#[derive(Default, Clone)]
struct View {
    n: u64,
    image: Arc<Vec<u8>>,
    url: String,
    title: String,
    loading: bool,
    /// Ce qu'une fenêtre d'alerte de la page a dit.
    said: String,
    closed: bool,
}

struct Order {
    method: &'static str,
    params: Value,
    reply: Option<mpsc::Sender<std::result::Result<Value, String>>>,
}

pub(crate) struct Live {
    orders: Mutex<mpsc::Sender<Order>>,
    view: Arc<(Mutex<View>, Condvar)>,
    used: Arc<Mutex<Instant>>,
}

pub(crate) type Lives = Mutex<HashMap<String, Arc<Live>>>;

fn lock<T>(m: &Mutex<T>) -> std::sync::MutexGuard<'_, T> {
    m.lock().unwrap_or_else(|e| e.into_inner())
}

/// Ce que la page d'ADÈS demande au navigateur.
#[derive(Deserialize)]
#[serde(tag = "op", rename_all = "lowercase")]
pub(crate) enum Ask {
    Open { url: String, w: u32, h: u32, scale: f64 },
    Size { w: u32, h: u32, scale: f64 },
    Back,
    Forward,
    Reload,
    Mouse { kind: String, x: f64, y: f64, #[serde(default)] button: String, #[serde(default)] count: u8, #[serde(default)] mods: u8 },
    Wheel { x: f64, y: f64, dx: f64, dy: f64 },
    Key { key: String, code: String, vk: u32, #[serde(default)] text: String, #[serde(default)] mods: u8 },
    Text { text: String },
    Copy,
    Pick { index: u32 },
    Look,
    /// Amène un élément à l'écran et dit où il est.
    Show { id: u32 },
    /// Un geste de l'agent sur un élément de la dernière lecture.
    Act { id: u32, r#do: String, #[serde(default)] text: String, #[serde(default)] dx: f64, #[serde(default)] dy: f64 },
    Close,
}

impl Live {
    fn start(app: &App, project: &str, space: &str) -> Result<Live> {
        let port = app.port.load(std::sync::atomic::Ordering::SeqCst);
        let blocked: Vec<String> = ["127.0.0.1", "localhost", "[::1]", "0.0.0.0"].iter().flat_map(|h| ["api", "ouvrir", "_nuxt"].map(|p| format!("*://{h}:{port}/{p}/*"))).chain(["file://*".to_string()]).collect();
        let profile = app.data.join("navigateur").join(crate::publish::space_scope(project, &format!("widget-{space}")));
        let mut browser = Browser::start(&profile, &blocked)?;
        browser.send("Page.enable", json!({}))?;
        browser.send("Page.addScriptToEvaluateOnNewDocument", json!({ "source": ONE_TAB }))?;
        browser.send("Emulation.setFocusEmulationEnabled", json!({ "enabled": true }))?;
        if let MaybeTlsStream::Plain(stream) = browser.socket.get_ref() {
            stream.set_nonblocking(true)?;
        }
        let (orders, receive) = mpsc::channel();
        let view = Arc::new((Mutex::new(View::default()), Condvar::new()));
        let used = Arc::new(Mutex::new(Instant::now()));
        let (shown, seen) = (view.clone(), used.clone());
        std::thread::spawn(move || {
            turn(&mut browser, &receive, &shown, &seen);
            browser.leave();
            let mut v = lock(&shown.0);
            v.closed = true;
            v.n += 1;
            drop(v);
            shown.1.notify_all();
        });
        Ok(Live { orders: Mutex::new(orders), view, used })
    }

    fn tell(&self, method: &'static str, params: Value) -> Result<()> {
        lock(&self.orders).send(Order { method, params, reply: None }).map_err(|_| refused("Le navigateur s'est fermé"))
    }

    fn call(&self, method: &'static str, params: Value) -> Result<Value> {
        let (reply, answer) = mpsc::channel();
        lock(&self.orders).send(Order { method, params, reply: Some(reply) }).map_err(|_| refused("Le navigateur s'est fermé"))?;
        answer.recv_timeout(Duration::from_secs(20)).map_err(|_| refused("La page ne répond pas"))?.map_err(refused)
    }

    fn eval(&self, expression: &str) -> Result<Value> {
        Ok(self.call("Runtime.evaluate", json!({ "expression": expression, "returnByValue": true }))?["result"]["value"].clone())
    }

    /// Attend que la page ait fini de bouger après un geste (8 s au plus).
    fn settle(&self) {
        std::thread::sleep(Duration::from_millis(350));
        let start = Instant::now();
        while start.elapsed() < Duration::from_secs(8) && !self.eval("document.readyState").is_ok_and(|v| v == "complete") {
            std::thread::sleep(Duration::from_millis(150));
        }
    }

    fn size(&self, w: u32, h: u32, scale: f64) -> Result<()> {
        let (w, h, scale) = (w.clamp(200, 2600), h.clamp(150, 2600), scale.clamp(1.0, 2.0));
        self.tell("Emulation.setDeviceMetricsOverride", json!({ "width": w, "height": h, "deviceScaleFactor": scale, "mobile": false }))?;
        self.tell("Page.startScreencast", json!({ "format": "jpeg", "quality": 80, "maxWidth": (f64::from(w) * scale) as u32, "maxHeight": (f64::from(h) * scale) as u32, "everyNthFrame": 1 }))
    }

    fn press(&self, x: f64, y: f64, count: u8) -> Result<()> {
        self.tell("Input.dispatchMouseEvent", json!({ "type": "mouseMoved", "x": x, "y": y }))?;
        for n in 1..=count {
            self.tell("Input.dispatchMouseEvent", json!({ "type": "mousePressed", "x": x, "y": y, "button": "left", "buttons": 1, "clickCount": n }))?;
            self.call("Input.dispatchMouseEvent", json!({ "type": "mouseReleased", "x": x, "y": y, "button": "left", "clickCount": n }))?;
        }
        Ok(())
    }

    /// Un geste de l'agent : de vrais événements de souris et de clavier, au centre de l'élément.
    fn act(&self, id: u32, what: &str, text: &str, dx: f64, dy: f64) -> Result<String> {
        let here = self.eval(&format!("(() => {{ const e = (window.__ades || [])[{id}]; if (!e || !e.isConnected) return null; if ('{}' !== 'scroll') e.scrollIntoView({{ block: 'nearest', inline: 'nearest', behavior: 'instant' }}); const r = e.getBoundingClientRect(), t = (e.type || '').toLowerCase(); return {{ x: r.left + r.width / 2, y: r.top + r.height / 2, secret: t === 'password' || t === 'file' || /one-time|password|cc-/.test(e.autocomplete || ''), select: e.tagName === 'SELECT', tick: t === 'checkbox' || t === 'radio', set: ['date', 'time', 'datetime-local', 'month', 'week', 'range', 'color'].includes(t), edit: e.isContentEditable || e.tagName === 'INPUT' || e.tagName === 'TEXTAREA' }}; }})()", if what == "scroll" { "scroll" } else { "" }))?;
        let (Some(x), Some(y)) = (here["x"].as_f64(), here["y"].as_f64()) else { return Ok("l'élément n'est plus sur la page".into()) };
        let value = json!(text).to_string();
        let done = match what {
            "scroll" => {
                self.call("Input.dispatchMouseEvent", json!({ "type": "mouseWheel", "x": x, "y": y, "deltaX": dx, "deltaY": if dy == 0.0 { 400.0 } else { dy } }))?;
                "défilement fait".to_string()
            }
            "drag" => {
                self.tell("Input.dispatchMouseEvent", json!({ "type": "mousePressed", "x": x, "y": y, "button": "left", "buttons": 1, "clickCount": 1 }))?;
                for i in 1..=10 {
                    self.call("Input.dispatchMouseEvent", json!({ "type": "mouseMoved", "x": x + dx * f64::from(i) / 10.0, "y": y + dy * f64::from(i) / 10.0, "button": "left", "buttons": 1 }))?;
                }
                self.call("Input.dispatchMouseEvent", json!({ "type": "mouseReleased", "x": x + dx, "y": y + dy, "button": "left", "clickCount": 1 }))?;
                "élément glissé".into()
            }
            "type" if here["secret"] == true => "ce champ est secret : c'est à la personne de le remplir, dans la page".into(),
            "type" if here["select"] == true => {
                let ok = self.eval(&format!("(() => {{ const e = window.__ades[{id}], v = {value}.trim().toLowerCase(), o = [...e.options]; const f = o.find((x) => x.text.trim().toLowerCase() === v || x.value.toLowerCase() === v) || o.find((x) => x.text.toLowerCase().includes(v)); if (!f) return false; e.value = f.value; e.dispatchEvent(new Event('input', {{ bubbles: true }})); e.dispatchEvent(new Event('change', {{ bubbles: true }})); return true; }})()"))?;
                if ok == true { "choix fait".into() } else { format!("« {text} » n'est pas dans la liste") }
            }
            "type" if here["set"] == true => {
                self.eval(&format!("(() => {{ const e = window.__ades[{id}]; Object.getOwnPropertyDescriptor(HTMLInputElement.prototype, 'value').set.call(e, {value}); e.dispatchEvent(new Event('input', {{ bubbles: true }})); e.dispatchEvent(new Event('change', {{ bubbles: true }})); }})()"))?;
                "champ réglé".into()
            }
            "type" if here["tick"] != true && here["edit"] == true => {
                self.press(x, y, 1)?;
                self.eval(&format!("(() => {{ const e = window.__ades[{id}]; e.focus(); if (e.select) e.select(); else {{ const r = document.createRange(); r.selectNodeContents(e); const s = getSelection(); s.removeAllRanges(); s.addRange(r); }} }})()"))?;
                if text.is_empty() {
                    self.eval("document.execCommand('delete')")?;
                } else {
                    self.call("Input.insertText", json!({ "text": text }))?;
                }
                "champ rempli".into()
            }
            "type" if here["tick"] != true => "cet élément ne se remplit pas".into(),
            _ => {
                self.press(x, y, if what == "double" { 2 } else { 1 })?;
                "clic fait".into()
            }
        };
        self.settle();
        Ok(done)
    }

    /// Attend une image plus récente que `after` (10 s au plus) : adresse, titre, chargement et image.
    pub(crate) fn frame(&self, after: u64) -> (u64, Arc<Vec<u8>>, Value) {
        *lock(&self.used) = Instant::now();
        let guard = lock(&self.view.0);
        let (v, _) = self.view.1.wait_timeout_while(guard, Duration::from_secs(10), |v| v.n <= after && !v.closed).unwrap_or_else(|e| e.into_inner());
        (v.n, v.image.clone(), json!({ "url": v.url, "title": v.title, "loading": v.loading, "said": v.said, "closed": v.closed }))
    }
}

/// Le fil qui tient la liaison avec le navigateur : il envoie les ordres et range les images reçues.
fn turn(browser: &mut Browser, orders: &mpsc::Receiver<Order>, view: &(Mutex<View>, Condvar), used: &Mutex<Instant>) {
    let mut waiting: HashMap<u64, mpsc::Sender<std::result::Result<Value, String>>> = HashMap::new();
    let change = |f: &dyn Fn(&mut View)| {
        let mut v = lock(&view.0);
        f(&mut v);
        v.n += 1;
        drop(v);
        view.1.notify_all();
    };
    loop {
        let mut idle = true;
        loop {
            match orders.try_recv() {
                Ok(o) => {
                    idle = false;
                    let Some(id) = browser.post(o.method, o.params) else { return };
                    if let Some(reply) = o.reply {
                        waiting.insert(id, reply);
                    }
                }
                Err(mpsc::TryRecvError::Empty) => break,
                Err(mpsc::TryRecvError::Disconnected) => return,
            }
        }
        match browser.socket.read() {
            Ok(Message::Text(raw)) => {
                idle = false;
                let m: Value = serde_json::from_str(raw.as_str()).unwrap_or(Value::Null);
                if let Some(id) = m["id"].as_u64() {
                    if let Some(reply) = waiting.remove(&id) {
                        let _ = reply.send(m["error"]["message"].as_str().map_or_else(|| Ok(m["result"].clone()), |e| Err(format!("Navigateur : {e}"))));
                    }
                    continue;
                }
                let p = &m["params"];
                match m["method"].as_str().unwrap_or_default() {
                    "Page.screencastFrame" => {
                        use base64::Engine as _;
                        let image = Arc::new(base64::engine::general_purpose::STANDARD.decode(p["data"].as_str().unwrap_or_default()).unwrap_or_default());
                        change(&|v| v.image = image.clone());
                        browser.post("Page.screencastFrameAck", json!({ "sessionId": p["sessionId"] }));
                    }
                    "Page.frameNavigated" if p["frame"]["parentId"].is_null() => change(&|v| (v.url, v.title, v.said) = (p["frame"]["url"].as_str().unwrap_or_default().into(), String::new(), String::new())),
                    "Page.navigatedWithinDocument" => {
                        // Seule la page elle-même compte, pas ses cadres.
                        let url = p["url"].as_str().unwrap_or_default();
                        let same = |v: &View| reqwest::Url::parse(&v.url).ok().zip(reqwest::Url::parse(url).ok()).is_some_and(|(a, b)| a.origin() == b.origin());
                        change(&|v| if same(v) { v.url = url.into() });
                    }
                    "Page.frameStartedLoading" => change(&|v| v.loading = true),
                    "Page.loadEventFired" | "Page.frameStoppedLoading" => change(&|v| v.loading = false),
                    "Page.javascriptDialogOpening" => {
                        // Une question de la page (« confirm ») reçoit non ; une simple alerte est montrée puis fermée.
                        let kind = p["type"].as_str().unwrap_or_default();
                        browser.post("Page.handleJavaScriptDialog", json!({ "accept": matches!(kind, "alert" | "beforeunload") }));
                        change(&|v| v.said = p["message"].as_str().unwrap_or_default().chars().take(300).collect());
                    }
                    _ => {}
                }
            }
            Ok(Message::Close(_)) => return,
            Ok(_) => {}
            Err(tungstenite::Error::Io(e)) if matches!(e.kind(), ErrorKind::WouldBlock | ErrorKind::Interrupted) => {}
            Err(_) => return,
        }
        if idle {
            if lock(used).elapsed() > IDLE {
                return;
            }
            let _ = browser.socket.flush();
            std::thread::sleep(Duration::from_millis(5));
        }
    }
}

impl App {
    pub(crate) fn live(&self, project: &str, space: &str) -> Option<Arc<Live>> {
        let live = lock(&self.lives).get(&format!("{project}|{space}")).cloned()?;
        let closed = lock(&live.view.0).closed;
        (!closed).then_some(live)
    }

    /// Un ordre de la page. Le navigateur démarre à la première adresse ouverte.
    pub(crate) fn live_ask(&self, project: &str, space: &str, ask: Ask) -> Result<Value> {
        if let Ask::Close = ask {
            // Sans aucun autre détenteur, le fil du navigateur s'arrête et ferme Chrome.
            let Some(live) = lock(&self.lives).remove(&format!("{project}|{space}")) else { return Ok(Value::Null) };
            let view = live.view.clone();
            drop(live);
            let _ = view.1.wait_timeout_while(lock(&view.0), Duration::from_secs(5), |v| !v.closed);
            return Ok(Value::Null);
        }
        let live = match (&ask, self.live(project, space)) {
            (_, Some(live)) => live,
            (Ask::Open { .. }, None) => {
                let mut all = lock(&self.lives);
                let key = format!("{project}|{space}");
                // L'ancien a pu se fermer seul, ou un autre onglet vient de l'ouvrir.
                match all.get(&key).filter(|l| !lock(&l.view.0).closed) {
                    Some(live) => live.clone(),
                    None => {
                        let live = Arc::new(Live::start(self, project, space)?);
                        all.insert(key, live.clone());
                        live
                    }
                }
            }
            _ => return Err(refused("Aucune page ouverte")),
        };
        *lock(&live.used) = Instant::now();
        match ask {
            Ask::Open { url, w, h, scale } => {
                let port = self.port.load(std::sync::atomic::Ordering::SeqCst);
                let url = match url.strip_prefix("space:") {
                    // Un fichier du Space : par son adresse secrète, la seule d'ADÈS que ce navigateur atteint.
                    Some(path) => format!("http://127.0.0.1:{port}/apercu/{}/{path}", self.preview_address(project, space)?),
                    None => allowed(&url, port)?.to_string(),
                };
                live.size(w, h, scale)?;
                let out = live.call("Page.navigate", json!({ "url": url }))?;
                if let Some(e) = out["errorText"].as_str().filter(|e| *e != "net::ERR_ABORTED") {
                    return Err(refused(format!("Cette page ne s'ouvre pas ({e})")));
                }
            }
            Ask::Size { w, h, scale } => live.size(w, h, scale)?,
            Ask::Back => { live.eval("history.back()")?; }
            Ask::Forward => { live.eval("history.forward()")?; }
            Ask::Reload => live.tell("Page.reload", json!({}))?,
            Ask::Mouse { kind, x, y, button, count, mods } => {
                let name = match kind.as_str() { "down" => "mousePressed", "up" => "mouseReleased", _ => "mouseMoved" };
                let button = ["left", "right", "middle"].into_iter().find(|b| *b == button).unwrap_or("none");
                if kind == "down" && button == "left" {
                    // Une liste native ne se dessine pas dans l'image : l'interface l'affiche elle-même.
                    let list = live.eval(&format!("(() => {{ let e = document.elementFromPoint({x}, {y}); while (e?.shadowRoot) {{ const d = e.shadowRoot.elementFromPoint({x}, {y}); if (!d || d === e) break; e = d; }} if (e?.tagName !== 'SELECT' || e.disabled || e.multiple) return null; window.__adesList = e; const r = e.getBoundingClientRect(); return {{ x: r.left, y: r.bottom, w: r.width, on: e.selectedIndex, options: [...e.options].slice(0, 400).map((o) => o.text) }}; }})()"))?;
                    if !list.is_null() {
                        return Ok(json!({ "list": list }));
                    }
                }
                live.tell("Input.dispatchMouseEvent", json!({ "type": name, "x": x, "y": y, "button": button, "buttons": if kind == "up" { 0 } else if button == "left" { 1 } else { 0 }, "clickCount": count, "modifiers": mods }))?;
            }
            Ask::Wheel { x, y, dx, dy } => live.tell("Input.dispatchMouseEvent", json!({ "type": "mouseWheel", "x": x, "y": y, "deltaX": dx, "deltaY": dy }))?,
            Ask::Key { key, code, vk, text, mods } => {
                let mut down = json!({ "type": if text.is_empty() { "rawKeyDown" } else { "keyDown" }, "key": key, "code": code, "windowsVirtualKeyCode": vk, "modifiers": mods });
                if !text.is_empty() {
                    down["text"] = text.into();
                }
                // Sans fenêtre, les raccourcis d'édition doivent être nommés.
                if mods & 6 != 0 {
                    if let Some(c) = [("a", "selectAll"), ("z", "undo"), ("y", "redo"), ("x", "cut")].iter().find(|c| c.0 == key.to_lowercase()) {
                        down["commands"] = json!([c.1]);
                    }
                }
                live.tell("Input.dispatchKeyEvent", down)?;
                live.call("Input.dispatchKeyEvent", json!({ "type": "keyUp", "key": key, "code": code, "windowsVirtualKeyCode": vk, "modifiers": mods }))?;
            }
            Ask::Text { text } => { live.call("Input.insertText", json!({ "text": text }))?; }
            Ask::Copy => return Ok(json!({ "text": live.eval("(() => { const e = document.activeElement; return e && e.type !== 'password' && typeof e.selectionStart === 'number' && e.selectionEnd > e.selectionStart ? e.value.slice(e.selectionStart, e.selectionEnd) : String(getSelection()); })()")? })),
            Ask::Pick { index } => { live.eval(&format!("(() => {{ const e = window.__adesList; if (!e) return; e.selectedIndex = {index}; e.dispatchEvent(new Event('input', {{ bubbles: true }})); e.dispatchEvent(new Event('change', {{ bubbles: true }})); }})()"))?; }
            Ask::Look => {
                live.settle();
                return live.eval(LOOK);
            }
            Ask::Show { id } => {
                let at = live.eval(&format!("(() => {{ const e = (window.__ades || [])[{id}]; if (!e || !e.isConnected) return null; const q = e.getBoundingClientRect(); e.scrollIntoView({{ block: q.top < 0 || q.bottom > innerHeight ? 'center' : 'nearest', inline: 'nearest', behavior: 'instant' }}); const r = e.getBoundingClientRect(); return {{ x: r.left + r.width / 2, y: r.top + r.height / 2 }}; }})()"))?;
                return Ok(at);
            }
            Ask::Act { id, r#do, text, dx, dy } => return Ok(json!({ "done": live.act(id, &r#do, &text, dx, dy)? })),
            Ask::Close => {}
        }
        Ok(json!({ "ok": true }))
    }
}
