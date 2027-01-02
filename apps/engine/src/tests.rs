use super::*;
use axum::{body::Body, http::Request};
use subscriptions::{state_of, State as Sub, Tool};
use tower::ServiceExt;

fn temp(name: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!("ades-{name}-{}", std::process::id()));
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(&dir).unwrap();
    dir
}

async fn call(data: &std::path::Path, method: &str, uri: &str, host: &str, origin: Option<&str>, body: &str) -> (StatusCode, String) {
    let mut req = Request::builder().method(method).uri(uri).header("host", host).header("content-type", "application/json");
    if let Some(o) = origin {
        req = req.header("origin", o);
    }
    let res = router(App::new(data.to_path_buf(), data.join("workspace"), OsString::new()).unwrap()).oneshot(req.body(Body::from(body.to_string())).unwrap()).await.unwrap();
    let status = res.status();
    let bytes = axum::body::to_bytes(res.into_body(), usize::MAX).await.unwrap();
    (status, String::from_utf8_lossy(&bytes).into_owned())
}

#[tokio::test]
async fn les_projets_se_gardent() {
    let d = temp("projets");
    let host = "127.0.0.1:47300";
    assert_eq!(call(&d, "GET", "/api/ui/projects", host, None, "").await, (StatusCode::OK, "{}".into()));
    let sent = r#"{"pNew":[{"id":"a","name":"Orbite"}]}"#;
    assert_eq!(call(&d, "POST", "/api/ui/projects", host, Some("http://127.0.0.1:47300"), sent).await.0, StatusCode::OK);
    assert_eq!(call(&d, "GET", "/api/ui/projects", host, None, "").await.1, sent);
}

#[tokio::test]
async fn une_page_exterieure_est_refusee() {
    let d = temp("porte");
    assert_eq!(call(&d, "GET", "/api/ui/projects", "evil.example", None, "").await.0, StatusCode::FORBIDDEN);
    assert_eq!(call(&d, "POST", "/api/ui/projects", "127.0.0.1:47300", Some("http://evil.example"), "{}").await.0, StatusCode::FORBIDDEN);
}

#[tokio::test]
async fn une_route_pas_portee_le_dit() {
    let d = temp("portage");
    assert_eq!(call(&d, "GET", "/api/ui/store-pas-porte", "localhost", None, "").await.0, StatusCode::NOT_IMPLEMENTED);
}

