#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

//! MarkdownViewer's shell (architecture component C3): window + lifecycle,
//! argv intake at cold start and on instance-forward, the native File→Open
//! dialog, the FR-015 drag-drop intake (native drop events, Rust-side), the
//! `webview-to-shell` listener and the presentation gate. The
//! pipelines themselves live in [`launch`], [`open`], [`state`] and
//! [`pipeline`]; this file is the wiring Tauri owns.

mod clipboard;
mod launch;
mod links;
mod open;
mod pipeline;
mod state;

use std::sync::Mutex;

use ipc_contract::WebviewToShell;
use tauri::menu::{CheckMenuItem, Menu, MenuItem, Submenu};
use tauri::{Listener, Manager, Theme};
use tauri_plugin_dialog::{DialogExt, FilePath};

use launch::LaunchArgs;
use pipeline::{
    flush_pending_after_page_load, handle_webview_message, run_drop, run_open, WEBVIEW_TO_SHELL,
};
use state::ShellState;

fn main() {
    // T-032's intake trace: one line per process, so the append-only file
    // segments itself into runs (`pipeline::trace` documents the destination
    // and the `MDVIEWER_DROP_TRACE` override / `off` switch).
    pipeline::trace("process start");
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
        // DS-015/W13 (FR-022, O18): the ONE shell-side navigation handler —
        // an inline Tauri plugin on `on_navigation` (registry-verified at this
        // ticket: plugin.rs:442-463, "Returning false cancels the navigation";
        // installed on every webview by manager/webview.rs:601-629, so this
        // config-created main window is covered) decides every navigation:
        // local link → gate (W11's drop) → `run_open` re-entry (the same
        // pipeline, watch switched per W3), `http(s)` → the default browser via
        // `std::process` per architecture D1's allow-list (NO crate), anchor →
        // cancel (routing only), app origin → allow, every other scheme → the
        // system handler. No message, no capability, no frontend relay —
        // T-003's rejected class stays unbuilt; `links.rs` carries the surface
        // evidence and the units.
        .plugin(links::navigation_plugin())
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
        // and posts ONE `DragDropEvent` with paths into the Rust side, where
        // `open_path` and the dialog already live (C3 is the one intake
        // owner); the webview never sees a path — relaying one would be the
        // fifth crossing message. Nothing is shown mid-drag:
        // `Enter`/`Over`/`Leave` are the OS cursor's job (FR-015/AC-020
        // observe only the drop's outcome; design deliberately spends no
        // drag-over highlight). An HTML5 drop cannot arrive either: on
        // Windows the native handler replaces WebView2's, so no frontend
        // listener exists to write (AD-009).
        //
        // T-032 + T-035 (source-traced delivery, then THE MOVE onto it): which
        // listener set receives that one event is decided by tauri-runtime-wry
        // lib.rs:4812-4816 — a `WebviewKind::WindowContent` webview (this app:
        // the window's own webview, built without the `unstable` feature —
        // lib.rs:4604-4609) posts a SYNTHESIZED WINDOW event, which
        // lib.rs:4186-4212 delivers to the WINDOW listeners only; a child
        // webview (multi-webview, `unstable`) would post a webview event
        // instead (lib.rs:4160-4184). Tauri keeps those sets disjoint:
        // `Builder::on_webview_event` pushes `webview_event_listeners` (tauri
        // app.rs:2222) and `Builder::on_window_event` pushes
        // `window_event_listeners` (app.rs:2201), and `WebviewEvent` carries
        // nothing but `DragDrop` (app.rs:202-205) — there is no bridge between
        // the two sets. T-035 therefore consumes the drop on the window
        // callback below (the channel that actually delivers on this build),
        // and this webview arm is KEPT as the second consumer: the kind switch
        // is either/or — one gesture is routed to exactly one set — so no drop
        // can run the chain twice, while the child/unstable configuration
        // keeps a consumer that would otherwise be left with none.
        .on_webview_event(|webview, event| {
            if let tauri::WebviewEvent::DragDrop(drop) = event {
                pipeline::trace_drag("on_webview_event", drop);
                if let tauri::DragDropEvent::Drop { paths, .. } = drop {
                    run_drop(webview.app_handle(), paths.clone());
                }
            }
        })
        // T-035's move: what was T-032's trace-only probe is now THE
        // CONSUMER — `WindowEvent::DragDrop` from the window listener set,
        // the set lib.rs:4186-4212 posts to for a `WindowContent` webview.
        // Every gesture step stays logged beside the consumption (T-032's
        // instrumentation KEPT as permanent logging, disclosed on that
        // ticket: this is the one chain the app cannot exercise headlessly,
        // so the listener trace is where the outcome is recorded).
        .on_window_event(|window, event| {
            if let tauri::WindowEvent::DragDrop(drop) = event {
                pipeline::trace_drag("on_window_event", drop);
                if let tauri::DragDropEvent::Drop { paths, .. } = drop {
                    run_drop(window.app_handle(), paths.clone());
                }
            }
        })
        .run(tauri::generate_context!())
        .expect("error while running MarkdownViewer");
}

