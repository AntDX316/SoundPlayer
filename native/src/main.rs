#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]
use soundplayer_library::{Access, FileAccess};
use std::{
    path::{Path, PathBuf},
    sync::Mutex,
};
use tauri::{
    ipc::{InvokeBody, Request, Response},
    State,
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

fn main() {
    tauri::Builder::default()
        .manage(Grants::default())
        .invoke_handler(tauri::generate_handler![
            choose_library,
            load_library,
            save_library
        ])
        .run(tauri::generate_context!())
        .expect("Could not launch SoundPlayer");
}
