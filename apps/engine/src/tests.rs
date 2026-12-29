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

async fn call(data: &PathBuf, method: &str, uri: &str, host: &str, origin: Option<&str>, body: &str) -> (StatusCode, String) {
    let mut req = Request::builder().method(method).uri(uri).header("host", host).header("content-type", "application/json");
    if let Some(o) = origin {
        req = req.header("origin", o);
    }
    let res = router(App { data: data.clone(), path: OsString::new() }).oneshot(req.body(Body::from(body.to_string())).unwrap()).await.unwrap();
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
    assert_eq!(call(&d, "GET", "/api/ui/missions", "localhost", None, "").await.0, StatusCode::NOT_IMPLEMENTED);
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
    use std::os::unix::fs::PermissionsExt;
    let d = temp("outils");
    for (name, code) in [("oui", 0), ("non", 1)] {
        let f = d.join(name);
        fs::write(&f, format!("#!/bin/sh\nexit {code}\n")).unwrap();
        fs::set_permissions(&f, fs::Permissions::from_mode(0o755)).unwrap();
    }
    let path = d.clone().into_os_string();
    let tool = |binary, status| Tool { id: "x", name: "X", binary, status };
    assert_eq!(state_of(&tool("oui", Some(&[])), &path).await, Sub::Connected);
    assert_eq!(state_of(&tool("non", Some(&[])), &path).await, Sub::NotConnected);
    assert_eq!(state_of(&tool("oui", None), &path).await, Sub::Unknown);
    assert_eq!(state_of(&tool("absent", Some(&[])), &path).await, Sub::NotInstalled);
}