// ---------------------------------------------------------------------------
// W12 — menu dispatch (design DS-014, the O13–O19 **crossing decision**, and
// DS-019/W16's File entries): every menu action executes SHELL-SIDE. The View
// skins route to the exclusive check mark plus a Rust-side `Window::set_theme`
// pin — no capability (ACL gates frontend *IPC*; this is a plain method call,
// so DS-013's declined frontend set-theme permission stays declined), no message
// (the theme chain rides Tauri's window-theme surface into the
// `prefers-color-scheme` media query the frontend already listens to), no
// eval — while File→Print runs `Webview::print()` and File→Reload re-runs the
// existing state-derived refresh arm. The message set stays architecture's
// four and `capabilities/default.json` stays exactly its two entries.
// ---------------------------------------------------------------------------

/// FR-014's exactly three skins — the requirement's vocabulary, which since
/// FR-017 is held **menu-side** (design's data-structures note: the
/// three-value `Skin` shape stays as the requirement's vocabulary — menu
/// items, oracles — while the DOM carries only the derived effective skin).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Skin {
    Dark,
    Bright,
    System,
}

impl Skin {
    /// The menu routes exactly these three — FR-014's three, no fourth
    /// option, in FR-014's own enumeration order.
    const ALL: [Skin; 3] = [Skin::Dark, Skin::Bright, Skin::System];

    /// The id each skin dispatches under (W12 step 2's routing key).
    fn id(self) -> &'static str {
        match self {
            Skin::Dark => "skin-dark",
            Skin::Bright => "skin-bright",
            Skin::System => "skin-system",
        }
    }

    /// The entry text — exactly FR-014's three labels.
    fn label(self) -> &'static str {
        match self {
            Skin::Dark => "Dark",
            Skin::Bright => "Bright",
            Skin::System => "System",
        }
    }

    /// W12 step 3's `set_theme` argument: `Dark` / `Light` pins an explicit
    /// choice (FR-014's explicit-wins rides the pin short-circuiting OS
    /// flips — W12 step 5), `None` = system (the Linux handler's own
    /// wording), i.e. launch-equivalent. Nothing pinned is ever written
    /// anywhere (SW-007 — `set_theme` is runtime window state).
    fn theme_pin(self) -> Option<Theme> {
        match self {
            Skin::Dark => Some(Theme::Dark),
            Skin::Bright => Some(Theme::Light),
            Skin::System => None,
        }
    }
}

/// One menu id → the single action it runs — design's split-table row
/// "**menu dispatch routing (W12, DS-014)** … each id routes to exactly one
/// action … an unknown id is ignored". There is no fifth kind: the skin ids
/// carry a `Skin`, the three File ids their shell-side effect, and anything
/// this app never built comes back `None` and reaches no handler.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum MenuAction {
    Open,
    Print,
    Reload,
    Skin(Skin),
}

fn menu_action(id: &str) -> Option<MenuAction> {
    match id {
        "open" => Some(MenuAction::Open),
        "print" => Some(MenuAction::Print),
        "reload" => Some(MenuAction::Reload),
        id => Skin::ALL
            .into_iter()
            .find(|skin| skin.id() == id)
            .map(MenuAction::Skin),
    }
}

/// W12 step 3's selection-mark state machine (pure): this Tauri ships no
/// radio type, so the handler keeps the three checks exclusive itself —
/// exactly the chosen skin reads checked, the other two read unchecked, so
/// the menu always reads true about the current skin.
fn exclusive_marks(chosen: Skin) -> [(Skin, bool); 3] {
    Skin::ALL.map(|skin| (skin, skin == chosen))
}

