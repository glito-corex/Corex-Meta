#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use std::{
    collections::HashMap,
    ffi::OsStr,
    path::{Path, PathBuf},
    sync::{Arc, Mutex},
    time::{SystemTime, UNIX_EPOCH},
};
use tauri::{
    webview::{DownloadEvent, NewWindowResponse},
    Manager, Url, WebviewUrl, WebviewWindowBuilder,
};
use tauri_plugin_opener::OpenerExt;

const APP_TITLE: &str = "Meta";
const APP_URL: &str = "https://meta.ai";

const TRUSTED_AUTH_DOMAINS: &[&str] = &[
    "meta.ai",
    "meta.com",
    "facebook.com",
    "fb.com",
    "fbsbx.com",
    "instagram.com",
    "threads.net",
];

fn is_trusted_auth_host(host: &str) -> bool {
    TRUSTED_AUTH_DOMAINS
        .iter()
        .any(|domain| host == *domain || host.ends_with(&format!(".{domain}")))
}

/// Navigation allowed inside the app window.
fn is_internal_url(url: &Url) -> bool {
    match url.scheme() {
        "about" | "blob" => true,
        "http" | "https" => url.host_str().is_some_and(is_trusted_auth_host),
        _ => false,
    }
}

/// Open web links outside Meta in the user's default browser.
fn open_external(app: &tauri::AppHandle, url: &Url) {
    if matches!(url.scheme(), "http" | "https" | "mailto" | "tel") {
        if let Err(error) = app.opener().open_url(url.as_str(), None::<&str>) {
            eprintln!("Could not open external link {url}: {error}");
        }
    }
}

/// Fichiers en cours de telechargement : URL -> emplacements temporaires.
type Pending = Arc<Mutex<HashMap<String, Vec<PathBuf>>>>;

/// Dossier temporaire unique, pour garder le nom d'origine du fichier.
fn temp_target(name: &OsStr) -> std::io::Result<PathBuf> {
    let id = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |d| d.as_nanos());
    let dir = std::env::temp_dir().join(format!("corex-meta-{id}"));
    std::fs::create_dir_all(&dir)?;
    Ok(dir.join(name))
}

/// Demande ou enregistrer (hors du thread d'interface), puis deplace le fichier.
fn save_as(app: tauri::AppHandle, temp: PathBuf) {
    std::thread::spawn(move || {
        let mut dialog = rfd::FileDialog::new().set_title("Enregistrer le fichier");
        if let Some(name) = temp.file_name() {
            dialog = dialog.set_file_name(name.to_string_lossy());
        }
        if let Ok(downloads) = app.path().download_dir() {
            dialog = dialog.set_directory(downloads);
        }
        if let Some(window) = app.get_webview_window("main") {
            dialog = dialog.set_parent(&window);
        }
        if let Some(path) = dialog.save_file() {
            // rename echoue d'un disque a l'autre : on copie alors.
            if std::fs::rename(&temp, &path).is_err() {
                if let Err(error) = std::fs::copy(&temp, &path) {
                    rfd::MessageDialog::new()
                        .set_title("Enregistrement impossible")
                        .set_description(format!(
                            "{error}\nFichier conserve ici : {}",
                            temp.display()
                        ))
                        .show();
                    return;
                }
            }
        }
        discard(&temp);
    });
}

fn discard(temp: &Path) {
    let _ = std::fs::remove_file(temp);
    if let Some(dir) = temp.parent() {
        let _ = std::fs::remove_dir(dir);
    }
}

/// Reduit la memoire de WebView2 quand la fenetre est minimisee.
#[cfg(windows)]
fn set_low_memory(window: &tauri::WebviewWindow, low: bool) {
    use webview2_com::Microsoft::Web::WebView2::Win32::*;
    use windows_core::Interface;
    let _ = window.with_webview(move |webview| unsafe {
        let level = if low {
            COREWEBVIEW2_MEMORY_USAGE_TARGET_LEVEL_LOW
        } else {
            COREWEBVIEW2_MEMORY_USAGE_TARGET_LEVEL_NORMAL
        };
        if let Ok(core) = webview.controller().CoreWebView2() {
            if let Ok(core) = core.cast::<ICoreWebView2_19>() {
                let _ = core.SetMemoryUsageTargetLevel(level);
            }
        }
    });
}
/// Folder where WebView2 keeps cookies, cache and local storage (keeps you signed in).
fn webview_data_dir(app: &tauri::AppHandle) -> tauri::Result<std::path::PathBuf> {
    Ok(app.path().app_local_data_dir()?.join("webview2"))
}

fn create_main_window(app: &tauri::AppHandle) -> tauri::Result<()> {
    let nav_app = app.clone();
    let popup_app = app.clone();

    let download_app = app.clone();
    let pending = Pending::default();

    let window = WebviewWindowBuilder::new(
        app,
        "main",
        WebviewUrl::External(APP_URL.parse().expect("Invalid Meta AI URL")),
    )
    .title(APP_TITLE)
    .inner_size(1000.0, 700.0)
    .min_inner_size(700.0, 550.0)
    .resizable(true)
    .data_directory(webview_data_dir(app)?)
    .on_download(move |_webview, event| {
        match event {
            DownloadEvent::Requested { url, destination } => {
                // WebView2 propose deja le bon nom (main.js, etc.).
                let name = destination
                    .file_name()
                    .map(OsStr::to_os_string)
                    .unwrap_or_else(|| "fichier.txt".into());
                match temp_target(&name) {
                    Ok(temp) => {
                        *destination = temp.clone();
                        pending
                            .lock()
                            .unwrap()
                            .entry(url.to_string())
                            .or_default()
                            .push(temp);
                        true
                    }
                    Err(error) => {
                        eprintln!("Dossier temporaire impossible : {error}");
                        false
                    }
                }
            }
            DownloadEvent::Finished { url, success, .. } => {
                let temp = pending
                    .lock()
                    .unwrap()
                    .get_mut(url.as_str())
                    .and_then(Vec::pop);
                if let Some(temp) = temp {
                    if success {
                        save_as(download_app.clone(), temp);
                    } else {
                        discard(&temp);
                    }
                }
                true
            }
            _ => true,
        }
    })
    .on_navigation(move |url| {
        if is_internal_url(url) {
            true
        } else {
            open_external(&nav_app, url);
            false
        }
    })
    .on_new_window(move |url, _features| {
        if is_internal_url(&url) {
            NewWindowResponse::Allow
        } else {
            open_external(&popup_app, &url);
            NewWindowResponse::Deny
        }
    })
    .build()?;

    #[cfg(windows)]
    {
        let handle = window.clone();
        window.on_window_event(move |event| {
            if let tauri::WindowEvent::Resized(_) = event {
                set_low_memory(&handle, handle.is_minimized().unwrap_or(false));
            }
        });
    }

    Ok(())
}

fn main() {
    tauri::Builder::default()
        .plugin(tauri_plugin_single_instance::init(|app, _args, _cwd| {
            if let Some(window) = app.get_webview_window("main") {
                let _ = window.unminimize();
                let _ = window.show();
                let _ = window.set_focus();
            } else {
                let _ = create_main_window(app);
            }
        }))
        .plugin(tauri_plugin_opener::init())
        .setup(|app| {
            create_main_window(app.handle())?;
            Ok(())
        })
        .run(tauri::generate_context!())
        .expect("Failed to run Meta");
}
