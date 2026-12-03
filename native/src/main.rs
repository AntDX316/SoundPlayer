#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]
use soundplayer_library::{Access, FileAccess};
use std::{
    path::{Path, PathBuf},
    sync::{
        atomic::{AtomicBool, Ordering},
        Mutex,
    },
};
use tauri::{
    ipc::{InvokeBody, Request, Response},
    Manager, State,
};

type Grants = Mutex<FileAccess>;

#[tauri::command]
async fn choose_library(save: bool, grants: State<'_, Grants>) -> Result<Option<PathBuf>, String> {
    let dialog = rfd::AsyncFileDialog::new().add_filter("ZIP Libraries", &["zip"]);
    let selected = if save {
        dialog
            .set_title("Save Library")
            .set_file_name("soundplayer-library.zip")
            .save_file()
            .await
    } else {
        dialog.set_title("Load Library").pick_file().await
    };
    let Some(file) = selected else {
        return Ok(None);
    };
    let path = file.path().to_owned();
    grants
        .lock()
        .unwrap()
        .grant(&path, if save { Access::Write } else { Access::Read })
        .map_err(|e| e.to_string())?;
    Ok(Some(path))
}

#[tauri::command]
async fn load_library(path: PathBuf, grants: State<'_, Grants>) -> Result<Response, String> {
    grants
        .lock()
        .unwrap()
        .read(&path)
        .map(Response::new)
        .map_err(|e| e.to_string())
}

#[tauri::command]
async fn save_library(request: Request<'_>, grants: State<'_, Grants>) -> Result<(), String> {
    let header = request
        .headers()
        .get("x-library-path")
        .and_then(|v| v.to_str().ok())
        .ok_or("Missing library path")?;
    let path = percent_encoding::percent_decode_str(header)
        .decode_utf8()
        .map_err(|e| e.to_string())?;
    let InvokeBody::Raw(bytes) = request.body() else {
        return Err("Expected binary archive".into());
    };
    grants
        .lock()
        .unwrap()
        .write(Path::new(path.as_ref()), bytes)
        .map_err(|e| e.to_string())
}

#[tauri::command]
fn finish_close(
    window: tauri::WebviewWindow,
    closing: State<'_, AtomicBool>,
) -> Result<(), String> {
    if closing.load(Ordering::Acquire) {
        window.destroy().map_err(|e| e.to_string())?;
    }
    Ok(())
}

fn main() {
    tauri::Builder::default()
        .menu(|app| {
            use tauri::menu::{AboutMetadata, Menu, MenuItem, PredefinedMenuItem, Submenu};
            let exit = MenuItem::with_id(app, "exit-player", "Exit", true, Some("CmdOrCtrl+Q"))?;
            let about = PredefinedMenuItem::about(
                app,
                Some("About SoundPlayer"),
                Some(AboutMetadata {
                    name: Some("SoundPlayer".into()),
                    version: Some(app.config().version.clone().unwrap_or_default()),
                    authors: Some(vec!["@AntDX316".into()]),
                    comments: Some(
                        "Audio player with spectrum visualization and library management.".into(),
                    ),
                    website: Some("https://x.com/AntDX316".into()),
                    copyright: Some("© 2024 SoundPlayer".into()),
                    ..Default::default()
                }),
            )?;
            let file = Submenu::with_items(app, "File", true, &[&exit])?;
            let help = Submenu::with_items(app, "Help", true, &[&about])?;
            Menu::with_items(app, &[&file, &help])
        })
        .on_menu_event(|app, event| {
            if event.id().as_ref() == "exit-player" {
                if let Some(player) = app.get_webview_window("main") {
                    let _ = player.close();
                }
            }
        })
        .manage(Grants::default())
        .manage(AtomicBool::new(false))
        .on_window_event(|window, event| {
            if let tauri::WindowEvent::CloseRequested { api, .. } = event {
                api.prevent_close();
                if window.state::<AtomicBool>().swap(true, Ordering::AcqRel) {
                    return;
                }
                if let Some(view) = window.get_webview_window(window.label()) {
                    let _ = view.eval("window.saveBeforeClose?.()");
                }
                // A stalled renderer must not trap the user in the window.
                let window = window.clone();
                std::thread::spawn(move || {
                    std::thread::sleep(std::time::Duration::from_millis(1500));
                    let _ = window.destroy();
                });
            }
        })
        .invoke_handler(tauri::generate_handler![
            finish_close,
            choose_library,
            load_library,
            save_library
        ])
        .run(tauri::generate_context!())
        .expect("Could not launch SoundPlayer");
}