/// W12 step 8: which entry the View menu marks at build — always `System`,
/// because launch is always system: `tauri.conf.json` carries no `theme`
/// key [measured] and `set_theme` is runtime window state, never written
/// (SW-007), so the first run of every session starts in system.
const fn marked_at_launch(skin: Skin) -> bool {
    matches!(skin, Skin::System)
}

/// One `CheckMenuItem`, built the way W12 step 1 specifies: `with_id`, no
/// accelerator (T-023's both-sub-causes record stands and no menu feature
/// depends on one — the shortcut route is the frontend-chord class), the
/// entry enabled, and the launch mark from [`marked_at_launch`].
fn check_item(app: &tauri::App, skin: Skin) -> tauri::Result<CheckMenuItem<tauri::Wry>> {
    CheckMenuItem::with_id(
        app,
        skin.id(),
        skin.label(),
        true,
        marked_at_launch(skin),
        None::<&str>,
    )
}

/// W12 steps 1/3/8: the View submenu's three check items. The **mark** is
/// the choice's record — shell-side state; the frontend keeps no session
/// skin of its own (DS-012 amended by DS-014).
struct SkinMarks {
    dark: CheckMenuItem<tauri::Wry>,
    bright: CheckMenuItem<tauri::Wry>,
    system: CheckMenuItem<tauri::Wry>,
}

impl SkinMarks {
    fn build(app: &tauri::App) -> tauri::Result<Self> {
        Ok(Self {
            dark: check_item(app, Skin::Dark)?,
            bright: check_item(app, Skin::Bright)?,
            system: check_item(app, Skin::System)?,
        })
    }

    fn item(&self, skin: Skin) -> &CheckMenuItem<tauri::Wry> {
        match skin {
            Skin::Dark => &self.dark,
            Skin::Bright => &self.bright,
            Skin::System => &self.system,
        }
    }

    /// W12 step 3, first half: mark the chosen entry, clear the other two —
    /// a mark that cannot be set is logged where it happens, so a broken
    /// menu never silently reads wrong about the current skin.
    fn apply(&self, chosen: Skin) {
        for (skin, checked) in exclusive_marks(chosen) {
            if let Err(error) = self.item(skin).set_checked(checked) {
                eprintln!(
                    "shell: cannot mark the View menu's {} entry: {error}",
                    skin.label()
                );
            }
        }
    }
}

/// W12 step 3, second half — the one shell→view state push this round needs,
/// riding Tauri's window-theme surface (DS-014's chosen route): a plain
/// Rust-side `Window::set_theme` call, so **no capability** (ACL gates
/// frontend IPC; the set-theme permission stays absent — DS-013's declined
/// frontend route is untouched), **no message** (the platform chain reaches O8's
/// already-shipped `prefers-color-scheme` listener: tao `CHANGE_THEME_MSG` →
/// `COREWEBVIEW2_PREFERRED_COLOR_SCHEME` → the page's media query
/// re-evaluates), **no eval** — the document stays displayed: no `present`,
/// no parse, no envelope re-armed (W12 step 4).
///
/// Disclosed side effect, quoted from design (DS-013 §4 / W12 step 5): "the
/// same call refreshes the native title bar … and menu bar where the platform
/// propagates it, and it re-skins the page's native scrollbars and form
/// controls (they ride `prefers-color-scheme` — arguably inside FR-014's
/// "controls" scope) — more of FR-014's stated scope, delivered with no
/// capability; platforms that don't propagate keep DS-013's recorded boundary
/// untouched." Disclosed, not designed: no oracle rests on it. Platform
/// honesty: the Windows chain is registry-verified end-to-end; macOS/Linux
/// propagation into WebKit's media query is platform behavior [known] —
/// owner-run AC-022 (design's Open questions #2, never executed here).
fn pin_theme(app: &tauri::AppHandle, skin: Skin) {
    let Some(window) = app.get_webview_window("main") else {
        eprintln!("shell: set_theme({}) skipped: no main window", skin.label());
        return;
    };
    if let Err(error) = window.set_theme(skin.theme_pin()) {
        eprintln!("shell: set_theme({}) failed: {error}", skin.label());
    }
}

