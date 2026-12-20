//! The shell's settings record — design C3's W17 pair over FR-025's first
//! (and only shell-side) storage, DS-020's two-store split: `skin` and
//! `layout` live HERE, webview-side `zoom` lives in the page's own
//! `localStorage` key (the split is forced by the fs boundary — "the frontend
//! cannot read it, the shell cannot read `localStorage` short of eval",
//! DS-020).
//!
//! Location and shape, quoted from design C3 (as the O36 round re-derives it
//! — DS-028 (3) / item 11): "The record is JSON under the
//! app config dir (`tauri path/desktop.rs:239`: "Returns the path to the
//! suggested directory for your app's config files … `config_dir()/
//! ${bundle_identifier}`" [measured]) and holds **three keys** - `skin`,
//! `layout`, and since item 11 the `recent` path list - and still nothing
//! else: **no document content, no window geometry, no window state**
//! (C-003's fence by FR-030's own words: recents store "paths and nothing
//! else … no document content, no file bytes")" — `app_config_dir`
//! verified in the local registry at this
//! ticket (`tauri-2.12.7/src/path/desktop.rs`: "Resolves to
//! [`config_dir`](Self::config_dir)`/${bundle_identifier}`"). The frontend
//! holds no `fs:*` (DS-002) — the record is written shell-side only.
//! *Since O44 (FR-042) the record carries a FOURTH shell key -
//! `remote_images` (the SIXTH remembered kind overall: the page-side
//! `zoom`/`positions` halves are the other store) - the quote above is the
//! dated three-key-era record; the parse/write below state the current
//! shape.*
//!
//! The record's `recent` half is DS-028 (3)'s "session copy in `settings` +
//! the record's … key": the session copy ([`recent`]) is memory only, the
//! write happens write-on-change through the same
//! [`store_view_settings`] motion the marks use — never a quit hook.
//!
//! The two functions are design's contract verbatim (C3's type-level block):
//! [`view_settings`] reads ONCE at setup — absent/unreadable/malformed ⇒ the
//! launch defaults (`skin = System`, `layout = Infinite`) with one log line,
//! never an error surface, never a retry loop (W17 step 1, Q-006 discipline) —
//! and [`store_view_settings`] writes at the moment a marked value changes
//! (write-on-select, never a quit hook: W17 step 4; "Quit: writes nothing
//! (step 4 already did)").
//!
//! Failure rows, design's own (DS-020's *Restore and live flows*): "record
//! unreadable ⇒ defaults + log; record write fails ⇒ log, the session keeps
//! working with correct marks, the next launch falls back to whatever was
//! last written". The read half returns defaults by construction (this
//! module's log line IS the design row's); the write half's `Err` is logged
//! by the menu handler and changes nothing else (`persist_view_settings` in
//! `main.rs`).

use std::fmt;
use std::path::{Path, PathBuf};
use std::sync::Mutex;

use ipc_contract::LayoutMode;
use tauri::{AppHandle, Manager};

use crate::Skin;

/// The record file under the app config dir (design names the directory, not
/// the file — this is the one small naming call within it; the file carries
/// the two enum strings and — since item 11 — the `recent` path list, and
/// nothing else).
const RECORD_FILE: &str = "view-settings.json";

/// P1 item 3 (AR-11 / FR-048) - the window geometry restore payload:
/// position + client size in PHYSICAL pixels (what the user set, DPI and
/// all) plus the maximized flag. Five numbers, never paths, never content.
/// The restore clamps to the current monitor (a saved rect from a
/// disconnected monitor must never park the window off-screen).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct WindowGeometry {
    pub x: i32,
    pub y: i32,
    pub width: u32,
    pub height: u32,
    pub maximized: bool,
}

/// DS-020's shell-owned record, widened by O36 (DS-028 (3) / item 11) —
/// "the ONE source of truth for the … menu-marked values" plus the recent
/// list: enum strings and PATHS, never document content, never window
/// geometry (C-003; FR-025's five kinds — the `recent` list is one of them,
/// the page-side `zoom`/`positions` keys are the others). `Vec<String>`
/// makes the struct non-`Copy` (it holds a heap list now) — every producer
/// composes a fresh record from the session copies instead.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct StoredSettings {
    pub skin: Skin,
    pub layout: LayoutMode,
    /// Item 11's list — paths as **lossy strings** (DS-028 (3): serde's
    /// `PathBuf` refuses non-UTF-8 on the wire and one such path must never
    /// make the whole record unwritable), most-recent first, at most
    /// [`RECENT_CAP`] entries, never content.
    pub recent: Vec<String>,
    /// O44 / FR-042 - the remote-content security setting, the SIXTH
    /// remembered kind (FR-025's widening): `false` (the delivery default,
    /// secure by default) = REMOTE IMAGES BLOCKED; `true` = remote images
    /// fetched shell-side and rendered. A bool that crosses nothing and
    /// keys nothing - display policy only (AR-6's guard (1)). The READ
    /// side treats an absent key as the default (the parse below; a
    /// pre-O44 record reads fine, DS-028 (3)'s rule).
    pub remote_images: bool,
    /// P1 item 3 (FR-048) - the window geometry restore payload. `None` =
    /// nothing to restore (a pre-P1 record reads the absent key as none;
    /// DS-028 (3)'s "old records read fine" rule). The one record's
    /// widening by the owner's roadmap row ("session + window-geometry
    /// restore ... state stays in the config dir").
    pub geometry: Option<WindowGeometry>,
    /// P1 item 3 (FR-048) - the session restore: the open tabs' PATHS in
    /// strip order (lossy strings - the `recent` precedent: paths and
    /// never content, C-003's fence kept), empty = nothing to restore.
    /// The tabs come back LAZY (payload-less): the active one reads at
    /// launch, the rest fill on first activation.
    pub session_tabs: Vec<String>,
    /// P1 item 3 (FR-048) - the session's active index (clamped to the
    /// list at restore; written only beside a non-empty session).
    pub session_active: usize,
}

