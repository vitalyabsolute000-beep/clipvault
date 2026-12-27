use rusqlite::{params, Connection};
use serde::{Deserialize, Serialize};
use std::collections::hash_map::DefaultHasher;
use std::hash::{Hash, Hasher};
use std::path::PathBuf;
use std::sync::Mutex;
use std::time::{SystemTime, UNIX_EPOCH};

pub const CURRENT_VERSION: &str = "0.2.0";

fn default_true() -> bool {
    true
}

fn default_theme() -> String {
    "auto".to_string()
}

/// Existing installs (settings.json written before this field existed)
/// are treated as coming from 0.1.0, so the What's New plaque shows once.
fn default_last_seen() -> String {
    "0.1.0".to_string()
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Settings {
    pub language: String,
    pub paused: bool,
    pub history_limit: i64,
    #[serde(default)]
    pub unlimited: bool,
    #[serde(default = "default_theme")]
    pub theme: String,
    #[serde(default)]
    pub autostart: bool,
    #[serde(default = "default_true")]
    pub auto_update: bool,
    #[serde(default = "default_true")]
    pub capture_images: bool,
    #[serde(default = "default_true")]
    pub show_main_on_start: bool,
    #[serde(default = "default_last_seen")]
    pub last_seen_version: String,
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            language: "en".to_string(),
            paused: false,
            history_limit: 500,
            unlimited: false,
            theme: "auto".to_string(),
            autostart: false,
            auto_update: true,
            capture_images: true,
            show_main_on_start: true,
            // Fresh installs have nothing to announce.
            last_seen_version: CURRENT_VERSION.to_string(),
        }
    }
}

#[derive(Debug, Clone)]
pub struct RawItem {
    pub id: i64,
    pub kind: String,
    pub text: Option<String>,
    pub thumb_path: Option<String>,
    pub width: Option<i64>,
    pub height: Option<i64>,
    pub preview: String,
    pub pinned: bool,
    pub created_at: i64,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Stats {
    pub total: i64,
    pub pinned: i64,
    pub texts: i64,
    pub images: i64,
}

pub struct Store {
    pub dir: PathBuf,
    pub images_dir: PathBuf,
    db: Mutex<Connection>,
    pub settings: Mutex<Settings>,
    pub suppress_hash: Mutex<Option<String>>,
}

pub fn now_unix() -> i64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_secs() as i64)
        .unwrap_or(0)
}

pub fn hash_str(s: &str) -> String {
    let mut h = DefaultHasher::new();
    s.hash(&mut h);
    format!("{:016x}", h.finish())
}

pub fn hash_image(width: u32, height: u32, bytes: &[u8]) -> String {
    let mut h = DefaultHasher::new();
    width.hash(&mut h);
    height.hash(&mut h);
    (bytes.len() as u64).hash(&mut h);
    let mut i = 0usize;
    while i < bytes.len() {
        bytes[i].hash(&mut h);
        i += 997;
    }
    format!("{:016x}", h.finish())
}

pub fn make_preview(text: &str) -> String {
    let collapsed = text.split_whitespace().collect::<Vec<_>>().join(" ");
    if collapsed.chars().count() > 180 {
        let cut: String = collapsed.chars().take(180).collect();
        format!("{}…", cut)
    } else {
        collapsed
    }
}

pub fn kind_detail(text: &str) -> &'static str {
    let t = text.trim();
    if t.starts_with("http://") || t.starts_with("https://") || t.starts_with("www.") {
        return "link";
    }
    if (t.starts_with('{') && t.ends_with('}')) || (t.starts_with('[') && t.ends_with(']')) {
        if serde_json::from_str::<serde_json::Value>(t).is_ok() {
            return "json";
        }
    }
    if t.len() == 7 && t.starts_with('#') && t[1..].chars().all(|c| c.is_ascii_hexdigit()) {
        return "color";
    }
    if t.len() == 4 && t.starts_with('#') && t[1..].chars().all(|c| c.is_ascii_hexdigit()) {
        return "color";
    }
    let code_hints = ["fn ", "function", "=>", "const ", "let ", "import ", "class ", "{\n", "();", "public ", "void "];
    if t.contains('\n') || code_hints.iter().any(|h| t.contains(h)) {
        return "code";
    }
    "text"
}

fn escape_like(q: &str) -> String {
    q.replace('\\', "\\\\").replace('%', "\\%").replace('_', "\\_")
}