/// W12 step 2's dispatch: one handler, routed by id (the pattern design cites
/// as `build_open_menu`'s). Every arm executes **shell-side** — per design's
/// split-table row, *no path and no payload crosses for any of them*: an arm
/// touches only window state, the platform print entry, or the pipeline the
/// app already runs.
fn dispatch_menu_action(app: &tauri::AppHandle, action: MenuAction, marks: &SkinMarks) {
    match action {
        // W3 / DS-006, unchanged: the dialog stays Rust-side.
        MenuAction::Open => open_file_dialog(app),
        // W12 step 6 / W16 step 2: the platform print dialog opens (wry
        // implements `print` per backend — webview2 / webkitgtk / wkwebview);
        // Cancel changes nothing.
        MenuAction::Print => match app.get_webview_window("main") {
            Some(window) => {
                if let Err(error) = window.print() {
                    eprintln!("shell: File→Print failed: {error}");
                }
            }
            None => eprintln!("shell: File→Print skipped: no main window"),
        },
        // W12 step 7: the shell runs the SAME state-derived refresh arm the
        // bridge's `Refresh` message feeds (W4 step 5) — the value is built
        // here and never emitted, so nothing crosses (FR-021: "with no
        // crossing at all"); the answer travels out on the existing `Render`.
        MenuAction::Reload => handle_webview_message(app, WebviewToShell::Refresh),
        // W12 step 3: mark first, then pin — one selection, two shell-side
        // effects, zero crossing.
        MenuAction::Skin(skin) => {
            marks.apply(skin);
            pin_theme(app, skin);
        }
    }
}

