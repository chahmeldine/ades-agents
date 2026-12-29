//! Lance le moteur seul (sans fenêtre), pour les essais : `ADES_PORT`, `ACROM_DATA`, `ACROM_WORKSPACE`.
use ades_engine::{subscriptions::user_path, App};

#[tokio::main]
async fn main() -> std::io::Result<()> {
    let dir = |k: &str| std::path::PathBuf::from(std::env::var(k).unwrap_or_else(|_| panic!("{k} manquant")));
    let port = std::env::var("ADES_PORT").ok().and_then(|p| p.parse().ok()).unwrap_or(47300);
    let (address, serving) = ades_engine::serve(App::new(dir("ACROM_DATA"), dir("ACROM_WORKSPACE"), user_path())?, port).await?;
    println!("http://{address}");
    serving.await
}