impl Store {
    pub fn open(dir: PathBuf) -> Result<Store, String> {
        std::fs::create_dir_all(&dir).map_err(|e| e.to_string())?;
        let images_dir = dir.join("images");
        std::fs::create_dir_all(&images_dir).map_err(|e| e.to_string())?;

        let conn = Connection::open(dir.join("clipvault.db")).map_err(|e| e.to_string())?;
        conn.execute_batch(
            "CREATE TABLE IF NOT EXISTS items (
                id INTEGER PRIMARY KEY AUTOINCREMENT,
                kind TEXT NOT NULL,
                hash TEXT NOT NULL,
                text TEXT,
                image_path TEXT,
                thumb_path TEXT,
                width INTEGER,
                height INTEGER,
                preview TEXT NOT NULL DEFAULT '',
                pinned INTEGER NOT NULL DEFAULT 0,
                created_at INTEGER NOT NULL
            );
            CREATE INDEX IF NOT EXISTS idx_items_created ON items(created_at DESC);
            CREATE INDEX IF NOT EXISTS idx_items_hash ON items(hash);",
        )
        .map_err(|e| e.to_string())?;

        let settings = Self::load_settings(&dir);
        Ok(Store {
            dir,
            images_dir,
            db: Mutex::new(conn),
            settings: Mutex::new(settings),
            suppress_hash: Mutex::new(None),
        })
    }

    fn load_settings(dir: &PathBuf) -> Settings {
        let path = dir.join("settings.json");
        if let Ok(raw) = std::fs::read_to_string(&path) {
            if let Ok(s) = serde_json::from_str::<Settings>(&raw) {
                return s;
            }
        }
        Settings::default()
    }

    pub fn save_settings(&self, s: &Settings) -> Result<(), String> {
        let raw = serde_json::to_string_pretty(s).map_err(|e| e.to_string())?;
        std::fs::write(self.dir.join("settings.json"), raw).map_err(|e| e.to_string())
    }

    pub fn get_settings(&self) -> Settings {
        self.settings.lock().map(|g| g.clone()).unwrap_or_default()
    }

    pub fn update_settings(&self, s: Settings) -> Result<Settings, String> {
        let mut s = s;
        if s.language != "ru" {
            s.language = "en".to_string();
        }
        s.history_limit = s.history_limit.clamp(50, 10_000);
        if !matches!(s.theme.as_str(), "auto" | "light" | "dark") {
            s.theme = "auto".to_string();
        }
        if s.last_seen_version.trim().is_empty() {
            s.last_seen_version = CURRENT_VERSION.to_string();
        }
        self.save_settings(&s)?;
        if let Ok(mut g) = self.settings.lock() {
            *g = s.clone();
        }
        Ok(s)
    }

    fn remove_files(paths: &[(Option<String>, Option<String>)]) {
        for (image, thumb) in paths {
            for p in [image, thumb] {
                if let Some(p) = p {
                    let _ = std::fs::remove_file(p);
                }
            }
        }
    }

    fn collect_paths(
        conn: &Connection,
        sql: &str,
        param: Option<i64>,
    ) -> Result<Vec<(Option<String>, Option<String>)>, String> {
        let mut stmt = conn.prepare(sql).map_err(|e| e.to_string())?;
        let mut out: Vec<(Option<String>, Option<String>)> = Vec::new();
        let mut run = |stmt: &mut rusqlite::Statement<'_>| -> Result<(), String> {
            let mut rows = match param {
                Some(v) => stmt.query(params![v]).map_err(|e| e.to_string())?,
                None => stmt.query([]).map_err(|e| e.to_string())?,
            };
            while let Some(row) = rows.next().map_err(|e| e.to_string())? {
                out.push((
                    row.get(0).map_err(|e| e.to_string())?,
                    row.get(1).map_err(|e| e.to_string())?,
                ));
            }
            Ok(())
        };
        run(&mut stmt).map_err(|e| e.to_string())?;
        Ok(out)
    }

    fn prune(&self, conn: &Connection, limit: i64) -> Result<(), String> {
        let total: i64 = conn
            .query_row("SELECT COUNT(*) FROM items", [], |r| r.get(0))
            .map_err(|e| e.to_string())?;
        let excess = total - limit;
        if excess > 0 {
            let paths = Self::collect_paths(
                conn,
                "SELECT image_path, thumb_path FROM items WHERE pinned = 0
                 ORDER BY created_at ASC, id ASC LIMIT ?1",
                Some(excess),
            )?;
            conn.execute(
                "DELETE FROM items WHERE id IN (
                    SELECT id FROM items WHERE pinned = 0 ORDER BY created_at ASC, id ASC LIMIT ?1
                )",
                params![excess],
            )
            .map_err(|e| e.to_string())?;
            Self::remove_files(&paths);
        }
        Ok(())
    }

    fn touch(conn: &Connection, hash: &str) -> Result<Option<i64>, String> {
        let now = now_unix();
        let existing: Option<i64> = conn
            .query_row(
                "SELECT id FROM items WHERE hash = ?1 ORDER BY created_at DESC, id DESC LIMIT 1",
                params![hash],
                |r| r.get(0),
            )
            .ok();
        if let Some(id) = existing {
            conn.execute(
                "UPDATE items SET created_at = ?1 WHERE id = ?2",
                params![now, id],
            )
            .map_err(|e| e.to_string())?;
            Ok(Some(id))
        } else {
            Ok(None)
        }
    }

    pub fn insert_text(&self, text: &str) -> Result<i64, String> {
        let hash = hash_str(text);
        let preview = make_preview(text);
        let settings = self.get_settings();
        let conn = self.db.lock().map_err(|e| e.to_string())?;
        if let Some(id) = Self::touch(&conn, &hash)? {
            return Ok(id);
        }
        conn.execute(
            "INSERT INTO items (kind, hash, text, preview, created_at) VALUES ('text', ?1, ?2, ?3, ?4)",
            params![hash, text, preview, now_unix()],
        )
        .map_err(|e| e.to_string())?;
        let id = conn.last_insert_rowid();
        if !settings.unlimited {
            self.prune(&conn, settings.history_limit)?;
        }
        Ok(id)
    }

    pub fn insert_image(
        &self,
        hash: &str,
        image_path: &str,
        thumb_path: &str,
        width: i64,
        height: i64,
    ) -> Result<i64, String> {
        let settings = self.get_settings();
        let conn = self.db.lock().map_err(|e| e.to_string())?;
        if let Some(id) = Self::touch(&conn, hash)? {
            return Ok(id);
        }
        conn.execute(
            "INSERT INTO items (kind, hash, image_path, thumb_path, width, height, preview, created_at)
             VALUES ('image', ?1, ?2, ?3, ?4, ?5, '', ?6)",
            params![hash, image_path, thumb_path, width, height, now_unix()],
        )
        .map_err(|e| e.to_string())?;
        let id = conn.last_insert_rowid();
        if !settings.unlimited {
            self.prune(&conn, settings.history_limit)?;
        }
        Ok(id)
    }

    pub fn list(&self, query: &str, pinned_only: bool, limit: i64) -> Result<Vec<RawItem>, String> {
        let conn = self.db.lock().map_err(|e| e.to_string())?;
        let pattern = format!("%{}%", escape_like(query.trim()));
        let q = query.trim();
        let mut stmt = if q.is_empty() && !pinned_only {
            conn.prepare(
                "SELECT id, kind, text, thumb_path, width, height, preview, pinned, created_at
                 FROM items ORDER BY pinned DESC, created_at DESC, id DESC LIMIT ?1",
            )
            .map_err(|e| e.to_string())?
        } else if q.is_empty() && pinned_only {
            conn.prepare(
                "SELECT id, kind, text, thumb_path, width, height, preview, pinned, created_at
                 FROM items WHERE pinned = 1 ORDER BY created_at DESC, id DESC LIMIT ?1",
            )
            .map_err(|e| e.to_string())?
        } else if pinned_only {
            conn.prepare(
                "SELECT id, kind, text, thumb_path, width, height, preview, pinned, created_at
                 FROM items WHERE pinned = 1 AND (text LIKE ?1 ESCAPE '\\' OR preview LIKE ?1 ESCAPE '\\')
                 ORDER BY created_at DESC, id DESC LIMIT ?2",
            )
            .map_err(|e| e.to_string())?
        } else {
            conn.prepare(
                "SELECT id, kind, text, thumb_path, width, height, preview, pinned, created_at
                 FROM items WHERE (text LIKE ?1 ESCAPE '\\' OR preview LIKE ?1 ESCAPE '\\')
                 ORDER BY pinned DESC, created_at DESC, id DESC LIMIT ?2",
            )
            .map_err(|e| e.to_string())?
        };

        let map_row = |r: &rusqlite::Row<'_>| -> rusqlite::Result<RawItem> {
            Ok(RawItem {
                id: r.get(0)?,
                kind: r.get(1)?,
                text: r.get(2)?,
                thumb_path: r.get(3)?,
                width: r.get(4)?,
                height: r.get(5)?,
                preview: r.get(6)?,
                pinned: r.get::<_, i64>(7)? != 0,
                created_at: r.get(8)?,
            })
        };

        let mut rows: Vec<RawItem> = Vec::new();
        if q.is_empty() {
            let mut rs = stmt.query(params![limit]).map_err(|e| e.to_string())?;
            while let Some(row) = rs.next().map_err(|e| e.to_string())? {
                rows.push(map_row(row).map_err(|e| e.to_string())?);
            }
        } else {
            let mut rs = stmt
                .query(params![pattern, limit])
                .map_err(|e| e.to_string())?;
            while let Some(row) = rs.next().map_err(|e| e.to_string())? {
                rows.push(map_row(row).map_err(|e| e.to_string())?);
            }
        }
        Ok(rows)
    }

    pub fn get(&self, id: i64) -> Result<RawItem, String> {
        let conn = self.db.lock().map_err(|e| e.to_string())?;
        conn.query_row(
            "SELECT id, kind, text, thumb_path, width, height, preview, pinned, created_at, image_path
             FROM items WHERE id = ?1",
            params![id],
            |r| {
                Ok((
                    RawItem {
                        id: r.get(0)?,
                        kind: r.get(1)?,
                        text: r.get(2)?,
                        thumb_path: r.get(3)?,
                        width: r.get(4)?,
                        height: r.get(5)?,
                        preview: r.get(6)?,
                        pinned: r.get::<_, i64>(7)? != 0,
                        created_at: r.get(8)?,
                    },
                    r.get::<_, Option<String>>(9)?,
                ))
            },
        )
        .map(|(item, _)| item)
        .map_err(|e| e.to_string())
    }

    pub fn get_image_path(&self, id: i64) -> Result<Option<String>, String> {
        let conn = self.db.lock().map_err(|e| e.to_string())?;
        conn.query_row("SELECT image_path FROM items WHERE id = ?1", params![id], |r| {
            r.get::<_, Option<String>>(0)
        })
        .map_err(|e| e.to_string())
    }

    pub fn toggle_pin(&self, id: i64) -> Result<bool, String> {
        let conn = self.db.lock().map_err(|e| e.to_string())?;
        conn.execute("UPDATE items SET pinned = 1 - pinned WHERE id = ?1", params![id])
            .map_err(|e| e.to_string())?;
        conn.query_row("SELECT pinned FROM items WHERE id = ?1", params![id], |r| {
            r.get::<_, i64>(0)
        })
        .map(|v| v != 0)
        .map_err(|e| e.to_string())
    }

    pub fn delete(&self, id: i64) -> Result<(), String> {
        let conn = self.db.lock().map_err(|e| e.to_string())?;
        let paths = Self::collect_paths(
            &conn,
            "SELECT image_path, thumb_path FROM items WHERE id = ?1",
            Some(id),
        )?;
        conn.execute("DELETE FROM items WHERE id = ?1", params![id])
            .map_err(|e| e.to_string())?;
        Self::remove_files(&paths);
        Ok(())
    }

    pub fn clear_history(&self) -> Result<i64, String> {
        let conn = self.db.lock().map_err(|e| e.to_string())?;
        let paths = Self::collect_paths(
            &conn,
            "SELECT image_path, thumb_path FROM items WHERE pinned = 0",
            None,
        )?;
        let n = conn
            .execute("DELETE FROM items WHERE pinned = 0", [])
            .map_err(|e| e.to_string())?;
        Self::remove_files(&paths);
        Ok(n as i64)
    }

    pub fn stats(&self) -> Result<Stats, String> {
        let conn = self.db.lock().map_err(|e| e.to_string())?;
        let (total, pinned, texts, images) = conn
            .query_row(
                "SELECT COUNT(*),
                    COALESCE(SUM(pinned), 0),
                    COALESCE(SUM(CASE WHEN kind = 'text' THEN 1 ELSE 0 END), 0),
                    COALESCE(SUM(CASE WHEN kind = 'image' THEN 1 ELSE 0 END), 0)
                 FROM items",
                [],
                |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?, r.get(3)?)),
            )
            .map_err(|e| e.to_string())?;
        Ok(Stats {
            total,
            pinned,
            texts,
            images,
        })
    }
}