/// File → Open… with the Ctrl+O / Cmd+O accelerator (design C3 dialog
/// paragraph, DS-006): the dialog trigger stays Rust-side, so opening a file
/// adds **no** crossing message — the set stays architecture's four. Its
/// declared accelerator is untouched (T-023's record; DS-014's closing note).
fn open_file_dialog(app: &tauri::AppHandle) {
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

/// The menu bar (W1 step 3 / W12 step 1 — grown from T-005's open-only
/// build, which design cites as the id-routing pattern): `File` = Open… +
/// Print… + Reload, `View` = FR-014's exactly three skins as check items with
/// `System` marked at build (W12 step 8 — launch is always system). **No
/// accelerators on the new items** (W12 step 1): T-023's record stands and no
/// menu feature depends on one — chords belong to the frontend lanes
/// (W14/W16), not to this menu.
///
/// Print and Reload still **show** their chords: FR-017's menu-label rule
/// (O22's visibility demand, T-036) puts the route in the entry's label as
/// TEXT — `Print…` TAB `Ctrl+P` and `Reload` TAB `Ctrl+R`, the very tab
/// column muda itself writes for a native accelerator (`{text}\t{accelerator}`,
/// so the chord lands right-aligned in Open…'s own accelerator column) — while
/// the accelerator argument stays `None::<&str>`: "The text is a label, never
/// an accelerator: T-023's measured finding stands". Open…'s accelerator
/// object is untouched — its fate rides T-034's design proposal.
fn build_open_menu(app: &tauri::App) -> tauri::Result<()> {
    let open_item = MenuItem::with_id(app, "open", "Open…", true, Some("CmdOrCtrl+O"))?;
    let print_item = MenuItem::with_id(app, "print", "Print…\tCtrl+P", true, None::<&str>)?;
    let reload_item = MenuItem::with_id(app, "reload", "Reload\tCtrl+R", true, None::<&str>)?;
    let file_menu =
        Submenu::with_items(app, "File", true, &[&open_item, &print_item, &reload_item])?;

    let marks = SkinMarks::build(app)?;
    let view_menu = Submenu::with_items(
        app,
        "View",
        true,
        &[&marks.dark, &marks.bright, &marks.system],
    )?;

    app.set_menu(Menu::with_items(app, &[&file_menu, &view_menu])?)?;
    app.on_menu_event(move |app, event| {
        let id: &str = event.id().as_ref();
        match menu_action(id) {
            Some(action) => dispatch_menu_action(app, action, &marks),
            // Unknown id: ignored (design's split-table row) and logged —
            // every non-success outcome is logged where it happens.
            None => eprintln!("shell: menu event with unknown id ignored: {id}"),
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

    /// W12 step 8 / W9 step 1 headless half: every launch starts in **system**
    /// because nothing pins a theme at startup — `tauri.conf.json` carries no
    /// `theme` key anywhere (top level, `app` or window entries), and
    /// `set_theme` is runtime window state that is never written (SW-007).
    /// This is the relaunch leg of AC-019/AC-022 that headless evidence *can*
    /// show: the first derived skin on the next run comes from the OS
    /// preference alone.
    #[test]
    fn relaunch_starts_in_system_no_theme_key_in_config() {
        fn carries_key(value: &Value, key: &str) -> bool {
            match value {
                Value::Object(map) => {
                    map.contains_key(key) || map.values().any(|v| carries_key(v, key))
                }
                Value::Array(items) => items.iter().any(|v| carries_key(v, key)),
                _ => false,
            }
        }
        let config = read_json_config("tauri.conf.json");
        assert!(
            !carries_key(&config, "theme"),
            "W12 step 8: tauri.conf.json must carry no `theme` key — launch is always \
             system (no configured pin survives into a run)",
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

// DS-014/W12's command-4 lane (design's split table: "menu dispatch routing",
// "menu-selection state → set_theme argument mapping", plus the AC-022 source
// pins). All of it is pure or file-reading — nothing here builds a Tauri app,
// opens a window or drives a menu: the live item-dispatch leg and the theme
// chain's macOS/Linux propagation are owner-run (design's Open questions #2
// and W12 step 2 → AC-022 at T-020), never executed from this lane.
#[cfg(test)]
mod menu_dispatch {
    use super::{exclusive_marks, marked_at_launch, menu_action, MenuAction, Skin, Theme};

    fn read_repo_file(relative: &str) -> String {
        let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join(relative);
        std::fs::read_to_string(&path)
            .unwrap_or_else(|e| panic!("cannot read {}: {e}", path.display()))
    }

    /// This file's source **before the first `#[cfg(test)]`** — the code the
    /// app actually runs. Slicing there is what keeps the source pins below
    /// non-self-satisfying: no string a test quotes can satisfy them, because
    /// the test module itself is outside the slice.
    fn menu_source_without_tests() -> String {
        let source = read_repo_file("src/main.rs");
        let tests_at = source
            .find("#[cfg(test)]")
            .unwrap_or_else(|| panic!("main.rs: expected a `#[cfg(test)]` module"));
        source[..tests_at].to_string()
    }

    /// Design's split-table row (W12/DS-014): "each id routes to exactly one
    /// action … no path and no payload crosses for any of them". One id, one
    /// action — the ids are distinct and the `Skin` carry is pinned by id.
    #[test]
    fn every_menu_id_routes_to_exactly_one_action() {
        assert_eq!(menu_action("open"), Some(MenuAction::Open));
        assert_eq!(menu_action("print"), Some(MenuAction::Print));
        assert_eq!(menu_action("reload"), Some(MenuAction::Reload));
        assert_eq!(menu_action("skin-dark"), Some(MenuAction::Skin(Skin::Dark)));
        assert_eq!(
            menu_action("skin-bright"),
            Some(MenuAction::Skin(Skin::Bright))
        );
        assert_eq!(
            menu_action("skin-system"),
            Some(MenuAction::Skin(Skin::System))
        );

        let mut ids: Vec<&str> = Skin::ALL.iter().map(|skin| skin.id()).collect();
        let distinct = ids.len();
        ids.sort_unstable();
        ids.dedup();
        assert_eq!(
            ids.len(),
            distinct,
            "every skin dispatches under its own id"
        );
    }

    /// The same row's "an unknown id is ignored" cell: ids this app never
    /// built (including look-alikes) reach no handler.
    #[test]
    fn unknown_menu_id_is_ignored() {
        assert_eq!(menu_action(""), None);
        assert_eq!(menu_action("view"), None);
        assert_eq!(menu_action("skin-purple"), None);
        assert_eq!(menu_action("print…"), None);
    }

    /// AC3's pinnable mapping — the menu selection to the `set_theme`
    /// argument (W12 step 3): dark → `Theme::Dark`, bright → `Theme::Light`,
    /// system → `None` (= follow the OS; the Linux handler's own wording).
    /// The requirement's three labels ride the same vocabulary.
    #[test]
    fn skin_selection_maps_to_the_set_theme_argument() {
        assert_eq!(Skin::Dark.theme_pin(), Some(Theme::Dark));
        assert_eq!(Skin::Bright.theme_pin(), Some(Theme::Light));
        assert_eq!(Skin::System.theme_pin(), None);
        assert_eq!(
            Skin::ALL.map(|skin| skin.label()),
            ["Dark", "Bright", "System"],
            "FR-014: exactly these three labels, in this order",
        );
    }

    /// W12 step 3's mark state machine: exactly the chosen entry reads
    /// checked (this Tauri ships no radio type — the handler keeps the three
    /// exclusive itself), for every one of the three possible choices.
    #[test]
    fn selection_marks_stay_exclusive() {
        for chosen in Skin::ALL {
            let marked: Vec<Skin> = exclusive_marks(chosen)
                .into_iter()
                .filter(|(_, checked)| *checked)
                .map(|(skin, _)| skin)
                .collect();
            assert_eq!(
                marked,
                vec![chosen],
                "{chosen:?}: exactly the chosen entry is marked, the other two are not",
            );
        }
    }

    /// W12 step 8's build-time mark: System, and only System, starts marked —
    /// launch is always system (no conf `theme` key, nothing persists).
    #[test]
    fn launch_marks_system_only() {
        assert!(marked_at_launch(Skin::System));
        assert!(!marked_at_launch(Skin::Dark));
        assert!(!marked_at_launch(Skin::Bright));
    }

    /// AC-022's headless source pin, markup half (design's split table:
    /// "frontend/index.html carries no `id="mv-skins"` row"): the selector of
    /// record moved into the native View menu — the button row and its data
    /// hooks are gone from the markup.
    #[test]
    fn index_html_carries_no_skin_button_row() {
        let markup = read_repo_file("../frontend/index.html");
        assert!(
            !markup.contains("id=\"mv-skins\""),
            "AC-022/FR-017: the #mv-skins row left index.html — the View menu is the selector",
        );
        assert!(
            !markup.contains("data-mv-skin"),
            "AC-022/FR-017: no skin control hooks remain in the markup",
        );
    }

    /// AC-022's headless source pin, menu half: the menu-building source (the
    /// part of `main.rs` above the test modules) declares the `File` entries
    /// and the `View` submenu's three skin entries — one `check_item` per
    /// FR-014 skin, all three built from the pinned `Skin` vocabulary. The
    /// two File label literals carry their chords since T-036 (FR-017's
    /// menu-label rule — `"Print…\tCtrl+P"` / `"Reload\tCtrl+R"`); everything
    /// else in this pin is T-026's unchanged.
    #[test]
    fn menu_source_declares_the_file_and_view_entries() {
        let source = menu_source_without_tests();
        for literal in [
            "\"File\"",
            "\"Open…\"",
            "\"Print…\\tCtrl+P\"",
            "\"Reload\\tCtrl+R\"",
            "\"View\"",
        ] {
            assert!(
                source.contains(literal),
                "W12 step 1: the menu source must declare the {literal} entry",
            );
        }
        for skin in ["Dark", "Bright", "System"] {
            let declared = format!("check_item(app, Skin::{skin})");
            assert!(
                source.contains(&declared),
                "W12 step 1: the View submenu must declare its {skin} entry ({declared})",
            );
        }
        assert!(
            source.contains("window.set_theme("),
            "DS-013/DS-014: the skin arm pins the theme with a Rust-side `set_theme` \
             call — a plain method invocation needs no capability, so the floor stays \
             exactly its two entries",
        );
    }
}

// T-035's gate-command-4 lane: the DROP LISTENER STRUCTURE — the same
// source-pin discipline T-026 used for the menu (`menu_dispatch` above) and
// AC-022 used for the markup. T-032's delivery measurement (kind switch →
// synthesized window event → `window_event_listeners`, disjoint from
// `webview_event_listeners`) is a fact about *tauri*'s source we cannot pin
// from here, but OUR half of it — which builder arm exists and where the
// dropped paths go — is this file's own text, so it is pinned: the window
// channel must exist and must reach `run_drop`, and the judged second arm
// must keep doing the same for the child/unstable configuration. Live
// behaviour (a real OS drag) has no headless home — no test opens a window —
// so it stays the owner-run leg, as on T-026/T-032.
#[cfg(test)]
mod drop_listener {
    fn read_main_source() -> String {
        let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("src/main.rs");
        std::fs::read_to_string(&path)
            .unwrap_or_else(|e| panic!("cannot read {}: {e}", path.display()))
    }

    /// `main.rs`'s source **before the first `#[cfg(test)]`** — the builder
    /// code the app actually runs. Same non-self-satisfying slice
    /// `menu_dispatch` uses: no string quoted below can come from the test
    /// modules themselves.
    fn builder_source() -> String {
        let source = read_main_source();
        let tests_at = source
            .find("#[cfg(test)]")
            .unwrap_or_else(|| panic!("main.rs: expected a `#[cfg(test)]` module"));
        source[..tests_at].to_string()
    }

    /// One builder arm's body: from its call marker to the marker that ends
    /// it (the next builder arm, or `.run(` for the last one) — so an
    /// assertion cannot be satisfied by the *other* arm's text or by the
    /// routing comments above.
    fn arm_body<'a>(source: &'a str, start_marker: &str, end_marker: &str) -> &'a str {
        let start = source
            .find(start_marker)
            .unwrap_or_else(|| panic!("main.rs: expected the builder arm `{start_marker}`"));
        let end = source[start + start_marker.len()..]
            .find(end_marker)
            .map(|offset| start + start_marker.len() + offset)
            .unwrap_or_else(|| panic!("main.rs: expected `{end_marker}` after `{start_marker}`"));
        &source[start..end]
    }

    /// AC1's window-channel pin — THE MOVE: the `Builder::on_window_event`
    /// arm exists (tauri posts a `WindowContent` drop as a synthesized
    /// `WindowEvent::DragDrop` into `window_event_listeners`), matches that
    /// event, and routes the dropped paths into the one intake chain
    /// (`run_drop`), with T-032's gesture tracing kept beside it.
    #[test]
    fn window_channel_arm_consumes_the_drop_and_runs_the_chain() {
        let source = builder_source();
        let arm = arm_body(
            &source,
            ".on_window_event(|",
            ".run(tauri::generate_context!())",
        );
        assert!(
            arm.contains("tauri::WindowEvent::DragDrop"),
            "T-035: the window-channel arm must match `WindowEvent::DragDrop` — the \
             set the runtime posts the drop to on this build",
        );
        assert!(
            arm.contains("run_drop(window.app_handle(), paths.clone())"),
            "T-035: the window-channel arm must route the dropped paths into `run_drop` \
             — the consumer lives on the channel that actually delivers",
        );
        assert!(
            arm.contains("trace_drag(\"on_window_event\""),
            "T-035: the gesture trace stays beside the consumption (T-032's \
             instrumentation kept as permanent logging)",
        );
    }

    /// AC1's judged second arm — BOTH ARMS: `Builder::on_webview_event` is
    /// kept as the consumer for the child/unstable configuration (where it
    /// is the only arm that can fire). The kind switch routes one gesture to
    /// exactly one of the two disjoint sets, so keeping it cannot double-run
    /// the chain, and dropping it would leave that configuration with no
    /// consumer at all.
    #[test]
    fn webview_channel_arm_keeps_the_consumer_for_child_webviews() {
        let source = builder_source();
        let arm = arm_body(&source, ".on_webview_event(|", ".on_window_event(|");
        assert!(
            arm.contains("tauri::WebviewEvent::DragDrop"),
            "T-035: the webview-channel arm stays — a child webview delivers its drop \
             as a `WebviewEvent`",
        );
        assert!(
            arm.contains("run_drop(webview.app_handle(), paths.clone())"),
            "T-035: the webview-channel arm must keep routing into `run_drop`",
        );
        assert!(
            arm.contains("trace_drag(\"on_webview_event\""),
            "T-035: the webview arm keeps its gesture trace line",
        );
    }

    /// AC1's contract guard: the move is wiring inside `main.rs`'s builder
    /// calls — no contract, capability or floor line moved with it. The four
    /// crossing messages are pinned where they are declared (command 4's
    /// ipc-contract lane); what is pinned here is that no fifth `emit`/`invoke`
    /// route appeared in the drop path: both arms reach `run_drop`, and
    /// `run_drop` is the module that already owned the chain.
    #[test]
    fn drop_arms_add_no_new_crossing_route() {
        let source = builder_source();
        for (start, end) in [
            (".on_window_event(|", ".run(tauri::generate_context!())"),
            (".on_webview_event(|", ".on_window_event(|"),
        ] {
            let arm = arm_body(&source, start, end);
            assert!(
                !arm.contains("emit_to(") && !arm.contains(".emit("),
                "T-035/AD-009: a drop arm must not reach the frontend — the drop \
                 re-enters `run_drop` only (contract stays FOUR)",
            );
        }
    }
}

// T-036's pin lane — FR-017's menu-label rule (O22's visibility demand):
// a File entry whose feature has a keyboard route DISPLAYS that route in its
// label, as TEXT. Both halves are pinned together: the chord text sits in the
// Print/Reload labels AND their accelerator argument stays `None::<&str>` —
// "The text is a label, never an accelerator: T-023's measured finding
// stands" — so this pin fails both when a chord text leaves a label and when
// someone converts a label into an accelerator object. Same non-self-
// satisfying slice T-026 (`menu_dispatch`) and T-035 (`drop_listener`) use:
// the assertions read only the builder code above the first `#[cfg(test)]`.
#[cfg(test)]
mod menu_labels {
    fn read_main_source() -> String {
        let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("src/main.rs");
        std::fs::read_to_string(&path)
            .unwrap_or_else(|e| panic!("cannot read {}: {e}", path.display()))
    }

    /// `main.rs`'s source **before the first `#[cfg(test)]`** — the menu
    /// construction the app actually runs (the slice the sibling pins use, so
    /// no string quoted below can come from a test module).
    fn builder_source() -> String {
        let source = read_main_source();
        let tests_at = source
            .find("#[cfg(test)]")
            .unwrap_or_else(|| panic!("main.rs: expected a `#[cfg(test)]` module"));
        source[..tests_at].to_string()
    }

    /// One entry's single `MenuItem::with_id(app, "<id>", …)` construction
    /// line — so an assertion cannot be satisfied by another entry's label or
    /// by the routing comments above.
    fn entry_line<'a>(source: &'a str, id: &str) -> &'a str {
        let marker = format!("MenuItem::with_id(app, \"{id}\"");
        let start = source
            .find(&marker)
            .unwrap_or_else(|| panic!("main.rs: expected the menu entry construction `{marker}`"));
        let end = source[start..]
            .find('\n')
            .map_or(source.len(), |offset| start + offset);
        &source[start..end]
    }

    /// FR-017's menu-label rule, both halves in one pin (T-036): the Print
    /// and Reload entries carry their chord IN THE LABEL — `"Print…\tCtrl+P"`
    /// / `"Reload\tCtrl+R"`, the tab column muda itself writes for a native
    /// accelerator, so the chord lands in the same right-aligned column
    /// Open…'s accelerator renders in — and neither entry gains an
    /// accelerator object (`None::<&str>` stays): the label informs, the
    /// frontend chord acts (T-023's measured finding stands). Open… is
    /// asserted unchanged — its accelerator object's fate rides T-034.
    #[test]
    fn file_entry_labels_carry_the_chord_and_no_accelerator_object_is_added() {
        let source = builder_source();
        for (id, label) in [
            ("print", "\"Print…\\tCtrl+P\""),
            ("reload", "\"Reload\\tCtrl+R\""),
        ] {
            let entry = entry_line(&source, id);
            assert!(
                entry.contains(label),
                "T-036/FR-017: the {id} entry's label must carry its chord as TEXT \
                 (expected {label} in: {entry})",
            );
            assert!(
                entry.contains("None::<&str>"),
                "T-036/FR-017: the {id} entry keeps no accelerator object — the text \
                 is a label, never an accelerator (T-023's finding stands; got: {entry})",
            );
        }
        let open = entry_line(&source, "open");
        assert!(
            open.contains("Some(\"CmdOrCtrl+O\")"),
            "T-036: Open…'s pre-existing accelerator object stays untouched — its fate \
             rides T-034 (got: {open})",
        );
    }
}
