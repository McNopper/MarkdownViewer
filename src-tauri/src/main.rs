#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

//! MarkdownViewer's shell (architecture component C3): window + lifecycle,
//! argv intake at cold start and on instance-forward, the native File→Open
//! dialog, the FR-015 drag-drop intake (native drop events, Rust-side), the
//! `webview-to-shell` listener and the presentation gate. The
//! pipelines themselves live in [`launch`], [`open`], [`state`] and
//! [`pipeline`]; this file is the wiring Tauri owns.

mod clipboard;
mod launch;
mod open;
mod pipeline;
mod state;

use std::sync::Mutex;

use ipc_contract::WebviewToShell;
use tauri::menu::{Menu, MenuItem, Submenu};
use tauri::{Listener, Manager};
use tauri_plugin_dialog::{DialogExt, FilePath};

use launch::LaunchArgs;
use pipeline::{
    flush_pending_after_page_load, handle_webview_message, run_drop, run_open, WEBVIEW_TO_SHELL,
};
use state::ShellState;

fn main() {
    tauri::Builder::default()
        // FR-011 / AD-003: a second process start is intercepted before any
        // window of its own exists — its argv re-enters the same pipeline on
        // the running instance (W2's warm leg; W1-style empty forward = just
        // focus).
        .plugin(tauri_plugin_single_instance::init(|app, argv, _cwd| {
            forward_launch(app, argv);
        }))
        // DS-006: the dialog API is shell-side; the capability floor keeps
        // the webview without any dialog permission.
        .plugin(tauri_plugin_dialog::init())
        // O8's copy (architecture AD-006 / DS-009): the application's one
        // clipboard mechanism, registered **Rust-side only**. The webview
        // never invokes it — it only sends the `write-clipboard` contract
        // message — so the plugin's `clipboard-manager:*` permission entries
        // stay absent from `capabilities/default.json`, which keeps
        // `core:default` exactly as DS-002 pins it (command 4's config pin).
        .plugin(tauri_plugin_clipboard_manager::init())
        .manage(Mutex::new(ShellState::default()))
        .setup(|app| {
            build_open_menu(app)?;
            listen_to_webview(app)?;
            launch_from_cold_argv(app);
            Ok(())
        })
        // The presentation gate's FIRST half (design C3): Tauri events are
        // not replayed to late listeners, so the held first payload goes out
        // once the webview has loaded — it can still land before the bridge
        // subscribes (measured +717 ms vs +718-720 ms), which the bridge's
        // post-subscription startup `Refresh` repairs (the second half,
        // W2 step 9).
        .on_page_load(|window, _payload| {
            flush_pending_after_page_load(window.app_handle());
        })
        // W11 steps 1–2 (FR-015, architecture AD-009): the native drag-drop
        // gesture arrives shell-side — `dragDropEnabled` stays at its default
        // (the scaffold's config carries no such key, so nothing is flipped),
        // the runtime's native handler consumes the gesture on all three OSes
        // and delivers `DragDropEvent::Drop { paths }` here, where `open_path`
        // and the dialog already live (C3 is the one intake owner). The
        // webview never sees a path — relaying one would be the fifth crossing
        // message — and nothing is shown mid-drag: `Enter`/`Over`/`Leave` are
        // the OS cursor's job (FR-015/AC-020 observe only the drop's outcome;
        // design deliberately spends no drag-over highlight). An HTML5 drop
        // cannot arrive either: on Windows the native handler replaces
        // WebView2's, so no frontend listener exists to write (AD-009).
        .on_webview_event(|webview, event| {
            if let tauri::WebviewEvent::DragDrop(tauri::DragDropEvent::Drop { paths, .. }) = event {
                run_drop(webview.app_handle(), paths.clone());
            }
        })
        .run(tauri::generate_context!())
        .expect("error while running MarkdownViewer");
}