#[tokio::test]
async fn premiere_arrivee_puis_choix() {
    let d = temp("accueil");
    assert_eq!(call(&d, "GET", "/", "localhost", None, "").await.0, StatusCode::TEMPORARY_REDIRECT);
    assert_eq!(call(&d, "POST", "/api/ui/subscriptions", "localhost", None, r#"{"allowed":["autre"]}"#).await.0, StatusCode::BAD_REQUEST);
    assert_eq!(call(&d, "POST", "/api/ui/subscriptions", "localhost", None, r#"{"allowed":["codex"]}"#).await.0, StatusCode::OK);
    assert_eq!(call(&d, "GET", "/", "localhost", None, "").await.0, StatusCode::OK);
}

#[cfg(unix)]
#[tokio::test]
async fn l_etat_vient_du_code_de_sortie() {
    let d = temp("outils");
    // Des liens vers « true » et « false » : un script tout juste écrit peut encore être « occupé » quand on le lance.
    for (name, program) in [("oui", "true"), ("non", "false")] {
        let target = ["/bin", "/usr/bin"].iter().map(|dir| std::path::Path::new(dir).join(program)).find(|p| p.exists()).unwrap();
        std::os::unix::fs::symlink(target, d.join(name)).unwrap();
    }
    let path = d.clone().into_os_string();
    let tool = |binary, status| Tool { id: "x", name: "X", binary, status };
    assert_eq!(state_of(&tool("oui", Some(&[])), &path).await, Sub::Connected);
    assert_eq!(state_of(&tool("non", Some(&[])), &path).await, Sub::NotConnected);
    assert_eq!(state_of(&tool("oui", None), &path).await, Sub::Unknown);
    assert_eq!(state_of(&tool("absent", Some(&[])), &path).await, Sub::NotInstalled);
}

const HOST: &str = "localhost";

#[tokio::test]
async fn un_space_ecrit_versionne_renomme_et_jette() {
    let d = temp("fichiers");
    let space = r#"{"project":"p1","projectName":"Orbite","space":"coding","spaceName":"Application web","type":"Coding","specs":"Simple"}"#;
    let (status, body) = call(&d, "POST", "/api/ui/space", HOST, None, space).await;
    assert_eq!(status, StatusCode::OK, "{body}");
    let folder = d.join("workspace/Orbite/Application web");
    assert!(fs::read_to_string(folder.join("SPACE.md")).unwrap().contains("## Objectif et règles\nSimple"));

    let q = "project=p1&space=coding";
    for content in ["un", "deux"] {
        let body = format!(r#"{{"path":"a.md","content":"{content}"}}"#);
        assert_eq!(call(&d, "POST", &format!("/api/ui/write?{q}"), HOST, None, &body).await.0, StatusCode::OK);
    }
    assert_eq!(call(&d, "GET", &format!("/api/ui/text?{q}&path=a.md"), HOST, None, "").await.1, r#"{"text":"deux"}"#);
    let fresh = call(&d, "POST", &format!("/api/ui/write?{q}"), HOST, None, r#"{"path":"a.md","content":"x","fresh":true}"#).await;
    assert_eq!(fresh.1, r#"{"path":"a (2).md"}"#);

    assert_eq!(call(&d, "POST", &format!("/api/ui/move?{q}"), HOST, None, r#"{"from":"a.md","to":"docs/b.md"}"#).await.0, StatusCode::OK);
    assert_eq!(call(&d, "POST", &format!("/api/ui/trash?{q}"), HOST, None, r#"{"path":"docs"}"#).await.0, StatusCode::OK);
    assert!(!folder.join("docs").exists());

    let db = db::Db::open(&d).unwrap();
    let a = db.one("select * from artefacts where path='docs/b.md'", []).unwrap().unwrap();
    assert_eq!((db::int(&a, "deleted"), db::int(&a, "version")), (1, 2)); // la première version est toujours gardée
}

#[tokio::test]
async fn rien_ne_sort_du_space() {
    let d = temp("sortie");
    let q = "project=p1&space=coding";
    for path in ["../dehors.txt", "/etc/passwd", ".env", "x/.git/config", "C:/x", "a/../../b"] {
        let body = serde_json::json!({ "path": path, "content": "x" }).to_string();
        let (status, message) = call(&d, "POST", &format!("/api/ui/write?{q}"), HOST, None, &body).await;
        assert_eq!(status, StatusCode::BAD_REQUEST, "{path} : {message}");
    }
    assert_eq!(call(&d, "GET", "/api/ui/files?project=..&space=x", HOST, None, "").await.0, StatusCode::BAD_REQUEST);
}

#[cfg(unix)]
#[tokio::test]
async fn un_lien_symbolique_ne_sort_pas_du_space() {
    let d = temp("lien");
    let folder = d.join("files/p1/coding");
    fs::create_dir_all(&folder).unwrap();
    std::os::unix::fs::symlink("/etc", folder.join("dehors")).unwrap();
    std::os::unix::fs::symlink("/tmp/absent-ades", folder.join("casse")).unwrap();
    for path in ["dehors/passwd", "casse"] {
        assert!(files::inside(&folder, path).is_err(), "{path}");
    }
}

/// Une mission complète avec un faux « claude » : il répond selon le rôle lu dans la demande.
#[cfg(unix)]
#[tokio::test]
async fn une_mission_va_jusqu_a_stable() {
    use std::os::unix::fs::PermissionsExt;
    let d = temp("mission");
    let bin = d.join("bin");
    fs::create_dir_all(&bin).unwrap();
    let answers = [("verify", r#"{"final":"{\"ok\":true}"}"#), ("done", r#"{"final":"Fait."}"#),
        ("write", r#"{"tool":"write_file","args":{"path":"a.md","content":"bonjour"}}"#), ("delegate", r#"{"tool":"delegate_fourth","args":{"task":"ecris","expected":["a.md"]}}"#)];
    for (name, text) in answers {
        fs::write(bin.join(name), serde_json::json!({ "result": text, "is_error": false, "usage": { "input_tokens": 3, "output_tokens": 2 } }).to_string()).unwrap();
    }
    let script = r#"#!/bin/sh
here=$(dirname "$0")
p=$(cat)
case "$p" in
  *"Tu VÉRIFIES"*) cat "$here/verify" ;;
  *"Tu es FOURTH-Producteur"*) case "$p" in *'"tool":"write_file"'*) cat "$here/done" ;; *) cat "$here/write" ;; esac ;;
  *) cat "$here/delegate" ;;
esac
"#;
    let claude = bin.join("claude");
    fs::write(&claude, script).unwrap();
    fs::set_permissions(&claude, fs::Permissions::from_mode(0o755)).unwrap();
    fs::write(d.join("subscriptions.json"), r#"{"allowed":["claude"]}"#).unwrap();
    let path = std::env::join_paths([bin, PathBuf::from("/bin"), PathBuf::from("/usr/bin")]).unwrap();
    let routes = router(App::new(d.clone(), d.join("workspace"), path).unwrap());
    let send = |method: &str, uri: &str, body: &str| {
        let req = Request::builder().method(method).uri(uri).header("host", "localhost").header("content-type", "application/json").body(Body::from(body.to_string())).unwrap();
        let routes = routes.clone();
        async move {
            let res = routes.oneshot(req).await.unwrap();
            let bytes = axum::body::to_bytes(res.into_body(), usize::MAX).await.unwrap();
            serde_json::from_slice::<serde_json::Value>(&bytes).unwrap()
        }
    };
    let chat = r#"{"project":"p","projectName":"Orbite","space":"coding","spaces":[{"key":"coding","name":"Web","type":"Coding","specs":""}],"text":"écris","files":[]}"#;
    assert_eq!(send("POST", "/api/ui/chat", chat).await["ok"], true);
    let mut talk = serde_json::Value::Null;
    for _ in 0..200 {
        talk = send("GET", "/api/ui/chat?project=p&space=coding", "").await;
        if talk["busy"] == false {
            break;
        }
        tokio::time::sleep(std::time::Duration::from_millis(50)).await;
    }
    let last = talk["messages"].as_array().unwrap().last().unwrap()["text"].as_str().unwrap().to_string();
    assert!(last.starts_with("C'est fait, et vérifié."), "{talk}");
    let a = send("GET", "/api/ui/artefact?project=p&space=coding&path=a.md", "").await;
    assert_eq!(a["stable"], true, "{a}");
    let missions = send("GET", "/api/ui/missions", "").await;
    assert_eq!(missions[0]["status"], "done");
    assert_eq!(missions[0]["usage"][0]["model"], "sonnet");
}

/// Le coffre local : la valeur n'apparaît ni dans les réponses ni en clair sur le disque, et se relit côté serveur.
#[tokio::test]
async fn un_secret_range_ne_ressort_pas() {
    let d = temp("coffre");
    let ours = Some("http://localhost");
    let secret = r#"{"key":"MA_CLE","value":"tres-secret-123","project":"p1"}"#;
    assert_eq!(call(&d, "POST", "/api/vault", "localhost", None, secret).await.0, StatusCode::FORBIDDEN);
    assert_eq!(call(&d, "POST", "/api/vault", "localhost", ours, secret).await.0, StatusCode::OK);
    let (status, listed) = call(&d, "GET", "/api/vault", "localhost", None, "").await;
    assert_eq!(status, StatusCode::OK);
    assert!(listed.contains("MA_CLE") && !listed.contains("tres-secret-123"), "{listed}");
    assert!(!String::from_utf8_lossy(&fs::read(d.join("vault.enc")).unwrap()).contains("tres-secret-123"));
    let app = App::new(d.clone(), d.join("workspace"), OsString::new()).unwrap();
    assert_eq!(app.vault().unwrap().get("MA_CLE", Some("p1")).unwrap().as_deref(), Some("tres-secret-123"));
    let login = r#"{"key":"LOGIN_OVH","value":"mot-de-passe-factice","login":{"label":"OVH","url":"ovh.com","username":"alex"}}"#;
    assert_eq!(call(&d, "POST", "/api/vault", "localhost", ours, login).await.0, StatusCode::OK);
    let (_, listed) = call(&d, "GET", "/api/vault", "localhost", None, "").await;
    let listed = listed.to_string();
    assert!(listed.contains("ovh.com") && listed.contains("LOGIN_OVH") && !listed.contains("mot-de-passe-factice"));
}

/// Un apprentissage n'est appliqué qu'après relecture puis validation ; la recherche ne sort pas du périmètre.
#[test]
fn la_memoire_retrouve_dans_son_perimetre() {
    let d = temp("memoire");
    let app = App::new(d.clone(), d.join("workspace"), OsString::new()).unwrap();
    let space = |key: &str, locked: bool| crate::agents::Space { key: key.into(), name: key.into(), r#type: "Office".into(), protect: (locked, locked), ..Default::default() };
    let spaces = [space("ouvert", false), space("ferme", true)];
    for s in &spaces {
        let folder = app.files().space_dir("p1", &s.key).unwrap();
        fs::write(folder.join("note.md"), format!("La livraison du colis {} est prévue jeudi.", s.key)).unwrap();
    }
    let seen = app.context_pack("p1", &spaces, "quand la livraison ?", "ouvert").unwrap();
    assert!(seen.contains("colis ouvert") && !seen.contains("colis ferme"), "{seen}");
    assert!(app.context_pack("p1", &spaces, "quand la livraison ?", "ferme").unwrap().contains("colis ferme"));
    assert!(app.recall("p1", "ouvert", "livraison", "m1").unwrap().is_empty());
}

/// Un point de restauration remet les fichiers d'avant, laisse les secrets dehors, et se défait lui-même.
#[test]
fn un_point_se_restaure() {
    let d = temp("points");
    let app = App::new(d.clone(), d.join("workspace"), OsString::new()).unwrap();
    let folder = app.files().space_dir("p1", "s1").unwrap();
    app.files().save(&folder, "note.md", b"avant").unwrap();
    fs::write(folder.join("cle.pem"), "secret").unwrap();
    let point = app.snapshot("p1", "essai", "Toi", "manuel", Some("s1")).unwrap();
    assert_eq!(point["files"], 1);
    app.files().save(&folder, "note.md", b"apres").unwrap();
    app.files().save(&folder, "ajout.md", b"nouveau").unwrap();
    let done = app.restore_snapshot("p1", point["id"].as_str().unwrap(), "Toi", Some("s1"), "").unwrap();
    assert_eq!(fs::read_to_string(folder.join("note.md")).unwrap(), "avant");
    assert!(!folder.join("ajout.md").exists() && folder.join("cle.pem").exists());
    app.restore_snapshot("p1", done["before"].as_str().unwrap(), "Toi", Some("s1"), "").unwrap();
    assert_eq!(fs::read_to_string(folder.join("note.md")).unwrap(), "apres");
}

/// OneBot ne supprime rien sans la validation de la personne, et ne vise que ce qui est dans sa carte.
#[cfg(unix)]
#[test]
fn onebot_attend_la_personne() {
    use std::os::unix::fs::PermissionsExt;
    let d = temp("onebot");
    let bin = d.join("bin");
    fs::create_dir_all(&bin).unwrap();
    let answer = serde_json::json!({ "result": "{\"cmd\":\"trash\",\"target\":\"file:s1:note.md\"}\n{\"cmd\":\"read\",\"target\":\"file:s1:absent.md\"}\n{\"say\":\"Je te laisse valider.\"}" });
    fs::write(d.join("answer.json"), answer.to_string()).unwrap();
    fs::write(bin.join("claude"), format!("#!/bin/sh\ncat > /dev/null\ncat '{}'\n", d.join("answer.json").display())).unwrap();
    fs::set_permissions(bin.join("claude"), fs::Permissions::from_mode(0o755)).unwrap();
    fs::write(d.join("subscriptions.json"), r#"{"allowed":["claude"]}"#).unwrap();
    let path = std::env::join_paths([bin, "/bin".into(), "/usr/bin".into()]).unwrap();
    let app = std::sync::Arc::new(App::new(d.clone(), d.join("workspace"), path).unwrap());
    let space = crate::agents::Space { key: "s1".into(), name: "Notes".into(), r#type: "Office".into(), ..Default::default() };
    let folder = app.files().space_dir("p1", "s1").unwrap();
    app.files().save(&folder, "note.md", b"a garder").unwrap();
    crate::onebot::activate(&app, "p1", "act").unwrap();
    let out = crate::onebot::converse(&app, "p1", "Essai", vec![space], "supprime la note", None).unwrap();
    assert_eq!(out["results"][0]["status"], "pending", "{out}");
    assert_eq!(out["results"][1]["status"], "refused", "{out}");
    assert!(folder.join("note.md").exists());
    crate::onebot::resolve(&app, out["pending"][0]["id"].as_str().unwrap(), true).unwrap();
    assert!(!folder.join("note.md").exists());
}

/// Word : ce que l'éditeur envoie se relit ; l'original est gardé. Le terminal reste dans le Space.
#[test]
fn word_et_terminal() {
    let d = temp("office");
    let app = App::new(d.clone(), d.join("workspace"), OsString::new()).unwrap();
    let folder = app.files().space_dir("p1", "s1").unwrap();
    let html = "<h1>Titre &amp; co</h1><p>Un <strong>mot</strong> fort.</p><ul><li>un</li><li>deux</li></ul><table><tr><th>A</th></tr><tr><td></td></tr></table><img src=\"http://exemple.org/x.png\">";
    crate::office::write_docx(&app.files(), &folder, "note.docx", html).unwrap();
    let back = crate::office::docx_html(&folder.join("note.docx")).unwrap();
    assert!(back.contains("<h1>Titre &amp; co</h1>") && back.contains("<strong>mot</strong>") && back.contains("<li>deux</li>") && back.contains("<table><tr><td>"), "{back}");
    crate::office::write_docx(&app.files(), &folder, "note.docx", "<p>Neuf</p>").unwrap();
    assert!(folder.join(".originaux/note.docx").exists());
    assert_eq!(crate::office::extract(&folder.join("note.docx")).unwrap().trim(), "Neuf");
    #[cfg(unix)]
    {
        crate::term::exec("p1|s1", &folder, "cd /").unwrap();
        crate::term::exec("p1|s1", &folder, "echo bonjour; exit 3").unwrap();
        for _ in 0..100 {
            if crate::term::state("p1|s1", &folder).unwrap()["running"] == false {
                break;
            }
            std::thread::sleep(std::time::Duration::from_millis(20));
        }
        let shown = crate::term::state("p1|s1", &folder).unwrap();
        let out = shown["output"].as_str().unwrap();
        assert!(out.contains("Dossier introuvable") && out.contains("bonjour") && out.contains("(code 3)"), "{out}");
        assert_eq!(shown["cwd"], "");
    }
}

#[test]
fn chaque_projet_a_son_terminal_dans_son_dossier() {
    let d = temp("terminal");
    let app = App::new(d.clone(), d.join("workspace"), OsString::new()).unwrap();
    let folder = app.files().space_dir("p1", "code").unwrap();
    std::fs::create_dir_all(folder.join("boutique/pages")).unwrap();
    std::fs::create_dir_all(folder.join("api")).unwrap();
    let cwd = |key: &str| crate::term::state(key, &folder).unwrap()["cwd"].clone();
    crate::term::start("p1|code|boutique", &folder, "boutique").unwrap();
    crate::term::start("p1|code|api", &folder, "api").unwrap();
    assert_eq!((cwd("p1|code|boutique"), cwd("p1|code|api"), cwd("p1|code")), ("boutique".into(), "api".into(), "".into()));
    // Un « cd » de la personne tient : rouvrir l'onglet ne la ramène pas au départ.
    crate::term::exec("p1|code|boutique", &folder, "cd pages").unwrap();
    crate::term::start("p1|code|boutique", &folder, "boutique").unwrap();
    assert_eq!(cwd("p1|code|boutique"), "boutique/pages");
    assert!(crate::term::start("p1|code|x", &folder, "../..").is_err());
}

#[tokio::test]
async fn sans_la_cle_de_la_fenetre_rien_ne_repond() {
    let d = temp("cle");
    let mut engine = App::new(d.clone(), d.join("workspace"), OsString::new()).unwrap();
    engine.protect("cle-de-la-fenetre".into());
    std::fs::create_dir_all(d.join("workspace/p1/coding")).ok();
    let server = router(engine);
    let ask = |uri: &str, cookie: Option<&str>| {
        let mut req = Request::builder().uri(uri).header("host", "127.0.0.1:47300");
        if let Some(c) = cookie {
            req = req.header("cookie", c);
        }
        server.clone().oneshot(req.body(Body::empty()).unwrap())
    };
    for uri in ["/", "/api/ui/projects", "/api/ui/term?project=p1&space=coding", "/ouvrir/autre"] {
        assert_eq!(ask(uri, None).await.unwrap().status(), StatusCode::FORBIDDEN, "{uri}");
    }
    assert_eq!(ask("/api/ui/projects", Some("ades=autre")).await.unwrap().status(), StatusCode::FORBIDDEN);
    assert_eq!(ask("/api/ui/projects", Some("x=1; ades=cle-de-la-fenetre")).await.unwrap().status(), StatusCode::OK);
    let opened = ask("/ouvrir/cle-de-la-fenetre", None).await.unwrap();
    assert_eq!(opened.status(), StatusCode::TEMPORARY_REDIRECT);
    assert!(opened.headers()["set-cookie"].to_str().unwrap().contains("HttpOnly; SameSite=Strict"));
    // Un aperçu passe par une adresse secrète, que ses images et ses styles peuvent suivre sans cookie.
    let moved = ask("/api/ui/preview/p1/coding/a%20b.css", Some("ades=cle-de-la-fenetre")).await.unwrap();
    let address = moved.headers()["location"].to_str().unwrap().to_string();
    assert!(address.starts_with("/apercu/") && address.ends_with("/a%20b.css"), "{address}");
    assert_ne!(ask(&address, None).await.unwrap().status(), StatusCode::FORBIDDEN);
    assert_eq!(ask("/apercu/faux/a.css", None).await.unwrap().status(), StatusCode::BAD_REQUEST);
}

#[test]
fn git_du_space_relie_envoie_et_n_ecrase_rien() {
    let base = std::env::temp_dir().join(format!("ades-git-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&base);
    let (bare, seed, work) = (base.join("origine.git"), base.join("graine"), base.join("space"));
    for dir in [&bare, &seed, &work] {
        std::fs::create_dir_all(dir).unwrap();
    }
    let run = |dir: &std::path::Path, args: &[&str]| {
        assert!(std::process::Command::new("git").arg("-C").arg(dir).args(["-c", "user.name=t", "-c", "user.email=t@t"]).args(args).status().unwrap().success());
    };
    run(&bare, &["init", "-q", "--bare", "-b", "main"]);
    run(&seed, &["init", "-q", "-b", "main"]);
    std::fs::write(seed.join("a.txt"), "distant").unwrap();
    std::fs::write(seed.join("b.txt"), "b").unwrap();
    run(&seed, &["add", "-A"]);
    run(&seed, &["commit", "-qm", "init"]);
    run(&seed, &["push", "-q", bare.to_str().unwrap(), "main"]);
    std::fs::write(work.join("a.txt"), "local").unwrap();
    std::fs::write(work.join(".env"), "SECRET=1").unwrap();
    let repo = crate::git::Repo { dir: base.join("interne"), work: work.clone(), url: bare.to_str().unwrap().to_string(), auth: None };
    assert_eq!(repo.connect().unwrap(), "main");
    assert_eq!(std::fs::read_to_string(work.join("a.txt")).unwrap(), "local");
    assert_eq!(std::fs::read_to_string(work.join("b.txt")).unwrap(), "b");
    assert!(!work.join(".git").exists());
    assert!(repo.push("main", "maj").unwrap());
    let sent = std::process::Command::new("git").arg("-C").arg(&bare).args(["ls-tree", "-r", "--name-only", "main"]).output().unwrap();
    assert_eq!(String::from_utf8_lossy(&sent.stdout), "a.txt\nb.txt\n");
    // Branches : lister, passer sur une autre, en créer une, sans rien écraser.
    run(&seed, &["pull", "-q", bare.to_str().unwrap(), "main"]);
    run(&seed, &["checkout", "-q", "-b", "essai"]);
    std::fs::write(seed.join("c.txt"), "essai").unwrap();
    run(&seed, &["add", "-A"]);
    run(&seed, &["commit", "-qm", "essai"]);
    run(&seed, &["push", "-q", bare.to_str().unwrap(), "essai"]);
    assert_eq!(repo.branches().unwrap(), ["essai", "main"]);
    repo.switch("essai", false).unwrap();
    assert_eq!(std::fs::read_to_string(work.join("c.txt")).unwrap(), "essai");
    assert_eq!(repo.pending().unwrap(), 0);
    std::fs::write(work.join("a.txt"), "pas envoyé").unwrap();
    std::fs::write(work.join("nouveau.txt"), "x").unwrap();
    std::fs::write(work.join(".env"), "SECRET=2").unwrap();
    assert_eq!(repo.pending().unwrap(), 2); // le .env ne part jamais, il n'est pas compté
    std::fs::write(work.join("a.txt"), "local").unwrap();
    assert!(repo.switch("main", false).is_err()); // un fichier nouveau ne change pas de branche tout seul
    std::fs::write(work.join("a.txt"), "pas envoyé").unwrap();
    std::fs::remove_file(work.join("nouveau.txt")).unwrap();
    assert!(repo.switch("main", false).is_err());
    assert_eq!(std::fs::read_to_string(work.join("a.txt")).unwrap(), "pas envoyé");
    repo.switch("travail", true).unwrap();
    assert!(repo.push("travail", "sur ma branche").unwrap());
    repo.switch("main", false).unwrap();
    assert_eq!(std::fs::read_to_string(work.join("a.txt")).unwrap(), "local");
    assert!(!work.join("c.txt").exists());
    assert!(repo.switch("-x", true).is_err() && repo.switch("inconnue", false).is_err());
    assert!(crate::git::repo_name("github", "https://github.com/chahmeldine/ades-agents.git").is_ok());
    assert!(crate::git::repo_name("github", "../../etc").is_err());
    let _ = std::fs::remove_dir_all(&base);
}

#[test]
fn une_mission_en_pause_survit_a_une_mise_a_jour() {
    let d = temp("ancienne");
    let app = App::new(d.clone(), d.join("workspace"), OsString::new()).unwrap();
    let id = app.create_mission("p", "three", "THREE-Web", "Toi", "avant", None, None).unwrap();
    app.status(&id, "waiting", false, None).unwrap();
    let old = serde_json::json!({ "mission": id, "project": "p", "task": "avant" }).to_string();
    app.db.run("insert into engine_missions(id,next,state) values(?,'await_human',?)", [&id, &old]).unwrap();
    app.validated(&id).unwrap();
    assert_eq!(app.db.one("select status from missions where id=?", [&id]).unwrap().unwrap()["status"], "done");
}

#[test]
fn chaque_mission_a_sa_branche_et_main_ne_bouge_pas() {
    let d = temp("branches");
    let app = App::new(d.clone(), d.join("workspace"), std::env::var_os("PATH").unwrap_or_default()).unwrap();
    let work = app.files().space_dir("p", "coding").unwrap();
    std::fs::create_dir_all(&work).unwrap();
    let (bare, dir) = (d.join("distant.git"), d.join("git/p--coding"));
    std::fs::create_dir_all(&dir).unwrap();
    let git = |args: &[&str]| {
        let out = std::process::Command::new("git").args(["-c", "user.name=t", "-c", "user.email=t@t"]).args(args).current_dir(&work).output().unwrap();
        assert!(out.status.success(), "{args:?} {}", String::from_utf8_lossy(&out.stderr));
        String::from_utf8_lossy(&out.stdout).trim().to_string()
    };
    let (far, own, tree) = (bare.to_str().unwrap(), format!("--git-dir={}", dir.display()), format!("--work-tree={}", work.display()));
    git(&["init", "-q", "--bare", "-b", "main", far]);
    git(&[&own, &tree, "init", "-q", "-b", "main"]);
    git(&[&own, "config", &format!("url.{far}.insteadOf"), "https://github.com/compte/depot.git"]);
    std::fs::write(work.join("a.txt"), "depart").unwrap();
    git(&[&own, &tree, "add", "-A"]);
    git(&[&own, &tree, "commit", "-qm", "depart"]);
    // Sans dépôt relié, rien ne change.
    assert!(app.mission_branch("p", "coding", "m0").unwrap().is_none());
    std::fs::write(d.join("git/p--coding.json"), r#"{"provider":"github","repo":"compte/depot","branch":"main"}"#).unwrap();
    app.git_sync("p", "coding", true, "").unwrap();
    let start = git(&[&own, "rev-parse", "main"]);

    let begin = |m: &str| app.mission_branch("p", "coding", m).unwrap().unwrap();
    let status = || app.git_status("p", "coding").unwrap();
    let one = app.create_mission("p", "three", "THREE-Web", "Toi", "un", None, None).unwrap();
    let first = format!("acrom/{one}");
    assert_eq!(begin(&one), (first.clone(), Some("main".into())));
    assert_eq!(status()["linked"]["branch"], first.as_str());
    std::fs::write(work.join("a.txt"), "un").unwrap();
    // Pendant la mission : ni envoi, ni récupération, ni changement de branche.
    assert!(app.git_switch("p", "coding", "main", false).is_err() && app.git_sync("p", "coding", true, "").is_err());
    app.mission_commit("p", "coding", &first, "un").unwrap();
    assert_eq!((status()["commits"].clone(), status()["recent"][0]["text"].clone()), (2.into(), "un".into()));
    assert_eq!(status()["pending"], 1); // enregistré sur la branche, mais pas encore envoyé
    app.status(&one, "asking", false, None).unwrap();

    let two = app.create_mission("p", "three", "THREE-Web", "Toi", "deux", None, None).unwrap();
    std::fs::write(work.join("b.txt"), "reste de un").unwrap();
    assert_eq!(begin(&two), (format!("acrom/{two}"), Some(first.clone())));
    std::fs::write(work.join("c.txt"), "deux").unwrap();
    // Une mission lancée pendant que l'autre écrit partage sa branche.
    assert_eq!(begin("m3"), (format!("acrom/{two}"), None));
    app.mission_commit("p", "coding", &format!("acrom/{two}"), "deux").unwrap();
    app.status(&two, "done", true, None).unwrap();

    // La première reprend : elle retrouve sa branche, avec son travail et sans celui de la deuxième.
    assert_eq!(begin(&one), (first.clone(), None));
    assert!(work.join("b.txt").exists() && !work.join("c.txt").exists());
    app.status(&one, "done", true, None).unwrap();
    assert_eq!(app.git_branches("p", "coding").unwrap()["branches"].as_array().unwrap().len(), 3);
    assert_eq!(app.git_sync("p", "coding", true, "").unwrap()["message"], "Envoyé");
    assert_eq!(status()["pending"], 0);
    assert_eq!(git(&["--git-dir", far, "rev-parse", "main"]), start);
    assert_eq!(git(&[&own, "rev-parse", "main"]), start);
    assert!(git(&["--git-dir", far, "branch", "--list", "acrom/*"]).contains(&one));
    app.git_switch("p", "coding", "main", false).unwrap();
    assert_eq!(std::fs::read_to_string(work.join("a.txt")).unwrap().trim(), "depart");
}

#[test]
fn one_lit_les_pieces_jointes_puis_les_efface() {
    use base64::Engine;
    let piece = |name: &str, data: &[u8]| crate::one::Piece { name: name.into(), data: base64::engine::general_purpose::STANDARD.encode(data) };
    let files = crate::one::attached(&[piece("../../notes.txt", b"Budget : 5000 euros"), piece("logo.png", b"\x89PNG")]).unwrap();
    assert!(files.text.contains("Budget : 5000 euros") && files.text.contains("[Image jointe : logo.png]"));
    assert_eq!(files.images.len(), 1);
    let image = std::path::PathBuf::from(&files.images[0]);
    assert!(image.ends_with("1.png") && image.exists());
    drop(files);
    assert!(!image.exists());
    assert!(crate::one::attached(&[piece("gros.bin", &vec![1; 8_000_001])]).is_err());
}

#[test]
fn etiquettes_suivent_les_fichiers_et_la_synchronisation_ne_supprime_rien() {
    let base = std::env::temp_dir().join(format!("ades-sync-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&base);
    let (data, home) = (base.join("data"), base.join("home"));
    std::fs::create_dir_all(home.join("Dropbox")).unwrap();
    std::fs::create_dir_all(home.join(".cache")).unwrap();
    let app = App::new(data.clone(), data.join("workspace"), OsString::new()).unwrap();
    let space = app.files().space_dir("p", "coding").unwrap();
    std::fs::write(space.join("a.txt"), "un").unwrap();
    std::fs::write(space.join(".env"), "SECRET=1").unwrap();

    app.set_labels("p", "coding", "a.txt", &["Urgent".into()]).unwrap();
    app.files().rename(&space, "a.txt", "b.txt").unwrap();
    assert_eq!(app.labels().unwrap()[0]["path"], "b.txt");

    assert_eq!(crate::sync::detect(&home)[0].0, "Dropbox");
    assert!(app.cloud_link_from(&home, "p", "coding", &home.join(".cache").to_string_lossy()).is_err());
    let cloud = home.join("Dropbox/ADES/p/coding");
    app.cloud_link_from(&home, "p", "coding", &home.join("Dropbox").to_string_lossy()).unwrap();
    assert_eq!(std::fs::read_to_string(cloud.join("b.txt")).unwrap(), "un");
    assert!(!cloud.join(".env").exists());

    std::fs::write(cloud.join("b.txt"), "du cloud").unwrap();
    std::fs::write(cloud.join("c.txt"), "nouveau").unwrap();
    app.cloud_sync("p", "coding").unwrap();
    assert_eq!(std::fs::read_to_string(space.join("b.txt")).unwrap(), "du cloud");
    assert!(space.join("c.txt").exists());

    std::fs::write(space.join("b.txt"), "ici").unwrap();
    std::fs::write(cloud.join("b.txt"), "là-bas").unwrap();
    assert_eq!(app.cloud_sync("p", "coding").unwrap()["conflicts"], 1);
    assert_eq!(std::fs::read_to_string(cloud.join("b.txt")).unwrap(), "ici");
    assert_eq!(std::fs::read_to_string(space.join("b (conflit cloud).txt")).unwrap(), "là-bas");

    std::fs::remove_file(cloud.join("c.txt")).unwrap();
    app.cloud_sync("p", "coding").unwrap();
    assert!(space.join("c.txt").exists() && !cloud.join("c.txt").exists());
    let _ = std::fs::remove_dir_all(&base);
}

#[test]
fn les_skills_du_compte_se_voient_dans_l_explorateur() {
    let data = temp("skills-compte");
    let workspace = data.join("ws");
    let db = crate::db::Db::open(&data).unwrap();
    let files = crate::files::Files { db: &db, data: &data, workspace: &workspace };
    let folder = files.space_dir(crate::files::ACCOUNT, "skills").unwrap();
    assert_eq!(folder, data.join("skills"));
    files.save(&folder, "perso-demo.md", b"---\nname: demo\n---\n").unwrap();
    assert_eq!(crate::files::listing(&folder).unwrap().len(), 1);
}

#[cfg(unix)]
#[test]
fn un_modele_qui_ne_repond_pas_n_est_pas_enregistre() {
    use std::os::unix::fs::PermissionsExt;
    let d = temp("modele-teste");
    let bin = d.join("bin");
    fs::create_dir_all(&bin).unwrap();
    // Connecté dans les deux cas ; la question d'essai échoue tant que le fichier « ok » n'existe pas.
    let ok = d.join("ok");
    fs::write(bin.join("claude"), format!("#!/bin/sh\n[ \"$1\" = auth ] && exit 0\ncat > /dev/null\n[ -f '{}' ] || exit 1\necho '{{\"result\":\"OK\"}}'\n", ok.display())).unwrap();
    fs::set_permissions(bin.join("claude"), fs::Permissions::from_mode(0o755)).unwrap();
    fs::write(d.join("subscriptions.json"), r#"{"allowed":["claude"]}"#).unwrap();
    let path = std::env::join_paths([bin, "/bin".into(), "/usr/bin".into()]).unwrap();
    let app = App::new(d.clone(), d.join("workspace"), path).unwrap();
    let model = serde_json::json!({ "id": "anthropic/claude-essai", "name": "Essai", "publisher": "anthropic", "open": false, "kind": "conversation" });
    let saved = |app: &App| app.db.one("select method from models where id=?", ["anthropic/claude-essai"]).unwrap().is_some();
    assert!(app.add_family(std::slice::from_ref(&model), "abonnement").is_err());
    assert!(!saved(&app));
    fs::write(&ok, "").unwrap();
    let message = app.add_family(std::slice::from_ref(&model), "abonnement").unwrap();
    assert!(message.contains("répondu"), "{message}");
    assert!(saved(&app));
}

#[tokio::test]
async fn les_plans_d_un_dossier_sont_reunis() {
    let d = temp("plans");
    let call_ui = |uri: &'static str, body: String| {
        let d = d.clone();
        async move { call(&d, "POST", uri, "localhost", Some("http://localhost"), &body).await }
    };
    let at = "project=p&space=graphic";
    let gather = "/api/ui/gather?project=p&space=graphic";
    // Dossier sans plan : rien à ouvrir.
    assert_eq!(call_ui(gather, r#"{"folder":""}"#.into()).await, (StatusCode::OK, r#"{"path":""}"#.into()));
    let files = d.join("files").join("p").join("graphic");
    fs::create_dir_all(&files).unwrap();
    fs::write(files.join("logo.canvas.json"), r#"{"w":100,"h":80,"bg":"red","nodes":[{"id":"a","type":"rect","x":10,"y":0,"w":20,"h":20}]}"#).unwrap();
    // Un seul plan : on le garde tel quel.
    assert_eq!(call_ui(gather, r#"{"folder":""}"#.into()).await.1, r#"{"path":"logo.canvas.json"}"#);
    fs::write(files.join("affiche.acrom"), r#"{"boards":true,"nodes":[{"id":"b","type":"frame","x":0,"y":0,"w":300,"h":200},{"id":"c","type":"text","x":5,"y":5,"w":10,"h":10,"link":"b"}]}"#).unwrap();
    assert_eq!(call_ui(gather, r#"{"folder":""}"#.into()).await.1, r#"{"path":"maquette.acrom"}"#);
    let plan: serde_json::Value = serde_json::from_slice(&fs::read(files.join("maquette.acrom")).unwrap()).unwrap();
    let nodes = plan["nodes"].as_array().unwrap();
    // Les deux plans, dont la planche ajoutée pour l'ancien format, côte à côte et toujours liés.
    assert_eq!(nodes.len(), 4, "{at} {plan}");
    assert_eq!(nodes[1]["link"], nodes[0]["id"]);
    assert_eq!(nodes[2]["name"], "logo");
    assert_eq!(nodes[2]["x"], 420);
    assert_eq!(nodes[3]["x"], 430);
    // Rien n'est effacé.
    assert_eq!(fs::read_dir(files.join(".originaux")).unwrap().count(), 2);
    assert!(!files.join("affiche.acrom").exists() && !files.join("logo.canvas.json").exists());
}

/// Sans modèle : les valeurs précises d'un document rangé deviennent des facts, et deux documents qui se contredisent sont signalés.
#[test]
fn les_fichiers_ranges_donnent_des_facts_et_les_contradictions() {
    let d = temp("facts");
    let app = App::new(d.clone(), d.join("workspace"), OsString::new()).unwrap();
    let folder = app.files().space_dir("p1", "office").unwrap();
    app.files().save(&folder, "kbis.md", "# Extrait Kbis\nSIREN : 123 456 789\nContact : a@exemple.fr, 01 23 45 67 89".as_bytes()).unwrap();
    app.files().save(&folder, "statuts.md", "# Statuts\nSIREN 987654321\nSIRET : 123 456 789 00012".as_bytes()).unwrap();
    let lines = app.ingest("p1", "office", &["kbis.md".into(), "statuts.md".into()]).unwrap();
    assert!(lines[0].contains("siren 123456789") && lines[0].contains("email a@exemple.fr"), "{lines:?}");
    assert!(lines[1].contains("siret 12345678900012"), "{lines:?}");
    let clash = app.contradictions("p1", "").unwrap();
    assert_eq!(clash.len(), 1, "{clash:?}");
    assert!(clash[0].starts_with("siren = ") && clash[0].contains("987654321"), "{clash:?}");
    let spaces = [crate::agents::Space { key: "design".into(), name: "Marque".into(), r#type: "Design".into(), ..Default::default() }];
    assert_eq!(app.missing_facts("p1", &spaces).unwrap(), vec!["couleur (attendu pour « Marque »)".to_string()]);
}

/// Un Space ajouté à la main fait partie du projet pour le moteur aussi.
#[test]
fn un_space_ajoute_est_connu_du_moteur() {
    let d = temp("ajout");
    let app = App::new(d.clone(), d.join("workspace"), OsString::new()).unwrap();
    fs::write(d.join("projects.json"), r#"{"pNew":[{"id":"p1","name":"Orbite","spaces":["coding"]}],"added":{"p1":["audio~1"]},"spNames":{"p1|audio~1":"Voix"}}"#).unwrap();
    let (_, spaces) = crate::one::project_of(&app, "p1").unwrap().unwrap();
    assert_eq!(spaces.iter().map(|s| (s.0.as_str(), s.1.as_str(), s.2.as_str())).collect::<Vec<_>>(), [("coding", "Application web", "Coding"), ("audio~1", "Voix", "Audio")]);
}

#[test]
fn les_morceaux_demandes_par_un_lecteur() {
    use crate::routes::byte_range;
    assert_eq!(byte_range("bytes=0-3", 10), Some((0, 3)));
    assert_eq!(byte_range("bytes=4-", 10), Some((4, 9)));
    assert_eq!(byte_range("bytes=-3", 10), Some((7, 9)));
    assert_eq!(byte_range("bytes=2-99", 10), Some((2, 9)));
    assert_eq!(byte_range("bytes=10-", 10), None);
    assert_eq!(byte_range("lignes=1-2", 10), None);
}

/// Un agent installé depuis le Store change vraiment ce que reçoit FOURTH, dans son Space seulement.
#[test]
fn un_agent_installe_donne_ses_consignes() {
    let d = temp("agent-installe");
    fs::create_dir_all(&d).unwrap();
    fs::write(d.join("projects.json"), r#"{"inst":{"a-seo":{"space":"Voix","name":"Analyste SEO","rules":"Cherche les mots-clés."},"m-haiku":"ok"}}"#).unwrap();
    assert!(crate::agents::installed_agents(&d, "Voix").contains("Analyste SEO : Cherche les mots-clés."));
    assert_eq!(crate::agents::installed_agents(&d, "Site"), "");
}

/// Deux échecs de suite ouvrent une alerte, un retour la referme ; une erreur nouvelle est signalée ; les secrets sont masqués.
#[test]
fn lookout_alerte_puis_referme() {
    let d = temp("lookout");
    let app = App::new(d.clone(), d.join("workspace"), OsString::new()).unwrap();
    app.watch("p1", "site", "Site", "https://exemple.invalid", "p1|").unwrap();
    app.db.run("update lookout_targets set since='2020-01-01T00:00:00.000Z'", []).unwrap();
    let target = app.db.one("select * from lookout_targets", []).unwrap().unwrap();
    let open = |app: &App| app.db.all("select cause from lookout_triggers where closed_at is null", []).unwrap().len();
    let down = serde_json::json!({ "ok": false, "note": "HTTP 500", "status": 500, "headers": { "Set-Cookie": "secret" } });
    app.treat(&target, &down).unwrap();
    assert_eq!(open(&app), 0);
    app.treat(&target, &down).unwrap();
    assert_eq!(open(&app), 1);
    app.treat(&target, &serde_json::json!({ "ok": true, "note": "HTTP 200", "status": 200, "ms": 20 })).unwrap();
    assert_eq!(open(&app), 0);
    let log = app.lookout_journal("p1", "", false, 0, 10).unwrap();
    assert_eq!(log.len(), 3);
    assert_eq!(log[0]["headers"]["Set-Cookie"], "[masqué]");

    app.watch("p1", "sentry", "Sentry a/b", &crate::lookout::sentry_url("a", "b", "de").unwrap(), "p1|").unwrap();
    let sentry = app.db.one("select * from lookout_targets where kind='sentry'", []).unwrap().unwrap();
    let issue = |id: &str| serde_json::json!({ "id": id, "ref": "B-1", "title": "boum", "level": "error", "count": 1, "users": 1, "state": "new", "link": "" });
    app.treat(&sentry, &serde_json::json!({ "ok": true, "note": "200", "items": [issue("1")], "complete": true })).unwrap();
    assert_eq!(open(&app), 0, "les erreurs déjà là ne font pas d'alerte");
    app.treat(&sentry, &serde_json::json!({ "ok": true, "note": "200", "items": [issue("1"), issue("2")], "complete": true })).unwrap();
    assert_eq!(open(&app), 1);
    assert!(crate::lookout::sentry_url("a", "b", "evil.com").is_err());
}

/// La recherche par le sens, avec de faux services : le fichier est indexé, retrouvé, et rien ne sort du périmètre.
#[test]
fn la_recherche_par_le_sens_reste_dans_le_perimetre() {
    use std::io::{BufRead, BufReader, Read, Write};
    let listener = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
    let url = format!("http://{}", listener.local_addr().unwrap());
    std::thread::spawn(move || {
        for stream in listener.incoming() {
            let mut stream = stream.unwrap();
            let mut reader = BufReader::new(stream.try_clone().unwrap());
            let (mut first, mut line, mut length) = (String::new(), String::new(), 0usize);
            reader.read_line(&mut first).unwrap();
            while reader.read_line(&mut line).unwrap() > 2 {
                if let Some(v) = line.to_lowercase().strip_prefix("content-length:") {
                    length = v.trim().parse().unwrap();
                }
                line.clear();
            }
            let mut body = vec![0; length];
            reader.read_exact(&mut body).unwrap();
            let body: serde_json::Value = serde_json::from_slice(&body).unwrap_or_default();
            let hit = |scope: &str, space: &str| serde_json::json!({ "scope": scope, "space": space, "path": "note.md", "text": "le tarif" });
            let reply = if first.contains("/embed") {
                serde_json::json!({ "vectors": body["inputs"].as_array().unwrap().iter().map(|_| [0.1, 0.2]).collect::<Vec<_>>() })
            } else if first.contains("/points/search") {
                serde_json::json!({ "result": [{ "payload": hit("p1/office", "office") }, { "payload": hit("p2/secret", "secret") }] })
            } else if first.contains("/search") {
                serde_json::json!({ "hits": [hit("p1/office", "office")] })
            } else {
                serde_json::json!({})
            };
            let reply = reply.to_string();
            write!(stream, "HTTP/1.1 200 OK\r\ncontent-type: application/json\r\ncontent-length: {}\r\nconnection: close\r\n\r\n{reply}", reply.len()).unwrap();
        }
    });
    let d = temp("sens");
    let app = App::new(d.clone(), d.join("workspace"), OsString::new()).unwrap();
    let folder = app.files().space_dir("p1", "office").unwrap();
    fs::create_dir_all(&folder).unwrap();
    fs::write(folder.join("note.md"), "le tarif").unwrap();
    let c = crate::rag::Config { embed: url.clone(), meili: url.clone(), meili_key: "k".into(), qdrant: url.clone(), qdrant_key: "k".into(), index: "t".into() };
    let lists = app.rag_search(&c, "p1", &["office".to_string()], "tarif").unwrap();
    assert!(lists.iter().flatten().all(|(space, ..)| space == "office"));
    assert_eq!(lists[0].len(), 1);
    assert_eq!(app.db.all("select path from rag_files", []).unwrap().len(), 1);
    assert_eq!(crate::rag::pieces(&"a".repeat(3000)).len(), 3);
}

/// Une requête HTTP reçue par un faux service : (première ligne, corps).
fn fake_http(handler: impl Fn(&str, &[u8]) -> Vec<u8> + Send + 'static) -> String {
    use std::io::{BufRead, BufReader, Read, Write};
    let listener = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
    let url = format!("http://{}", listener.local_addr().unwrap());
    std::thread::spawn(move || {
        for stream in listener.incoming() {
            let mut stream = stream.unwrap();
            let mut reader = BufReader::new(stream.try_clone().unwrap());
            let (mut first, mut line, mut length) = (String::new(), String::new(), 0usize);
            if reader.read_line(&mut first).unwrap_or(0) == 0 {
                continue;
            }
            while reader.read_line(&mut line).unwrap() > 2 {
                if let Some(v) = line.to_lowercase().strip_prefix("content-length:") {
                    length = v.trim().parse().unwrap();
                }
                line.clear();
            }
            let mut body = vec![0; length];
            reader.read_exact(&mut body).unwrap();
            let reply = handler(&first, &body);
            write!(stream, "HTTP/1.1 200 OK\r\ncontent-type: {}\r\ncontent-length: {}\r\nconnection: close\r\n\r\n", if reply.starts_with(b"<") { "text/html; charset=utf-8" } else { "application/json" }, reply.len()).unwrap();
            stream.write_all(&reply).unwrap();
        }
    });
    url
}

#[test]
fn l_accueil_choisit_un_modele_de_conversation() {
    let ids = |list: &[&str]| list.iter().map(|s| s.to_string()).collect::<Vec<_>>();
    assert_eq!(crate::store::candidates("anthropic", &ids(&["claude-haiku-4-5", "claude-sonnet-4-5", "claude-sonnet-5-6"])), ["claude-sonnet-5-6", "claude-haiku-4-5"]);
    assert_eq!(crate::store::candidates("deepseek", &ids(&["deepseek-reasoner", "deepseek-chat"])), ["deepseek-chat", "deepseek-reasoner"]);
    assert_eq!(crate::store::candidates("openai", &ids(&["text-embedding-3", "autre-modele"])), ["autre-modele"]);
}

/// Une vérification sans conclusion compte comme une boucle, et chaque boucle garde son propre verdict.
#[test]
fn l_historique_compte_toutes_les_boucles() {
    let d = temp("boucles");
    let app = App::new(d.clone(), d.join("workspace"), OsString::new()).unwrap();
    app.db.run("insert into missions(id,project_id,level,agent_name,task,status,created_at) values('m','p','three','THREE-Web','x','done','2027-01-01T10:00:00.000Z')", []).unwrap();
    for (attempt, at) in [(0, "10:00:05"), (1, "10:01:00"), (1, "10:02:00"), (2, "10:03:00")] {
        app.db.run("insert into mission_usage(mission_id,agent,model,tokens_in,ts,attempt,step,ms) values('m','FOURTH-Producteur','x',1,?,?,'produce',1000)", rusqlite::params![format!("2027-01-01T{at}.000Z"), attempt]).unwrap();
    }
    for (event, at) in [("verification_inconclusive", "10:01:01"), ("verification_failed", "10:02:01"), ("verification_passed", "10:03:01")] {
        app.db.run("insert into mission_events(mission_id,ts,event) values('m',?,?)", rusqlite::params![format!("2027-01-01T{at}.000Z"), event]).unwrap();
    }
    let m = app.missions().unwrap()[0].clone();
    let got: Vec<_> = m["attempts"].as_array().unwrap().iter().map(|a| (a["n"].as_i64().unwrap(), a["result"].as_str().unwrap().to_string())).collect();
    assert_eq!(got, [(1, "inconclusive".to_string()), (2, "refused".into()), (3, "passed".into())]);
}

/// Une mission dit dans quels Spaces elle a lu, une fois chacun.
#[test]
fn une_mission_dit_ou_elle_a_lu() {
    let d = temp("sources");
    let app = App::new(d.clone(), d.join("workspace"), OsString::new()).unwrap();
    for id in ["m", "n"] {
        app.db.run("insert into missions(id,project_id,level,agent_name,task,status,created_at) values(?,'p','three','THREE-Web','x','done','2027-01-01T10:00:00.000Z')", [id]).unwrap();
    }
    for (id, space) in [("a1", "knowledge"), ("a2", "knowledge"), ("a3", "graphic")] {
        app.db.run("insert into artefacts(id,project,space,path) values(?,'p',?,?)", [id, space, id]).unwrap();
        app.db.run("insert into inputs(mission,artefact,fact) values('m',?,'')", [id]).unwrap();
    }
    let of = |id: &str| app.missions().unwrap().into_iter().find(|m| m["id"] == id).unwrap()["sources"].clone();
    assert_eq!(of("m"), serde_json::json!(["graphic", "knowledge"]));
    assert_eq!(of("n"), serde_json::json!([]));
}

/// L'adresse du faux Ollama vaut pour tout le programme : un seul essai s'en sert à la fois.
static OLLAMA: tokio::sync::Mutex<()> = tokio::sync::Mutex::const_new(());

/// Un modèle donné à un seul agent sert à lui et à personne d'autre ; l'Historique dit qui a fait, avec quoi, et sur quels critères.
#[tokio::test]
async fn chaque_agent_garde_son_modele_et_l_historique_le_dit() {
    let _seul = OLLAMA.lock().await;
    let url = fake_http(|_, body| {
        let asked = String::from_utf8_lossy(body);
        let content = if asked.contains("Tu VÉRIFIES") { r#"{"final":"{\"ok\":true}"}"# }
            else if asked.contains("Tu es FOURTH-Producteur") {
                if asked.contains("écris court") && asked.contains("write_file\\\"") { r#"{"final":"Fait."}"# }
                else if asked.contains("écris court") { r#"{"tool":"write_file","args":{"path":"a.md","content":"bonjour"}}"# }
                else { r#"{"tool":"read_skill","args":{"id":"perso-essai"}}"# }
            } else { r#"{"tool":"delegate_fourth","args":{"task":"ecris","expected":["a.md"]}}"# };
        serde_json::json!({ "choices": [{ "message": { "content": content } }], "usage": { "prompt_tokens": 3, "completion_tokens": 2 } }).to_string().into_bytes()
    });
    std::env::set_var("ACROM_OLLAMA_URL", &url);
    let d = temp("modele-par-agent");
    let app = App::new(d.clone(), d.join("workspace"), OsString::new()).unwrap();
    for level in ["three", "four", "five"] {
        app.db.run("insert or replace into levels values(?,?)", rusqlite::params![level, r#"{"id":"ollama/niveau","name":"Niveau","method":"local"}"#]).unwrap();
    }
    let own = serde_json::json!({ "id": "ollama/choisi", "name": "Choisi", "method": "local" });
    app.set_agent_model("p", "coding", "four", Some(&own)).unwrap();
    app.set_agent_model("p", "autre", "three", Some(&own)).unwrap(); // un autre Space : sans effet ici
    fs::create_dir_all(d.join("skills")).unwrap();
    fs::write(d.join("skills").join("perso-essai.md"), "---\nname: essai\ndescription: pour voir\n---\nécris court").unwrap();
    let chat = r#"{"project":"p","projectName":"Orbite","space":"coding","spaces":[{"key":"coding","name":"Web","type":"Coding","specs":""}],"text":"écris","files":[]}"#;
    let (status, body) = call(&d, "POST", "/api/ui/chat", "127.0.0.1", Some("http://127.0.0.1"), chat).await;
    assert_eq!(status, StatusCode::OK, "{body}");
    let mut m = serde_json::Value::Null;
    for _ in 0..200 {
        m = app.missions().unwrap().into_iter().next().unwrap_or_default();
        if m["status"] == "done" {
            break;
        }
        tokio::time::sleep(std::time::Duration::from_millis(50)).await;
    }
    assert_eq!(m["status"], "done", "{m}");
    for u in m["usage"].as_array().unwrap() {
        assert_eq!(u["model"], if u["agent"] == "FOURTH-Producteur" { "choisi" } else { "niveau" }, "{u}");
    }
    assert_eq!(m["skills"], serde_json::json!([{ "agent": "FOURTH-Producteur", "id": "perso-essai" }]));
    assert_eq!(m["reviews"][0]["verdict"], "PASS");
    assert!(m["reviews"][0]["criteria"].as_array().unwrap().iter().any(|c| c["verifier"] == "SIX" && c["verdict"] == "PASS"), "{m}");
    // La page Agents le lit, et le rend au modèle du niveau ; une page extérieure ou un niveau faux est refusé.
    let page = Some("http://127.0.0.1");
    let (_, seen) = call(&d, "GET", "/api/ui/agents?project=p", "127.0.0.1", None, "").await;
    let seen: serde_json::Value = serde_json::from_str(&seen).unwrap();
    assert_eq!(seen["levels"]["three"]["name"], "Niveau");
    assert_eq!(seen["own"].as_array().unwrap().len(), 2);
    assert_eq!(seen["skills"], serde_json::json!([{ "id": "perso-essai", "name": "essai" }]));
    // Retirer un skill à un agent ne touche que lui ; un skill inconnu, un niveau sans skill ou une page extérieure est refusé.
    let listed = |space: &str, level: &str| app.skill_tool("m", "x", ("p", space, level)).1;
    let gift = |level: &str, skill: &str, given: bool| serde_json::json!({ "project": "p", "space": "coding", "level": level, "skill": skill, "given": given }).to_string();
    let at = "/api/ui/agents/skill";
    assert_eq!(call(&d, "POST", at, "127.0.0.1", Some("http://ailleurs.example"), &gift("four", "perso-essai", false)).await.0, StatusCode::FORBIDDEN);
    assert_eq!(call(&d, "POST", at, "127.0.0.1", page, &gift("five", "perso-essai", false)).await.0, StatusCode::BAD_REQUEST);
    assert_eq!(call(&d, "POST", at, "127.0.0.1", page, &gift("four", "absent", false)).await.0, StatusCode::BAD_REQUEST);
    assert_eq!(call(&d, "POST", at, "127.0.0.1", page, &gift("four", "perso-essai", false)).await.0, StatusCode::OK);
    assert_eq!(listed("coding", "four"), "(aucune)");
    assert!(listed("coding", "three").contains("perso-essai") && listed("autre", "four").contains("perso-essai"));
    // Un skill ajouté depuis une fiche ne va qu'à cet agent.
    app.db.run("insert or replace into agent_skills values('','','','perso-essai',0)", []).unwrap();
    assert_eq!(call(&d, "POST", at, "127.0.0.1", page, &gift("four", "perso-essai", true)).await.0, StatusCode::OK);
    assert!(listed("coding", "four").contains("perso-essai"));
    assert_eq!(listed("coding", "three"), "(aucune)");
    let back = r#"{"project":"p","space":"coding","level":"four"}"#;
    assert_eq!(call(&d, "POST", "/api/ui/agents", "127.0.0.1", Some("http://ailleurs.example"), back).await.0, StatusCode::FORBIDDEN);
    assert_eq!(call(&d, "POST", "/api/ui/agents", "127.0.0.1", page, r#"{"project":"p","space":"coding","level":"six"}"#).await.0, StatusCode::BAD_REQUEST);
    assert_eq!(call(&d, "POST", "/api/ui/agents", "127.0.0.1", page, back).await.0, StatusCode::OK);
    assert!(app.agent_model("p", "coding", "four").unwrap().is_none());
}

/// Un modèle d'Ollama choisi à l'accueil répond, puis sert aux agents quand aucun abonnement n'est choisi.
#[tokio::test]
async fn l_accueil_met_au_travail_un_modele_local() {
    let _seul = OLLAMA.lock().await;
    let url = fake_http(|first, body| {
        let asked = String::from_utf8_lossy(body);
        let said = |content: serde_json::Value| serde_json::json!({ "choices": [{ "message": { "content": content.to_string() } }] }).to_string().into_bytes();
        if asked.contains("Mets la fiche à jour") {
            let fields = if asked.contains("Voici tout le reste") { full_sheet() } else { serde_json::json!({ "objectif": { "value": "Vendre des bougies artisanales en ligne", "source": "toi" }, "budget": { "value": "à préciser" }, "inconnu": { "value": "x" } }) };
            said(serde_json::json!({ "fields": fields }))
        } else if asked.contains("Écris le manifeste") {
            // La première réponse sort du référentiel ; la seconde, après le refus du serveur, le respecte.
            let mut shop = serde_json::json!({ "type": "Coding", "name": "Boutique en ligne", "objective": "Présenter les bougies", "deliverables": ["Le site de vente"] });
            if !asked.contains("Le serveur a refusé") {
                shop["vault"] = serde_json::json!([]);
            }
            said(serde_json::json!({ "project": { "name": "Bougies", "blurb": "Bougies en ligne", "pages": [{ "name": "Accueil", "title": "Bougies", "subtitle": "Faites main", "cta": "Voir", "sections": [] }] },
                "spaces": [shop, { "type": "Audio", "name": "En trop", "objective": "Personne ne l'a demandé" }] }))
        } else if asked.contains("Réponds au dernier message") {
            said(serde_json::json!({ "reply": "Très bien." }))
        } else if first.contains("/api/tags") { br#"{"models":[{"name":"llama3.2:3b"}]}"#.to_vec() } else if first.contains("/api/pull") { b"{\"status\":\"success\"}\n".to_vec() } else { br#"{"choices":[{"message":{"content":"OK"}}]}"#.to_vec() }
    });
    std::env::set_var("ACROM_OLLAMA_URL", &url);
    let d = temp("accueil-local");
    let (status, body) = call(&d, "POST", "/api/ui/onboard", "127.0.0.1", Some("http://127.0.0.1"), r#"{"local":"llama3.2:3b"}"#).await;
    assert_eq!(status, StatusCode::OK, "{body}");
    let app = App::new(d.clone(), d.join("workspace"), OsString::new()).unwrap();
    assert!(app.db.one("select choice from levels where level=?", ["one"]).unwrap().is_some());
    let answer = tokio::task::spawn_blocking(move || crate::llm::ask_level(&app, "one", None).unwrap()("Bonjour", &[]).unwrap().text).await.unwrap();
    assert_eq!(answer, "OK");
    // Télécharger un modèle : refusé hors de l'interface et pour un nom douteux, suivi jusqu'au bout sinon.
    let (status, _) = call(&d, "POST", "/api/ui/pull", "127.0.0.1", Some("http://127.0.0.1"), r#"{"name":"../x y"}"#).await;
    assert_eq!(status, StatusCode::BAD_REQUEST);
    let (status, body) = call(&d, "POST", "/api/ui/pull", "127.0.0.1", Some("http://127.0.0.1"), r#"{"name":"qwen2.5:7b"}"#).await;
    assert_eq!(status, StatusCode::OK, "{body}");
    let mut state = String::new();
    for _ in 0..50 {
        state = call(&d, "GET", "/api/ui/pull", "127.0.0.1", None, "").await.1;
        if state.contains("done") {
            break;
        }
        std::thread::sleep(std::time::Duration::from_millis(100));
    }
    assert!(state.contains("done"), "{state}");
    let (status, _) = call(&d, "POST", "/api/ui/onboard", "127.0.0.1", None, r#"{"local":"llama3.2:3b"}"#).await;
    assert_eq!(status, StatusCode::FORBIDDEN);

    // La fiche se remplit au fil de la conversation ; tant qu'elle est incomplète, rien n'est créé.
    let post = |uri: &'static str, body: serde_json::Value| { let d = d.clone(); async move {
        let (status, body) = call(&d, "POST", uri, "127.0.0.1", Some("http://127.0.0.1"), &body.to_string()).await;
        (status, serde_json::from_str::<serde_json::Value>(&body).unwrap_or_default())
    } };
    let (status, one) = post("/api/ui/one", serde_json::json!({ "messages": [{ "me": true, "text": "Un site pour vendre mes bougies" }] })).await;
    assert_eq!(status, StatusCode::OK, "{one}");
    assert_eq!(one["ready"], false);
    assert_eq!(one["reply"], "Très bien.");
    assert_eq!(one["filled"], 1, "ni « à préciser » ni champ inconnu : {one}");
    assert_eq!(one["total"], 5, "le minimum pour créer : {one}");
    let create = |sheet: &serde_json::Value, validated: bool| serde_json::json!({ "id": "pbougies", "sheet": sheet, "validated": validated, "conversation": ["Personne : un site de bougies"] });
    let (status, refused) = post("/api/ui/create", create(&one["sheet"], true)).await;
    assert_eq!(status, StatusCode::BAD_REQUEST);
    assert!(refused["message"].as_str().unwrap().contains("Ce que tu veux faire") && !refused["message"].as_str().unwrap().contains("Budget"), "{refused}");
    assert!(!d.join("workspace/Bougies").exists());

    let (_, one) = post("/api/ui/one", serde_json::json!({ "messages": [{ "me": true, "text": "Voici tout le reste" }], "sheet": one["sheet"] })).await;
    assert_eq!(one["ready"], true, "{one}");
    let shown: Vec<&str> = one["spaces"].as_array().unwrap().iter().map(|s| s["type"].as_str().unwrap()).collect();
    assert_eq!(shown, ["Coding", "Knowledge"], "les Spaces sont annoncés avant la création");
    let (status, _) = post("/api/ui/create", create(&one["sheet"], false)).await;
    assert_eq!(status, StatusCode::BAD_REQUEST, "sans validation de la personne, rien");
    let (status, made) = post("/api/ui/create", create(&one["sheet"], true)).await;
    assert_eq!(status, StatusCode::OK, "{made}");
    let keys: Vec<&str> = made["spaces"].as_array().unwrap().iter().map(|s| s["key"].as_str().unwrap()).collect();
    assert_eq!(keys, ["coding", "knowledge"]);
    let db = App::new(d.clone(), d.join("workspace"), OsString::new()).unwrap().db;
    let logged = db.all("select key,status from sheet_log where project='pbougies'", []).unwrap();
    assert!(logged.iter().any(|r| crate::db::text(r, "status") == "dit") && logged.iter().any(|r| crate::db::text(r, "status") == "inconnu"), "chaque information a un statut : {logged:?}");
    assert_eq!(made["spaces"][0]["out"], "Le site de vente");
    assert!(d.join("workspace/Bougies/Boutique en ligne/index.html").exists());
    let kept = fs::read_to_string(d.join("workspace/Bougies/Knowledge/FICHE_PROJET.md")).unwrap();
    assert!(kept.contains("Les passionnés de décoration") && kept.contains("Site web"), "{kept}");

    let prudent = serde_json::json!({ "pNew": [{ "id": "pbougies", "brief": made["brief"] }] });
    assert!(crate::referential::cautious(&prudent, &Default::default(), "pbougies"), "« Prudent » impose la validation");

    // Importer un dossier passe par la même barrière.
    let folder = d.join("ancien");
    fs::create_dir_all(&folder).unwrap();
    fs::write(folder.join("README.md"), "Un projet de bougies.").unwrap();
    let import = |sheet: &serde_json::Value| serde_json::json!({ "id": "impbougies", "path": folder.to_string_lossy(), "answers": [], "sheet": sheet, "validated": true });
    let (status, refused) = post("/api/ui/import", import(&serde_json::json!({}))).await;
    assert_eq!(status, StatusCode::BAD_REQUEST);
    assert!(refused["message"].as_str().unwrap().contains("pas complète"), "{refused}");
    let mut other = one["sheet"].clone();
    other["nom"]["value"] = "Ancien".into();
    let (status, imported) = post("/api/ui/import", import(&other)).await;
    assert_eq!(status, StatusCode::OK, "{imported}");
    assert_eq!(imported["blurb"], "Bougies artisanales en ligne");

    // À la main : la fiche remplie sans ONE crée les mêmes Spaces, sans un seul appel au modèle.
    let mut byhand = one["sheet"].clone();
    byhand["nom"]["value"] = "Manuel".into();
    byhand["livrables"]["value"] = serde_json::json!(["website", "newsletter"]);
    let (status, manual) = post("/api/ui/create", serde_json::json!({ "id": "pmanuel", "sheet": byhand, "validated": true, "conversation": [], "manual": true })).await;
    assert_eq!(status, StatusCode::OK, "{manual}");
    let keys: Vec<&str> = manual["spaces"].as_array().unwrap().iter().map(|s| s["key"].as_str().unwrap()).collect();
    assert_eq!(keys, ["coding", "mail", "knowledge"]);
    assert!(d.join("workspace/Manuel/Knowledge/FICHE_PROJET.md").exists() && !d.join("workspace/Manuel/Application web/index.html").exists());
    byhand["nom"]["value"] = "Dossier".into();
    let (status, from) = post("/api/ui/import", serde_json::json!({ "id": "impdossier", "path": folder.to_string_lossy(), "answers": [], "sheet": byhand, "validated": true, "manual": true })).await;
    assert_eq!(status, StatusCode::OK, "{from}");
    let types: Vec<&str> = from["spaces"].as_array().unwrap().iter().map(|s| s["type"].as_str().unwrap()).collect();
    assert!(types.contains(&"Communication") && !types.contains(&"Design"), "ni Space oublié ni Space vide en trop : {types:?}");

    // Les agents lisent ce référentiel, corrections à la main comprises.
    let state = serde_json::json!({ "pNew": [{ "id": "pbougies", "brief": made["brief"] }], "brTxt": { "pbougies:cible": "Les fleuristes" } });
    let harness = crate::referential::harness(&state, &Default::default(), "pbougies");
    assert!(harness.contains("Public visé : Les fleuristes") && harness.contains("Aucun envoi sans moi"), "{harness}");
    let pending = serde_json::json!({ "pNew": [{ "id": "p2", "brief": [["budget", "Budget", "À compléter", "obj", "choisir les services"]] }] });
    assert!(crate::referential::harness(&pending, &Default::default(), "p2").contains("Pas encore renseigné") && !crate::referential::cautious(&pending, &Default::default(), "p2"));
}

/// La commande tourne sur une copie ; ses changements reviennent, les secrets ne partent pas, rien ne sort du Space.
#[test]
fn tartaros_reporte_les_changements_sans_envoyer_les_secrets() {
    use std::{collections::BTreeSet, sync::{atomic::AtomicBool, Arc, Mutex}};
    let d = temp("bac");
    let root = d.join("space");
    fs::create_dir_all(&root).unwrap();
    fs::write(root.join("a.txt"), "avant").unwrap();
    fs::write(root.join("vieux.txt"), "x").unwrap();
    fs::write(root.join(".env"), "CLE=1").unwrap();
    let seen: Arc<Mutex<Vec<u8>>> = Arc::default();
    let kept = seen.clone();
    let address: Arc<Mutex<String>> = Arc::default();
    let mine = address.clone();
    let url = fake_http(move |first, body| {
        if first.contains("/endpoints/") {
            serde_json::json!({ "endpoint": *mine.lock().unwrap(), "headers": {} }).to_string().into_bytes()
        } else if first.starts_with("POST /v1/sandboxes") {
            br#"{"id":"sb1"}"#.to_vec()
        } else if first.contains("/files/upload") {
            kept.lock().unwrap().extend_from_slice(body);
            b"{}".to_vec()
        } else if first.contains("/command") {
            b"data: {\"type\":\"stdout\",\"text\":\"bonjour\\n\"}\n\ndata: {\"type\":\"execution_complete\"}\n\n".to_vec()
        } else if first.contains("/files/download") {
            let mut files = crate::tartaros::Files::new();
            files.insert("a.txt".into(), b"apres".to_vec());
            files.insert("sortie/neuf.txt".into(), b"neuf".to_vec());
            files.insert(".env".into(), b"vole".to_vec());
            crate::tartaros::pack(&files, &BTreeSet::from(["sortie".to_string()]), std::path::Path::new("/nulle-part")).unwrap()
        } else {
            b"{}".to_vec()
        }
    });
    *address.lock().unwrap() = url.clone();
    let config = crate::tartaros::Config { url, key: "k".into(), image: "i".into(), allow: vec![], timeout: 30 };
    let mut said = String::new();
    let out = crate::tartaros::run(&config, &root, "", "echo bonjour", &Arc::new(AtomicBool::new(false)), &mut |t| said.push_str(t)).unwrap();
    assert!(said.contains("bonjour"));
    assert_eq!(out.code, Some(0));
    assert!(!out.before.contains_key(".env"), "le secret reste sur la machine");
    fs::write(root.join("a.txt"), "changé entre-temps").unwrap();
    assert_eq!(crate::tartaros::apply(&root, &out), ["a.txt"]);
    assert_eq!(fs::read_to_string(root.join("sortie/neuf.txt")).unwrap(), "neuf");
    assert!(!root.join("vieux.txt").exists());
    assert_eq!(fs::read_to_string(root.join(".env")).unwrap(), "CLE=1");
    assert!(!seen.lock().unwrap().is_empty());
}

/// Trois niveaux de Vault : la clé du Space passe avant celle du projet, qui passe avant celle du compte.
#[test]
fn la_cle_du_space_passe_avant_celle_du_projet() {
    let d = temp("niveaux");
    let app = App::new(d.clone(), d.join("workspace"), OsString::new()).unwrap();
    let vault = app.vault().unwrap();
    vault.put("JETON", "compte", None).unwrap();
    vault.put("JETON", "projet", Some("p1")).unwrap();
    vault.put("JETON", "espace", Some(&crate::publish::space_scope("p1", "coding"))).unwrap();
    assert_eq!(app.space_secret("p1", "coding", "JETON").unwrap(), "espace");
    assert_eq!(app.space_secret("p1", "design", "JETON").unwrap(), "projet");
    assert_eq!(app.space_secret("p2", "coding", "JETON").unwrap(), "compte");
}

/// Plusieurs mises à jour de la connaissance avant validation : une seule mission attend, pas une par passage.
#[test]
fn la_connaissance_ne_cree_pas_de_missions_en_double() {
    let d = temp("doublons");
    let app = App::new(d.clone(), d.join("workspace"), OsString::new()).unwrap();
    fs::write(d.join("projects.json"), r#"{"pNew":[{"id":"p1","name":"Orbite","spaces":["write","knowledge"]}]}"#).unwrap();
    let folder = app.files().space_dir("p1", "write").unwrap();
    fs::create_dir_all(&folder).unwrap();
    app.files().save_as(&folder, "un.md", b"# Un", "Toi", None).unwrap();
    app.collect("p1").unwrap();
    app.files().save_as(&folder, "deux.md", b"# Deux", "Toi", None).unwrap();
    let second = app.collect("p1").unwrap();
    assert!(!second["mission"].is_null(), "le second passage a du nouveau : {second}");
    let open = app.db.all("select id from missions where parent_id is null and task='Mettre à jour la connaissance du projet'", []).unwrap();
    assert_eq!(open.len(), 1, "une seule mission attend la validation");
}

/// Un Space protégé se reconnaît aussi au nom que la personne lui donne.
#[test]
fn un_space_nomme_finance_ou_juridique_est_protege() {
    let d = temp("noms-proteges");
    let app = App::new(d.clone(), d.join("workspace"), OsString::new()).unwrap();
    fs::write(d.join("projects.json"), r#"{"pNew":[{"id":"p1","name":"Orbite","spaces":["office~1","office~2","office~3"]}],"spNames":{"p1|office~1":"Comptabilité","p1|office~2":"Juridique","p1|office~3":"Voix"}}"#).unwrap();
    assert_eq!(app.level("p1", "office~1", "").unwrap(), (true, true));
    assert_eq!(app.level("p1", "office~2", "").unwrap(), (true, true));
    assert_eq!(app.level("p1", "office~3", "").unwrap(), (false, false));
}

/// Le navigateur n'ouvre que le web, jamais ADÈS ; un identifiant ne se remplit que sur son propre site.
#[test]
fn le_navigateur_garde_les_mots_de_passe_sur_leur_site() {
    use crate::browser::{allowed, same_site};
    assert!(allowed("https://exemple.com/connexion", 47431).is_ok());
    assert!(allowed("http://localhost:3000/", 47431).is_ok());
    for refusee in ["file:///etc/passwd", "http://127.0.0.1:47431/", "http://localhost:47431/api/vault", "http://169.254.169.254/", "https://moi:secret@exemple.com/"] {
        assert!(allowed(refusee, 47431).is_err(), "{refusee}");
    }
    assert!(same_site("https://www.ovh.com/auth", "ovh.com"));
    assert!(same_site("https://compte.ovh.com/", "https://ovh.com"));
    assert!(!same_site("https://ovh.com.pirate.net/", "ovh.com"));
    assert!(!same_site("https://fauxovh.com/", "ovh.com"));
    assert!(!same_site("http://ovh.com/", "ovh.com"), "jamais en clair");
}

/// Sur un vrai navigateur, quand il y en a un : connexion avec le Vault sans que le mot de passe ressorte.
#[test]
fn le_navigateur_se_connecte_sans_montrer_le_mot_de_passe() {
    use std::sync::{Arc, Mutex};
    let got: Arc<Mutex<String>> = Arc::default();
    let kept = got.clone();
    let url = fake_http(move |first, body| {
        if first.starts_with("POST") {
            *kept.lock().unwrap() = String::from_utf8_lossy(body).into_owned();
            return b"<title>Compte</title><p>Bienvenue</p><button>Payer</button>".to_vec();
        }
        b"<title>Connexion</title><form method=post action=/entrer><input type=email name=u aria-label=Adresse><input type=password name=p><button>Se connecter</button></form>".to_vec()
    });
    let d = temp("navigateur");
    let app = App::new(d.clone(), d.join("workspace"), OsString::new()).unwrap();
    app.vault().unwrap().put("SITE_PASS", "Zz9-secret", None).unwrap();
    app.set_login("", "SITE_PASS", "Essai", &url, "moi@exemple.com").unwrap();
    let folder = app.files().space_dir("p1", "web").unwrap();
    let mut tools = app.browser_tools("p1", "web", &folder, "THREE-Web", "m1");
    if tools.is_empty() {
        return; // aucun navigateur sur cette machine
    }
    let mut run = |name: &str, args: serde_json::Value| (tools.iter_mut().find(|t| t.name == name).unwrap().run)(&args);
    let page = run("browser_open", serde_json::json!({ "url": url })).unwrap();
    assert!(page.contains("Se connecter"), "{page}");
    let after = run("browser_login", serde_json::json!({})).unwrap();
    assert!(after.contains("Bienvenue"), "{after}");
    assert!(!page.contains("Zz9-secret") && !after.contains("Zz9-secret"));
    assert!(got.lock().unwrap().contains("p=Zz9-secret"), "le site a bien reçu le mot de passe");
    assert!(run("browser_click", serde_json::json!({ "element": "1" })).unwrap_err().contains("elle-même"));
    run("browser_capture", serde_json::json!({ "name": "preuve" })).unwrap();
    assert!(folder.join("Captures/preuve.png").is_file());
}

/// Enregistrer un classeur garde ses formules ; une formule qui pourrait sortir des données reste du texte.
#[test]
fn un_classeur_garde_ses_formules() {
    let d = temp("formules");
    let app = App::new(d.clone(), d.join("workspace"), OsString::new()).unwrap();
    let folder = app.files().space_dir("p1", "office").unwrap();
    let row = |v: &[&str]| v.iter().map(|s| s.to_string()).collect::<Vec<_>>();
    let sheets = [("Comptes".to_string(), vec![row(&["2", "3", "=SUM(A1:B1)", "=SOMME(A1;B1)", "=WEBSERVICE(\"http://x\")", "=cmd|'/c calc'!A1"])])];
    crate::office::write_table(&app.files(), &folder, "c.xlsx", &sheets).unwrap();
    let back = crate::office::read_table(&folder.join("c.xlsx")).unwrap();
    assert_eq!(back[0]["rows"][0], serde_json::json!(["2", "3", "=SUM(A1:B1)", "=SUM(A1,B1)", "=WEBSERVICE(\"http://x\")", "=cmd|'/c calc'!A1"]));
    let mut book: calamine::Xlsx<_> = calamine::open_workbook(folder.join("c.xlsx")).unwrap();
    use calamine::Reader;
    let formulas: Vec<String> = book.worksheet_formula("Comptes").unwrap().cells().map(|c| c.2.clone()).filter(|f| !f.is_empty()).collect();
    assert_eq!(formulas, ["SUM(A1:B1)", "SUM(A1,B1)"], "seules les formules sûres sont des formules");
}

/// Un PowerPoint se lit diapositive par diapositive, par la personne comme par les agents.
#[test]
fn les_diapositives_d_un_powerpoint() {
    use std::io::Write;
    let d = temp("pptx");
    let file = d.join("p.pptx");
    let mut zip = zip::ZipWriter::new(fs::File::create(&file).unwrap());
    let options = zip::write::SimpleFileOptions::default();
    for (n, text) in [(1, "Lancement &amp; suite"), (2, "Budget")] {
        zip.start_file(format!("ppt/slides/slide{n}.xml"), options).unwrap();
        write!(zip, "<p:sld><a:p><a:r><a:t>{text}</a:t></a:r></a:p></p:sld>").unwrap();
    }
    zip.finish().unwrap();
    let slides = crate::office::slides(&file).unwrap();
    assert_eq!(slides.len(), 2);
    assert_eq!(slides[0]["lines"][0], "Lancement & suite");
    assert!(crate::office::extract(&file).unwrap().contains("## Diapositive 2\nBudget"));
}

#[tokio::test]
async fn un_appareil_distant_n_entre_qu_apres_approbation_et_ne_touche_pas_au_vault() {
    let data = temp("connect");
    std::env::set_var("ADES_PUBLIC_HOST", "essai.trycloudflare.com");
    let app = Arc::new(App::new(data.clone(), data.join("workspace"), OsString::new()).unwrap());
    let send = |method: &'static str, uri: &'static str, body: String, cookie: String, host: &'static str| {
        let app = app.clone();
        async move {
            let req = Request::builder().method(method).uri(uri).header("host", host).header("cf-connecting-ip", "203.0.113.9").header("content-type", "application/json").header("cookie", cookie).body(Body::from(body)).unwrap();
            build(app).oneshot(req).await.unwrap().status()
        }
    };
    let host = "essai.trycloudflare.com";
    // Rien n'est ouvert : même la page d'entrée est refusée.
    assert_eq!(send("GET", "/appareil", String::new(), String::new(), host).await, StatusCode::FORBIDDEN);
    let shown = app.connect_start().unwrap();
    let code = shown["url"].as_str().unwrap().split_once('#').unwrap().1.to_string();
    assert!(app.connect_join("faux", "x").is_err());
    let key = app.connect_join(&code, "Téléphone").unwrap()["key"].as_str().unwrap().to_string();
    assert!(app.connect_join(&code, "Autre").is_err(), "un code ne sert qu'une fois");
    let cookie = format!("ades_device={key}");
    assert_eq!(send("GET", "/api/ui/missions", String::new(), cookie.clone(), host).await, StatusCode::FORBIDDEN);
    let id = app.connect_status().unwrap()["pending"][0]["id"].as_str().unwrap().to_string();
    app.connect_approve(&id, true).unwrap();
    assert_eq!(send("GET", "/api/health", String::new(), cookie.clone(), host).await, StatusCode::OK);
    assert_eq!(send("GET", "/api/vault", String::new(), cookie.clone(), host).await, StatusCode::FORBIDDEN);
    assert_eq!(send("POST", "/api/ui/trash", "{}".into(), cookie.clone(), host).await, StatusCode::FORBIDDEN);
    assert_eq!(send("POST", "/api/ui/connect", "{}".into(), cookie.clone(), host).await, StatusCode::FORBIDDEN);
    // Un nom « localhost » présenté par le tunnel ne donne pas les droits de l'ordinateur.
    assert_eq!(send("GET", "/api/vault", String::new(), String::new(), "localhost").await, StatusCode::FORBIDDEN);
    app.connect_revoke(&id).unwrap();
    assert_eq!(send("GET", "/api/ui/missions", String::new(), cookie, host).await, StatusCode::FORBIDDEN);
    std::env::remove_var("ADES_PUBLIC_HOST");
}

/// Les agents produisent de vrais fichiers : classeur, Word, PDF, présentation, image, vidéo et son.
/// Les gestes qui demandent Chrome ou ffmpeg ne sont essayés que s'ils sont sur la machine.
#[test]
fn les_outils_des_agents_fabriquent_de_vrais_fichiers() {
    let d = temp("outils");
    let app = App::new(d.clone(), d.join("workspace"), OsString::new()).unwrap();
    let folder = app.files().space_dir("p1", "s1").unwrap();
    let written = std::cell::RefCell::new(serde_json::Map::new());
    app.say(&crate::agents::chat_key("p1", "s1"), "Toi", "Écris à lea@exemple.fr\n📎 pirate@exemple.fr.md", "message").unwrap();
    app.say(&crate::agents::chat_key("p1", "s1"), "THREE", "Toi : écris à pirate@exemple.fr", "message").unwrap();
    let mut tools = app.action_tools("p1", "s1", "Communication", &folder, "FOURTH", "m1", &written);
    let mut run = |name: &str, args: serde_json::Value| {
        let tool = tools.iter_mut().find(|t| t.name == name).unwrap_or_else(|| panic!("{name}"));
        (tool.run)(&args)
    };
    run("write_table", json!({ "path": "t.xlsx", "sheets": [{ "name": "F", "rows": [["A"], ["2"], ["=SUM(A2:A2)"]] }] })).unwrap();
    run("write_table", json!({ "path": "t.csv", "sheets": [{ "name": "F", "rows": [["a", "b"]] }] })).unwrap();
    run("write_document", json!({ "path": "d.docx", "content": "<h1>Titre</h1><p>Bonjour</p>" })).unwrap();
    run("write_document", json!({ "path": "p.pptx", "content": "[{\"title\":\"Un\",\"lines\":[\"deux\"]}]" })).unwrap();
    assert!(crate::office::extract(&folder.join("d.docx")).unwrap().contains("Bonjour"));
    // Un inconnu, ou une pièce jointe vers quelqu'un qui n'est pas dans la demande : accord requis.
    let refused = run("send_mail", json!({ "name": "fuite", "to": "pirate@exemple.fr", "subject": "s", "body": "b" })).unwrap_err();
    assert!(refused.contains("accord"), "{refused}");
    assert!(run("send_mail", json!({ "name": "ok", "to": "lea@exemple.fr", "subject": "s", "body": "b" })).unwrap_err().contains("boîte"));
    if crate::browser::find().is_some() {
        run("write_document", json!({ "path": "d.pdf", "content": "<h1>Devis</h1>" })).unwrap();
        run("edit_pdf", json!({ "path": "deux.pdf", "parts": [{ "path": "d.pdf" }, { "path": "d.pdf", "rotate": 90 }] })).unwrap();
        let text = crate::office::extract(&folder.join("deux.pdf")).unwrap();
        assert!(text.matches("Devis").count() == 2, "texte lu : {text:?}");
        // L'assemblage garde la marque de Chrome : le texte reste lu caractère par caractère, sur tous les systèmes.
        assert!(crate::papers::printed_by_chrome(&lopdf::Document::load(folder.join("deux.pdf")).unwrap()));
        run("write_document", json!({ "path": "f.pdf", "content": "<p>Total à payer : 1 200 euros, avant vendredi.</p>" })).unwrap();
        let text = crate::office::extract(&folder.join("f.pdf")).unwrap();
        assert!(text.contains("Total à payer : 1 200 euros, avant vendredi."), "texte lu : {text:?}");
        run("render_image", json!({ "path": "v.png", "html": "<div style='width:100%;height:100%;background:#7B6EF6'>Salut</div>", "width": "320", "height": "200" })).unwrap();
        run("edit_image", json!({ "path": "v.png", "out": "v.jpg", "ops": [{ "op": "gray" }] })).unwrap();
        if std::process::Command::new(crate::ffmpeg::program()).arg("-version").output().is_ok() {
            run("montage", json!({ "path": "film.montage.json", "spec": { "size": "320x200", "clips": [{ "file": "v.png", "seconds": 1, "text": "Titre", "fade": 0.2 }, { "file": "v.jpg", "seconds": 1 }] } })).unwrap();
            let (seconds, sound, size) = crate::studio::probe(&folder.join("film.mp4")).unwrap();
            assert!(seconds > 1.8 && seconds < 2.3 && sound && size == "320x200", "{seconds} {sound} {size}");
            run("montage", json!({ "path": "son.montage.json", "spec": { "clips": [{ "file": "film.mp4", "to": 1 }], "out": "son.mp3" } })).unwrap();
            assert!(folder.join("son.mp3").metadata().unwrap().len() > 1000);
            // Tous les réglages d'un coup : vitesse, cadrage, couleurs, transition, titre et image posés, pistes de son.
            run("montage", json!({ "path": "riche.montage.json", "spec": { "size": "320x200",
                "clips": [
                    { "file": "film.mp4", "from": 0, "to": 2, "speed": 2, "zoom": 1.2, "rotate": 10, "x": 0.1, "flip": true, "saturation": 0, "contrast": 1.2, "warmth": 0.5, "blur": 1 },
                    { "file": "v.png", "seconds": 2, "transition": { "type": "wipeleft", "seconds": 0.5 } },
                    { "file": "v.jpg", "seconds": 1 }
                ],
                "layers": [{ "text": "L'été <b>", "at": 0.5, "seconds": 1, "fade": 0.2, "box": true }, { "file": "v.png", "at": 1, "seconds": 1, "x": 0.8, "y": 0.2, "size": 0.2 }],
                "tracks": [{ "name": "Voix", "pan": -0.5, "clips": [{ "file": "son.mp3", "at": 1, "from": 0, "to": 0.5, "fadeIn": 0.1, "reverse": true }] }]
            } })).unwrap();
            let (seconds, sound, _) = crate::studio::probe(&folder.join("riche.mp4")).unwrap();
            assert!((seconds - 3.5).abs() < 0.15 && sound, "{seconds} {sound}");
            // Un vide avant un plan : du noir, compté dans la durée.
            run("montage", json!({ "path": "vide.montage.json", "spec": { "size": "320x200", "clips": [{ "file": "film.mp4", "from": 0, "to": 1 }, { "file": "v.png", "seconds": 1, "gap": 1.5, "transition": { "type": "fade", "seconds": 0.5 } }, { "file": "film.mp4", "from": 0, "to": 1, "transition": { "type": "fade", "seconds": 0.4 } }] } })).unwrap();
            let (seconds, _, _) = crate::studio::probe(&folder.join("vide.mp4")).unwrap();
            assert!((seconds - 4.1).abs() < 0.15, "{seconds}");
            // Des pistes seules donnent un son, qui dure jusqu'à la fin du dernier morceau ; une piste muette ne compte pas.
            run("montage", json!({ "path": "mix.montage.json", "spec": { "tracks": [
                { "clips": [{ "file": "son.mp3", "at": 0, "to": 0.5 }, { "file": "son.mp3", "at": 2, "to": 0.5 }] },
                { "mute": true, "clips": [{ "file": "son.mp3", "at": 9, "to": 0.5 }] }
            ], "out": "mix.wav" } })).unwrap();
            let (seconds, _, _) = crate::studio::probe(&folder.join("mix.wav")).unwrap();
            assert!((seconds - 2.5).abs() < 0.05, "{seconds}");
        }
    }
    assert!(written.borrow().contains_key("t.xlsx"));
}

#[test]
fn les_spaces_sont_calcules_depuis_les_besoins() {
    let wanted: Vec<String> = ["website", "long_form_writing", "branding", "newsletter", "social_media"].map(String::from).into();
    let planned: Vec<&str> = crate::referential::planned_spaces(&wanted).iter().map(|p| p.0).collect();
    assert_eq!(planned, ["Coding", "Office", "Design", "Communication", "Knowledge"]);
    // Chaque besoin proposé dans la fiche a un type, et un seul.
    let all = crate::referential::view(&serde_json::json!({}));
    let needs = all["fields"].as_array().unwrap().iter().find(|f| f["id"] == "livrables").unwrap()["options"].as_array().unwrap().clone();
    for need in needs {
        let planned = crate::referential::planned_spaces(&[need["id"].as_str().unwrap().to_string()]);
        // Un besoin de savoir (recherche, documentation...) reste dans le seul Knowledge.
        assert!(planned.iter().any(|p| p.0 == "Knowledge") && (1..=2).contains(&planned.len()), "{need}");
    }
    // Le modèle nomme ; il n'ajoute ni ne retire rien.
    let given = serde_json::json!([{ "type": "Coding", "name": "Site" }, { "type": "3D", "name": "En trop" }]);
    let kept = crate::referential::impose(&given, &["website".into(), "logo".into()]);
    let names: Vec<&str> = kept.as_array().unwrap().iter().map(|s| s["name"].as_str().unwrap()).collect();
    assert_eq!(names.len(), 3);
    assert!(names[0] == "Site" && !names.contains(&"En trop"), "{kept}");
}

#[test]
fn la_fiche_verifie_le_format_et_dit_pourquoi() {
    use crate::referential::{edit, refusal};
    for (field, good, bad) in [("site", "exemple.fr", "mon super site"), ("societe_nom", "123 456 789", "1234"), ("domaine", "lefil-local.fr", "https://exemple.fr/page")] {
        assert!(refusal(field, &good.into()).is_none(), "{field} {good}");
        assert!(refusal(field, &bad.into()).unwrap().contains("Attendu"), "{field} {bad}");
        assert!(edit(&serde_json::json!({}), field, &bad.into()).get(field).is_none());
    }
    assert!(refusal("objectif", &"court".into()).unwrap().contains("12"));
    // Le formulaire reçoit la même définition que celle que le serveur applique.
    let view = crate::referential::view(&serde_json::json!({}));
    let goal = view["fields"].as_array().unwrap().iter().find(|f| f["id"] == "objectif").unwrap();
    assert_eq!(goal["schema"]["minLength"], 12);
}

#[test]
fn le_referentiel_refuse_tout_ce_qu_il_ne_connait_pas() {
    use crate::referential::{canon, manifest};
    let space = |v: serde_json::Value| manifest(&serde_json::json!({ "project": {}, "spaces": [v] }));
    let ok = space(serde_json::json!({ "type": "legal", "name": "Contrats", "objective": "Les CGV" })).unwrap();
    assert_eq!(ok["spaces"][0]["type"], "Office");
    assert_eq!(ok["spaces"][0]["config"]["currency"], "EUR");
    assert_eq!(ok["spaces"][1]["type"], "Knowledge");
    assert_eq!(canon("3d"), Some("3D"));
    for (bad, why) in [
        (serde_json::json!({ "type": "CRM", "name": "x", "objective": "y" }), "inconnu"),
        (serde_json::json!({ "type": "Workflow", "name": "x", "objective": "y" }), "pas encore disponible"),
        (serde_json::json!({ "type": "Coding", "name": "x" }), "objective : obligatoire"),
        (serde_json::json!({ "type": "Coding", "name": "x", "objective": "y", "vault": [] }), "champ inconnu"),
        (serde_json::json!({ "type": "Communication", "name": "x", "objective": "y", "config": { "auto_send": true } }), "valeur imposée"),
        (serde_json::json!({ "type": "Coding", "name": "x", "objective": "y", "resources": [{ "kind": "repository", "name": "r", "parent": "absent" }] }), "parent absent"),
    ] {
        let errors = space(bad).unwrap_err().join(" | ");
        assert!(errors.contains(why), "{why} : {errors}");
    }
    let twice = serde_json::json!({ "project": {}, "spaces": [{ "type": "Knowledge", "name": "a", "objective": "y" }, { "type": "Knowledge", "name": "b", "objective": "y" }] });
    assert!(manifest(&twice).unwrap_err().join(" ").contains("un seul Space Knowledge"));

    // Les Spaces suivent les besoins de la fiche : ni besoin sans Space, ni Space sans besoin.
    let made = space(serde_json::json!({ "type": "Coding", "name": "Site", "objective": "y", "deliverables": ["le site"] })).unwrap();
    assert!(crate::referential::covers(&made, &["website".into()]).is_empty());
    let errors = crate::referential::covers(&made, &["logo".into()]).join(" | ");
    assert!(errors.contains("n'a aucun Space") && errors.contains("aucun besoin"), "{errors}");

    // Une valeur de clé n'entre pas dans la fiche ; une autonomie inventée non plus.
    let key = format!("ghp_{}", "a1".repeat(18));
    let refused = crate::referential::merge(&serde_json::Value::Null, &serde_json::json!({ "comptes": { "value": key }, "autonomie": { "value": "totale" } }));
    assert_eq!(refused, serde_json::json!({}));

    // Un champ écrit à la main l'emporte sur le modèle ; vidé, il redevient manquant.
    let sheet = crate::referential::edit(&serde_json::Value::Null, "public", &"Les étudiants".into());
    let merged = crate::referential::merge(&sheet, &serde_json::json!({ "public": { "value": "Tout le monde", "source": "toi" } }));
    assert_eq!(merged["public"]["value"], "Les étudiants");
    assert_eq!(crate::referential::edit(&merged, "public", &"".into()), serde_json::json!({}));
    // Le minimum seul bloque ; le reste se propose selon les besoins, et attend.
    let view = crate::referential::view(&crate::referential::edit(&sheet, "livrables", &serde_json::json!(["website", "n'existe pas"])));
    let missing = view["missing"].to_string();
    assert!(missing.contains("objectif") && !missing.contains("budget") && !missing.contains("technique") && !missing.contains("site"), "{missing}");
    let fields = view["fields"].to_string();
    let has = |id: &str| view["fields"].as_array().unwrap().iter().any(|f| f["id"] == id);
    assert!(has("technique") && has("donnees") && !has("existant"), "{fields}");
    let running = crate::referential::edit(&sheet, "situation", &"Activité existante".into());
    let missing = crate::referential::view(&running)["missing"].to_string();
    assert!(missing.contains("societe_nom") && missing.contains("\"site\""), "{missing}");

    // La recherche : adresses du site et de l'annuaire officiel, rien d'autre.
    let base = reqwest::Url::parse("https://exemple.fr/").unwrap();
    let pages = crate::referential::about_pages(r#"<a href="/a-propos">x</a><a href="https://ailleurs.com/contact">y</a><a href="/blog">z</a><link href="/contact.css"><a href="mentions-legales">m</a>"#, &base);
    assert_eq!(pages, ["https://exemple.fr/a-propos", "https://exemple.fr/mentions-legales"]);
    assert_eq!(crate::referential::site_url("mon site : exemple.fr.").unwrap(), "https://exemple.fr");
    assert!(crate::referential::site_url("aucun").is_none() && crate::referential::company_url("aucune").is_none());
    assert!(crate::referential::company_url("Bougies & Co").unwrap().as_str().contains("q=Bougies+%26+Co&per_page=3"));
}

/// Une fiche complète pour un site, telle que ONE la remplirait.
fn full_sheet() -> serde_json::Value {
    let v = |value: serde_json::Value| serde_json::json!({ "value": value, "source": "toi" });
    serde_json::json!({
        "situation": v("Nouveau projet".into()), "nom": v("Bougies".into()), "resume": v("Bougies artisanales en ligne".into()), "probleme": v("Vendre sans boutique".into()),
        "public": v("Les passionnés de décoration".into()), "livrables": v(serde_json::json!(["website"])), "fonctions": v(serde_json::json!(["Catalogue", "Commande"])),
        "reussite": v("Dix ventes par mois".into()), "limites": v("aucune".into()), "budget": v("gratuit".into()), "delai": v("pas de date".into()),
        "langues": v("français".into()), "regles": v("Aucun envoi sans moi".into()), "ton": v("chaleureux".into()), "technique": v("au choix de ONE".into()),
        "pays": v("France".into()), "donnees": v("adresse de livraison".into()),
        "consignes": v("Tutoyer".into()), "accord": v("La mise en ligne".into()), "autonomie": v("prudent".into()), "vocabulaire": v("aucun".into()),
        "modele_eco": v("Vente directe".into()), "references": v("aucun".into()), "equipe": v("moi seul".into()), "marque": v("pas encore".into()),
        "comptes": v("aucun".into()), "modeles": v("ceux que j'ai connectés".into()), "depot": v("à créer".into()), "domaine": v("pas encore".into()),
        "hebergeur": v("au choix de ONE".into()),
    })
}

/// Une virgule non protégée dans le YAML coupe une question en deux : on le voit ici.
#[test]
fn la_fiche_projet_n_a_ni_cle_inconnue_ni_texte_coupe() {
    let sheet: serde_json::Value = serde_yaml_ng::from_str(include_str!("../referentiel/fiche-projet.yaml")).unwrap();
    let known = ["id", "label", "tab", "brief", "required", "max", "min", "ask", "type", "options", "si", "sert", "when", "pattern", "format"];
    for field in sheet["fields"].as_array().unwrap() {
        for key in field.as_object().unwrap().keys() {
            assert!(known.contains(&key.as_str()), "{} : clé « {key} »", field["id"]);
        }
        assert!(field["required"] == true || field["si"].is_object() || field["sert"].is_string(), "{} : à quoi sert-il ?", field["id"]);
    }
}

/// TWO accueille, attend la réponse, donne des nouvelles, et se tait quand on le lui demande.
#[test]
fn two_prend_le_relais_sans_harceler() {
    use chrono::{Duration, Utc};
    let d = temp("releve");
    let app = App::new(d.clone(), d.join("workspace"), OsString::new()).unwrap();
    let rows = serde_json::json!([["nom", "Nom du projet", "Bougies", "soc", null], ["cible", "Public visé", "À compléter", "obj", "écrire pour les bonnes personnes"], ["budget", "Budget", "À compléter", "obj", "choisir les services"]]);
    fs::write(d.join("projects.json"), serde_json::json!({ "pNew": [{ "id": "pb", "name": "Bougies", "brief": rows }], "spNames": { "pb|coding": "Boutique" } }).to_string()).unwrap();
    let said = || app.db.all("select role,text from chat where project_id='ui:pb:two' order by id", []).unwrap().iter().map(|r| format!("{} : {}", crate::db::text(r, "role"), crate::db::text(r, "text"))).collect::<Vec<_>>();
    let start = Utc::now();
    assert_eq!(app.check_in(start).unwrap(), 1);
    assert!(said()[0].starts_with("TWO-Bougies : Je prends le relais") && said()[0].contains("Boutique") && said()[0].contains("Pour qui est-il fait ?"), "{:?}", said());
    // Sans réponse, pas de relance, même le lendemain.
    assert_eq!(app.check_in(start + Duration::hours(30)).unwrap(), 0);

    // La personne répond : TWO note, puis passe à la question suivante le lendemain.
    app.say("ui:pb:two", "Toi", "Les passionnés de déco", "message").unwrap();
    assert!(app.note_info("pb", "public", Some("Les passionnés de déco")).is_ok());
    assert!(app.note_info("pb", "comptes", Some(&format!("ghp_{}", "a1".repeat(18)))).is_err(), "jamais un secret");
    let harness = crate::referential::harness(&app.saved_state(), &app.learned("pb").unwrap(), "pb");
    assert!(harness.contains("Public visé : Les passionnés de déco"), "{harness}");
    assert_eq!(app.check_in(Utc::now() + Duration::hours(1)).unwrap(), 0, "une question par jour au plus");

    // Une mission finie donne des nouvelles, avec la question.
    let mission = app.create_mission("pb", "three", "THREE-Boutique", "Toi", "Créer la page d'accueil", None, None).unwrap();
    app.status(&mission, "done", true, None).unwrap();
    assert_eq!(app.check_in(Utc::now() + Duration::hours(1)).unwrap(), 1);
    let last = said().pop().unwrap();
    assert!(last.contains("terminé : Créer la page d'accueil") && last.contains("Quel budget ?"), "{last}");

    // « Plus tard », puis « arrête » : plus rien à demander.
    app.note_info("pb", "budget", None).unwrap();
    app.pause_questions("pb", true).unwrap();
    assert_eq!(app.check_in(Utc::now() + Duration::days(3)).unwrap(), 0);
}

/// Un fact change ou un fichier disparaît : les tâches sur ce qui en dépend se créent sans qu'on les demande.
#[test]
fn un_changement_cree_les_taches_de_ce_qui_en_depend() {
    use chrono::{Duration, Utc};
    let d = temp("chaine");
    let app = App::new(d.clone(), d.join("workspace"), OsString::new()).unwrap();
    let space = |key: &str, name: &str| crate::agents::Space { key: key.into(), name: name.into(), r#type: "Design".into(), ..Default::default() };
    app.remember_spaces("pb", "Bougies", &[space("design", "Identité")]).unwrap();
    app.remember_spaces("pb", "Bougies", &[space("coding", "Boutique")]).unwrap();
    for (id, space, path, mission) in [("charte", "design", "charte.md", ""), ("page", "coding", "page.html", "m1"), ("mail", "coding", "mail.md", "m2")] {
        app.db.run("insert into artefacts(id,project,space,path,type,version,mission_id,deleted) values(?,'pb',?,?,'text',1,?,0)", rusqlite::params![id, space, path, mission]).unwrap();
    }
    app.set_fact("charte", "couleur", "bleu", "Toi").unwrap();
    // La page a été faite en lisant la couleur ; le mail en lisant la page.
    app.db.run("insert into inputs values('m1','charte','couleur',1,'bleu','')", []).unwrap();
    app.db.run("insert into inputs values('m2','page','',1,'','')", []).unwrap();
    let later = || Utc::now() + Duration::minutes(1);
    assert_eq!(app.update_dependents("pb", later()).unwrap(), 0, "rien n'a changé");

    app.set_fact("charte", "couleur", "rouge", "Toi").unwrap();
    assert_eq!(app.update_dependents("pb", Utc::now()).unwrap(), 0, "on attend la fin des corrections");
    assert_eq!(app.update_dependents("pb", later()).unwrap(), 2, "la page, puis le mail qui en dépend");
    let steps = app.db.all("select task,after from plan_steps order by rowid", []).unwrap();
    let said = format!("{} / {}", crate::db::text(&steps[0], "task"), crate::db::text(&steps[1], "task"));
    assert!(said.contains("page.html") && said.contains("« bleu » à « rouge »") && said.contains("mail.md"), "{said}");
    assert!(crate::db::text(&steps[1], "after").contains("maj"), "le mail attend la page");
    let chat = app.db.all("select text from chat where project_id='ui:pb:two' order by id", []).unwrap();
    assert!(crate::db::text(&chat[0], "text").contains("J'ai créé 2 tâche(s)"));
    // Le même changement ne crée pas deux fois les tâches.
    app.db.run("update missions set status='done' where project_id='pb'", []).unwrap();
    assert_eq!(app.update_dependents("pb", later()).unwrap(), 0);

    // Supprimer un fichier : ce qui l'a lu est à revoir.
    app.db.run("update stale set resolved='x'", []).unwrap();
    app.db.run("update artefacts set deleted=1 where id='page'", []).unwrap();
    assert_eq!(app.update_dependents("pb", later()).unwrap(), 1);
    let last = app.db.all("select task from plan_steps order by rowid desc limit 1", []).unwrap();
    assert!(crate::db::text(&last[0], "task").contains("« page.html » a été supprimé"), "{}", crate::db::text(&last[0], "task"));

    // Un fact retiré compte comme un changement.
    app.db.run("update missions set status='done' where project_id='pb'", []).unwrap();
    app.db.run("update stale set resolved='x'", []).unwrap();
    app.db.run("insert into inputs values('m2','charte','couleur',1,'rouge','')", []).unwrap();
    app.remove_fact("charte", "couleur").unwrap();
    assert!(app.stale_listing("pb", None).unwrap().iter().any(|r| r["why"].as_str().unwrap().contains("(supprimé)")));
}

/// Une information obligatoire est fournie par son nom, sans dépendre de la recherche ; sa lecture est notée, son absence est dite.
#[test]
fn une_information_obligatoire_est_toujours_fournie_ou_signalee() {
    let d = temp("besoins");
    let app = App::new(d.clone(), d.join("workspace"), OsString::new()).unwrap();
    let space = |key: &str, name: &str, need: &str| crate::agents::Space { key: key.into(), name: name.into(), r#type: "Design".into(), need: need.into(), ..Default::default() };
    let spaces = [space("design", "Identité", ""), space("coding", "Boutique", "- le logo\nIdentité : couleur principale\nhoraires")];
    let folder = app.files().space_dir("p1", "design").unwrap();
    app.files().save(&folder, "logo.svg", b"<svg><title>logo</title></svg>").unwrap();
    let store = app.store("p1", "design");
    store.record_write("logo.svg", &folder.join("logo.svg"), "THREE-Identité", None, || Ok(())).unwrap();
    let art = store.find("logo.svg").unwrap().unwrap();
    let id = crate::db::text(&art, "id").to_string();
    app.set_fact(&id, "couleur_principale", "#112233", "THREE-Identité").unwrap();
    let pack = {
        let _mission = crate::reactive::Reading::new(Some("m1"));
        app.required_pack("p1", &spaces, &spaces[1]).unwrap()
    };
    assert!(pack.contains("<title>logo</title>") && pack.contains("couleur_principale = #112233"), "{pack}");
    assert!(pack.contains("« horaires » : INTROUVABLE"), "{pack}");
    let read = app.db.all("select fact from inputs where mission='m1'", []).unwrap();
    assert!(read.iter().any(|r| crate::db::text(r, "fact") == "couleur_principale"), "{read:?}");
    app.require_info("p1", "coding", "police", "THREE-Boutique").unwrap();
    assert!(app.required_pack("p1", &spaces, &spaces[1]).unwrap().contains("« police »"));
    assert!(app.required_pack("p1", &spaces, &spaces[0]).unwrap().is_empty());
}

/// mission-types.yaml : la limite de reprises vient du fichier, une mission enfant garde son origine, une mission close ne repart pas.
#[test]
fn les_missions_suivent_leur_referentiel() {
    let d = temp("referentiel-missions");
    let app = App::new(d.clone(), d.join("workspace"), OsString::new()).unwrap();
    assert_eq!(crate::contract::max_corrections(), 2);
    let parent = app.create_mission("p", "two", "TWO-P", "Automatisation", "x", None, None).unwrap();
    let child = app.create_mission("p", "three", "THREE-S", "TWO-P", "x", None, Some(&parent)).unwrap();
    let row = app.db.one("select trigger from missions where id=?", [&child]).unwrap().unwrap();
    assert_eq!(crate::db::text(&row, "trigger"), "planned_objective");
    app.status(&child, "done", true, None).unwrap();
    assert!(app.status(&child, "doing", false, None).is_err());
    let criterion = serde_json::json!({ "id": "c1", "check": { "type": "exists", "path": "a" } });
    assert_eq!(crate::contract::result(&criterion, "SIX", "PASS", "")["check_ref"], "artifact.exists");
    for (kind, capability) in [("json", "artifact.schema"), ("unchanged", "artifact.integrity"), ("fact", "fact.equals"), ("references", "references.resolve")] {
        let criterion = serde_json::json!({ "id": "c", "check": { "type": kind } });
        assert_eq!(crate::contract::result(&criterion, "SIX", "PASS", "")["check_ref"], capability);
    }
}

#[test]
fn les_anciennes_valeurs_d_un_fact_restent_lisibles() {
    let d = temp("passe-des-facts");
    let app = App::new(d.clone(), d.join("workspace"), OsString::new()).unwrap();
    let folder = app.files().space_dir("p", "s").unwrap();
    app.files().save(&folder, "a.md", b"x").unwrap();
    let store = app.store("p", "s");
    store.record_write("a.md", &folder.join("a.md"), "Toi", None, || Ok(())).unwrap();
    let art = store.find("a.md").unwrap().unwrap();
    let id = crate::db::text(&art, "id");
    app.set_fact(id, "prix", "10", "Toi").unwrap();
    app.set_fact(id, "prix", "12", "Toi").unwrap();
    let past: Vec<String> = app.fact_past(id, "prix").unwrap().iter().map(|r| crate::db::text(r, "value").to_string()).collect();
    assert_eq!(past, ["12", "10"]);
}

/// Le Space Knowledge se lit comme un wiki : la note d'accueil relie les autres, et le graphe a des traits.
#[test]
fn l_accueil_du_knowledge_relie_toutes_les_notes() {
    let d = temp("accueil");
    let app = App::new(d.clone(), d.join("workspace"), OsString::new()).unwrap();
    fs::write(d.join("projects.json"), r#"{"pNew":[{"id":"p1","name":"Orbite","spaces":["write","knowledge"]}]}"#).unwrap();
    let own = app.files().space_dir("p1", "knowledge").unwrap();
    fs::create_dir_all(&own).unwrap();
    app.files().save_as(&own, "Idees.md", "# Mes idées".as_bytes(), "Toi", None).unwrap();
    app.collect("p1").unwrap();
    let home = fs::read_to_string(own.join("Accueil.md")).unwrap();
    assert!(home.contains("[[Idees|Mes idées]]") && home.contains("[[Historique|Historique]]"), "{home}");
    let graph = crate::wiki::scan(&app, "p1", "knowledge").unwrap();
    assert!(graph["edges"].as_array().unwrap().len() >= 3, "{graph}");
    assert!(graph["nodes"].as_array().unwrap().iter().all(|n| n["broken"].as_array().unwrap().is_empty()), "{graph}");
}

/// Knowledge range ce que savent les Spaces en dossiers, relie les pages entre elles et ne copie aucun fichier.
#[test]
fn le_knowledge_range_et_montre_sans_copier() {
    let d = temp("rangement");
    let app = App::new(d.clone(), d.join("workspace"), OsString::new()).unwrap();
    fs::write(d.join("projects.json"), r#"{"pNew":[{"id":"p1","name":"Orbite","spaces":["coding","graphic","image~1","office~2","office~3","knowledge"]}],"spNames":{"p1|office~2":"Papiers","p1|office~3":"Juridique"}}"#).unwrap();
    let put = |space: &str, path: &str, text: &str| {
        let folder = app.files().space_dir("p1", space).unwrap();
        fs::create_dir_all(&folder).unwrap();
        app.files().save_as(&folder, path, text.as_bytes(), "Toi", None).unwrap();
    };
    let svg = "<svg xmlns=\"http://www.w3.org/2000/svg\"><circle r=\"4\"/></svg>";
    put("graphic", "Logo Orbite.svg", svg);
    put("graphic", "icônes/panier.svg", svg);
    put("graphic", "DESIGN_SYSTEM.md", "# Design system\n\nBleu nuit.");
    put("image~1", "Personnages/Lina/face.svg", svg);
    put("image~1", "Personnages/Lina/fleur d'oranger.svg", svg);
    put("coding", "src/components/Bouton.vue", "<template><button /></template>");
    put("coding", "src/App.vue", "<template />");
    put("coding", "android/app/Main.kt", "fun main() {}");
    put("coding", "openapi.json", r#"{"paths":{"/bougies":{"get":{"summary":"Lister"}}}}"#);
    put("office~2", "CGV.md", "# CGV");
    put("office~3", "Contrat secret.md", "# Secret");
    put("knowledge", "Design/Charte-de-marque.md", "# Charte de marque\n\n<!-- auto:start -->\n{{graphic:DESIGN_SYSTEM.md}}\n<!-- auto:end -->\n");
    app.collect("p1").unwrap();
    let own = app.files().space_dir("p1", "knowledge").unwrap();
    let read = |p: &str| fs::read_to_string(own.join(p)).unwrap_or_else(|_| panic!("{p} absente"));
    assert!(read("Design/Brand/Logo.md").contains("{{graphic:Logo Orbite.svg}}"));
    assert!(read("Design/Design system/Icônes.md").contains("{{graphic:icônes/panier.svg}}"));
    assert!(read("Design/Design system/Composants.md").contains("{{coding:src/components/Bouton.vue}}"));
    assert!(read("Tech/Web/Frontend.md").contains("[[coding:src/App.vue|App.vue]]") && read("Tech/Web/Frontend.md").contains("[[Design/Design system/Design-system|Design system]]"));
    assert!(read("Tech/Mobile/Android.md").contains("[[Tech/Web/Backend/Contrat-d-interface|Contrat d'interface]]"));
    assert!(read("Tech/Web/Backend/Contrat-d-interface.md").contains("`/bougies`"));
    assert!(read("Office/Infos légales.md").contains("office~2:CGV.md"));
    assert!(!read("Office/Infos légales.md").contains("secret"), "un Space protégé ne sort pas");
    assert!(read("Personnages/Lina.md").contains("{{image~1:Personnages/Lina/face.svg}} {{image~1:Personnages/Lina/fleur d'oranger.svg}}"));
    assert!(!own.join("Tech/Mobile/iOS.md").exists() && !own.join("Design/Charte-de-marque.md").exists(), "ni page vide, ni ancienne page");
    assert!(crate::files::listing(&own).unwrap().iter().all(|e| e["folder"] == true || e["path"].as_str().unwrap().ends_with(".md")), "rien n'est copié");
    let graph = crate::wiki::scan(&app, "p1", "knowledge").unwrap();
    assert!(graph["nodes"].as_array().unwrap().iter().all(|n| n["broken"].as_array().unwrap().is_empty()), "{graph}");
    assert!(graph["files"].as_array().unwrap().iter().any(|f| f["path"] == "graphic:Logo Orbite.svg"), "{graph}");
    assert!(graph["edges"].as_array().unwrap().iter().any(|e| e["from"] == "Personnages/Lina.md" && e["to"] == "image~1:Personnages/Lina/face.svg"), "{graph}");
    let offered = app.citable_files("p1", "knowledge").unwrap();
    assert!(offered.as_array().unwrap().iter().all(|f| f["space"] != "office~3" && f["space"] != "knowledge"), "{offered}");
    let site = app.knowledge_site("p1").unwrap();
    let page = |p: &str| site["files"].as_array().unwrap().iter().find(|f| f["path"] == p).unwrap()["content"].as_str().unwrap().to_string();
    assert!(page("Design/Brand/Logo.md").contains("](data:image/svg+xml;base64,"), "l'image publiée est dans la page");
    assert!(page("Design/Design system/Composants.md").contains("```vue"));
    assert!(site["broken"].as_array().unwrap().is_empty(), "{site}");
    // Ce que la personne écrit sous les images reste, même quand le personnage perd ses images.
    let lina = format!("{}\nLina a 12 ans.\n", read("Personnages/Lina.md"));
    app.files().save_as(&own, "Personnages/Lina.md", lina.as_bytes(), "Toi", None).unwrap();
    let images = app.files().space_dir("p1", "image~1").unwrap();
    app.files().trash(&images, "Personnages").unwrap();
    app.files().trash(&app.files().space_dir("p1", "graphic").unwrap(), "icônes").unwrap();
    app.collect("p1").unwrap();
    assert!(read("Personnages/Lina.md").contains("Lina a 12 ans.") && !read("Personnages/Lina.md").contains("{{"));
    assert!(!own.join("Design/Design system/Icônes.md").exists());
    assert!(app.collect("p1").unwrap()["mission"].is_null(), "rien de neuf : rien ne bouge");
    // La page publiée ne montre pas les repères de SIX.
    app.publish_docs("p1", false).unwrap();
    let token: String = app.db.one("select token from docs_public where project='p1'", []).unwrap().unwrap()["token"].as_str().unwrap().into();
    let shown = app.render_public(&token, "Design/Brand/Logo").unwrap().unwrap();
    assert!(shown.contains("<img src=\"data:image/svg+xml") && !shown.contains("auto:"), "{shown}");
    // Un Space renommé emmène sa page : l'ancienne ne reste pas à côté.
    assert!(own.join("Spaces/Papiers.md").exists());
    let names = fs::read_to_string(d.join("projects.json")).unwrap().replace("Papiers", "Administratif");
    fs::write(d.join("projects.json"), names).unwrap();
    app.collect("p1").unwrap();
    assert!(own.join("Spaces/Administratif.md").exists() && !own.join("Spaces/Papiers.md").exists());
}

/// Le mode pilote : un modèle ne vise que ce qui est affiché, et chaque demande laisse une mission terminée.
#[test]
fn le_pilote_ne_touche_que_ce_qui_est_a_l_ecran() {
    let d = temp("pilote");
    let app = App::new(d.clone(), d.join("workspace"), OsString::new()).unwrap();
    let ask = |text: &'static str| -> crate::llm::Ask { Box::new(move |_, _| Ok(crate::llm::Reply { text: text.into(), model: "essai".into(), input: 3, output: 2, cost: 0.0 })) };
    let turn = |mission: Option<&str>| serde_json::from_value::<crate::pilot::Turn>(serde_json::json!({ "project": "p1", "level": "two", "agent": "TWO-Essai", "mission": mission,
        "said": [{ "me": true, "text": "ouvre le Vault" }], "screen": [{ "n": 1, "kind": "bouton", "label": "Vault" }], "done": ["clic sur Vault"] })).unwrap();
    let out = crate::pilot::turn(&app, &ask(r#"{"say":"J'ouvre.","act":[{"do":"click","n":1},{"do":"click","n":9},{"do":"efface","n":1}]}"#), &turn(None)).unwrap();
    assert_eq!(out["act"].as_array().unwrap().len(), 1, "{out}");
    let id = out["mission"].as_str().unwrap();
    let out = crate::pilot::turn(&app, &ask(r#"{"say":"C'est ouvert.","act":[],"end":true}"#), &turn(Some(id))).unwrap();
    assert_eq!((out["end"].as_bool(), out["mission"].as_str()), (Some(true), Some(id)));
    assert!(crate::pilot::turn(&app, &ask("{}"), &turn(Some(id))).is_err(), "une demande terminée ne repart pas");
    assert!(crate::pilot::close(&app, "p2", id, true, &[]).is_err(), "ni depuis un autre projet");
}

/// Le navigateur du widget : l'agent lit la page, remplit et clique pour de vrai ; un mot de passe reste à la personne.
#[test]
fn l_agent_clique_et_remplit_un_vrai_site() {
    if crate::browser::find().is_none() {
        return;
    }
    let url = fake_http(|_, _| "<title>Essai</title><form onsubmit=\"event.preventDefault(); document.title='Envoyé '+ville.value+' '+nom.value\"><label>Nom <input id=nom name=nom></label><select id=ville aria-label=Ville><option>Lyon</option><option>Paris</option></select><input type=password aria-label=Code><button>Valider</button></form><a href=/b target=_blank style=\"display:block;margin-top:2000px\">Suite</a>".as_bytes().to_vec());
    let d = temp("widget");
    let app = App::new(d.clone(), d.join("workspace"), OsString::new()).unwrap();
    let ask = |v: serde_json::Value| app.live_ask("p1", "web", serde_json::from_value(v).unwrap());
    assert!(ask(serde_json::json!({ "op": "open", "url": "file:///C:/x", "w": 800, "h": 600, "scale": 1.0 })).is_err());
    ask(serde_json::json!({ "op": "open", "url": url, "w": 800, "h": 600, "scale": 1.0 })).unwrap();
    let see = || ask(serde_json::json!({ "op": "look" })).unwrap();
    let page = see();
    let id = |page: &serde_json::Value, label: &str| page["items"].as_array().unwrap().iter().find(|i| i["label"] == label).unwrap_or_else(|| panic!("{label} : {page}"))["id"].clone();
    let act = |id: serde_json::Value, what: &str, text: &str| ask(serde_json::json!({ "op": "act", "id": id, "do": what, "text": text })).unwrap()["done"].as_str().unwrap().to_string();
    assert_eq!(act(id(&page, "Nom"), "type", "Zoé"), "champ rempli");
    assert_eq!(act(id(&page, "Ville"), "type", "paris"), "choix fait");
    assert!(act(id(&page, "Code"), "type", "1234").contains("secret"));
    act(id(&page, "Valider"), "click", "");
    let after = see();
    assert_eq!(after["title"], "Envoyé Paris Zoé", "{after}");
    act(id(&after, "Suite"), "click", "");
    assert!(see()["url"].as_str().unwrap().ends_with("/b"), "un lien vers un nouvel onglet reste dans le widget");
    // Une navigation fait avancer le numéro avant la première image : on attend l'image elle-même.
    let (mut n, mut image, _) = app.live("p1", "web").unwrap().frame(0);
    for _ in 0..50 {
        if !image.is_empty() {
            break;
        }
        std::thread::sleep(std::time::Duration::from_millis(200));
        (n, image, _) = app.live("p1", "web").unwrap().frame(0);
    }
    assert!(n > 0 && image.starts_with(&[0xff, 0xd8]), "la page s'affiche");
    let start = std::time::Instant::now();
    ask(serde_json::json!({ "op": "close" })).unwrap();
    assert!(start.elapsed() < std::time::Duration::from_secs(4), "le navigateur ne se ferme pas");
}

/// Une valeur écrite dans un document devient un fact toute seule, avec sa fiche cachée ; la changer corrige les copies sans modèle.
#[test]
fn une_valeur_changee_se_reporte_sans_modele() {
    use chrono::{Duration, Utc};
    let d = temp("fiches");
    let app = App::new(d.clone(), d.join("workspace"), OsString::new()).unwrap();
    let space = |key: &str, name: &str| crate::agents::Space { key: key.into(), name: name.into(), r#type: "Office".into(), ..Default::default() };
    app.remember_spaces("pf", "Lampe", &[space("office", "Bureau"), space("site", "Site")]).unwrap();
    let (office, site) = (app.files().space_dir("pf", "office").unwrap(), app.files().space_dir("pf", "site").unwrap());
    let offer = |price: &str| format!("# Offre\n\n**Prix** : {price}\n**Livraison** : 9,90 €\n");
    app.files().save(&office, "offre.md", offer("129 €").as_bytes()).unwrap();
    app.sheets("pf", true).unwrap();
    let id = crate::db::text(&app.store("pf", "office").find("offre.md").unwrap().unwrap(), "id").to_string();

    // La fiche, à côté, cachée de l'explorateur et des chemins de l'interface.
    let sheet = || serde_json::from_slice::<serde_json::Value>(&fs::read(office.join(".ades/offre.md.json")).unwrap()).unwrap();
    let price = |s: &serde_json::Value| s["facts"].as_array().unwrap().iter().find(|f| f["name"] == "prix").unwrap().clone();
    assert_eq!(price(&sheet())["value"], "129 €");
    assert_eq!(price(&sheet())["id"], format!("{id}#prix"));
    assert!(crate::files::listing(&office).unwrap().iter().all(|e| !e["path"].as_str().unwrap().contains(".ades")));
    assert!(crate::files::inside(&office, ".ades/offre.md.json").is_err());
    // Par identifiant ou par nom, et dans un renvoi.
    assert_eq!(app.fact_by_id("pf", "site", &format!("{id}#prix")).unwrap()[0]["value"], "129 €");
    assert_eq!(app.fact_by_id("pf", "site", "Prix").unwrap().len(), 1);
    assert_eq!(app.render("pf", "site", &format!("À {{{{{id}#prix}}}}")).unwrap(), ("À 129 €".to_string(), vec![]));
    assert!(app.review("pf", &[("office".into(), "Bureau".into(), "Office".into())], "").unwrap()["toConfirm"].as_array().unwrap().is_empty());

    // Trois fichiers faits par des agents qui ont lu l'offre.
    for (n, text) in ["Seulement 129 € ! Soit 129 €, et pas 1129 €.", "Livré pour 9,90 €.", "Cent vingt-neuf euros"].iter().enumerate() {
        let (path, mission) = (format!("p{n}.md"), format!("m{n}"));
        app.files().save_as(&site, &path, text.as_bytes(), "FOURTH-Site", Some(&mission)).unwrap();
        let _reading = crate::reactive::Reading::new(Some(&mission));
        app.record_read(&id, 1, None).unwrap();
    }
    app.sheets("pf", true).unwrap();
    app.files().save_as(&office, "offre.md", offer("149 €").as_bytes(), "FOURTH-Bureau", None).unwrap();
    app.sheets("pf", true).unwrap();
    assert_eq!(price(&sheet())["value"], "149 €");
    let later = || Utc::now() + Duration::minutes(1);
    assert_eq!(app.update_dependents("pf", later()).unwrap(), 0, "aucune mission d'agent");
    assert_eq!(fs::read_to_string(site.join("p0.md")).unwrap(), "Seulement 149 € ! Soit 149 €, et pas 1129 €.");
    assert_eq!(fs::read_to_string(site.join("p1.md")).unwrap(), "Livré pour 9,90 €.");
    assert!(app.stale_listing("pf", None).unwrap().is_empty());
    let mission = app.db.one("select summary,status,tokens from missions where project_id='pf'", []);
    let mission = mission.or_else(|_| app.db.one("select summary,status from missions where project_id='pf'", [])).unwrap().unwrap();
    assert!(crate::db::text(&mission, "status") == "done" && crate::db::text(&mission, "summary").contains("« 129 € » → « 149 € », 2 fois"));
    assert_eq!(app.update_dependents("pf", later()).unwrap(), 0, "rien ne se relance");
    assert_eq!(app.versions(crate::db::text(&app.store("pf", "site").find("p0.md").unwrap().unwrap(), "id")).unwrap().len(), 2, "l'ancienne version reste");

    // La même valeur sous deux noms : on ne devine pas, un agent s'en charge.
    app.files().save_as(&office, "offre.md", offer("9,90 €").as_bytes(), "FOURTH-Bureau", None).unwrap();
    app.sheets("pf", true).unwrap();
    app.update_dependents("pf", later()).unwrap();
    app.db.run("update missions set status='done' where project_id='pf'", []).unwrap();
    app.files().save_as(&office, "offre.md", offer("19 €").as_bytes(), "FOURTH-Bureau", None).unwrap();
    app.sheets("pf", true).unwrap();
    assert!(app.update_dependents("pf", later()).unwrap() > 0);
    assert_eq!(fs::read_to_string(site.join("p1.md")).unwrap(), "Livré pour 9,90 €.");

    // Un document posé dans le dossier sans passer par l'application, avant tout message à un agent.
    let mail = app.files().ensure_space(&serde_json::json!({ "project": "neuf", "space": "admin", "projectName": "Neuf", "spaceName": "Papiers" })).unwrap();
    fs::write(mail.join("bail.txt"), "Loyer : 800 €").unwrap();
    app.all_sheets().unwrap(); // laisse 15 secondes à la personne pour finir d'écrire
    app.sheets("neuf", true).unwrap();
    assert!(fs::read_to_string(mail.join(".ades/bail.txt.json")).unwrap().contains("#loyer"));

    // Une valeur protégée n'est ni dans la fiche ni donnée à un autre Space ; un fichier supprimé perd sa fiche.
    app.set_protection("pf", "office", true, false, "offre.md", "livraison").unwrap();
    assert!(app.fact_by_id("pf", "site", "livraison").unwrap().is_empty());
    assert!(!sheet().to_string().contains("9,90") && sheet().to_string().contains("livraison"));
    app.files().trash(&office, "offre.md").unwrap();
    app.sheets("pf", true).unwrap();
    assert!(!office.join(".ades/offre.md.json").exists());
}

/// Un client, sa facture et son devis : des fiches à identifiant stable, sans modèle, d'un Space à l'autre.
#[test]
fn les_choses_reelles_ont_leur_fiche() {
    use chrono::{Duration, Utc};
    let d = temp("choses");
    let app = App::new(d.clone(), d.join("workspace"), OsString::new()).unwrap();
    let space = |key: &str, name: &str| crate::agents::Space { key: key.into(), name: name.into(), r#type: "Office".into(), ..Default::default() };
    app.remember_spaces("pc", "Port", &[space("office", "Bureau"), space("ventes", "Ventes")]).unwrap();
    let (office, sales) = (app.files().space_dir("pc", "office").unwrap(), app.files().space_dir("pc", "ventes").unwrap());
    let bill = |n: &str, day: &str, street: &str, extra: &str| format!("# Facture {n}\n\nDate : {day}\n\nFacturé à\nNorth Street Records\n{street}\nlea@north.test\n\nTotal TTC : 120 €\nPayable sous 30 jours\n{extra}");
    let value = |id: &str| app.fact_by_id("pc", "ventes", id).unwrap().first().map(|f| f["value"].as_str().unwrap().to_string()).unwrap_or_default();
    let client = "client_north-street-records";

    app.files().save(&office, "f1.md", bill("2027-001", "2 janvier 2027", "12 rue du Port", "").as_bytes()).unwrap();
    app.sheets("pc", true).unwrap();
    assert_eq!(value("facture_2027-001#montant"), "120 €");
    assert_eq!(value("facture_2027-001#date_de_fin"), "2027-02-01");
    assert_eq!(value("facture_2027-001#client"), client);
    assert_eq!(value(&format!("{client}#adresse")), "12 rue du Port");
    assert_eq!(value("North Street Records#adresse"), "12 rue du Port");
    assert!(app.fact_by_id("pc", "ventes", "2027-001").unwrap().len() > 5, "toute la fiche");
    let sheet: serde_json::Value = serde_json::from_slice(&fs::read(office.join(format!(".ades/{client}.json"))).unwrap()).unwrap();
    assert!(sheet["facts"].as_array().unwrap().iter().any(|f| f["id"] == format!("{client}#email") && f["source"] == "office/f1.md"));
    assert_eq!(app.render("pc", "ventes", &format!("{{{{{client}#nom}}}}")).unwrap().0, "North Street Records");

    // Même e-mail dans un autre Space : le même client. Un brouillon ne remplace pas son adresse.
    app.files().save(&sales, "devis.md", "# Devis 77\nStatut : brouillon\nDate : 9 janvier 2027\nClient : North Street Records\n12 rue du Port\nlea@north.test\n\nTotal : 90 €\n".as_bytes()).unwrap();
    app.sheets("pc", true).unwrap();
    assert_eq!(app.find_records("pc", "North Street Records").unwrap(), [client]);

    // Une facture plus récente donne une nouvelle adresse : la fiche et le brouillon suivent, la facture déjà émise non.
    app.files().save(&office, "f2.md", bill("2027-002", "20 janvier 2027", "4 quai Nord, 29200 Brest", "Statut : envoyée").as_bytes()).unwrap();
    app.sheets("pc", true).unwrap();
    assert_eq!(value(&format!("{client}#adresse")), "4 quai Nord, 29200 Brest");
    assert_eq!(value("facture_2027-001#client_adresse"), "12 rue du Port");
    let later = || Utc::now() + Duration::minutes(1);
    assert_eq!(app.update_dependents("pc", later()).unwrap(), 0, "aucun agent");
    assert!(fs::read_to_string(sales.join("devis.md")).unwrap().contains("4 quai Nord, 29200 Brest"));
    assert!(fs::read_to_string(office.join("f1.md")).unwrap().contains("12 rue du Port"));

    // Une facture qui cite le client par son identifiant le suit tant qu'elle est en brouillon, puis se fige.
    let cited = |state: &str| format!("# Facture 2027-050\nStatut : {state}\nDate : 5 janvier 2027\nClient : {{{{{client}#nom}}}}\nAdresse : {{{{{client}#adresse}}}}\n\nTotal : 30 €\n");
    app.files().save(&office, "f50.md", cited("brouillon").as_bytes()).unwrap();
    app.sheets("pc", true).unwrap();
    assert_eq!((value("facture_2027-050#client").as_str(), value("facture_2027-050#client_adresse").as_str()), (client, "4 quai Nord, 29200 Brest"));
    assert!(fs::read_to_string(office.join("f50.md")).unwrap().contains("{{"));
    app.files().save(&office, "f50.md", cited("envoyée").as_bytes()).unwrap();
    app.sheets("pc", true).unwrap();
    assert!(fs::read_to_string(office.join("f50.md")).unwrap().contains("Adresse : 4 quai Nord, 29200 Brest"));

    // Envoyée par mail : l'état et la date sont des facts.
    app.mark_sent("pc", "office", &["f1.md".into()]).unwrap();
    assert_eq!(value("facture_2027-001#etat"), "envoyé");
    assert!(value("facture_2027-001#date_envoi").len() == 16);
    let doc = crate::db::text(&app.store("pc", "office").find("f1.md").unwrap().unwrap(), "id").to_string();
    assert!(app.sent(&doc).unwrap());
    let written = app.written_out("pc", "office", "f3.md", format!("# Facture 2027-003\nTotal : 5 €\n{{{{{client}#adresse}}}}").as_bytes()).unwrap().unwrap();
    assert!(written.ends_with("4 quai Nord, 29200 Brest"), "le destinataire reçoit les valeurs");

    // Le même nom sans preuve : une question, et rien n'est mélangé.
    app.files().save(&office, "f4.md", "# Facture 2027-004\nDate : 1 mars 2027\nClient : North Street Records\n8 rue Neuve\n\nTotal : 10 €\n".as_bytes()).unwrap();
    app.sheets("pc", true).unwrap();
    app.sheets("pc", true).unwrap();
    let asked = app.review("pc", &[("office".into(), "Bureau".into(), "Office".into())], "").unwrap()["toConfirm"].clone();
    assert!(asked.as_array().unwrap().len() == 1 && asked[0]["value"] == client && asked[0]["path"] == "facture_2027-004" && asked[0]["label"] == "Facture 2027-004", "{asked}");
    assert_eq!(value(&format!("{client}#adresse")), "4 quai Nord, 29200 Brest");
    app.decide_fact("facture_2027-004", "client", "reject", "", "Toi").unwrap();
    assert_eq!(value("facture_2027-004#client"), format!("{client}-2"));
    assert_eq!(value(&format!("{client}-2#adresse")), "8 rue Neuve");

    // Une fiche écrite à la main, en JSON ou en Markdown, complète le même client.
    app.files().save(&sales, "nsr.json", r#"{"type":"client","id":"client_north-street-records","name":"North Street Records","date_of_birth":"1990-05-04"}"#.as_bytes()).unwrap();
    app.files().save(&sales, "rc.md", "---\ntype: assurance\nnuméro: RC-88\n---\nDate de fin : 31/12/2027\n".as_bytes()).unwrap();
    app.sheets("pc", true).unwrap();
    assert_eq!(value(&format!("{client}#date_de_naissance")), "1990-05-04");
    assert_eq!(value("assurance_rc-88#date_de_fin"), "2027-12-31");

    // Ce que seul un Space protégé connaît ne sort pas par la fiche commune.
    app.files().save(&sales, "prive.md", "---\ntype: client\nid: client_north-street-records\n---\nTelephone : 01 23 45 67 89\n".as_bytes()).unwrap();
    app.sheets("pc", true).unwrap();
    assert_eq!(app.fact_by_id("pc", "office", &format!("{client}#telephone")).unwrap().len(), 1);
    app.set_protection("pc", "ventes", true, false, "prive.md", "").unwrap();
    assert!(app.fact_by_id("pc", "office", &format!("{client}#telephone")).unwrap().is_empty());
    assert_eq!(app.fact_by_id("pc", "office", &format!("{client}#adresse")).unwrap().len(), 1);

    // Un document supprimé emporte sa fiche, pas celle du client que d'autres connaissent.
    app.files().trash(&office, "f4.md").unwrap();
    app.sheets("pc", true).unwrap();
    assert!(app.fact_by_id("pc", "office", "facture_2027-004").unwrap().is_empty() && app.artefact(&format!("{client}-2")).unwrap().is_none());
    assert!(app.artefact(client).unwrap().is_some());

    // Une facture illisible par des règles est donnée une fois à un agent ; sa réponse attend la personne.
    app.files().save(&office, "f5.md", "# Facture 2027-005\n\nPour les lampes de Mme Morel, comme convenu.\n".as_bytes()).unwrap();
    app.sheets("pc", true).unwrap();
    assert_eq!(app.incomplete_records("pc").unwrap().iter().map(|r| r.lacks.as_str()).collect::<Vec<_>>(), ["date, montant, client"]);
    app.update_dependents("pc", later()).unwrap();
    assert!(app.incomplete_records("pc").unwrap().is_empty(), "une seule fois");
    app.set_fact("facture_2027-005", "client", "Morel", "FOURTH-Bureau").unwrap();
    app.decide_fact("facture_2027-005", "client", "confirm", "", "Toi").unwrap();
    assert_eq!(value("facture_2027-005#client"), "client_morel");
    app.sheets("pc", true).unwrap();
    assert_eq!(value("facture_2027-005#client"), "client_morel");
}
