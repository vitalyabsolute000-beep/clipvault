mod storage;
mod watcher;

use base64::{engine::general_purpose::STANDARD, Engine as _};
use serde::Serialize;
use std::sync::Arc;
use storage::{kind_detail, Settings, Stats, Store};
use tauri::menu::{Menu, MenuItem};
use tauri::tray::TrayIconBuilder;
use tauri::{AppHandle, Emitter, Manager, WebviewUrl, WebviewWindowBuilder};
use tauri_plugin_global_shortcut::{
    Code, GlobalShortcutExt, Modifiers, Shortcut, ShortcutState,
};

const PANEL_LABEL: &str = "panel";
const CHANGED_EVENT: &str = "clip://changed";

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
struct ItemView {
    id: i64,
    kind: String,
    kind_detail: String,
    preview: String,
    text: Option<String>,
    created_at: i64,
    pinned: bool,
    width: Option<i64>,
    height: Option<i64>,
    thumb_data_url: Option<String>,
}

fn thumb_data_url(path: &Option<String>) -> Option<String> {
    let p = path.as_ref()?;
    let bytes = std::fs::read(p).ok()?;
    Some(format!("data:image/png;base64,{}", STANDARD.encode(bytes)))
}

fn to_view(store: &Store, raw: storage::RawItem) -> ItemView {
    let _ = store;
    let detail = match raw.kind.as_str() {
        "image" => "image".to_string(),
        _ => raw
            .text
            .as_deref()
            .map(kind_detail)
            .unwrap_or("text")
            .to_string(),
    };
    ItemView {
        id: raw.id,
        kind: raw.kind,
        kind_detail: detail,
        preview: raw.preview,
        text: raw.text,
        created_at: raw.created_at,
        pinned: raw.pinned,
        width: raw.width,
        height: raw.height,
        thumb_data_url: thumb_data_url(&raw.thumb_path),
    }
}

const UPDATE_REPO: &str = "vitalyabsolute000-beep/clipvault";

fn apply_autostart(enabled: bool) -> Result<(), String> {
    use winreg::enums::{HKEY_CURRENT_USER, KEY_WRITE};
    use winreg::RegKey;
    let hkcu = RegKey::predef(HKEY_CURRENT_USER);
    let (key, _) = hkcu
        .create_subkey_with_flags(r"Software\Microsoft\Windows\CurrentVersion\Run", KEY_WRITE)
        .map_err(|e| e.to_string())?;
    if enabled {
        let exe = std::env::current_exe().map_err(|e| e.to_string())?;
        key.set_value("ClipVault", &format!("\"{}\"", exe.display()))
            .map_err(|e| e.to_string())?;
    } else {
        match key.delete_value("ClipVault") {
            Ok(()) => {}
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => {}
            Err(e) => return Err(e.to_string()),
        }
    }
    Ok(())
}

fn parse_version(v: &str) -> Vec<u64> {
    v.trim()
        .trim_start_matches('v')
        .split('.')
        .map(|part| {
            let digits: String = part.chars().take_while(|c| c.is_ascii_digit()).collect();
            digits.parse::<u64>().unwrap_or(0)
        })
        .collect()
}