impl StoredSettings {
    /// W17 step 1/6's launch defaults (FR-025): system skin, infinite
    /// layout - what an absent, unreadable or malformed record reads, and
    /// what the marks are built from on a first launch. An empty recent
    /// list is the first-launch case (nothing opened yet); no geometry and
    /// an empty session are the first-launch / pre-P1 case (FR-048).
    pub const LAUNCH_DEFAULT: StoredSettings = StoredSettings {
        skin: Skin::System,
        layout: LayoutMode::Infinite,
        recent: Vec::new(),
        remote_images: false,
        geometry: None,
        session_tabs: Vec::new(),
        session_active: 0,
    };
}

/// P1 item 3's bound - the session restore's cap (20 tabs, this stage's
/// figure, the `RECENT_CAP` precedent): the record never holds more
/// however it was composed; a bigger session restores its FIRST 20.
pub const SESSION_CAP: usize = 20;

/// Item 11's bound — **cap 10, this stage's figure** (FR-030 delegates it:
/// "a fixed small bound is the requirement, and this document invents no
/// number for it"). Applied on the record WRITE (and so on every read-back
/// of a file this build wrote); the File menu's tail draws at most this
/// many entries from the session copy.
pub const RECENT_CAP: usize = 10;

/// Why a record write can fail — design's failure row exists for exactly this
/// path ("record write fails ⇒ log, the session keeps working with correct
/// marks, the next launch falls back to whatever was last written"), so the
/// `Err` is data for the caller's log line, never a surface.
#[derive(Debug)]
pub enum SettingsError {
    /// The app config dir cannot be resolved (tauri's path error — its own
    /// message rides along so the log line stays specific).
    ConfigDir(tauri::Error),
    /// The record could not be serialized to JSON (cannot happen for two
    /// enum strings; mapped rather than unwrapped — no step on the write path
    /// panics).
    Encode(serde_json::Error),
    /// The config dir or the record file could not be written.
    Io(std::io::Error),
}

impl fmt::Display for SettingsError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            SettingsError::ConfigDir(error) => {
                write!(formatter, "cannot resolve the app config dir: {error}")
            }
            SettingsError::Encode(error) => {
                write!(formatter, "cannot serialize the record: {error}")
            }
            SettingsError::Io(error) => write!(formatter, "cannot write the record: {error}"),
        }
    }
}

impl std::error::Error for SettingsError {}

/// The session's copy of the record's `skin` half — the value the OTHER menu
/// arm composes its write from (a layout selection must persist the current
/// skin with the new layout, and vice versa: the record always carries both
/// keys). Written by [`seed`] at setup and by [`store_view_settings`] on
/// every select, so it cannot drift from what the record holds. The `layout`
/// half's session copy is the shell's own — `pipeline::current_layout`,
/// T-037's single-writer value, seeded from the record at setup — so each
/// value keeps exactly one session writer (DS-020's one-source-of-truth
/// discipline carried into the session state).
static CURRENT_SKIN: Mutex<Skin> = Mutex::new(Skin::System);

/// Item 11's session copy of the record's `recent` list (DS-028 (3)) —
/// memory only, seeded from the record at setup and written back
/// write-on-change through [`store_view_settings`] (never a quit hook).
/// Paths as lossy strings, exactly as the record stores them; the File
/// menu's tail is rebuilt from THIS list at the same seam as the title.
static RECENT: Mutex<Vec<String>> = Mutex::new(Vec::new());

/// O44 / FR-042 — the session copy of the remote-content security setting
/// (the sixth remembered kind): `false` (the delivery default) = remote
/// images BLOCKED; `true` = allowed. Seeded from the record at setup,
/// written by the View-menu arm through [`store_view_settings`], and read
/// by the asset route's mirror (`assets::REMOTE_ALLOWED` follows this at
/// both seams — the fetcher's gate never holds the state lock).
static REMOTE_IMAGES: Mutex<bool> = Mutex::new(false);

/// P1 item 3 (FR-048) - the geometry session copy: the window-event saves
/// write it, every record compose reads it (`session_side`). `None` until
/// the first save or seed.
static GEOMETRY: Mutex<Option<WindowGeometry>> = Mutex::new(None);

/// P1 item 3 (FR-048) - the session restore's copy (paths in strip order +
/// the active index). The `recent` rule one key wider: a skin/layout write
/// composes through [`session_side`] and can never drop the session back
/// out of the record.
static SESSION: Mutex<SessionCopy> = Mutex::new(SessionCopy::EMPTY);

#[derive(Debug, Clone, PartialEq, Eq)]
struct SessionCopy {
    tabs: Vec<String>,
    active: usize,
}

impl SessionCopy {
    const EMPTY: SessionCopy = SessionCopy {
        tabs: Vec::new(),
        active: 0,
    };
}

/// P1 item 3's compose helper - the session-side half of every record
/// write (geometry + session), one helper so no compose site can forget a
/// key. The policy fields carry the LAUNCH_DEFAULT values: every compose
/// site writes those explicitly and spreads this for the rest.
pub fn session_side() -> StoredSettings {
    let geometry = *GEOMETRY.lock().expect("geometry lock poisoned");
    let session = SESSION.lock().expect("session lock poisoned").clone();
    StoredSettings {
        geometry,
        session_tabs: session.tabs,
        session_active: session.active,
        ..StoredSettings::LAUNCH_DEFAULT
    }
}

/// P1 item 3: the geometry session copy moves FIRST (the window moved
/// either way), then the caller composes and writes (the O44 pattern's
/// failure row: a failed write leaves the session correct and the record
/// at whatever was last written).
pub fn set_geometry(geometry: WindowGeometry) {
    *GEOMETRY.lock().expect("geometry lock poisoned") = Some(geometry);
}

