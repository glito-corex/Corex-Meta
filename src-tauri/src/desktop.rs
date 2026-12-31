//! Comportement propre a Windows, Linux et macOS.
use super::{create_main_window, is_internal_url, open_external};
use std::{
    collections::HashMap,
    ffi::OsStr,
    path::{Path, PathBuf},
    sync::{Arc, Mutex},
    time::{SystemTime, UNIX_EPOCH},
};
use tauri::{
    webview::{DownloadEvent, NewWindowResponse},
    AppHandle, Manager, WebviewWindowBuilder, Wry,
};

/// Fichiers en cours de telechargement : URL -> emplacements temporaires.
type Pending = Arc<Mutex<HashMap<String, Vec<PathBuf>>>>;

pub fn single_instance() -> tauri::plugin::TauriPlugin<Wry> {
    tauri_plugin_single_instance::init(|app, _args, _cwd| {
        if let Some(window) = app.get_webview_window("main") {
            let _ = window.unminimize();
            let _ = window.show();
            let _ = window.set_focus();
        } else {
            let _ = create_main_window(app);
        }
    })
}

pub fn build(
    app: &AppHandle,
    builder: WebviewWindowBuilder<'_, Wry, AppHandle>,
) -> tauri::Result<()> {
    let popup_app = app.clone();
    let download_app = app.clone();
    let pending = Pending::default();

    // Dossier des cookies et du cache (garde la session).
    let data_dir = app.path().app_local_data_dir()?.join("webview2");

    let window = builder
        .title("Meta")
        .inner_size(1000.0, 700.0)
        .min_inner_size(700.0, 550.0)
        .resizable(true)
        .data_directory(data_dir)
        .on_download(move |_webview, event| match event {
            DownloadEvent::Requested { url, destination } => {
                // Le navigateur integre propose deja le bon nom (main.js, etc.).
                let name = destination
                    .file_name()
                    .map(OsStr::to_os_string)
                    .unwrap_or_else(|| "fichier.txt".into());
                match temp_target(&name) {
                    Ok(temp) => {
                        *destination = temp.clone();
                        let mut map = pending.lock().unwrap();
                        map.entry(url.to_string()).or_default().push(temp);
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
    #[cfg(not(windows))]
    let _ = window;

    Ok(())
}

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
fn save_as(app: AppHandle, temp: PathBuf) {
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
