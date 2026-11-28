#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use serde::Deserialize;
use std::{fs, path::PathBuf, thread, time::Duration};
use tauri::{Emitter, Manager};

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
struct BrowserTask {
    url: String,
    #[serde(default)]
    page_url: String,
    #[serde(default)]
    title: String,
    #[serde(default)]
    kind: String,
}

fn inbox_dir() -> Option<PathBuf> {
    #[cfg(target_os = "windows")]
    let base = std::env::var_os("APPDATA").map(PathBuf::from)?;
    #[cfg(not(target_os = "windows"))]
    let base = std::env::var_os("XDG_DATA_HOME")
        .map(PathBuf::from)
        .or_else(|| std::env::var_os("HOME").map(|h| PathBuf::from(h).join(".local/share")))?;
    Some(base.join("SUSU-Download-Manager").join("inbox"))
}

#[tauri::command]
fn start_download(app: tauri::AppHandle, url: String, destination: String, connections: usize) -> Result<(), String> {
    if !(url.starts_with("https://") || url.starts_with("http://")) {
        return Err("Only direct HTTP and HTTPS URLs are supported.".into());
    }
    if destination.trim().is_empty() {
        return Err("A destination path is required.".into());
    }
    let app_handle = app.clone();
    thread::spawn(move || {
        let result = susu_download_core::http::download_http(&url, &destination, connections.clamp(1, 128))
            .map_err(|e| format!("{e:?}"));
        let _ = app_handle.emit("download-finished", serde_json::json!({
            "url": url,
            "destination": destination,
            "ok": result.is_ok(),
            "error": result.err()
        }));
    });
    Ok(())
}

fn main() {
    tauri::Builder::default()
        .invoke_handler(tauri::generate_handler![start_download])
        .setup(|app| {
            let handle = app.handle().clone();
            if let Some(inbox) = inbox_dir() {
                thread::spawn(move || loop {
                    if let Ok(entries) = fs::read_dir(&inbox) {
                        for entry in entries.flatten() {
                            let path = entry.path();
                            if path.extension().and_then(|s| s.to_str()) != Some("json") {
                                continue;
                            }
                            if let Ok(bytes) = fs::read(&path) {
                                if let Ok(task) = serde_json::from_slice::<BrowserTask>(&bytes) {
                                    let _ = handle.emit("browser-task", serde_json::json!({
                                        "url": task.url,
                                        "pageUrl": task.page_url,
                                        "title": task.title,
                                        "kind": task.kind
                                    }));
                                }
                            }
                            let _ = fs::remove_file(path);
                        }
                    }
                    thread::sleep(Duration::from_millis(750));
                });
            }
            Ok(())
        })
        .run(tauri::generate_context!())
        .expect("error while running SUSU Download Manager");
}