/// P1 item 3: the session copy's write-on-change seam (the `note_recent`
/// pattern) - returns whether the copy ACTUALLY changed, which is what the
/// presentation seam's record write keys off. Capped here (SESSION_CAP)
/// however composed; an out-of-range active index clamps to the last tab.
pub fn set_session(tabs: Vec<String>, active: usize) -> bool {
    let mut session = SESSION.lock().expect("session lock poisoned");
    let mut tabs = tabs;
    tabs.truncate(SESSION_CAP);
    let active = active.min(tabs.len().saturating_sub(1));
    let changed = session.tabs != tabs || session.active != active;
    *session = SessionCopy { tabs, active };
    changed
}

/// W17 step 2's session seed — the record read at setup becomes the
/// session's current skin AND (since item 11) the session's recent list —
/// no write happens here (setup writes nothing; only a menu SELECT or a new
/// successful open writes, W17 step 4 / DS-028 (3)). The layout half seeds
/// through `pipeline::seed_layout`.
pub fn seed(record: &StoredSettings) {
    *CURRENT_SKIN.lock().expect("current skin lock poisoned") = record.skin;
    *RECENT.lock().expect("recent list lock poisoned") = record.recent.clone();
    *REMOTE_IMAGES.lock().expect("remote images lock poisoned") = record.remote_images;
    // P1 item 3: the session-side copies seed too - a menu or tab write
    // right after setup composes from the copies, and an unseeded copy
    // would drop the record's own geometry/session back out of it.
    *GEOMETRY.lock().expect("geometry lock poisoned") = record.geometry;
    *SESSION.lock().expect("session lock poisoned") = SessionCopy {
        tabs: record.session_tabs.clone(),
        active: record.session_active,
    };
    crate::assets::set_remote_allowed(record.remote_images);
}

/// The session's current skin — the key the layout arm's write composes.
pub fn current_skin() -> Skin {
    *CURRENT_SKIN.lock().expect("current skin lock poisoned")
}

/// The session's recent list — the value the File menu's tail is rebuilt
/// from and the value every record write carries (so a skin/layout selection
/// can never drop the list back out of the record).
pub fn recent() -> Vec<String> {
    RECENT.lock().expect("recent list lock poisoned").clone()
}

pub fn remote_images() -> bool {
    *REMOTE_IMAGES.lock().expect("remote images lock poisoned")
}

/// O44 / FR-042 — the View-menu arm's write: the session copy moves FIRST
/// (the choice happened either way), then the caller composes and stores
/// the record ([`store_view_settings`] re-seeds this copy before the write
/// is attempted - DS-020's failure row).
pub fn set_remote_images(allowed: bool) {
    *REMOTE_IMAGES.lock().expect("remote images lock poisoned") = allowed;
}

/// DS-028 (3)'s insert seam — called by `ShellState::open_succeeded` for
/// every successful open: `retain` (an entry exists at most once) →
/// `insert(0, …)` (most recent first) → `truncate(RECENT_CAP)`. Returns
/// whether the session list actually CHANGED, which is what the presentation
/// seam's write-on-change keys off (`pipeline::present` →
/// `store_view_settings`) — reopening the document already at the front
/// changes nothing, so no record write happens for it.
pub fn note_recent(path: &Path) -> bool {
    let mut list = RECENT.lock().expect("recent list lock poisoned");
    let before = list.clone();
    insert_recent(&mut list, path.to_string_lossy().into_owned());
    *list != before
}

/// [`note_recent`]'s list logic as one pure function (the unit's home —
/// row 11's "retain → insert(0, …) → truncate(RECENT_CAP)" rule, order and
/// dedup spelled out): a re-open MOVES the entry to the front and keeps it
/// exactly once; the cap keeps the first [`RECENT_CAP`] entries.
fn insert_recent(list: &mut Vec<String>, entry: String) {
    list.retain(|known| known != &entry);
    list.insert(0, entry);
    list.truncate(RECENT_CAP);
}

/// W17 step 1 / C3's contract: `shell::view_settings(app: &AppHandle) ->
/// StoredSettings` — the ONE read at setup. Absent (first launch),
/// unreadable or malformed ⇒ [`StoredSettings::LAUNCH_DEFAULT`] with one log
/// line — never an error surface, never a retry loop (design's failure row).
pub fn view_settings(app: &AppHandle) -> StoredSettings {
    match record_path(app) {
        Ok(path) => read_record(&path),
        Err(error) => {
            eprintln!("shell: view-settings record unreachable ({error}) - launch defaults");
            StoredSettings::LAUNCH_DEFAULT
        }
    }
}

/// W17 step 4 / C3's contract: `shell::store_view_settings(app, s) ->
/// Result<(), SettingsError>` — write-on-select, skin/layout only, called by
/// the menu handler in the same motion that moves the mark (never a quit
/// hook). The session's skin copy updates in the same call, BEFORE the write
/// is attempted: the selection happened either way, so a failed write leaves
/// the session in step with the marks ("the session keeps working with
/// correct marks") while the record keeps whatever was last written.
pub fn store_view_settings(app: &AppHandle, record: StoredSettings) -> Result<(), SettingsError> {
    *CURRENT_SKIN.lock().expect("current skin lock poisoned") = record.skin;
    *REMOTE_IMAGES.lock().expect("remote images lock poisoned") = record.remote_images;
    crate::assets::set_remote_allowed(record.remote_images);
    write_record(&record_path(app)?, record)
}

/// O44 / FR-042 — the session's remote-content policy read (the
/// document_view seam writes it into every state delivery so the page can
/// strip remote srcs while blocked).
pub fn remote_images_blocked() -> bool {
    !*REMOTE_IMAGES.lock().expect("remote images lock poisoned")
}

/// The record's path: the app config dir (the location design cites — see
/// the module docs) joined with the record's file name.
fn record_path(app: &AppHandle) -> Result<PathBuf, SettingsError> {
    app.path()
        .app_config_dir()
        .map(|dir| dir.join(RECORD_FILE))
        .map_err(SettingsError::ConfigDir)
}

