use tauri::{Url, WebviewUrl, WebviewWindowBuilder};
use tauri_plugin_opener::OpenerExt;

#[cfg(desktop)]
mod desktop;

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

fn create_main_window(app: &tauri::AppHandle) -> tauri::Result<()> {
    let nav_app = app.clone();
    let url = APP_URL.parse().expect("Invalid Meta AI URL");
    let builder = WebviewWindowBuilder::new(app, "main", WebviewUrl::External(url)).on_navigation(
        move |url| {
            if is_internal_url(url) {
                true
            } else {
                open_external(&nav_app, url);
                false
            }
        },
    );

    #[cfg(desktop)]
    desktop::build(app, builder)?;
    #[cfg(mobile)]
    builder.build()?;

    Ok(())
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    let builder = tauri::Builder::default();
    #[cfg(desktop)]
    let builder = builder.plugin(desktop::single_instance());

    builder
        .plugin(tauri_plugin_opener::init())
        .setup(|app| {
            create_main_window(app.handle())?;
            Ok(())
        })
        .run(tauri::generate_context!())
        .expect("Failed to run Meta");
}
