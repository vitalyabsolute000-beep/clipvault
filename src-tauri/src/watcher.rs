use crate::storage::{hash_image, hash_str, Store};
use std::sync::Arc;
use std::time::Duration;
use tauri::{AppHandle, Emitter};

const POLL_MS: u64 = 350;

fn save_image_files(
    store: &Store,
    hash: &str,
    width: u32,
    height: u32,
    bytes: &[u8],
) -> Result<(String, String), String> {
    let img = image::RgbaImage::from_raw(width, height, bytes.to_vec())
        .ok_or_else(|| "invalid clipboard image size".to_string())?;
    let dyn_img = image::DynamicImage::ImageRgba8(img);

    let original_path = store.images_dir.join(format!("{}.png", hash));
    dyn_img
        .save(&original_path)
        .map_err(|e| e.to_string())?;

    let thumb_w = if width > 320 { 320 } else { width.max(1) };
    let thumb = dyn_img.thumbnail(thumb_w, 320);
    let thumb_path = store.images_dir.join(format!("{}_thumb.png", hash));
    thumb.save(&thumb_path).map_err(|e| e.to_string())?;

    Ok((
        original_path.display().to_string(),
        thumb_path.display().to_string(),
    ))
}

pub fn start(app: AppHandle, store: Arc<Store>) {
    std::thread::spawn(move || {
        let mut clipboard = match arboard::Clipboard::new() {
            Ok(c) => c,
            Err(e) => {
                eprintln!("[watcher] clipboard unavailable: {e}");
                return;
            }
        };
        let mut last_hash: Option<String> = None;

        // Seed with whatever is already on the clipboard so launching the
        // app does not capture pre-existing content. Only copies made
        // after startup enter the history.
        match clipboard.get_text() {
            Ok(text) if !text.trim().is_empty() => {
                last_hash = Some(hash_str(&text));
            }
            _ => {
                if let Ok(img) = clipboard.get_image() {
                    last_hash = Some(hash_image(img.width as u32, img.height as u32, &img.bytes));
                }
            }
        }

        loop {
            std::thread::sleep(Duration::from_millis(POLL_MS));
            let paused = store.get_settings().paused;

            // Text first: cheaper and avoids decoding images on every poll.
            match clipboard.get_text() {
                Ok(text) if !text.trim().is_empty() => {
                    let hash = hash_str(&text);
                    if last_hash.as_deref() == Some(hash.as_str()) {
                        continue;
                    }
                    last_hash = Some(hash.clone());
                    if paused {
                        continue;
                    }
                    let suppressed = store
                        .suppress_hash
                        .lock()
                        .ok()
                        .and_then(|g| g.clone());
                    if suppressed.as_deref() == Some(hash.as_str()) {
                        if let Ok(mut g) = store.suppress_hash.lock() {
                            *g = None;
                        }
                        continue;
                    }
                    match store.insert_text(&text) {
                        Ok(_) => {
                            let _ = app.emit("clip://changed", ());
                        }
                        Err(e) => eprintln!("[watcher] insert text: {e}"),
                    }
                    continue;
                }
                _ => {}
            }

            // Image fallback.
            match clipboard.get_image() {
                Ok(img) => {
                    let hash = hash_image(img.width as u32, img.height as u32, &img.bytes);
                    if last_hash.as_deref() == Some(hash.as_str()) {
                        continue;
                    }
                    last_hash = Some(hash.clone());
                    if paused || !store.get_settings().capture_images {
                        continue;
                    }
                    let suppressed = store
                        .suppress_hash
                        .lock()
                        .ok()
                        .and_then(|g| g.clone());
                    if suppressed.as_deref() == Some(hash.as_str()) {
                        if let Ok(mut g) = store.suppress_hash.lock() {
                            *g = None;
                        }
                        continue;
                    }
                    match save_image_files(&store, &hash, img.width as u32, img.height as u32, &img.bytes) {
                        Ok((original, thumb)) => {
                            match store.insert_image(
                                &hash,
                                &original,
                                &thumb,
                                img.width as i64,
                                img.height as i64,
                            ) {
                                Ok(_) => {
                                    let _ = app.emit("clip://changed", ());
                                }
                                Err(e) => eprintln!("[watcher] insert image: {e}"),
                            }
                        }
                        Err(e) => eprintln!("[watcher] save image: {e}"),
                    }
                }
                Err(_) => {
                    // Empty or unsupported clipboard content.
                }
            }
        }
    });
}