/// The read half over a path (W17 step 1) — path-parameterized so gate
/// command 4 exercises it over a temp dir instead of a live app:
/// `Ok`-parsed ⇒ the stored `skin`/`layout`; anything else ⇒ the launch
/// defaults, exactly one log line per outcome.
fn read_record(path: &Path) -> StoredSettings {
    let text = match std::fs::read_to_string(path) {
        Ok(text) => text,
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => {
            // The first launch: absent is a normal outcome, not a failure —
            // still one log line, per design's row ("absent, unreadable or
            // malformed ⇒ launch defaults … with a log line").
            eprintln!("shell: view-settings record absent - launch defaults (first launch?)");
            return StoredSettings::LAUNCH_DEFAULT;
        }
        Err(error) => {
            eprintln!("shell: view-settings record unreadable ({error}) - launch defaults");
            return StoredSettings::LAUNCH_DEFAULT;
        }
    };
    match parse_record(&text) {
        Some(record) => record,
        None => {
            eprintln!("shell: view-settings record malformed - launch defaults");
            StoredSettings::LAUNCH_DEFAULT
        }
    }
}

/// Parse the record: all four keys, all values in vocabulary — the two enum
/// halves are all-or-nothing, because design's row gives the DEFAULTS for a
/// malformed record rather than a half-recovered one ("absent, unreadable or
/// malformed ⇒ launch defaults (`skin = System`, `layout = Infinite`)") —
/// while the O36 `recent` key widens the READ side only: **an absent key is
/// the empty list, not a malformed record** (DS-028 (3): "old records read
/// fine"), and a present key that is not an array of strings fails the whole
/// record like any other malformed shape (no half-recovery).
/// The layout half reads the raw string on purpose (DS-023 (d)): the wire
/// enum must keep refusing the legacy `"a4"` spelling, so the record — and
/// only the record — carries that history.
fn parse_record(text: &str) -> Option<StoredSettings> {
    let value: serde_json::Value = serde_json::from_str(text).ok()?;
    let skin = parse_skin(value.get("skin")?.as_str()?)?;
    let layout = parse_layout(value.get("layout")?.as_str()?)?;
    let recent = match value.get("recent") {
        None => Vec::new(), // a pre-O36 record: reads as an empty list
        Some(key) => {
            let items = key.as_array()?;
            let mut paths = Vec::with_capacity(items.len());
            for item in items {
                paths.push(item.as_str()?.to_string());
            }
            paths
        }
    };
    // O44 / FR-042: the remote-content key is READ-side optional - a
    // pre-O44 record has no key and reads as the delivery default (BLOCKED,
    // never malformed: "old records read fine", DS-028 (3)'s rule). A
    // present key that is not a bool fails the whole record like any other
    // malformed shape.
    let remote_images = match value.get("remote_images") {
        None => false,
        Some(key) => key.as_bool()?,
    };
    // P1 item 3 (FR-048): the geometry key is READ-side optional (a pre-P1
    // record has none and restores nothing - never malformed). A present
    // key that is not the five-value object fails the whole record like
    // any other malformed shape (no half-recovery).
    let geometry = match value.get("geometry") {
        None => None,
        Some(key) => {
            let x = key.get("x")?.as_i64()? as i32;
            let y = key.get("y")?.as_i64()? as i32;
            let width = key.get("width")?.as_u64()? as u32;
            let height = key.get("height")?.as_u64()? as u32;
            let maximized = key.get("maximized")?.as_bool()?;
            Some(WindowGeometry {
                x,
                y,
                width,
                height,
                maximized,
            })
        }
    };
    // P1 item 3: the session keys are READ-side optional (a pre-P1 record
    // has none and restores nothing); a present `session` that is not an
    // array of strings, or a present `session_active` that is not a whole
    // number, fails the whole record like any other malformed shape.
    let session_tabs = match value.get("session") {
        None => Vec::new(),
        Some(key) => {
            let items = key.as_array()?;
            let mut paths = Vec::with_capacity(items.len());
            for item in items {
                paths.push(item.as_str()?.to_string());
            }
            paths
        }
    };
    let session_active = match value.get("session_active") {
        None => 0,
        Some(key) => key.as_u64()? as usize,
    };
    Some(StoredSettings {
        skin,
        layout,
        recent,
        remote_images,
        geometry,
        session_tabs,
        session_active,
    })
}

/// The write half over a path — creates the config dir when it does not
/// exist yet (a first launch has never written the record), then writes the
/// two enum strings and — since item 11 — the `recent` list **only when it
/// is non-empty** (DS-028 (3): "the write side emits the key only when the
/// list is non-empty", so a launch with no recents keeps the record's
/// two-key shape byte-for-byte) and nothing else (C-003's fence is what the
/// units pin). The list is capped here — the record never holds more than
/// [`RECENT_CAP`] entries however it was composed.
fn write_record(path: &Path, record: StoredSettings) -> Result<(), SettingsError> {
    let mut value = serde_json::json!({
        "skin": record_skin_str(record.skin),
        "layout": record.layout,
        // O44 / FR-042: the remote-content choice is ALWAYS written (the
        // sixth kind's shell half - state, not a one-shot), so the record's
        // shape names the security default explicitly.
        "remote_images": record.remote_images,
    });
    if !record.recent.is_empty() {
        let mut recent = record.recent;
        recent.truncate(RECENT_CAP);
        value["recent"] =
            serde_json::Value::Array(recent.into_iter().map(serde_json::Value::String).collect());
    }
    // P1 item 3 (FR-048): the geometry key only when something is stored
    // (the `recent` emission rule), and the session keys only beside a
    // non-empty session - a pre-P1-shape record stays byte-for-byte the
    // same for a pre-P1-shape session.
    if let Some(geometry) = record.geometry {
        value["geometry"] = serde_json::json!({
            "x": geometry.x,
            "y": geometry.y,
            "width": geometry.width,
            "height": geometry.height,
            "maximized": geometry.maximized,
        });
    }
    if !record.session_tabs.is_empty() {
        let mut tabs = record.session_tabs;
        tabs.truncate(SESSION_CAP);
        value["session_active"] = serde_json::json!(record.session_active.min(tabs.len() - 1));
        value["session"] =
            serde_json::Value::Array(tabs.into_iter().map(serde_json::Value::String).collect());
    }
    let text = serde_json::to_string_pretty(&value).map_err(SettingsError::Encode)?;
    if let Some(dir) = path.parent() {
        std::fs::create_dir_all(dir).map_err(SettingsError::Io)?;
    }
    std::fs::write(path, text).map_err(SettingsError::Io)
}