/// File → Open… with the Ctrl+O / Cmd+O accelerator (design C3 dialog
/// paragraph, DS-006): the dialog trigger stays Rust-side, so opening a file
/// adds **no** crossing message — the set stays architecture's four.
fn build_open_menu(app: &tauri::App) -> tauri::Result<()> {
    let open_item = MenuItem::with_id(app, "open", "Open…", true, Some("CmdOrCtrl+O"))?;
    let file_menu = Submenu::with_items(app, "File", true, &[&open_item])?;
    app.set_menu(Menu::with_items(app, &[&file_menu])?)?;
    app.on_menu_event(|app, event| {
        if event.id() == "open" {
            let app = app.clone();
            app.dialog()
                .file()
                // FR-001: the dialog filters on `*.md`. Cancelling it (None)
                // changes nothing (W3 step 2).
                .add_filter("Markdown", &["md"])
                .pick_file(move |selection| match selection {
                    None => {}
                    Some(file_path) => match file_path {
                        FilePath::Path(path) => run_open(&app, &path),
                        FilePath::Url(url) => {
                            eprintln!("shell: dialog returned a non-file URL, ignored: {url}")
                        }
                    },
                });
        }
    });
    Ok(())
}

/// The `webview-to-shell` listener: bridge messages are deserialized against
/// the closed contract; anything off-contract never reaches a handler and is
/// logged (the enum *is* the boundary — architecture's C4 row).
fn listen_to_webview(app: &tauri::App) -> tauri::Result<()> {
    let app_handle = app.handle().clone();
    app.listen(WEBVIEW_TO_SHELL, move |event| {
        match serde_json::from_str::<WebviewToShell>(event.payload()) {
            Ok(message) => handle_webview_message(&app_handle, message),
            Err(error) => eprintln!(
                "shell: off-contract webview-to-shell payload rejected: {error} (payload: {})",
                event.payload()
            ),
        }
    });
    Ok(())
}

/// Cold start (W1/W2): `LaunchArgs::parse(env::args_os())` — zero file
/// arguments means the empty viewer with no document work before the window
/// shows (QA-001 / NFR-PERF-003). A path's open runs on its own thread so
/// window show never waits on read or parse (W2 step 3).
fn launch_from_cold_argv(app: &tauri::App) {
    if let Some(path) = LaunchArgs::parse(std::env::args_os()).path {
        let app_handle = app.handle().clone();
        std::thread::spawn(move || run_open(&app_handle, &path));
    }
}

/// The single-instance forward (W2 warm leg): focus the running window, then
/// re-enter `LaunchArgs::parse` + the open pipeline — no second window, no
/// dialog (FR-011, AD-003).
///
/// The plugin's argv carries the program name as element 0, exactly like
/// `env::args_os()` (its docs, read at this ticket), so both routes feed
/// `LaunchArgs::parse` unchanged. The forwarded working directory is
/// deliberately not consumed: design pins "first argument only", and the
/// association verb hands over an absolute path (`"%1"`), so a *relative*
/// forward resolves against this instance's working directory — stated here
/// rather than inventing a cwd rule the design does not have.
fn forward_launch(app: &tauri::AppHandle, argv: Vec<String>) {
    if let Some(window) = app.get_webview_window("main") {
        if let Err(error) = window.set_focus() {
            eprintln!("shell: cannot focus the running window: {error}");
        }
    }
    if let Some(path) = LaunchArgs::parse(argv).path {
        let app_handle = app.clone();
        std::thread::spawn(move || run_open(&app_handle, &path));
    }
}

// DS-002 catcher 1: gate command 4 (`cargo test --workspace`) pins the two
// configuration lines that keep the webview walled off — any flip (or a
// deleted key) fails the test. The use-catcher is gate command 5's ESLint
// ban; catching deletion of these guards is review-only (stated in DS-002).
#[cfg(test)]
mod config_pin {
    use serde_json::Value;

    fn read_json_config(relative: &str) -> Value {
        let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join(relative);
        let text = std::fs::read_to_string(&path)
            .unwrap_or_else(|e| panic!("cannot read {}: {e}", path.display()));
        serde_json::from_str(&text)
            .unwrap_or_else(|e| panic!("cannot parse {}: {e}", path.display()))
    }

    #[test]
    fn with_global_tauri_is_explicitly_false() {
        let config = read_json_config("tauri.conf.json");
        assert_eq!(
            config["app"].get("withGlobalTauri"),
            Some(&Value::Bool(false)),
            "DS-002: app.withGlobalTauri must be present and explicitly false",
        );
    }

