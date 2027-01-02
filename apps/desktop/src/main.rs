//! L'application de bureau ADÈS : le moteur démarre dans le programme, une fenêtre l'affiche.
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use ades_engine::{subscriptions::user_path, App};
use tauri::{Manager, WebviewUrl, WebviewWindowBuilder};

const PORT: u16 = 47300;

fn main() {
    tauri::Builder::default()
        .plugin(tauri_plugin_single_instance::init(|app, _, _| {
            if let Some(w) = app.get_webview_window("main") {
                let _ = w.unminimize();
                let _ = w.set_focus();
            }
        }))
        .setup(|app| {
            let data = app.path().app_data_dir()?.join("data");
            // Les dossiers des projets, là où le moteur Python les met aussi : ~/Acrom.
            let workspace = app.path().home_dir()?.join("Acrom");
            let mut engine = App::new(data, workspace, user_path())?;
            let key = ades_engine::secret()?;
            engine.protect(key.clone());
            let (address, serving) = tauri::async_runtime::block_on(ades_engine::serve(engine, PORT))?;
            tauri::async_runtime::spawn(serving);
            let url = format!("http://{address}/ouvrir/{key}").parse()?;
            let home = format!("http://{address}/");
            // La page n'a aucun accès aux fonctions natives : elle ne parle qu'à l'API locale.
            // La fenêtre n'affiche qu'ADÈS : un lien vers l'extérieur s'ouvre dans le navigateur de la personne.
            WebviewWindowBuilder::new(app, "main", WebviewUrl::External(url))
                .on_navigation(move |to| {
                    let inside = to.as_str().starts_with(&home) || matches!(to.scheme(), "about" | "blob");
                    if !inside && matches!(to.scheme(), "http" | "https") {
                        let _ = open::that_detached(to.as_str());
                    }
                    inside
                })
                .title("ADES SYSTEM")
                .inner_size(1440.0, 900.0)
                .min_inner_size(900.0, 600.0)
                .build()?;
            Ok(())
        })
        .run(tauri::generate_context!())
        .expect("ADES SYSTEM n'a pas pu démarrer");
}