/// The record's `skin` strings — the shell's own vocabulary (the menu's
/// `Skin`), spelled the way the contract spells its enums: lowercase,
/// variant-for-variant. A mapping test below pins the round trip.
fn record_skin_str(skin: Skin) -> &'static str {
    match skin {
        Skin::Dark => "dark",
        Skin::Bright => "bright",
        Skin::System => "system",
    }
}

/// The inverse of [`record_skin_str`] — anything off the vocabulary is
/// `None`, which [`parse_record`] turns into the launch defaults (malformed
/// record ⇒ defaults, never a partial recovery).
fn parse_skin(text: &str) -> Option<Skin> {
    match text {
        "dark" => Some(Skin::Dark),
        "bright" => Some(Skin::Bright),
        "system" => Some(Skin::System),
        _ => None,
    }
}

/// The record's `layout` strings — O26's three-value vocabulary **plus the
/// legacy `"a4"`**, read record-side only (DS-023 (d)). Records written by
/// pre-O26 builds (T-037/T-038 onward) hold `"layout": "a4"`, written when
/// A4 named exactly ONE mode: the portrait sheets of T-028's CSS — so the
/// legacy spelling restores as **`A4Portrait`**. The two alternatives are
/// rejected on the record: falling to the malformed arm would silently
/// downgrade the stored mode to infinite (an accident, against this repo's
/// "stated behavior, never an accident" rule), and a contract-level
/// `#[serde(alias = "a4")]` would make the WIRE accept a string the
/// TypeScript mirror refuses — permanent mirror drift on a protocol with no
/// past (only the stored record has history, so the history lives here).
/// The write side always emits the new spelling, so the migration completes
/// on the next selection; anything off all four spellings is `None` ⇒ the
/// launch defaults, exactly like any other malformed record.
fn parse_layout(text: &str) -> Option<LayoutMode> {
    match text {
        "infinite" => Some(LayoutMode::Infinite),
        "a4_portrait" => Some(LayoutMode::A4Portrait),
        "a4_landscape" => Some(LayoutMode::A4Landscape),
        "a4" => Some(LayoutMode::A4Portrait), // legacy pre-O26 record (DS-023 (d))
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::atomic::{AtomicUsize, Ordering};

    /// A unique temp record path per test (the repo's temp-dir pattern —
    /// `state.rs`/`open.rs` tests), removed after the assertions.
    fn temp_record(tag: &str) -> PathBuf {
        static COUNTER: AtomicUsize = AtomicUsize::new(0);
        let dir = std::env::temp_dir().join(format!(
            "mv-settings-{tag}-{}-{}",
            std::process::id(),
            COUNTER.fetch_add(1, Ordering::SeqCst)
        ));
        let path = dir.join(RECORD_FILE);
        let _ = std::fs::remove_dir_all(&dir);
        path
    }

    fn cleanup(path: &Path) {
        if let Some(dir) = path.parent() {
            let _ = std::fs::remove_dir_all(dir);
        }
    }

    /// Design's `StoredSettings` read/write row (Verifiability, gate 4),
    /// as O36 re-derives it (DS-028 (3)): "write ⇒ only the enum strings
    /// round-trip" — every one of the nine combinations survives write →
    /// read unchanged, and with an EMPTY recent list the file itself carries
    /// EXACTLY the two keys with enum-vocabulary values: no path, no window
    /// geometry, no document bytes (C-003's fence; FR-025's five kinds —
    /// the `recent` key is emitted only when the list is non-empty, pinned
    /// by the dedicated recents unit below). The layout value is pinned off
    /// O26's THREE spellings — the write side emits the wire vocabulary
    /// verbatim, never the legacy `"a4"` (DS-023 (c)/(d): the new spelling
    /// lands on every write, so the record upgrades itself).
    #[test]
    fn record_round_trips_every_combination_and_carries_only_two_enum_strings() {
        for skin in [Skin::Dark, Skin::Bright, Skin::System] {
            for layout in [
                LayoutMode::Infinite,
                LayoutMode::A4Portrait,
                LayoutMode::A4Landscape,
            ] {
                let path = temp_record("roundtrip");
                let record = StoredSettings {
                    skin,
                    layout,
                    recent: Vec::new(),
                    remote_images: false,
                    ..StoredSettings::LAUNCH_DEFAULT
                };

                write_record(&path, record.clone()).expect("write succeeds on a fresh temp dir");
                assert_eq!(
                    read_record(&path),
                    record,
                    "{skin:?}/{layout:?}: write → read round-trips",
                );

                let text = std::fs::read_to_string(&path).expect("record readable");
                let value: serde_json::Value =
                    serde_json::from_str(&text).expect("record is valid JSON");
                let object = value.as_object().expect("record is a JSON object");
                let mut keys: Vec<&str> = object.keys().map(String::as_str).collect();
                keys.sort_unstable();
                assert_eq!(
                    keys,
                    ["layout", "remote_images", "skin"],
                    "an empty recent list keeps the record at its three policy keys \
                     (C-003: never content, never geometry; O44's security flag is \
                     policy, not content)",
                );
                assert!(
                    ["dark", "bright", "system"].contains(&object["skin"].as_str().unwrap_or("")),
                    "the skin key holds one enum string (got {:?})",
                    object["skin"],
                );
                assert!(
                    ["infinite", "a4_portrait", "a4_landscape"]
                        .contains(&object["layout"].as_str().unwrap_or("")),
                    "the layout key holds one of O26's three enum strings (got {:?})",
                    object["layout"],
                );
                cleanup(&path);
            }
        }
    }

    /// AR-11 / P1 item 3 (FR-048): the geometry key round-trips (five
    /// numbers, maximized as a flag), appears ONLY when something is stored
    /// (the `recent` emission rule), and an absent key reads as nothing to
    /// restore - a pre-P1 record reads fine (DS-028 (3)'s rule).
    #[test]
    fn record_round_trips_the_geometry_and_emits_it_only_when_stored() {
        let path = temp_record("geometry");
        let record = StoredSettings {
            skin: Skin::Dark,
            layout: LayoutMode::Infinite,
            geometry: Some(WindowGeometry {
                x: 120,
                y: -40,
                width: 1280,
                height: 800,
                maximized: true,
            }),
            ..StoredSettings::LAUNCH_DEFAULT
        };
        write_record(&path, record.clone()).expect("write succeeds on a fresh temp dir");
        assert_eq!(
            read_record(&path),
            record,
            "geometry write read round-trips"
        );
        let mut none = record;
        none.geometry = None;
        write_record(&path, none.clone()).expect("rewrite succeeds");
        let text = std::fs::read_to_string(&path).expect("record readable");
        let value: serde_json::Value = serde_json::from_str(&text).expect("record is JSON");
        assert!(
            value.get("geometry").is_none(),
            "the geometry key appears only when something is stored",
        );
        assert_eq!(read_record(&path), none);
        cleanup(&path);
    }

    /// AR-11 / P1 item 3 (FR-048): the session keys round-trip (paths in
    /// strip order + the active index), emit only beside a non-empty
    /// session, an absent key reads as nothing to restore, and the WRITE
    /// caps the list at SESSION_CAP however it was composed (the
    /// RECENT_CAP precedent).
    #[test]
    fn record_round_trips_the_session_and_caps_it_on_write() {
        let path = temp_record("session");
        let record = StoredSettings {
            skin: Skin::Bright,
            layout: LayoutMode::A4Portrait,
            session_tabs: vec!["C:/docs/a.md".to_string(), "C:/docs/b.md".to_string()],
            session_active: 1,
            ..StoredSettings::LAUNCH_DEFAULT
        };
        write_record(&path, record.clone()).expect("write succeeds on a fresh temp dir");
        assert_eq!(
            read_record(&path),
            record,
            "the session write read round-trips"
        );
        // The cap on write: 25 compose fine, the file and the read hold 20.
        let mut over = record.clone();
        over.session_tabs = (0..25).map(|i| format!("doc-{i}.md")).collect();
        over.session_active = 24;
        write_record(&path, over).expect("second write succeeds");
        let capped = read_record(&path);
        assert_eq!(
            capped.session_tabs.len(),
            SESSION_CAP,
            "the write caps the list"
        );
        assert_eq!(
            capped.session_active,
            SESSION_CAP - 1,
            "an out-of-range active clamps to the last kept tab",
        );
        // Empty session -> neither key (the pre-P1 shape stays byte-stable).
        let mut empty = record;
        empty.session_tabs = Vec::new();
        empty.session_active = 0;
        write_record(&path, empty.clone()).expect("third write succeeds");
        let text = std::fs::read_to_string(&path).expect("record readable");
        let value: serde_json::Value = serde_json::from_str(&text).expect("record is JSON");
        assert!(
            value.get("session").is_none() && value.get("session_active").is_none(),
            "the session keys appear only beside a non-empty session",
        );
        assert_eq!(read_record(&path), empty);
        cleanup(&path);
    }

    /// W17 step 1, absent half: no file ⇒ the launch defaults — system skin,
    /// infinite layout — with no error surface (the log line is this
    /// module's read path; this unit pins the VALUES the design row names).
    #[test]
    fn absent_record_reads_the_launch_defaults() {
        let path = temp_record("absent");
        assert_eq!(read_record(&path), StoredSettings::LAUNCH_DEFAULT);
        assert_eq!(StoredSettings::LAUNCH_DEFAULT.skin, Skin::System);
        assert_eq!(StoredSettings::LAUNCH_DEFAULT.layout, LayoutMode::Infinite);
        cleanup(&path);
    }

    /// W17 step 1, unreadable half: the path exists but cannot be read as a
    /// file (a directory in the record's place — the portable unreadable
    /// case on every OS) ⇒ the same launch defaults, still no error surface.
    #[test]
    fn unreadable_record_reads_the_launch_defaults() {
        let path = temp_record("unreadable");
        std::fs::create_dir_all(&path).expect("a directory stands where the record would");
        assert_eq!(read_record(&path), StoredSettings::LAUNCH_DEFAULT);
        cleanup(&path);
    }

    /// W17 step 1, malformed half: not-JSON, an off-vocabulary skin, a record
    /// missing a key, and a layout string off ALL FOUR record spellings —
    /// each reads the LAUNCH DEFAULTS as one unit (design's row recovers
    /// nothing from a malformed record: "malformed ⇒ launch defaults
    /// (`skin = System`, `layout = Infinite`)"). DS-023 (c) checked the two
    /// `"layout":"a4"` fixtures against `parse_record`: they keep their
    /// INTENDED fault exactly as written (skin is read first, and the second
    /// one is missing `skin`), so neither is a legacy-record test — that one
    /// is the dedicated unit below.
    #[test]
    fn malformed_record_reads_the_launch_defaults() {
        for text in [
            "{not json",
            r#"{"skin":"teal","layout":"a4"}"#,
            r#"{"skin":"dark"}"#,
            r#"{"layout":"a4"}"#,
            r#"["skin","layout"]"#,
            // Off all four record spellings (DS-023 (d): the vocabulary is
            // infinite / a4_portrait / a4_landscape + legacy a4 — nothing
            // else parses, however well-formed the rest of the record is).
            r#"{"skin":"dark","layout":"paper"}"#,
            r#"{"skin":"dark","layout":"a4-landscape"}"#,
        ] {
            let path = temp_record("malformed");
            let dir = path.parent().expect("temp record has a parent");
            std::fs::create_dir_all(dir).expect("temp dir");
            std::fs::write(&path, text).expect("write the malformed payload");
            assert_eq!(
                read_record(&path),
                StoredSettings::LAUNCH_DEFAULT,
                "{text:?} is malformed ⇒ the launch defaults, one unit",
            );
            cleanup(&path);
        }
    }

    /// DS-023 (d)'s legacy restore, pinned as its OWN unit beside the
    /// malformed arm: a record written by a pre-O26 build holds
    /// `"layout": "a4"` — written when A4 named exactly ONE mode (the
    /// portrait sheets) — and it reads as **A4Portrait**, never as the
    /// malformed arm (which would silently downgrade the stored mode to
    /// infinite) and never through the wire enum (which must keep refusing
    /// the string the TypeScript mirror refuses). Both halves are pinned:
    /// the file-level READ (the path the app actually takes) and the four
    /// record spellings the read side accepts — everything else still reads
    /// as the launch defaults (the malformed unit above).
    #[test]
    fn legacy_a4_record_reads_as_a4_portrait() {
        let path = temp_record("legacy-a4");
        let dir = path.parent().expect("temp record has a parent");
        std::fs::create_dir_all(dir).expect("temp dir");
        std::fs::write(&path, r#"{"skin":"dark","layout":"a4"}"#).expect("write the legacy record");
        assert_eq!(
            read_record(&path),
            StoredSettings {
                skin: Skin::Dark,
                layout: LayoutMode::A4Portrait,
                recent: Vec::new(), // a pre-O36 record carries no `recent` key at all
                remote_images: false, // a pre-O44 record carries no `remote_images` key
                ..StoredSettings::LAUNCH_DEFAULT  // and no P1 geometry/session keys
            },
            "a pre-O26 record restores its stored mode as A4Portrait (the one A4 that existed)",
        );
        cleanup(&path);

        assert_eq!(parse_layout("infinite"), Some(LayoutMode::Infinite));
        assert_eq!(parse_layout("a4_portrait"), Some(LayoutMode::A4Portrait));
        assert_eq!(parse_layout("a4_landscape"), Some(LayoutMode::A4Landscape));
        assert_eq!(
            parse_layout("a4"),
            Some(LayoutMode::A4Portrait),
            "DS-023 (d): the legacy record spelling maps to portrait",
        );
        for off_vocabulary in ["", "paper", "A4", "a4-portrait", "portrait"] {
            assert_eq!(
                parse_layout(off_vocabulary),
                None,
                "{off_vocabulary:?} is off all four record spellings ⇒ malformed arm",
            );
        }

        // The write side never emits the legacy spelling: the migration
        // completes on the next selection (DS-023 (d)).
        let value = serde_json::json!({ "layout": LayoutMode::A4Portrait });
        assert_eq!(value["layout"], "a4_portrait");
    }

    /// The skin strings round-trip through the record's own vocabulary —
    /// DS-001's mapping-test precedent applied to the shell's `Skin` (both
    /// enums are declared where they are used; the record is where they
    /// meet).
    #[test]
    fn skin_strings_round_trip_variant_for_variant() {
        for skin in [Skin::Dark, Skin::Bright, Skin::System] {
            assert_eq!(parse_skin(record_skin_str(skin)), Some(skin));
        }
        assert_eq!(parse_skin("teal"), None);
        assert_eq!(parse_skin(""), None);
    }

    /// The session's skin copy (the half the OTHER menu arm composes its
    /// write from) is seeded from the record at setup — this test owns the
    /// static alone, so parallel tests cannot interleave with it. The store
    /// side of the same copy (`store_view_settings` updating it before the
    /// file write is judged) needs a live `AppHandle`, so it stays a
    /// code-reviewed guarantee at that one definition; what the pins can
    /// reach — both selections calling it — is `menu_dispatch`'s
    /// both-arms-write source pin.
    #[test]
    fn session_skin_copy_is_seeded_from_the_record() {
        seed(&StoredSettings {
            skin: Skin::Bright,
            layout: LayoutMode::A4Portrait,
            recent: Vec::new(),
            remote_images: true,
            ..StoredSettings::LAUNCH_DEFAULT
        });
        assert_eq!(current_skin(), Skin::Bright);
        assert!(
            remote_images(),
            "seed carries the security choice into the session copy (O44)",
        );
        seed(&StoredSettings::LAUNCH_DEFAULT);
        assert_eq!(current_skin(), Skin::System);
        assert!(!remote_images(), "the launch default is BLOCKED (O44)");
    }

    // ------------------------------------------------------------------
    // O36 item 11 — the recents units (DS-028 (3)): the record's `recent`
    // round-trip (order preserved, cap applied on write, an OLD record
    // without the key reads as empty) and the pure insert rule the session
    // copy runs. Row 11's pins (a) — these own the store's own half; the
    // menu half (the File tail) is main.rs's `menu_dispatch` pin, and the
    // session wiring is the cross-file seam pin there too (a live
    // `recent()` assertion would race every `open_succeeded` in the state
    // units, so the STATIC is pinned by source, never by value).
    // ------------------------------------------------------------------

    /// Row 11 pin (a), first half: a record written WITH recents round-trips
    /// the list byte-for-byte (order preserved — most recent first), the
    /// `recent` key appears ONLY when the list is non-empty, and the write
    /// side caps the list at [`RECENT_CAP`] however it was composed. The
    /// values are PATHS and nothing else (FR-030: "paths and nothing else …
    /// no document content, no file bytes" — C-003's half of the old pin,
    /// re-derived to "paths only in `recent`, never content").
    #[test]
    fn record_round_trips_the_recent_list_and_caps_it_on_write() {
        let path = temp_record("recents");
        let record = StoredSettings {
            skin: Skin::Dark,
            layout: LayoutMode::Infinite,
            recent: vec![
                "C:/docs/c.md".to_string(),
                "C:/docs/b.md".to_string(),
                "C:/docs/a.md".to_string(),
            ],
            remote_images: false,
            ..StoredSettings::LAUNCH_DEFAULT
        };
        write_record(&path, record.clone()).expect("write succeeds on a fresh temp dir");
        let read = read_record(&path);
        assert_eq!(
            read.recent, record.recent,
            "order preserved: most recent first, write → read round-trips",
        );
        let text = std::fs::read_to_string(&path).expect("record readable");
        let value: serde_json::Value = serde_json::from_str(&text).expect("record is JSON");
        let object = value.as_object().expect("record is an object");
        let mut keys: Vec<&str> = object.keys().map(String::as_str).collect();
        keys.sort_unstable();
        assert_eq!(
            keys,
            ["layout", "recent", "remote_images", "skin"],
            "the four-key shape since item 11 + O44 (paths only - never content)",
        );
        assert_eq!(
            object["recent"].as_array().map(Vec::len),
            Some(3),
            "the recent key holds the path list (got {:?})",
            object["recent"],
        );

        // The cap is applied ON WRITE: twelve entries compose fine, the file
        // holds the first ten (FR-030's bound — cap 10, this stage's figure).
        let mut over = StoredSettings {
            skin: Skin::System,
            layout: LayoutMode::Infinite,
            recent: Vec::new(),
            remote_images: false,
            ..StoredSettings::LAUNCH_DEFAULT
        };
        for index in 0..12 {
            over.recent.push(format!("doc-{index}.md"));
        }
        write_record(&path, over).expect("second write succeeds");
        let capped = read_record(&path);
        assert_eq!(
            capped.recent.len(),
            RECENT_CAP,
            "the write side truncates at RECENT_CAP ({RECENT_CAP})",
        );
        assert_eq!(capped.recent.first().map(String::as_str), Some("doc-0.md"));
        cleanup(&path);
    }

    /// Row 11 pin (a), second half: a record WITHOUT the `recent` key —
    /// every record written before O36 — reads as an EMPTY list (never the
    /// malformed arm: "old records read fine"), and a record whose `recent`
    /// key is not an array of strings fails the whole record exactly like
    /// any other malformed shape (no half-recovery, design's all-or-nothing
    /// row). With an empty list the write side omits the key, so a healed
    /// record is back to its two-key shape.
    #[test]
    fn an_old_record_without_the_recent_key_reads_it_as_empty() {
        let path = temp_record("old-record");
        let dir = path.parent().expect("temp record has a parent");
        std::fs::create_dir_all(dir).expect("temp dir");
        std::fs::write(&path, r#"{"skin":"dark","layout":"infinite"}"#)
            .expect("write the old record");
        let read = read_record(&path);
        assert_eq!(
            read.recent,
            Vec::<String>::new(),
            "an old record reads the recent list as empty",
        );
        assert_eq!(
            read.skin,
            Skin::Dark,
            "…and keeps its two enum values intact"
        );

        // Empty ⇒ the key is not written back (DS-028 (3): "the write side
        // emits the key only when the list is non-empty").
        write_record(&path, read).expect("rewrite");
        let text = std::fs::read_to_string(&path).expect("record readable");
        assert!(
            !text.contains("recent"),
            "an empty list emits no `recent` key (got: {text})",
        );
        cleanup(&path);

        for malformed in [
            r#"{"skin":"dark","layout":"infinite","recent":"C:/docs/a.md"}"#,
            r#"{"skin":"dark","layout":"infinite","recent":[1,2]}"#,
        ] {
            std::fs::create_dir_all(dir).expect("temp dir");
            std::fs::write(&path, malformed).expect("write the malformed record");
            assert_eq!(
                read_record(&path),
                StoredSettings::LAUNCH_DEFAULT,
                "{malformed} fails the whole record (all-or-nothing), never a partial recovery",
            );
            cleanup(&path);
        }
    }

    /// The insert rule itself (DS-028 (3): `retain` → `insert(0, …)` →
    /// `truncate(RECENT_CAP)`), as one pure unit: a first open lands at the
    /// front; a re-open MOVES the entry to the front and keeps it exactly
    /// once; a new open pushes the previous front back; the cap keeps the
    /// ten most recent. This is what makes the menu's MRU order right by
    /// construction — and `note_recent`'s change flag falls out of it (a
    /// re-open already at the front changes nothing ⇒ no record write).
    #[test]
    fn insert_recent_is_most_recent_first_deduplicated_and_capped() {
        let mut list: Vec<String> = Vec::new();

        insert_recent(&mut list, "a.md".into());
        assert_eq!(
            list,
            vec!["a.md".to_string()],
            "a first open lands at the front"
        );

        insert_recent(&mut list, "b.md".into());
        insert_recent(&mut list, "c.md".into());
        assert_eq!(
            list,
            vec!["c.md".to_string(), "b.md".to_string(), "a.md".to_string()],
            "MRU: newest first",
        );

        insert_recent(&mut list, "a.md".into());
        assert_eq!(
            list,
            vec!["a.md".to_string(), "c.md".to_string(), "b.md".to_string()],
            "a re-open MOVES the entry to the front and keeps it exactly once",
        );

        for index in 0..(RECENT_CAP + 3) {
            insert_recent(&mut list, format!("doc-{index}.md"));
        }
        assert_eq!(list.len(), RECENT_CAP, "capped at RECENT_CAP");
        assert_eq!(
            list.first().map(String::as_str),
            Some(format!("doc-{}.md", RECENT_CAP + 2).as_str()),
            "the newest entry is still the front after the cap",
        );
        assert!(
            !list.iter().any(|entry| entry == "doc-0.md"),
            "the oldest entries fell off the capped tail",
        );
    }
}