    #[test]
    fn capability_is_core_default_only() {
        // DS-002's capability floor (amended by O11): the window gets
        // core:default (the event channel the four messages use) plus exactly
        // one fullscreen permission, core:window:allow-set-fullscreen — and
        // nothing else: no dialog:* (DS-006 keeps the dialog Rust-side), no
        // http:* (Q-003), no fs:*, and the manifest's
        // allow-set-fullscreen-on-monitor / allow-set-simple-fullscreen stay
        // out (one window, one chord). Config and this expected set are
        // applied in ONE motion (DS-002's pair): either half alone fails here,
        // which is the fail-closed pairing working.
        let capability = read_json_config("capabilities/default.json");
        let permissions = capability["permissions"]
            .as_array()
            .unwrap_or_else(|| panic!("capabilities/default.json: permissions must be an array"));
        // Robustness: a non-string entry must NOT drop out of the exact-set
        // assertion via filter_map (a silent shrink would read as a match) —
        // collect every entry as its JSON form and pin that no non-string
        // exists, before the &str comparison below.
        assert!(
            permissions.iter().all(|p| p.is_string()),
            "DS-002: every capability permission entry must be a string",
        );
        let names: Vec<&str> = permissions.iter().filter_map(|p| p.as_str()).collect();
        assert_eq!(
            names,
            ["core:default", "core:window:allow-set-fullscreen"],
            "DS-002: the window capability must be exactly core:default + \
             core:window:allow-set-fullscreen (O11 floor) and nothing else",
        );
    }

    /// Architecture's O9 compliance handoff, pinned beside its two siblings:
    /// the NSIS compressor is `zlib` (the approved-sixteen module), never
    /// the LZMA default (CPL-1.0, off the list) — and the FR-010 association
    /// declaration stays the single `.md` source alongside it.
    #[test]
    fn nsis_compression_is_pinned_to_zlib_and_associations_stay_intact() {
        let config = read_json_config("tauri.conf.json");
        assert_eq!(
            config["bundle"]["windows"]["nsis"].get("compression"),
            Some(&Value::String("zlib".to_string())),
            "O9 compliance pin: bundle.windows.nsis.compression must be zlib",
        );
        let associations = config["bundle"]["fileAssociations"]
            .as_array()
            .unwrap_or_else(|| panic!("bundle.fileAssociations must stay an array (FR-010)"));
        assert_eq!(
            associations.len(),
            1,
            "SW-006: fileAssociations remains the single association declaration",
        );
        assert_eq!(
            associations[0]["ext"],
            Value::Array(vec![Value::String("md".into())])
        );
    }

    /// T-019's uninstall-cleanup half (architecture's association table,
    /// cleanup-ownership cell — the repo-owned NSIS hook): the bundler
    /// compiles the hook into `installer.nsi` only while
    /// `bundle.windows.nsis.installerHooks` names the file, and no other
    /// gate command reads either half of that wiring — a dropped key or a
    /// renamed file would silently bring back the three post-uninstall
    /// residues T-016's F4 found (the `Markdown_backup` value, the empty
    /// `.md` default, Explorer's `FileExts\.md\OpenWithProgids` entry).
    /// So the wiring itself is pinned beside its two NSIS siblings: key
    /// present, file present, uninstall hook point defined. Deleting this
    /// pin is review-visible, exactly like the O9 compression pin's.
    #[test]
    fn nsis_uninstall_cleanup_hook_is_wired() {
        let config = read_json_config("tauri.conf.json");
        assert_eq!(
            config["bundle"]["windows"]["nsis"].get("installerHooks"),
            Some(&Value::String("nsis-hooks.nsh".to_string())),
            "T-019: bundle.windows.nsis.installerHooks must name the repo-owned \
             uninstall-cleanup hook file",
        );
        let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("nsis-hooks.nsh");
        let hooks = std::fs::read_to_string(&path)
            .unwrap_or_else(|e| panic!("cannot read {}: {e}", path.display()));
        assert!(
            hooks.contains("!macro NSIS_HOOK_POSTUNINSTALL"),
            "T-019: nsis-hooks.nsh must define NSIS_HOOK_POSTUNINSTALL (installer.nsi \
             calls it after APP_UNASSOCIATE has restored the extension default)",
        );
    }
}