fn version_is_newer(candidate: &str, current: &str) -> bool {
    let a = parse_version(candidate);
    let b = parse_version(current);
    for i in 0..a.len().max(b.len()) {
        let x = a.get(i).copied().unwrap_or(0);
        let y = b.get(i).copied().unwrap_or(0);
        if x != y {
            return x > y;
        }
    }
    false
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
struct UpdateInfo {
    version: String,
    name: String,
    body: String,
    html_url: String,
    published_at: String,
}

#[tauri::command]
fn get_app_version(app: AppHandle) -> String {
    app.package_info().version.to_string()
}

#[tauri::command]
fn check_for_updates() -> Result<Option<UpdateInfo>, String> {
    let url = format!(
        "https://api.github.com/repos/{}/releases/latest",
        UPDATE_REPO
    );
    let response = ureq::get(&url)
        .set("User-Agent", "ClipVault")
        .set("Accept", "application/vnd.github+json")
        .call();
    let response = match response {
        Ok(r) => r,
        Err(ureq::Error::Status(404, _)) => return Ok(None),
        Err(e) => return Err(e.to_string()),
    };
    let json: serde_json::Value = response.into_json().map_err(|e| e.to_string())?;
    let tag = json
        .get("tag_name")
        .and_then(|v| v.as_str())
        .unwrap_or_default()
        .to_string();
    let version = tag.trim_start_matches('v').to_string();
    if !version_is_newer(&version, env!("CARGO_PKG_VERSION")) {
        return Ok(None);
    }
    let text = |key: &str| {
        json.get(key)
            .and_then(|v| v.as_str())
            .unwrap_or_default()
            .to_string()
    };
    Ok(Some(UpdateInfo {
        version,
        name: text("name"),
        body: text("body"),
        html_url: text("html_url"),
        published_at: text("published_at"),
    }))
}

#[tauri::command]
fn list_items(
    store: tauri::State<'_, Arc<Store>>,
    query: Option<String>,
    pinned_only: Option<bool>,
) -> Result<Vec<ItemView>, String> {
    let rows = store.list(
        query.as_deref().unwrap_or(""),
        pinned_only.unwrap_or(false),
        200,
    )?;
    Ok(rows.into_iter().map(|r| to_view(&store, r)).collect())
}

#[tauri::command]
fn copy_item(
    app: AppHandle,
    store: tauri::State<'_, Arc<Store>>,
    id: i64,
    plain: Option<bool>,
) -> Result<(), String> {
    let _ = plain; // MVP stores text only, clipboard set is plain by construction.
    let item = store.get(id)?;
    let mut clipboard = arboard::Clipboard::new().map_err(|e| e.to_string())?;

    if item.kind == "text" {
        let text = item.text.clone().unwrap_or_default();
        if let Ok(mut g) = store.suppress_hash.lock() {
            *g = Some(storage::hash_str(&text));
        }
        clipboard.set_text(text).map_err(|e| e.to_string())?;
    } else {
        let path = store
            .get_image_path(id)?
            .ok_or_else(|| "image file missing".to_string())?;
        let img = image::open(&path).map_err(|e| e.to_string())?;
        let rgba = img.to_rgba8();
        let (w, h) = (rgba.width(), rgba.height());
        let bytes = rgba.into_raw();
        if let Ok(mut g) = store.suppress_hash.lock() {
            *g = Some(storage::hash_image(w, h, &bytes));
        }
        clipboard
            .set_image(arboard::ImageData {
                width: w as usize,
                height: h as usize,
                bytes: bytes.into(),
            })
            .map_err(|e| e.to_string())?;
    }

    // The panel hides itself from the frontend after showing the
    // "copied" toast; the main window stays open on copy.
    let _ = app;
    Ok(())
}

#[tauri::command]
fn delete_item(
    app: AppHandle,
    store: tauri::State<'_, Arc<Store>>,
    id: i64,
) -> Result<(), String> {
    store.delete(id)?;
    let _ = app.emit(CHANGED_EVENT, ());
    Ok(())
}

#[tauri::command]
fn toggle_pin(
    app: AppHandle,
    store: tauri::State<'_, Arc<Store>>,
    id: i64,
) -> Result<bool, String> {
    let pinned = store.toggle_pin(id)?;
    let _ = app.emit(CHANGED_EVENT, ());
    Ok(pinned)
}

#[tauri::command]
fn clear_history(
    app: AppHandle,
    store: tauri::State<'_, Arc<Store>>,
) -> Result<i64, String> {
    let n = store.clear_history()?;
    let _ = app.emit(CHANGED_EVENT, ());
    Ok(n)
}

#[tauri::command]
fn get_settings(store: tauri::State<'_, Arc<Store>>) -> Settings {
    store.get_settings()
}

#[tauri::command]
fn save_settings(
    store: tauri::State<'_, Arc<Store>>,
    settings: Settings,
) -> Result<Settings, String> {
    let saved = store.update_settings(settings)?;
    apply_autostart(saved.autostart)?;
    Ok(saved)
}

#[tauri::command]
fn set_paused(
    store: tauri::State<'_, Arc<Store>>,
    paused: bool,
) -> Result<Settings, String> {
    let mut s = store.get_settings();
    s.paused = paused;
    store.update_settings(s)
}

#[tauri::command]
fn get_stats(store: tauri::State<'_, Arc<Store>>) -> Result<Stats, String> {
    store.stats()
}

#[tauri::command]
fn open_data_dir(store: tauri::State<'_, Arc<Store>>) -> Result<(), String> {
    std::fs::create_dir_all(&store.dir).map_err(|e| e.to_string())?;
    std::process::Command::new("explorer")
        .arg(&store.dir)
        .spawn()
        .map(|_| ())
        .map_err(|e| e.to_string())
}

#[tauri::command]
fn hide_panel(app: AppHandle) {
    if let Some(panel) = app.get_webview_window(PANEL_LABEL) {
        let _ = panel.hide();
    }
}

fn toggle_panel(app: &AppHandle) {
    let Some(panel) = app.get_webview_window(PANEL_LABEL) else {
        return;
    };
    let visible = panel.is_visible().unwrap_or(false);
    if visible {
        let _ = panel.hide();
    } else {
        let _ = panel.center();
        let _ = panel.show();
        let _ = panel.set_focus();
        let _ = app.emit("panel://shown", ());
    }
}

fn show_main(app: &AppHandle) {
    if let Some(window) = app.get_webview_window("main") {
        let _ = window.show();
        let _ = window.set_focus();
    }
}

fn create_panel(app: &tauri::App) -> tauri::Result<()> {
    let window = WebviewWindowBuilder::new(
        app,
        PANEL_LABEL,
        WebviewUrl::App("panel.html".into()),
    )
    .title("ClipVault Quick Search")
    .inner_size(640.0, 460.0)
    .decorations(false)
    .transparent(true)
    .shadow(false)
    .resizable(false)
    .skip_taskbar(true)
    .always_on_top(true)
    .visible(false)
    .build()?;
    let _ = window.center();
    Ok(())
}

fn setup_tray(app: &tauri::App) -> tauri::Result<()> {
    let open = MenuItem::with_id(app, "open", "Open ClipVault", true, None::<&str>)?;
    let quick = MenuItem::with_id(
        app,
        "quick",
        "Quick search    Ctrl+Shift+V",
        true,
        None::<&str>,
    )?;
    let pause = MenuItem::with_id(app, "pause", "Pause / resume capture", true, None::<&str>)?;
    let data = MenuItem::with_id(app, "data", "Open data folder", true, None::<&str>)?;
    let quit = MenuItem::with_id(app, "quit", "Quit", true, None::<&str>)?;
    let menu = Menu::with_items(app, &[&open, &quick, &pause, &data, &quit])?;

    let mut builder = TrayIconBuilder::with_id("main")
        .tooltip("ClipVault")
        .menu(&menu)
        .show_menu_on_left_click(false)
        .on_menu_event(|app, event| match event.id.as_ref() {
            "open" => show_main(app),
            "quick" => toggle_panel(app),
            "pause" => {
                if let Some(store) = app.try_state::<Arc<Store>>() {
                    let mut s = store.get_settings();
                    s.paused = !s.paused;
                    let _ = store.update_settings(s.clone());
                    let _ = app.emit("settings://changed", s);
                }
            }
            "data" => {
                if let Some(store) = app.try_state::<Arc<Store>>() {
                    let _ = std::fs::create_dir_all(&store.dir);
                    let _ = std::process::Command::new("explorer")
                        .arg(&store.dir)
                        .spawn();
                }
            }
            "quit" => app.exit(0),
            _ => {}
        });

    if let Some(icon) = app.default_window_icon().cloned() {
        builder = builder.icon(icon);
    }
    builder.build(app)?;
    Ok(())
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_opener::init())
        .plugin(
            tauri_plugin_global_shortcut::Builder::new()
                .with_handler(|app, _shortcut, event| {
                    if event.state() != ShortcutState::Pressed {
                        return;
                    }
                    toggle_panel(app);
                })
                .build(),
        )
        .setup(|app| {
            let dir = app
                .path()
                .app_local_data_dir()
                .unwrap_or_else(|_| std::env::temp_dir().join("ClipVault"));
            // app_data_dir follows the bundle identifier; keep a stable product folder.
            let dir = dir
                .parent()
                .map(|p| p.join("ClipVault"))
                .unwrap_or(dir);
            let store = Arc::new(Store::open(dir)?);
            app.manage(store.clone());

            create_panel(app)?;
            setup_tray(app)?;
            if store.get_settings().autostart {
                if let Err(e) = apply_autostart(true) {
                    eprintln!("[autostart] {e}");
                }
            }
            watcher::start(app.handle().clone(), store.clone());

            if !store.get_settings().show_main_on_start {
                if let Some(main) = app.get_webview_window("main") {
                    let _ = main.hide();
                }
            }

            let shortcut = Shortcut::new(
                Some(Modifiers::CONTROL | Modifiers::SHIFT),
                Code::KeyV,
            );
            if let Err(e) = app.global_shortcut().register(shortcut) {
                eprintln!("[hotkey] Ctrl+Shift+V: {e}");
            }

            if let Some(main) = app.get_webview_window("main") {
                let handle = main.clone();
                main.on_window_event(move |event| {
                    if let tauri::WindowEvent::CloseRequested { api, .. } = event {
                        api.prevent_close();
                        let _ = handle.hide();
                    }
                });
            }

            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            list_items,
            copy_item,
            delete_item,
            toggle_pin,
            clear_history,
            get_settings,
            save_settings,
            set_paused,
            get_stats,
            open_data_dir,
            hide_panel,
            get_app_version,
            check_for_updates
        ])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
