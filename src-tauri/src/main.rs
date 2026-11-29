#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use tauri::{webview::{DownloadEvent, NewWindowResponse}, Manager, Url, WebviewUrl, WebviewWindowBuilder};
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

/// Suggest a safe filename based on the download URL.
fn suggested_filename(url: &Url) -> String {
    url.path_segments()
        .and_then(|mut segments| segments.next_back())
        .filter(|name| !name.is_empty())
        .map(|name| {
            name.chars()
                .map(|c| if c.is_ascii_alphanumeric() || matches!(c, '.' | '-' | '_') { c } else { '_' })
                .collect::<String>()
        })
        .filter(|name| name != "." && name != ".." && !name.is_empty())
        .unwrap_or_else(|| "meta-download".to_string())
}

/// Folder where WebView2 keeps cookies, cache and local storage (keeps you signed in).
fn webview_data_dir(app: &tauri::AppHandle) -> tauri::Result<std::path::PathBuf> {
    Ok(app.path().app_local_data_dir()?.join("webview2"))
}

fn create_main_window(app: &tauri::AppHandle) -> tauri::Result<()> {
    let nav_app = app.clone();
    let popup_app = app.clone();

    WebviewWindowBuilder::new(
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
                let filename = suggested_filename(&url);
                let mut dialog = rfd::FileDialog::new()
                    .set_title("Enregistrer le fichier")
                    .set_file_name(&filename);

                if let Some(download_dir) = dirs_download_fallback() {
                    dialog = dialog.set_directory(download_dir);
                }

                match dialog.save_file() {
                    Some(path) => {
                        eprintln!("Meta download requested: {url} -> {}", path.display());
                        *destination = path;
                        true
                    }
                    None => {
                        eprintln!("Meta download cancelled by user: {url}");
                        false
                    }
                }
            }
            DownloadEvent::Finished { url, path, success } => {
                eprintln!("Meta download finished: {url}, path: {path:?}, success: {success}");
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

    Ok(())
}

/// Use the Windows Downloads folder as the initial location when available.
fn dirs_download_fallback() -> Option<std::path::PathBuf> {
    std::env::var_os("USERPROFILE").map(|profile| {
        std::path::PathBuf::from(profile).join("Downloads")
    })
}

fn main() {
    tauri::Builder::default()
        .plugin(tauri_plugin_opener::init())
        .plugin(tauri_plugin_single_instance::init(|app, _args, _cwd| {
            if let Some(window) = app.get_webview_window("main") {
                let _ = window.unminimize();
                let _ = window.show();
                let _ = window.set_focus();
            } else {
                let _ = create_main_window(app);
            }
        }))
        .setup(|app| {
            create_main_window(app.handle())?;
            Ok(())
        })
        .run(tauri::generate_context!())
        .expect("Failed to run Meta");
}
