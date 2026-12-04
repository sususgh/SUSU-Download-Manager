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

fn downloads_dir() -> Result<PathBuf, String> {
    #[cfg(target_os = "windows")]
    let home = std::env::var_os("USERPROFILE").map(PathBuf::from);
    #[cfg(not(target_os = "windows"))]
    let home = std::env::var_os("HOME").map(PathBuf::from);
    let home = home.ok_or_else(|| "Cannot determine the current user's home directory".to_string())?;
    let dir = home.join("Downloads");
    fs::create_dir_all(&dir).map_err(|e| format!("Cannot create Downloads directory: {e}"))?;
    Ok(dir)
}

#[tauri::command]
fn prepare_download_path(filename: String) -> Result<String, String> {
    let cleaned: String = filename.chars().map(|c| {
        if c.is_control() || matches!(c, '/' | '\\\\' | ':' | '*' | '?' | '"' | '<' | '>' | '|') {
            '_'
        } else { c }
    }).take(180).collect();
    let name = cleaned.trim().trim_matches('.').to_string();
    let name = if name.is_empty() || name == "." || name == ".." {
        "download.bin".to_string()
    } else { name };
    let dir = downloads_dir()?;
    let mut candidate = dir.join(&name);
    if candidate.exists() {
        let path = std::path::Path::new(&name);
        let stem = path.file_stem().and_then(|v| v.to_str()).unwrap_or("download");
        let ext = path.extension().and_then(|v| v.to_str());
        for index in 1..10_000 {
            let file = match ext {
                Some(ext) => format!("{stem} ({index}).{ext}"),
                None => format!("{stem} ({index})"),
            };
            candidate = dir.join(file);
            if !candidate.exists() { break; }
        }
        if candidate.exists() {
            return Err("Too many files with the same name in Downloads".into());
        }
    }
    candidate.to_str().map(str::to_owned)
        .ok_or_else(|| "Download path is not valid UTF-8".to_string())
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
        let progress_handle = app_handle.clone();
        let progress_url = url.clone();
        let progress_destination = destination.clone();
        let result = susu_download_core::http::download_http_with_progress(
            &url,
            &destination,
            connections.clamp(1, 128),
            move |downloaded, total| {
                let _ = progress_handle.emit("download-progress", serde_json::json!({
                    "url": progress_url,
                    "destination": progress_destination,
                    "downloaded": downloaded,
                    "total": total
                }));
            },
        ).map_err(|e| format!("{e:?}"));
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
        .invoke_handler(tauri::generate_handler![start_download, prepare_download_path])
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
