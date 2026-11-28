//! The shell's settings record — design C3's W17 pair over FR-025's first
//! (and only shell-side) storage, DS-020's two-store split: `skin` and
//! `layout` live HERE, webview-side `zoom` lives in the page's own
//! `localStorage` key (the split is forced by the fs boundary — "the frontend
//! cannot read it, the shell cannot read `localStorage` short of eval",
//! DS-020).
//!
//! Location and shape, quoted from design C3: "The record is JSON under the
//! app config dir (`tauri path/desktop.rs:239`: "Returns the path to the
//! suggested directory for your app's config files … `config_dir()/
//! ${bundle_identifier}`" [measured]) and holds two enum strings — `skin`,
//! `layout` — and nothing else: no path, no window geometry, no document
//! content (C-003's fence; FR-025's 'beyond these three values, nothing
//! persists')" — `app_config_dir` verified in the local registry at this
//! ticket (`tauri-2.12.7/src/path/desktop.rs`: "Resolves to
//! [`config_dir`](Self::config_dir)`/${bundle_identifier}`"). The frontend
//! holds no `fs:*` (DS-002) — the record is written shell-side only.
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
/// exactly the two enum strings and nothing else).
const RECORD_FILE: &str = "view-settings.json";

/// DS-020's shell-owned record — "the ONE source of truth for the two
/// menu-marked values": two enum strings, never a path, never window
/// geometry, never document content (C-003; FR-025's three-value fence —
/// the third value, `zoom`, lives webview-side in `localStorage`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct StoredSettings {
    pub skin: Skin,
    pub layout: LayoutMode,
}

impl StoredSettings {
    /// W17 step 1/6's launch defaults (FR-025): system skin, infinite
    /// layout — what an absent, unreadable or malformed record reads, and
    /// what the marks are built from on a first launch.
    pub const LAUNCH_DEFAULT: StoredSettings = StoredSettings {
        skin: Skin::System,
        layout: LayoutMode::Infinite,
    };
}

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

/// W17 step 2's session seed: the record read at setup becomes the session's
/// current skin — no write happens here (setup writes nothing; only a menu
/// SELECT writes, W17 step 4). The layout half seeds through
/// `pipeline::seed_layout`.
pub fn seed(record: StoredSettings) {
    *CURRENT_SKIN.lock().expect("current skin lock poisoned") = record.skin;
}

/// The session's current skin — the key the layout arm's write composes.
pub fn current_skin() -> Skin {
    *CURRENT_SKIN.lock().expect("current skin lock poisoned")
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
    write_record(&record_path(app)?, record)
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

/// Parse the record: both keys, both values in vocabulary — all-or-nothing,
/// because design's row gives the DEFAULTS for a malformed record rather
/// than a half-recovered one ("absent, unreadable or malformed ⇒ launch
/// defaults (`skin = System`, `layout = Infinite`)"). The layout half reads
/// the raw string on purpose (DS-023 (d)): the wire enum must keep refusing
/// the legacy `"a4"` spelling, so the record — and only the record — carries
/// that history.
fn parse_record(text: &str) -> Option<StoredSettings> {
    let value: serde_json::Value = serde_json::from_str(text).ok()?;
    let skin = parse_skin(value.get("skin")?.as_str()?)?;
    let layout = parse_layout(value.get("layout")?.as_str()?)?;
    Some(StoredSettings { skin, layout })
}

/// The write half over a path — creates the config dir when it does not
/// exist yet (a first launch has never written the record), then writes the
/// two enum strings and nothing else (C-003's fence is what the units pin).
fn write_record(path: &Path, record: StoredSettings) -> Result<(), SettingsError> {
    let value = serde_json::json!({
        "skin": record_skin_str(record.skin),
        "layout": record.layout,
    });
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

    /// Design's `StoredSettings` read/write row (Verifiability, gate 4):
    /// "write ⇒ only the two enum strings round-trip" — every one of the nine
    /// combinations survives write → read unchanged, and the file itself
    /// carries EXACTLY the two keys with enum-vocabulary values: no path, no
    /// window geometry, no document bytes (C-003's fence; FR-025's
    /// "beyond these three values, nothing persists"). The layout value is
    /// pinned off O26's THREE spellings — the write side emits the wire
    /// vocabulary verbatim, never the legacy `"a4"` (DS-023 (c)/(d): the
    /// new spelling lands on every write, so the record upgrades itself).
    #[test]
    fn record_round_trips_every_combination_and_carries_only_two_enum_strings() {
        for skin in [Skin::Dark, Skin::Bright, Skin::System] {
            for layout in [
                LayoutMode::Infinite,
                LayoutMode::A4Portrait,
                LayoutMode::A4Landscape,
            ] {
                let path = temp_record("roundtrip");
                let record = StoredSettings { skin, layout };

                write_record(&path, record).expect("write succeeds on a fresh temp dir");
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
                    ["layout", "skin"],
                    "exactly two keys, nothing else (C-003: never a path, never content)",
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
        seed(StoredSettings {
            skin: Skin::Bright,
            layout: LayoutMode::A4Portrait,
        });
        assert_eq!(current_skin(), Skin::Bright);
        seed(StoredSettings::LAUNCH_DEFAULT);
        assert_eq!(current_skin(), Skin::System);
    }
}
