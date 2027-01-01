#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

//! MarkdownViewer's shell (architecture component C3): window + lifecycle,
//! argv intake at cold start and on instance-forward, the native File→Open
//! dialog, the FR-015 drag-drop intake (native drop events, Rust-side), the
//! `webview-to-shell` listener and the presentation gate. The
//! pipelines themselves live in [`launch`], [`open`], [`state`] and
//! [`pipeline`]; this file is the wiring Tauri owns.

mod assets;
mod clipboard;
mod launch;
mod links;
mod open;
mod pipeline;
mod settings;
mod state;

use std::path::PathBuf;
use std::sync::Mutex;

use ipc_contract::{DragCommand, FitCommand, LayoutMode, ViewAction, WebviewToShell, ZoomCommand};
use tauri::menu::{CheckMenuItem, Menu, MenuItem, PredefinedMenuItem, Submenu};
use tauri::{Listener, Manager, Theme};
use tauri_plugin_dialog::{DialogExt, FilePath};

use launch::LaunchDecision;
use pipeline::{
    flush_pending_after_page_load, handle_webview_message, run_drop, run_open, WEBVIEW_TO_SHELL,
};
use settings::StoredSettings;
use state::ShellState;

fn main() {
    // T-032's intake trace: one line per process, so the append-only file
    // segments itself into runs (`pipeline::trace` documents the destination
    // and the `MDVIEWER_DROP_TRACE` override / `off` switch).
    pipeline::trace("process start");
    // O38/O39's argv intake — decided BEFORE anything of the app is built.
    // The text commands (help / version / usage error) end THIS process right
    // here with their own output and exit code — a typo never reaches the
    // window — and only the open decision continues into the builder. The
    // single-instance plugin runs later still (it intercepts inside the
    // build, before `Builder::run`), so a second process's `--help` prints
    // from its own terminal instead of being forwarded. O38's resolution
    // happens once, at startup, against THIS process's working directory —
    // the launching shell's: the terminal's directory for
    // `MarkdownViewer foo.md`, the shortcut's "Start in" for a GUI launch.
    let launch_paths = match launch::decide(std::env::args_os()) {
        LaunchDecision::Open(paths) => paths,
        decision => {
            let code =
                launch::text_command(&decision, &mut std::io::stdout(), &mut std::io::stderr())
                    // `None` is the `Open` arm matched above — stand down
                    // defensively rather than start a window nobody asked for.
                    .unwrap_or(launch::EXIT_USAGE);
            std::process::exit(code);
        }
    };
    let document = if launch_paths.is_empty() {
        None // no file argument: the plain window, no document work (W1 step 2)
    } else {
        let cwd = std::env::current_dir().unwrap_or_else(|error| {
            eprintln!(
                "shell: cannot read the working directory ({error}); a relative \
                 argument stays relative and resolves at read time"
            );
            PathBuf::new() // "" joins to a no-op — launch::resolve's logged degradation
        });
        // FR-002's single-document policy runs where the owner can SEE it:
        // the launching shell's stderr carries the ignored-extras line (on the
        // warm leg the second process prints it from its own terminal too —
        // forward_launch applies the same policy again where the document
        // actually opens).
        launch::select_document(launch_paths, &mut std::io::stderr())
            .map(|path| launch::resolve(path, &cwd))
    };
    tauri::Builder::default()
        // FR-011 / AD-003: a second process start is intercepted before any
        // window of its own exists — its argv re-enters the same pipeline on
        // the running instance (W2's warm leg; W1-style empty forward = just
        // focus). O38/O39: the plugin's third callback value is the SECOND
        // process's working directory (lib.rs:41-44), consumed by
        // forward_launch so a relative forward resolves where it was typed.
        .plugin(tauri_plugin_single_instance::init(|app, argv, cwd| {
            forward_launch(app, argv, cwd);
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
        // O44 / FR-041 / AR-6: the document-scoped read-only asset route.
        // The page requests images BY NAME (the document's location never
        // crosses); the handler resolves against the CURRENT document's
        // directory (fail-closed traversal, size-capped) and answers OFF
        // the UI thread through the responder (the freeze discipline: no
        // main-thread I/O, no state lock in the handler - the resolve root
        // is a plain RwLock mirror, the security gate an atomic).
        .register_asynchronous_uri_scheme_protocol("mv-asset", |_ctx, request, responder| {
            assets::handle_asset_request(request, responder);
        })
        .manage(Mutex::new(ShellState::default()))
        .setup(|app| {
            // W17 steps 1–2 — T-038, in the order DS-020's registry-verified
            // startup guarantees (measured at this ticket in the local
            // registry: tauri-2.12.7 `app.rs:2691` builds the config windows,
            // `:2697` runs THIS closure, both from the event loop's `Ready`
            // arm at `:1443` — "before any further event is dispatched, i.e.
            // no frame can paint while setup is still running"). Read the
            // record FIRST, seed the session copies, build both mark sets
            // from it, then apply the stored skin pin — marks and pin land
            // before any frame can paint ("the menu reads true before the
            // owner can look, by construction", W17 step 2), and `set_theme`
            // is a property, not a replayed event, so the page's FIRST
            // media-query evaluation reads the pin (DS-020 startup step 4).
            let stored = settings::view_settings(app.handle());
            settings::seed(&stored); // the session's skin + recents copy (O36 item 11) for the write halves
            build_open_menu(app, &stored)?; // both mark sets from the record
            pipeline::seed_layout(stored.layout); // the first render stamps the stored layout (T-037's hand-off)
            pin_theme(app.handle(), stored.skin); // the stored pin - System included (None = follow the OS)
                                                  // AR-11 / P1 item 3 (FR-048): the stored geometry applies
                                                  // shell-side (clamped to the current monitor) and the session
                                                  // returns LAZY - the tabs land payload-less and the ACTIVE
                                                  // one's path reads next (the daily-driver view; with an argv
                                                  // document that one wins and the session's active stays lazy).
            apply_window_geometry(app.handle(), &stored);
            listen_to_webview(app)?;
            let session_active = restore_session(app.handle(), &stored);
            launch_from_cold_argv(app, document.or(session_active));
            // AR-11 / P1 item 3's ARM gate (the owner's small-window
            // report): geometry saves start only now - the create-time and
            // restore-time events above must never persist.
            GEOMETRY_ARMED.store(true, std::sync::atomic::Ordering::Relaxed);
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
            // FR-017's skin pin, RE-APPLIED at page load (the owner's
            // restart report: the pin applied in setup lands BEFORE the
            // window's first composed frame, and that frame paint can leave
            // the title bar stale). Reads the SESSION copy seeded at setup
            // (never a second disk read of the record, and never stale if a
            // menu selection happened while the page was loading).
            pin_theme(window.app_handle(), settings::current_skin());
        })
        // W11 steps 1–2 (FR-015, architecture AD-009): the native drag-drop
        // gesture arrives shell-side — `dragDropEnabled` stays at its default
        // (the scaffold's config carries no such key, so nothing is flipped),
        // the runtime's native handler consumes the gesture on all three OSes
        // and posts ONE `DragDropEvent` with paths into the Rust side, where
        // `open_path` and the dialog already live (C3 is the one intake
        // owner); the webview never sees a path — relaying one would be a
        // crossing message the contract does not carry (seven since AR-3's
        // grant, T-079). An HTML5 drop cannot arrive either: on Windows the
        // native handler replaces WebView2's, so no frontend listener exists
        // to write (AD-009).
        //
        // **Since O36 (item 24, branch A — DS-027): the `Enter`/`Leave`/`Drop`
        // arms ALSO carry the acknowledgment.** Each arm calls
        // `pipeline::drag_ack` — a view-only `Render` carrying the one-shot
        // `view.drag` (`enter` on Enter, `leave` on Leave, and on Drop so
        // "clears … when the drag … completes" holds even where no `Leave`
        // follows) — through the SAME emit path the menu's one-shot fields
        // ride, so no `.emit(` appears in these arms and the contract stays
        // seven (an envelope FIELD, never a message). `Over` is deliberately
        // NEVER forwarded (row 24: a mouse-move-rate emission would re-arm
        // the envelope continuously for no observable gain — the guarantee
        // is enter/leave, not hover tracking), and the shell's change guard
        // (`ShellState::note_drag`) skips repeated no-change pairs.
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
                match drop {
                    tauri::DragDropEvent::Enter { .. } => {
                        pipeline::drag_ack(webview.app_handle(), DragCommand::Enter, false);
                    }
                    tauri::DragDropEvent::Leave => {
                        pipeline::drag_ack(webview.app_handle(), DragCommand::Leave, false);
                    }
                    tauri::DragDropEvent::Drop { paths, .. } => {
                        // The forced `leave` clears the acknowledgment even
                        // where the platform delivers no `Leave` (row 24).
                        pipeline::drag_ack(webview.app_handle(), DragCommand::Leave, true);
                        run_drop(webview.app_handle(), paths.clone());
                    }
                    // `Over` and any future step: never forwarded (item 24).
                    _ => {}
                }
            }
        })
        // T-035's move: what was T-032's trace-only probe is now THE
        // CONSUMER — `WindowEvent::DragDrop` from the window listener set,
        // the set lib.rs:4186-4212 posts to for a `WindowContent` webview.
        // Every gesture step stays logged beside the consumption (T-032's
        // instrumentation KEPT as permanent logging, disclosed on that
        // ticket: this is the one chain the app cannot exercise headlessly,
        // so the listener trace is where the outcome is recorded). The O36
        // acknowledgment rides this arm the same way it rides the webview one
        // above — identical arms, one event set each.
        .on_window_event(|window, event| {
            if let tauri::WindowEvent::DragDrop(drop) = event {
                pipeline::trace_drag("on_window_event", drop);
                match drop {
                    tauri::DragDropEvent::Enter { .. } => {
                        pipeline::drag_ack(window.app_handle(), DragCommand::Enter, false);
                    }
                    tauri::DragDropEvent::Leave => {
                        pipeline::drag_ack(window.app_handle(), DragCommand::Leave, false);
                    }
                    tauri::DragDropEvent::Drop { paths, .. } => {
                        pipeline::drag_ack(window.app_handle(), DragCommand::Leave, true);
                        run_drop(window.app_handle(), paths.clone());
                    }
                    // `Over` and any future step: never forwarded (item 24).
                    _ => {}
                }
            }
            // DS-026 TRIGGER 1 (W10 step 4a): both fullscreen routes resize
            // the window, so menu visibility re-derives here — the SAME
            // stateless action the menu route applies directly (its body
            // carries the disclosed residual's wording). Equal state ⇒ no-op
            // fixed point, so no event can start a loop; no message crosses.
            if let tauri::WindowEvent::Resized(_) | tauri::WindowEvent::Moved(_) = event {
                sync_menu_bar(window);
                // AR-11 / P1 item 3 (FR-048): the geometry's throttled
                // save - at most one record write per second while the
                // window moves (a drag fires these at event rate).
                save_geometry(window, false);
            }
            // AR-11 / P1 item 3: the close-side FLUSH - the last move
            // before the window goes is never lost to the throttle.
            if let tauri::WindowEvent::CloseRequested { .. } = event {
                save_geometry(window, true);
            }
        })
        .run(tauri::generate_context!())
        .expect("error while running MarkdownViewer");
}

// ---------------------------------------------------------------------------
// W12 — menu dispatch (design DS-014, the O13–O19 **crossing decision**, and
// DS-019/W16's File entries; since O20–O22, DS-020's layout entries too):
// every menu action executes SHELL-SIDE. The View skins route to the
// exclusive check mark plus a Rust-side `Window::set_theme`
// pin — no capability (ACL gates frontend *IPC*; this is a plain method call,
// so DS-013's declined frontend set-theme permission stays declined), no eval
// — while the View's THREE layout entries (FR-019's mode set; two until O26
// widened it) route
// to the exclusive check
// mark plus a **view-only `Render`** (`payload: None` + `view.layout`, W12
// step 3b / DS-020) on the channel the page already listens to: the render
// message's SHAPE widened, its variant count did not; the set's count is
// **seven** since AR-3's grant (T-079: `Back` + `CloseDocument` joined
// AR-1's fifth), and `capabilities/default.json` stays
// exactly its two entries (the view-only render rides `core:default` like
// every other message). File→Print runs `Webview::print()` and File→Reload
// re-runs the existing state-derived refresh arm.
//
// Since O23–O27 (FR-017's grouping + DS-021/DS-022/DS-024) the bar carried
// THREE menus: `File`, `View` (two submenus — `Skins`, `Display`) and `Help`.
// **Since O36 (T-078's rows 4/5/11/12/16/17/18/21/22/23 → DS-027/DS-028)
// it carries FOUR:** the four top-level labels take their mnemonic markers
// (`&File`, `&Edit`, `&View`, `&Help` — muda passes them through verbatim),
// `File` grows **Back / Close / Properties** plus the recent tail, `Edit` is
// the new home of **Find / Select All / Copy** (their `action` values ride
// the render envelope), `View`'s Display submenu gains **Fit Width**, and
// `Help` gains **Keyboard Shortcuts** beside About. The fullscreen entry is a
// plain `MenuItem` reading and toggling the window
// shell-side (`is_fullscreen` → `set_fullscreen`, NO mark — DS-021's ruling),
// the three zoom entries are plain `MenuItem`s emitting DS-022's one-shot
// `view.zoom` step through the one render emit path, `Help → About` shows
// the committed credits in the dialog plugin's native message dialog
// (W18 step 4 / DS-024), and Properties / Keyboard Shortcuts are its two
// DS-028 siblings — each an arm that crosses nothing at all, so the message
// set, the capability floor and the command set are untouched by them.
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

/// FR-019's three layout entries — W12 step 1/3b (DS-020, widened by O26 →
/// DS-023). The vocabulary itself is the contract's [`LayoutMode`] (the wire
/// enum, `infinite`/`a4_portrait`/`a4_landscape`); this file owns only the
/// MENU side of it: which id each entry dispatches under, and the label the
/// owner reads (requirements' own names — "Infinite" / "DIN A4 Portrait" /
/// "DIN A4 Landscape"; O20's original "layout - Infinite or Dina4" ask is
/// the two-entry starting point this set widens).
const LAYOUTS: [LayoutMode; 3] = [
    LayoutMode::Infinite,
    LayoutMode::A4Portrait,
    LayoutMode::A4Landscape,
];

/// The id a layout entry dispatches under (W12 step 2's routing key) — the
/// menu ids requirements' names spell (DS-023 (a)).
fn layout_id(layout: LayoutMode) -> &'static str {
    match layout {
        LayoutMode::Infinite => "layout-infinite",
        LayoutMode::A4Portrait => "layout-a4-portrait",
        LayoutMode::A4Landscape => "layout-a4-landscape",
    }
}

/// The entry text — FR-019's three labels.
fn layout_label(layout: LayoutMode) -> &'static str {
    match layout {
        LayoutMode::Infinite => "Infinite",
        LayoutMode::A4Portrait => "DIN A4 Portrait",
        LayoutMode::A4Landscape => "DIN A4 Landscape",
    }
}

/// W12 step 8 / FR-025's launch mark for the layout set — T-038's flip of
/// T-037's provisional pin. OLD (pre-T-038): "always **Infinite**, because a
/// launch with an empty or absent settings record starts infinite (T-038
/// moves this mark onto the record's stored value)" — the parenthesized move
/// IS this ticket: the mark is the record's stored layout, and the DEFAULT
/// (absent record ⇒ Infinite, W17 step 1) is exactly what keeps the old
/// claim true on a first launch. Launch is now stored-or-system, per FR-025.
fn layout_marked_at_launch(layout: LayoutMode, record: &StoredSettings) -> bool {
    layout == record.layout
}

/// One menu id → the single action it runs — design's split-table row
/// "**menu dispatch routing (W12, DS-014)** … each id routes to exactly one
/// action … an unknown id is ignored". The id vocabulary is fixed: the File
/// ids carry their shell-side effect, the skin ids carry a `Skin`, the
/// layout ids a `LayoutMode`, `fullscreen` the plain window toggle (W12 step
/// 3c / DS-021), the `zoom-*` ids DS-022's one-shot step (W12 step 3d), and
/// `about` the dialog arm (W12 step 3e / DS-024) — and since O36 the
/// **step 3f ids**: `find` / `select-all` / `copy` / `fit-width` ride
/// DS-027's envelope fields, `back` / `close` run the ONE history/close
/// implementations (items 12/23), `properties` / `shortcuts` the two
/// DS-028 dialogs, and `recent-{i}` the session list's i-th entry (bounds-
/// checked in the arm) — and anything this app never built comes back `None`
/// and reaches no handler.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum MenuAction {
    Open,
    Print,
    Reload,
    Skin(Skin),
    Layout(LayoutMode),
    Fullscreen,
    Zoom(ZoomCommand),
    About,
    // O36 (step 3f — items 5/11/12/16/17/18/21/22/23 → DS-027 / DS-028):
    Find,
    SelectAll,
    Copy,
    FitWidth,
    Back,
    /// O47 / FR-045 (AR-8): File > Forward - the mirror history step on the
    /// ACTIVE tab's own forward stack (the chord and the navbar button are
    /// the other two routes; one primitive).
    Forward,
    Close,
    Properties,
    Shortcuts,
    /// O43 / FR-040 — File → Exit: quit the application (the process exits
    /// cleanly, the window closes with it, nothing written — C-003). The
    /// shell's own edge: no message, no capability, no dependency.
    Exit,
    /// O44 / FR-042 — the View menu's security toggle (CHECKED = remote
    /// images BLOCKED; the delivery default, persisted as the sixth
    /// remembered kind).
    BlockRemoteImages,
    /// The recent tail's `recent-{i}` — the i-th SESSION entry (the list's
    /// own index, checked again at dispatch: an out-of-range id is ignored).
    Recent(usize),
}

fn menu_action(id: &str) -> Option<MenuAction> {
    match id {
        "open" => Some(MenuAction::Open),
        "print" => Some(MenuAction::Print),
        "reload" => Some(MenuAction::Reload),
        "fullscreen" => Some(MenuAction::Fullscreen),
        "zoom-in" => Some(MenuAction::Zoom(ZoomCommand::In)),
        "zoom-out" => Some(MenuAction::Zoom(ZoomCommand::Out)),
        "zoom-reset" => Some(MenuAction::Zoom(ZoomCommand::Reset)),
        "about" => Some(MenuAction::About),
        "find" => Some(MenuAction::Find),
        "select-all" => Some(MenuAction::SelectAll),
        "copy" => Some(MenuAction::Copy),
        "fit-width" => Some(MenuAction::FitWidth),
        "back" => Some(MenuAction::Back),
        "forward" => Some(MenuAction::Forward),
        "close" => Some(MenuAction::Close),
        "properties" => Some(MenuAction::Properties),
        "shortcuts" => Some(MenuAction::Shortcuts),
        "exit" => Some(MenuAction::Exit),
        "block-remote-images" => Some(MenuAction::BlockRemoteImages),
        id => Skin::ALL
            .into_iter()
            .find(|skin| skin.id() == id)
            .map(MenuAction::Skin)
            .or_else(|| {
                LAYOUTS
                    .into_iter()
                    .find(|layout| layout_id(*layout) == id)
                    .map(MenuAction::Layout)
            })
            .or_else(|| recent_index(id).map(MenuAction::Recent)),
    }
}

/// The recent tail's id shape: `recent-{i}` with a decimal index (row 11).
/// Anything else — `recent-`, `recent-x`, a look-alike — is `None` and
/// reaches no handler (the unknown-id rule), while an index PAST the session
/// list is caught bounds-checked in the dispatch arm (an unknown id is
/// ignored there too, the same rule one step later).
fn recent_index(id: &str) -> Option<usize> {
    id.strip_prefix("recent-")?.parse().ok()
}

/// W12 step 3's selection-mark state machine (pure): this Tauri ships no
/// radio type, so the handler keeps the three checks exclusive itself —
/// exactly the chosen skin reads checked, the other two read unchecked, so
/// the menu always reads true about the current skin.
fn exclusive_marks(chosen: Skin) -> [(Skin, bool); 3] {
    Skin::ALL.map(|skin| (skin, skin == chosen))
}

/// W12 step 1/3b's layout half (FR-019 → DS-023): the same rule over the
/// THREE layout entries — each set exclusive WITHIN ITSELF (the skins and
/// the layouts are two independent sets of six entries in total), so the
/// View menu always reads true about the current layout too.
fn exclusive_layout_marks(chosen: LayoutMode) -> [(LayoutMode, bool); 3] {
    LAYOUTS.map(|layout| (layout, layout == chosen))
}

/// W12 step 8: which skin entry the View menu marks at build — T-038's flip
/// of T-026's pin. OLD (pre-T-038): `matches!(skin, Skin::System)` under the
/// doc "because launch is always system: `tauri.conf.json` carries no `theme`
/// key [measured] and `set_theme` is runtime window state, never written
/// (SW-007), so the first run of every session starts in system". NEW
/// (FR-025/DS-020): the mark is **the record's stored skin** — launch is
/// stored-or-system ("restored when remembered, system when not",
/// requirements' restatement of FR-014's old clause) — and the no-conf-theme
/// half of the old claim stands untouched (W17 step 2: `set_theme` stays
/// runtime window state, never a config key; `tauri.conf.json` still carries
/// no `theme` key, which command 4's config pin keeps asserting). An absent
/// record reads [`settings::StoredSettings::LAUNCH_DEFAULT`] (System), so the
/// old behavior survives exactly as the DEFAULT, not as the rule.
fn marked_at_launch(skin: Skin, record: &StoredSettings) -> bool {
    skin == record.skin
}

/// One `CheckMenuItem`, built the way W12 step 1 specifies: `with_id`, no
/// accelerator (T-023's both-sub-causes record stands and no menu feature
/// depends on one — the shortcut route is the frontend-chord class), the
/// entry enabled, and the launch mark from [`marked_at_launch`] — since
/// T-038 the RECORD's skin, so a stored launch opens marked on the stored
/// entry (W17 step 2: "the menu is built with both mark sets from the
/// record").
fn check_item(
    app: &tauri::App,
    skin: Skin,
    record: &StoredSettings,
) -> tauri::Result<CheckMenuItem<tauri::Wry>> {
    CheckMenuItem::with_id(
        app,
        skin.id(),
        skin.label(),
        true,
        marked_at_launch(skin, record),
        None::<&str>,
    )
}

/// FR-019's layout twin of [`check_item`] — the same construction W12 step 1
/// prescribes for the three View layout entries: id from [`layout_id`], label
/// from [`layout_label`], no accelerator (no layout selection has a keyboard
/// route — FR-017's rule is conditional on one existing), and the launch mark
/// from [`layout_marked_at_launch`] — since T-038 the record's stored layout
/// (an absent record reads Infinite, FR-025's launch default).
fn layout_check_item(
    app: &tauri::App,
    layout: LayoutMode,
    record: &StoredSettings,
) -> tauri::Result<CheckMenuItem<tauri::Wry>> {
    CheckMenuItem::with_id(
        app,
        layout_id(layout),
        layout_label(layout),
        true,
        layout_marked_at_launch(layout, record),
        None::<&str>,
    )
}

/// W12 steps 1/3/8: the `Skins` submenu's three skin check items. The **mark**
/// is
/// the choice's record — shell-side state; the frontend keeps no session
/// skin of its own (DS-012 amended by DS-014).
struct SkinMarks {
    dark: CheckMenuItem<tauri::Wry>,
    bright: CheckMenuItem<tauri::Wry>,
    system: CheckMenuItem<tauri::Wry>,
}

impl SkinMarks {
    fn build(app: &tauri::App, record: &StoredSettings) -> tauri::Result<Self> {
        Ok(Self {
            dark: check_item(app, Skin::Dark, record)?,
            bright: check_item(app, Skin::Bright, record)?,
            system: check_item(app, Skin::System, record)?,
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

/// W12 step 1 (FR-019 → DS-023): the `Display` submenu's THREE layout check
/// items — **Infinite / DIN A4 Portrait / DIN A4 Landscape**, requirements'
/// O26 mode set — with the launch mark from
/// [`layout_marked_at_launch`] (the record's stored layout since T-038;
/// Infinite on a first launch, FR-025). The mark
/// is again the choice's record shell-side: the page keeps no layout store
/// (DS-020's single-writer rule), it applies whatever `view.layout` the shell
/// sends.
struct LayoutMarks {
    infinite: CheckMenuItem<tauri::Wry>,
    a4_portrait: CheckMenuItem<tauri::Wry>,
    a4_landscape: CheckMenuItem<tauri::Wry>,
}

impl LayoutMarks {
    fn build(app: &tauri::App, record: &StoredSettings) -> tauri::Result<Self> {
        Ok(Self {
            infinite: layout_check_item(app, LayoutMode::Infinite, record)?,
            a4_portrait: layout_check_item(app, LayoutMode::A4Portrait, record)?,
            a4_landscape: layout_check_item(app, LayoutMode::A4Landscape, record)?,
        })
    }

    fn item(&self, layout: LayoutMode) -> &CheckMenuItem<tauri::Wry> {
        match layout {
            LayoutMode::Infinite => &self.infinite,
            LayoutMode::A4Portrait => &self.a4_portrait,
            LayoutMode::A4Landscape => &self.a4_landscape,
        }
    }

    /// W12 step 3b's first half: the same exclusive mark over the three layout
    /// entries — a mark that cannot be set is logged where it happens, so a
    /// broken menu never silently reads wrong about the current layout.
    fn apply(&self, chosen: LayoutMode) {
        for (layout, checked) in exclusive_layout_marks(chosen) {
            if let Err(error) = self.item(layout).set_checked(checked) {
                eprintln!(
                    "shell: cannot mark the View menu's {} entry: {error}",
                    layout_label(layout)
                );
            }
        }
    }
}

/// W12 step 1's View submenu as the dispatch handler holds it: SIX check
/// entries in two exclusive sets — three skins (FR-014/FR-017) and three
/// layouts (FR-019) — each set exclusive within itself (no radio type in this
/// Tauri: the handler keeps the checks exclusive), both held shell-side because both
/// marks are shell-side. The grouping into the `Skins` / `Display` submenus
/// (FR-017's O23 pairing) is structure only: this state still holds every
/// mark the View menu reads.
///
/// Since O36 (item 18 → DS-027) it holds a SEVENTH check entry of its own —
/// `Fit Width` — with the one difference the design rules: its mark reads the
/// shell's **session** flag (never the record — FR-035(d) keeps fit width out
/// of the store, so every launch starts off and the mark cannot lie about a
/// previous session). Single commander: only this dispatch arm flips it, so
/// unlike the two exclusive sets it needs no exclusivity rule — just a mark
/// that follows its own flag.
struct ViewMarks {
    skins: SkinMarks,
    layouts: LayoutMarks,
    fit_width: CheckMenuItem<tauri::Wry>,
    /// O44 / FR-042 — the security mark: CHECKED = remote images BLOCKED
    /// (the delivery default). Built from the record (the sixth remembered
    /// kind, FR-025's widening), synced by its own dispatch arm.
    remote_images_item: CheckMenuItem<tauri::Wry>,
}

impl ViewMarks {
    fn build(app: &tauri::App, record: &StoredSettings) -> tauri::Result<Self> {
        Ok(Self {
            skins: SkinMarks::build(app, record)?,
            layouts: LayoutMarks::build(app, record)?,
            // The mark starts FALSE on every launch: the flag is session-only
            // (`pipeline::toggle_fit_width` owns it, nothing persists it) and
            // a session starts with the window-width default (O26's rule -
            // FR-035(a)), so the build mark is off by construction. No
            // accelerator (the entry has no keyboard route - FR-017's rule).
            fit_width: CheckMenuItem::with_id(
                app,
                "fit-width",
                "Fit Width",
                true,
                false,
                None::<&str>,
            )?,
            // O44 / FR-042: the security mark starts from the RECORD
            // (blocked = checked; the choice persists - the sixth
            // remembered kind), so a relaunch cannot silently flip it.
            remote_images_item: CheckMenuItem::with_id(
                app,
                "block-remote-images",
                "Block Remote Images",
                true,
                !record.remote_images,
                None::<&str>,
            )?,
        })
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
    // ONE `set_theme` to the target, never `None` first: `set_theme(None)`
    // immediately followed by `set_theme(Some(...))` writes opposite
    // `DWMWA_USE_IMMERSIVE_DARK_MODE` values microseconds apart with no DWM
    // composition flush between them (DWM coalesces the pair and leaves a
    // stale caption background brush - measured on this reference machine:
    // 5/10 dark restarts painted a pale caption with white text while the
    // attribute read 1) AND queues two `ThemeChanged` events that push two
    // `SetPreferredColorScheme` values into WebView2 (flipping the page's
    // media query twice on every pin, re-theming diagrams twice).
    let target = skin.theme_pin();
    let pinned = window.set_theme(target);
    if let Err(error) = &pinned {
        eprintln!("shell: set_theme({}) failed: {error}", skin.label());
    }
    // Windows caption brush refresh through REAL frame boundaries: write
    // the opposite attribute value, let DWM compose and flush a frame
    // (`DwmFlush` blocks until DWM has consumed the batch - measured ~16 ms
    // per flush, ~32 ms total), then write the target and flush again.
    // Measured 6/6 heal on stuck captions at 0 ms sleep and 8/8 with 80 ms;
    // same-value `DWM20` writes and `RedrawWindow`/`WM_NCPAINT` healed 0/8.
    // Tao's `preferred_theme`/`current_theme` stay at `target` - the value
    // written last IS `target`'s dark flag, so tao and DWM never desync.
    #[cfg(windows)]
    if pinned.is_ok() {
        if let Some(values) = caption_dwm_values(skin) {
            refresh_caption_frame(&window, values);
        }
    }
}

/// The `(opposite, target)` values of `DWMWA_USE_IMMERSIVE_DARK_MODE` (20)
/// that frame-separate a caption brush rebuild: `(0, 1)` for Dark (set
/// light first, then dark), `(1, 0)` for Bright. `System` (`None`) returns
/// `None` - it follows the OS via tao's single `set_theme(None)` rather than
/// being forced through explicit values.
#[cfg(any(windows, test))]
fn caption_dwm_values(skin: Skin) -> Option<(u32, u32)> {
    match skin {
        Skin::Dark => Some((0, 1)),
        Skin::Bright => Some((1, 0)),
        Skin::System => None,
    }
}

/// Public `dwmapi` calls only (no crate dependency, no shell-manifest edge,
/// so D1's crate list is untouched; `hwnd` is the window's live Win32 handle
/// from Tauri). Writes the opposite `DWMWA_USE_IMMERSIVE_DARK_MODE` value
/// with a DWM frame flush between the two writes so DWM cannot coalesce
/// them, ending on `values.1` (the target).
#[cfg(windows)]
fn refresh_caption_frame(window: &tauri::WebviewWindow, values: (u32, u32)) {
    #[link(name = "dwmapi")]
    extern "system" {
        #[link_name = "DwmSetWindowAttribute"]
        fn dwm_set_window_attribute(
            hwnd: *mut std::ffi::c_void,
            attr: u32,
            value: *const u32,
            cb: u32,
        ) -> i32;
        #[link_name = "DwmFlush"]
        fn dwm_flush();
    }
    const DWMWA_USE_IMMERSIVE_DARK_MODE: u32 = 20;
    let Ok(hwnd) = window.hwnd() else {
        eprintln!("shell: caption DWM refresh skipped: window handle unavailable");
        return;
    };
    let raw = hwnd.0 as isize as *mut std::ffi::c_void;
    let cb = std::mem::size_of::<u32>() as u32;
    // SAFETY: `raw` is a live window HWND owned by this process on this
    // thread; `&opposite`/`&target` point to live local `u32`s for `cb` bytes;
    // `DwmFlush` takes no pointers and blocks until DWM consumes the batch.
    unsafe {
        let opposite = values.0;
        if dwm_set_window_attribute(
            raw,
            DWMWA_USE_IMMERSIVE_DARK_MODE,
            &opposite as *const u32,
            cb,
        ) != 0
        {
            eprintln!("shell: caption DWM refresh opposite write failed (0x80070057-family HRESULT non-zero)");
            return;
        }
        dwm_flush();
        let target = values.1;
        if dwm_set_window_attribute(
            raw,
            DWMWA_USE_IMMERSIVE_DARK_MODE,
            &target as *const u32,
            cb,
        ) != 0
        {
            eprintln!("shell: caption DWM refresh target write failed (HRESULT non-zero)");
            return;
        }
        dwm_flush();
    }
}

/// W12 step 2's dispatch: one handler, routed by id (the pattern design cites
/// as `build_open_menu`'s). Design's split-table row, cell by cell — since
/// T-038 with the record write landed in both selection arms: the skin id ⇒
/// mark + **record write** + `set_theme` (W12 step 3), the **layout id ⇒
/// mark + record write + a view-only `Render` with `payload: None`** (W12
/// step 3b / DS-020; the shell's current layout rides the emission from
/// [`pipeline::select_layout`], and the record always carries BOTH keys —
/// the arm composes them from [`pipeline::current_layout`] /
/// [`settings::current_skin`], one session copy per value), print ⇒
/// `Webview::print()`, reload ⇒ the refresh arm, **fullscreen ⇒ the
/// read-then-toggle with NO mark and NO record write (W12 step 3c / DS-021),
/// zoom ⇒ a view-only `Render` carrying DS-022's one-shot step with NO mark
/// and NO record write (W12 step 3d), about ⇒ the native message dialog
/// (W12 step 3e / DS-024 — it crosses nothing)**, an unknown id never reaches
/// here. **No path crosses for any of them and no variant is added** — the
/// render message's shape widened, its count did not.
fn dispatch_menu_action(app: &tauri::AppHandle, action: MenuAction, marks: &ViewMarks) {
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
        // W12 step 3: mark, write-on-select, then pin — one selection, three
        // shell-side effects, zero crossing. The record carries both keys:
        // the layout half comes from the shell's session copy (T-037's
        // single-writer value, seeded from the record at setup).
        MenuAction::Skin(skin) => {
            marks.skins.apply(skin);
            let record = settings::StoredSettings {
                skin,
                layout: pipeline::current_layout(),
                recent: settings::recent(),
                remote_images: settings::remote_images(),
                ..settings::session_side()
            };
            persist_view_settings(app, record);
            pin_theme(app, skin);
        }
        // W12 step 3b (FR-024 → DS-020): mark, write-on-select, then record
        // the choice as the shell's current layout and emit the view-only
        // `Render` — `payload: None` + `view.layout` on the channel the page
        // already listens to. No file read, no parse, no state transition: in
        // `Empty`/`Unreadable` the flip still lands and the document stays
        // exactly as it is. The skin half of the record comes from the
        // session copy `store_view_settings` keeps in step.
        MenuAction::Layout(layout) => {
            marks.layouts.apply(layout);
            let record = settings::StoredSettings {
                skin: settings::current_skin(),
                layout,
                recent: settings::recent(),
                remote_images: settings::remote_images(),
                ..settings::session_side()
            };
            persist_view_settings(app, record);
            pipeline::select_layout(app, layout);
        }
        // W12 step 3c (O24 → DS-021): read-then-toggle, shell-side, PLAIN
        // ACTION — no `set_checked` can exist for this item (it is a
        // `MenuItem`, not a `CheckMenuItem`) and `store_view_settings` is not
        // touched (fullscreen is transient window state — FR-025's fence):
        // "no mark to go stale, no record growth, no message". The chord route
        // and this one drive one and the same toggle, each consulting the
        // authoritative getter immediately before writing.
        MenuAction::Fullscreen => toggle_fullscreen(app),
        // W12 step 3d (O25 → DS-022): the one-shot step the menu asked for —
        // no mark (the scale is never reported shell-side), no record write
        // (the shell owns no zoom), no theme: just the view-only `Render`
        // carrying `view.zoom` beside the record's unchanged layout, through
        // the shell's ONE render emit path.
        MenuAction::Zoom(zoom) => pipeline::menu_zoom(app, zoom),
        // W12 step 3e (O27 → DS-024): the native message dialog — no mark (no
        // state a check could track), no record value, no view-facing message
        // of any kind. The arm crosses nothing at all.
        MenuAction::About => show_about(app),
        // W12 step 3f (T-078's O36 ids → DS-027 / DS-028), each arm cell by
        // cell — none of them adds a variant, a capability or a store key of
        // its own, and none writes the record except through the existing
        // write-on-select above (recents ride `present`'s write-on-change).

        // Items 5/22 → DS-027's `action`: the Edit menu's reach into the
        // page rides the view-only `Render` — envelope out, message back
        // (copy's answer returns on the `WriteClipboard` message that already
        // exists). The values are the wire's own `ViewAction` set, spelled by
        // the contract type — nothing can be invented here (main.rs routes
        // them; `messages.ts` parses the same strings).
        MenuAction::Find => {
            pipeline::menu_view_action(app, pipeline::ViewField::Action(ViewAction::OpenFind))
        }
        MenuAction::SelectAll => {
            pipeline::menu_view_action(app, pipeline::ViewField::Action(ViewAction::SelectAll))
        }
        MenuAction::Copy => {
            pipeline::menu_view_action(app, pipeline::ViewField::Action(ViewAction::Copy))
        }
        // Item 18 → DS-027's `fit_width`: flip the shell's SESSION flag,
        // move this entry's mark to match it (NO record write — FR-035(d)
        // keeps fit width out of the store: a relaunch marks it off), and
        // emit the EXPLICIT on/off command beside the unchanged layout.
        MenuAction::FitWidth => {
            let command = pipeline::toggle_fit_width();
            if let Err(error) = marks.fit_width.set_checked(command == FitCommand::On) {
                eprintln!("shell: cannot mark the View menu's Fit Width entry: {error}");
            }
            pipeline::menu_view_action(app, pipeline::ViewField::FitWidth(command));
        }
        // Item 12 → DS-028 (2): the ONE history step behind the menu entry
        // AND the granted `back` message (a pop shell-side + the open
        // pipeline in Keep mode). Disabled when the history is empty — this
        // arm is the defensive path for a platform dispatching it anyway.
        MenuAction::Back => pipeline::open_back(app),
        // O47 / FR-045 (AR-8): the Forward MIRROR of the same seam - the
        // `Alt+ArrowRight` chord, File→Forward and the navbar's Forward
        // button are ONE implementation, three triggers, on the ACTIVE
        // tab's own forward stack. Disabled when it is empty - this arm is
        // the defensive path for a platform dispatching it anyway.
        MenuAction::Forward => pipeline::open_forward(app),
        // Item 23 → DS-028 (4) + DS-027's `empty` arm: the ONE close step
        // behind File→Close AND the granted `close_document` message (watch
        // released, state → Empty, the empty re-present through the existing
        // message class). Disabled when nothing is presented.
        MenuAction::Close => pipeline::close_document(app),
        // Item 16 → DS-028's dialog clause: `std::fs::metadata` shell-side,
        // native message dialog, NOTHING crosses (the About pattern's sibling).
        MenuAction::Properties => show_properties(app),
        // Item 17 → the same clause over one static constant: no page
        // involvement, no store key, no new number.
        MenuAction::Shortcuts => show_shortcuts(app),
        // O43 / FR-040 — File → Exit: quit the application (DS-033's arm).
        // The shell's own edge: the process exits cleanly with code 0, the
        // window closes with it. AR-11 / P1 item 3 (FR-048) amends the old
        // "nothing is written here": the geometry FLUSHES at exit (the
        // record's key is current when the process leaves) - the record's
        // other writes already happened at their own seams (C-003). No
        // message, no capability, no dependency — and no
        // document state gates it: quitting is not document-gated.
        MenuAction::Exit => {
            if let Some(webview) = app.get_webview_window("main") {
                save_geometry(&webview.as_ref().window(), true);
            }
            app.exit(0)
        }
        // O44 / FR-042 — the View menu's security toggle: the mark's NEW
        // state IS the blocked state (checked = block). The session copy
        // and the record move together (the sixth remembered kind), the
        // fetcher gate follows, and the active view re-presents so the
        // blocked/fetched swap lands without a reload.
        MenuAction::BlockRemoteImages => {
            let blocked = marks
                .remote_images_item
                .is_checked()
                .expect("the security mark's check state is readable");
            settings::set_remote_images(!blocked);
            let record = settings::StoredSettings {
                skin: settings::current_skin(),
                layout: pipeline::current_layout(),
                recent: settings::recent(),
                remote_images: settings::remote_images(),
                ..settings::session_side()
            };
            persist_view_settings(app, record);
            pipeline::represent_active(app);
        }
        // Item 11 → DS-028 (3): the i-th SESSION entry, bounds-checked (an
        // index past the list is ignored and logged — the unknown-id rule),
        // a live entry re-enters `run_open` — FR-001's own pipeline, "no
        // second open path" — so a dead entry lands in FR-006's visible
        // error through exactly that path and STAYS in the list.
        MenuAction::Recent(index) => {
            let recent = settings::recent();
            match recent.get(index) {
                Some(path) => run_open(app, std::path::Path::new(path)),
                None => {
                    eprintln!("shell: menu event with out-of-range recent index ignored: {index}")
                }
            }
        }
    }
}

/// W17 step 4's write-on-select, shared by both menu arms — and design's
/// failure row decides what an `Err` means: "record write fails ⇒ log, the
/// session keeps working with correct marks, the next launch falls back to
/// whatever was last written" (DS-020). So the error is a log line, never a
/// surface: the mark has already moved and the session skin copy is already
/// in step ([`settings::store_view_settings`] updates it before the write is
/// attempted) — only the FILE write can have failed, and only the next
/// launch would ever notice it. No quit hook exists to add (W17 step 5).
fn persist_view_settings(app: &tauri::AppHandle, record: StoredSettings) {
    if let Err(error) = settings::store_view_settings(app, record) {
        eprintln!("shell: cannot store the view settings: {error}");
    }
}

// ---------------------------------------------------------------------------
// AR-11 / P1 item 3 (FR-048) - the window geometry's save side: the
// `Resized`/`Moved` window events capture position + client size + the
// maximized flag into the settings session copy and write the record
// THROTTLED (at most one write per second - a drag fires these at event
// rate); `CloseRequested` and File->Exit FLUSH so the last move before an
// exit is never lost. The write is the record's own compose (every key),
// the same logged motion every selection uses. Shell-side method calls -
// no capability grows (DS-013's set_theme precedent).
// ---------------------------------------------------------------------------

/// The save throttle's last-write clock (epoch millis; 0 = never).
static LAST_GEOMETRY_SAVE_MS: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);

/// The saver's ARM gate (the owner's 2026-12-20 small-window report): the
/// window's create-time events fire BEFORE setup's restore (tauri builds
/// the config windows first), so a save could capture the pre-restore,
/// pre-layout rect - and the 1 s throttle then suppressed the corrected
/// save. The saver arms only AFTER the restore has applied; a late
/// delivered create-event after arming still saves the LIVE (restored)
/// rect, which is correct.
static GEOMETRY_ARMED: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);

/// Capture the window's geometry in PHYSICAL pixels (what the user set -
/// the restore clamps to the current monitor, so a DPI change cannot lose
/// the window) plus the maximized flag.
fn capture_geometry(window: &tauri::Window) -> settings::WindowGeometry {
    let position = window
        .outer_position()
        .unwrap_or(tauri::PhysicalPosition::new(0, 0));
    let size = window
        .inner_size()
        .unwrap_or(tauri::PhysicalSize::new(800, 600));
    settings::WindowGeometry {
        x: position.x,
        y: position.y,
        width: size.width,
        height: size.height,
        maximized: window.is_maximized().unwrap_or(false),
    }
}

/// Save the geometry - throttled (`force` flushes, the exit paths). The
/// session copy moves first (O44's failure-row pattern), then the composed
/// record writes; an `Err` is a log line, never a surface. Pre-restore
/// events never save (the ARM gate) and pre-layout garbage never persists
/// (the size floor: a sub-200x150 rect is window noise, not a choice).
fn save_geometry(window: &tauri::Window, force: bool) {
    if !GEOMETRY_ARMED.load(std::sync::atomic::Ordering::Relaxed) {
        return;
    }
    let geometry = capture_geometry(window);
    if geometry.width < 200 || geometry.height < 150 {
        return; // pre-layout noise: never persist it
    }
    let now_ms = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|elapsed| elapsed.as_millis() as u64)
        .unwrap_or(0);
    let last = LAST_GEOMETRY_SAVE_MS.load(std::sync::atomic::Ordering::Relaxed);
    if !force && now_ms.saturating_sub(last) < 1000 {
        return;
    }
    LAST_GEOMETRY_SAVE_MS.store(now_ms, std::sync::atomic::Ordering::Relaxed);
    settings::set_geometry(geometry);
    let record = settings::StoredSettings {
        skin: settings::current_skin(),
        layout: pipeline::current_layout(),
        recent: settings::recent(),
        remote_images: settings::remote_images(),
        ..settings::session_side()
    };
    if let Err(error) = settings::store_view_settings(window.app_handle(), record) {
        eprintln!("shell: cannot store the window geometry: {error}");
    }
}

/// The restore clamp (P1 item 3): keep the window REACHABLE on the current
/// monitor - an axis keeps at least an 80 px strip of the window inside the
/// monitor's extent. A window larger than the monitor lands with that strip
/// visible (the manual max/min order avoids `clamp`'s panic on a reversed
/// range). Pure: the unit below pins the four interesting shapes.
fn clamp_axis(value: i32, size: u32, min: i32, extent: u32) -> i32 {
    let low = min - size as i32 + 80;
    let high = min + extent as i32 - 80;
    value.max(low).min(high)
}

/// AR-11 / P1 item 3: the stored geometry at launch - applied shell-side
/// (plain method calls; no capability, DS-013's precedent), clamped to the
/// CURRENT monitor so a saved rect from a disconnected monitor can never
/// park the window off-screen. Size first, then position, then the
/// maximized flag (the restore rect survives un-maximizing).
fn apply_window_geometry(app: &tauri::AppHandle, stored: &StoredSettings) {
    let Some(geometry) = stored.geometry else {
        return;
    };
    let Some(webview) = app.get_webview_window("main") else {
        return;
    };
    let window = webview.as_ref().window();
    let monitor = window
        .current_monitor()
        .ok()
        .flatten()
        .map(|monitor| {
            let position = monitor.position();
            let size = monitor.size();
            (position.x, position.y, size.width, size.height)
        })
        .unwrap_or((0, 0, u32::MAX, u32::MAX));
    let (mx, my, mw, mh) = monitor;
    let x = clamp_axis(geometry.x, geometry.width, mx, mw);
    let y = clamp_axis(geometry.y, geometry.height, my, mh);
    // The small-window heal (the owner's report): a stored size below a
    // usable minimum is noise, not a choice - the SIZE is skipped (the
    // config default stands) while the position still applies. This also
    // heals a record corrupted by the pre-restore save class.
    if geometry.width >= 400 && geometry.height >= 300 {
        if let Err(error) =
            window.set_size(tauri::PhysicalSize::new(geometry.width, geometry.height))
        {
            eprintln!("shell: geometry restore set_size failed: {error}");
        }
    } else {
        eprintln!(
            "shell: stored window size {}x{} below the usable minimum - keeping the default",
            geometry.width, geometry.height
        );
    }
    if let Err(error) = window.set_position(tauri::PhysicalPosition::new(x, y)) {
        eprintln!("shell: geometry restore set_position failed: {error}");
    }
    if geometry.maximized {
        if let Err(error) = window.maximize() {
            eprintln!("shell: geometry restore maximize failed: {error}");
        }
    }
}

/// AR-11 / P1 item 3 (FR-048): the session restore at cold start - the
/// tabs return LAZY (payload-less), and the ACTIVE one's path is what the
/// launch reads next: the daily-driver view is the last session's active
/// document; with an argv document the caller prefers that one and this
/// tab stays lazy until visited (the `tab_action` read leg).
fn restore_session(app: &tauri::AppHandle, stored: &StoredSettings) -> Option<PathBuf> {
    if stored.session_tabs.is_empty() {
        return None;
    }
    pipeline::restore_session(app, stored.session_tabs.clone(), stored.session_active)
}

/// DS-026 / W10 step 4a — the fullscreen MENU-BAR sync: a **stateless ACTION
/// with zero stored state**, called from both of DS-026's triggers — the
/// `Resized`/`Moved` window-event arms (the route the chord can have) and, on
/// the menu route, directly after a successful `set_fullscreen` (state-first:
/// tao writes the fullscreen state before any geometry call, so the getter
/// already reads the NEW value when `set_fullscreen` returns — entry and exit
/// alike).
///
/// Derivation, in full: read `is_fullscreen()` then `is_menu_visible()`; a
/// fullscreen window with a visible bar ⇒ `hide_menu()`, a windowed window
/// with a hidden bar ⇒ `show_menu()`, every pair that already matches the mode
/// ⇒ **no-op** — the fixed point, so no event can start a loop (DS-026 (c)).
/// Nothing is stored between calls: T-051's drift half cannot bite because no
/// value persists, and a getter or apply error is logged where it happens and
/// ends the call — W10's error row ("logged, workflow ends; window state
/// unchanged") — with the failure surface a *visible menu bar*, fail-visible
/// to the owner, never a stored value that lies.
///
/// Visibility level, NOT `remove_menu`: `remove_menu` takes the window's menu
/// lock and drops the manager stash entry, disturbing `window()` readers such
/// as the skin theme pin (DS-026 (c)).
///
/// **macOS — no cfg branch here, by design:** tauri's three menu APIs already
/// carry `#[cfg(not(target_os = "macos"))]` bodies, so on macOS `hide_menu` /
/// `show_menu` compile to no-ops and `is_menu_visible()` falls through to a
/// constant `Ok(false)` — the action is inert there (a no-op raises no event,
/// a constant cannot drift), and the bar's fullscreen behavior belongs to
/// AppKit's native fullscreen Space: platform behavior [known] → owner-run /
/// platform note (DS-026 (c), Open-questions flag 5).
///
/// **Disclosed residual (Windows, the monitor-sized edge).** The chord route has no shell entry point, so when a window's outer frame already covers the monitor exactly - on entry, *and* on exit, where the saved placement equals the current rectangle - the bounds step's rectangle equals the window's current one and the shell may receive *neither* `Resized` (Microsoft's change-conditioned `WM_SIZE`; tao's style step passes `SWP_NOSIZE`) *nor* `Moved` (if Windows normalizes `SWP_NOMOVE`). In that case the menu bar stays wrong **on the F11 route only** - visible in fullscreen, hidden after exit - until the next resize or move re-derives it. It is not silent: the state is fail-visible (a bar where the design says none), the owner-run P-corner probe measures the corner on every acceptance round, and closing it for good costs one of DS-021's escalation list (a sixth message, a timer, or a command/capability) - a requirements-round ask, never a quiet implementation choice. (W10's wording, quoted — DS-026 (d).)
fn sync_menu_bar(window: &tauri::Window<tauri::Wry>) {
    let fullscreen = match window.is_fullscreen() {
        Ok(fullscreen) => fullscreen,
        Err(error) => {
            eprintln!("shell: fullscreen menu sync could not read is_fullscreen: {error}");
            return;
        }
    };
    let visible = match window.is_menu_visible() {
        Ok(visible) => visible,
        Err(error) => {
            eprintln!("shell: fullscreen menu sync could not read is_menu_visible: {error}");
            return;
        }
    };
    if fullscreen && visible {
        if let Err(error) = window.hide_menu() {
            eprintln!("shell: fullscreen menu sync could not hide the menu bar: {error}");
        }
    } else if !fullscreen && !visible {
        if let Err(error) = window.show_menu() {
            eprintln!("shell: fullscreen menu sync could not show the menu bar: {error}");
        }
    }
    // The two remaining pairs already match the mode — the fixed point: a
    // repeat call for the same state finds them and no-ops, so a `SetMenu`
    // raised `WM_SIZE` (buffered by tao, dispatched after this handler)
    // derives the same decision and changes nothing.
}

/// W12 step 3c (O24 → DS-021): the fullscreen entry's arm — the SAME
/// read-then-toggle the chord performs (W10 step 2), executed as plain Rust:
/// read `Window::is_fullscreen()` (the authoritative getter), then
/// `Window::set_fullscreen(!current)`. **No `set_checked` call exists for this
/// item** and **no record is written** — the ruling is PLAIN ACTION, because
/// nothing observes a chord-driven fullscreen change (DS-021: "no mark to go
/// stale, no record growth, no message"), so the label cannot lie about state
/// it does not carry. Both routes consult the getter before writing, so
/// neither carries a mirrored boolean. Errors are logged where they happen
/// (design's error row: "logged, workflow ends; window state unchanged").
fn toggle_fullscreen(app: &tauri::AppHandle) {
    let Some(window) = app.get_webview_window("main") else {
        eprintln!("shell: View→Full Screen skipped: no main window");
        return;
    };
    match window.is_fullscreen() {
        Ok(current) => {
            if let Err(error) = window.set_fullscreen(!current) {
                eprintln!("shell: View→Full Screen failed: {error}");
            } else {
                // DS-026 TRIGGER 2 — the direct apply (menu route, both
                // directions): state-first, so the sync's getter already
                // reads the NEW value — and on the monitor-sized edge this
                // is what guarantees the menu route outright. The later
                // `Resized`/`Moved` finds the fixed point and no-ops. The
                // sync takes the `&Window` the event arm hands it — this
                // `WebviewWindow` wraps exactly that window (its own
                // fullscreen/menu calls all delegate to it), so unwrap it
                // once, here.
                sync_menu_bar(&window.as_ref().window());
            }
        }
        Err(error) => eprintln!("shell: View→Full Screen could not read the window state: {error}"),
    }
}

/// The application's name — O36 item 1 (DS-028 (1)): one constant for the
/// title's fallback (`Empty` and `Unreadable` state ⇒ just the app name) and
/// for the config-pin test below, which pins it against `tauri.conf.json`'s
/// window `title` so the two spellings can never drift. Beside [`CREDITS`],
/// both compile-time data.
const APP_TITLE: &str = "MarkdownViewer";

/// The credits `Help → About` shows — W18 step 2's embed: compile-time data,
/// never runtime state (no file read at launch, no path, no packaging
/// resource, no fourth store; C-003's fence untouched — these are dependency
/// names and licenses, never a path and never document content). A missing
/// file fails at compile time — "the honest failure point, before any dialog
/// can lie" (DS-024).
const CREDITS: &str = include_str!("../credits.txt");

/// Help → Keyboard Shortcuts (O36 item 17 → DS-028's dialog clause) — the
/// static text of the About pattern's sibling: no page involvement, no store
/// key, no crossing, no new number. **Every line is `Chord — action`** and
/// the content answers FR-034's TWO binding floors:
///
/// * **completeness** — the whole floor list is here (Ctrl+O, Ctrl+F,
///   F3/Ctrl+G, F11/Ctrl+Cmd+F, Esc, the zoom set + Ctrl+wheel, Ctrl+P,
///   Ctrl+R/F5, the navigation keys) plus the two native fall-through routes
///   FR-017/FR-013(i) require to be named (Ctrl+A / Ctrl+C — listed because
///   they ACT, through the webview's native selection copy, which no
///   frontend handler intercepts);
/// * **truth** - only routes that act IN THIS BUILD. The granted chords
///   (`Alt+←` → Back, `Alt+→` → Forward, `Ctrl+W` → Close document,
///   `Ctrl+Tab`/`Ctrl+Shift+Tab` → tab cycle, `Ctrl+Shift+T` → reopen -
///   AR-3, AR-8, AR-10, arms shipped in the bridge and the surface) join
///   exactly because they now exist: FR-034's rule is "the entry grows
///   when the grants land", and before each landing the same truth floor
///   kept it OUT.
///
/// The wordings are this stage's ("wording and layout are design's");
/// `main.rs`'s dialog pin enumerates the floor lines against this constant.
const SHORTCUTS_HELP: &str = "\
Keyboard shortcuts

Ctrl+O — Open a file
Ctrl+F — Find in document
F3 / Ctrl+G — Find: open / repeat the search
Esc — Close the find bar first, then leave full screen
F11 / Ctrl+Cmd+F — Toggle full screen
Ctrl++ — Zoom in
Ctrl+- — Zoom out
Ctrl+0 — Reset zoom
Ctrl+wheel — Zoom with the mouse wheel
Ctrl+P — Print
Ctrl+R / F5 — Reload the document
Home — Start of the document (first sheet in A4)
End — End of the document (last sheet in A4)
PageUp / PageDown — One step (screenful in Infinite, sheet in A4)
Ctrl+Home / Ctrl+End — Document start / end
Ctrl+A — Select the whole document (the webview's native route)
Ctrl+C — Copy the selection (the webview's native route)
Alt+← — Back to the previously displayed document
Alt+→ — Forward to the next displayed document
Ctrl+Tab / Ctrl+Shift+Tab — Next / previous tab
Ctrl+Shift+T — Reopen the last closed tab
Middle-click / Ctrl+click — Open a link in a new tab
Ctrl+W — Close the document (the window stays open)";

/// W12 step 3e / W18 step 4 (O27 → DS-024): `Help → About` routes to the
/// dialog plugin's **message** dialog — the very plugin File→Open already
/// drives (`DialogExt`), `kind: Info` + `buttons: Ok` by the plugin's own
/// defaults. The async `show` is the sanctioned main-thread form (the
/// plugin's own doc: `blocking_show` "cannot be executed on the main thread
/// as it will freeze your application"), so this arm calls `show`, never
/// `blocking_show`. About is pure display: **no `emit`, no channel write, no
/// record, no mark** — the page is untouched (a presented document stays
/// displayed, `Empty` stays empty), and the **eight**-message set, the
/// two-entry capability floor and the six commands stand unchanged (DS-024's
/// accounting).
fn show_about(app: &tauri::AppHandle) {
    app.dialog()
        .message(CREDITS)
        .title("About MarkdownViewer")
        .show(|_| {});
}

/// File → Open… (design C3 dialog paragraph, DS-006): the dialog trigger
/// stays Rust-side, so the PICK adds **no** crossing message — the path never
/// leaves the shell (C4's no-path rule). Both routes reach this one function:
/// the menu's Open entry, and — since AR-1's grant (T-039) — the
/// `WebviewToShell::OpenDialog` arm the bridge's Ctrl+O/Cmd+O chord emits
/// (FR-001's keyboard route: the request is field-less, so no path crosses
/// and the two-entry capability floor stands). The chord lives in the LABEL
/// as text
/// (`Open…\tCtrl+O`, W12 step 1 / FR-017's menu-label rule); the accelerator
/// argument is `None::<&str>` — T-023's both-sub-causes record is why the old
/// `Some("CmdOrCtrl+O")` retired: it did not dispatch while the page held
/// focus and it double-drew the chord beside any label we add.
fn open_file_dialog(app: &tauri::AppHandle) {
    let app = app.clone();
    app.dialog()
        .file()
        // FR-001, amended by FR-046 (O49): the dialog filters the accepted
        // document set - `*.md`, `*.mmd`, `*.mermaid`. Cancelling it (None)
        // changes nothing (W3 step 2).
        .add_filter("Markdown", &["md", "mmd", "mermaid"])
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

/// File → Properties (O36 item 16 → DS-028's dialog clause): `std::fs::
/// metadata` over the PRESENTED path, shell-side, shown through the
/// About-pattern native message dialog. Read-only (C-003 stands — one
/// metadata call, never a write) and NOTHING crosses (FR-033's path
/// boundary, literally: the shell shows the NAME in a NATIVE dialog, never
/// in a payload). The timestamp is **local time at second precision**,
/// formatted with `jiff` so it matches what the filesystem reports on any
/// machine (DS-028's timezone-aware formatter; `jiff` replaces `chrono` under
/// RUSTSEC-2026-0543 - `jiff` is that advisory's recommended alternative).
///
/// Failures follow the design's error rows, each logged where it happens:
/// no document presented (the menu entry is disabled — this is the
/// defensive path for a platform dispatching it anyway) ⇒ no dialog, no
/// error surface; `fs::metadata` failing (the file vanished underneath) ⇒
/// one log line, no dialog — this design invents no error dialog for an
/// edge no requirement covers; no modified time ⇒ same (the floor is a
/// displayed document's three FACTS — a partial dialog would lie by
/// omission).
/// Formats a `SystemTime` in the given time zone at `%Y-%m-%d %H:%M:%S`
/// (`jiff`, maintained replacement for unmaintained `chrono` per
/// RUSTSEC-2026-0543). Pure conversion so tests pin exact zone math.
fn format_timestamp_in_zone(
    modified: std::time::SystemTime,
    tz: jiff::tz::TimeZone,
) -> Result<String, String> {
    let ts = jiff::Timestamp::try_from(modified).map_err(|error| error.to_string())?;
    Ok(ts
        .to_zoned_datetime(tz)
        .strftime("%Y-%m-%d %H:%M:%S")
        .to_string())
}

/// Local system time formatting at second precision for the Properties dialog.
fn format_local_timestamp(modified: std::time::SystemTime) -> Result<String, String> {
    format_timestamp_in_zone(modified, jiff::tz::TimeZone::system())
}

fn show_properties(app: &tauri::AppHandle) {
    let Some(path) = shell_document_path(app) else {
        eprintln!("shell: Properties requested with no document presented - inert");
        return;
    };
    let name = path
        .file_name()
        .map(|name| name.to_string_lossy().into_owned())
        .unwrap_or_else(|| path.to_string_lossy().into_owned());
    let metadata = match std::fs::metadata(&path) {
        Ok(metadata) => metadata,
        Err(error) => {
            eprintln!("shell: Properties cannot read {}: {error}", path.display());
            return;
        }
    };
    let Some(modified) = metadata.modified().ok() else {
        eprintln!(
            "shell: Properties: no modified time for {} - no dialog opened",
            path.display()
        );
        return;
    };
    let modified = match format_local_timestamp(modified) {
        Ok(text) => text,
        Err(error) => {
            eprintln!("shell: Properties cannot format modified time: {error}");
            return;
        }
    };
    let bytes = metadata.len();
    let kib = bytes as f64 / 1024.0;
    // FR-033's floor, this stage's formatting: the byte count is the primary
    // figure, the KiB figure is beside it (design's own sample shape).
    app.dialog()
        .message(format!(
            "Name:      {name}\nSize:      {bytes} bytes ({kib:.1} KiB)\nModified:  {modified}"
        ))
        .title("Properties")
        .show(|_| {});
}

/// Help → Keyboard Shortcuts (O36 item 17 → DS-028's dialog clause): the
/// same About-pattern dialog over the static [`SHORTCUTS_HELP`] constant —
/// no page involvement, no store key, no crossing, no new number. The async
/// `show` is the sanctioned main-thread form (DS-024's own pin), exactly
/// like [`show_about`].
fn show_shortcuts(app: &tauri::AppHandle) {
    app.dialog()
        .message(SHORTCUTS_HELP)
        .title("Keyboard Shortcuts")
        .show(|_| {});
}

/// The presented document's path for the two dialog arms — the shell's own
/// state behind the one `Mutex` (Properties' metadata source; the dialog
/// itself never crosses, so this lock never leaves the shell).
fn shell_document_path(app: &tauri::AppHandle) -> Option<PathBuf> {
    app.state::<state::SharedShellState>()
        .inner()
        .lock()
        .expect("shell state lock poisoned")
        .current_path()
}

/// O36 (DS-028 (4)) — the File menu's state-bearing entries as the menu
/// holds them, so the presentation seam can re-derive them from state
/// without rebuilding the bar. Menu items are `Send + Sync` handles (tauri's
/// own unsafe impls), so this static is the one place they live; it is
/// filled exactly once, by [`build_open_menu`], before any route can
/// present.
struct FileMenuHandles {
    /// The submenu the recent tail is appended to / removed from.
    file: Submenu<tauri::Wry>,
    /// Item 12: enabled iff the history can step (DS-028 (4)'s inert rule).
    back: MenuItem<tauri::Wry>,
    /// O47 / FR-045 (AR-8): Forward, the mirror entry - enabled iff the
    /// active tab's forward stack can step.
    forward: MenuItem<tauri::Wry>,
    /// Item 23: enabled iff a document is presented.
    close: MenuItem<tauri::Wry>,
    /// Item 16: enabled iff a document is presented.
    properties: MenuItem<tauri::Wry>,
    /// The tail's separator — part of the TAIL (an empty recent list shows
    /// no dangling separator; this judgment is stated: the design draws
    /// "separator + up to ten entries" as one unit).
    tail_separator: Option<PredefinedMenuItem<tauri::Wry>>,
    /// The `recent-{i}` items, in MRU order.
    tail: Vec<MenuItem<tauri::Wry>>,
    /// The session list the tail was last built from — the change detector
    /// so a watcher re-read does not churn the native menu.
    tail_paths: Vec<String>,
}

static FILE_MENU: Mutex<Option<FileMenuHandles>> = Mutex::new(None);

/// DS-028 (4) / row 11's `sync_file_menu` - THE seam's menu half: called
/// from `pipeline::present` right after the title write (and once from
/// [`build_open_menu`] for the build-time state), so the flags and the tail
/// are computed from the SAME state the title describes and can never go
/// stale between calls (the DS-021 desync class cannot bite: every state
/// change here happens inside `present`, shell-side).
///
/// The shell-derived inputs arrive as VALUES (`history_depth`,
/// `presented`) - the caller snapshots them inside `present`'s state
/// section and calls this AFTER the state guard is released, so this
/// function never runs with the state lock held while touching the native
/// menu (the v0.4.0 freeze fix's lock discipline; the setup-time call
/// holds the guard only on the UI thread itself, where it cannot wait).
///
/// Two jobs: the three inert enables (Back / Close / Properties - disabled,
/// never a no-op: "the menu reads true before the owner can click"), and the
/// recent tail - rebuilt ONLY when the session list actually changed, so an
/// ordinary re-read or refresh costs nothing beyond the three enable writes.
fn sync_file_menu(
    app: &tauri::AppHandle,
    back_depth: usize,
    forward_depth: usize,
    presented: bool,
) {
    let mut guard = FILE_MENU.lock().expect("file menu lock poisoned");
    let Some(menu) = guard.as_mut() else {
        // Setup builds the menu before any presentation can run, so this is
        // only reachable if the order above ever regressed — logged, not
        // crashed (the seam stays total).
        eprintln!("shell: menu sync before the menu was built - ignored");
        return;
    };

    // The inert entries: Back steps the history, Close/Properties need a
    // presented document (DS-028 (4) — one rule for all three).
    set_entry_enabled(&menu.back, back_depth > 0, "Back");
    set_entry_enabled(&menu.forward, forward_depth > 0, "Forward");
    set_entry_enabled(&menu.close, presented, "Close");
    set_entry_enabled(&menu.properties, presented, "Properties");

    // The recent tail (item 11): rebuilt from the SESSION list (kept in
    // step with the record by the write-on-change), labels = file names,
    // bounded by `settings::RECENT_CAP`.
    let recent = settings::recent();
    if recent == menu.tail_paths {
        return;
    }
    for item in menu.tail.drain(..) {
        if let Err(error) = menu.file.remove(&item) {
            eprintln!("shell: cannot drop a stale recent menu entry: {error}");
        }
    }
    if let Some(separator) = menu.tail_separator.take() {
        if let Err(error) = menu.file.remove(&separator) {
            eprintln!("shell: cannot drop the stale recent separator: {error}");
        }
    }
    if recent.is_empty() {
        menu.tail_paths = recent;
        return;
    }
    match PredefinedMenuItem::separator(app) {
        Ok(separator) => match menu.file.append(&separator) {
            Ok(()) => menu.tail_separator = Some(separator),
            Err(error) => eprintln!("shell: cannot append the recent separator: {error}"),
        },
        Err(error) => eprintln!("shell: cannot build the recent separator: {error}"),
    }
    for (index, path) in recent.iter().take(settings::RECENT_CAP).enumerate() {
        // The label is the file NAME (the record holds the path; the menu
        // shows the name — NAME out, path stays in the shell).
        let label = std::path::Path::new(path)
            .file_name()
            .map(|name| name.to_string_lossy().into_owned())
            .unwrap_or_else(|| path.clone());
        match MenuItem::with_id(app, format!("recent-{index}"), label, true, None::<&str>) {
            Ok(item) => match menu.file.append(&item) {
                Ok(()) => menu.tail.push(item),
                Err(error) => eprintln!("shell: cannot append recent-{index}: {error}"),
            },
            Err(error) => eprintln!("shell: cannot build recent-{index}: {error}"),
        }
    }
    menu.tail_paths = recent;
}

/// One enable write, logged where it happens (a mark that cannot move is
/// fail-visible, never silent — the DS-028 (4) flags read true or say why
/// they could not).
fn set_entry_enabled(item: &MenuItem<tauri::Wry>, enabled: bool, name: &str) {
    if let Err(error) = item.set_enabled(enabled) {
        eprintln!("shell: cannot enable/disable the File menu's {name} entry: {error}");
    }
}

/// DS-028 (3)'s write-on-change, driven by `pipeline::present`'s seam: the
/// record is composed from the three session copies (skin, layout, recents)
/// and written through the SAME logged motion every selection uses — never a
/// quit hook. Only runs when the insert actually changed the list.
fn persist_recent(app: &tauri::AppHandle) {
    let record = settings::StoredSettings {
        skin: settings::current_skin(),
        layout: pipeline::current_layout(),
        recent: settings::recent(),
        remote_images: settings::remote_images(),
        ..settings::session_side()
    };
    persist_view_settings(app, record);
}

/// The menu bar (W1 step 3 / W12 step 1 - grown from T-005's open-only
/// build, which design cites as the id-routing pattern): **four menus since
/// O36** — `File` (Open… / Print… / Reload, then the state-bearing
/// Back / Close / Properties after a separator; the recent tail is appended
/// by the seam's sync), **`Edit`** (the O36 home: Find / Select All / Copy,
/// items 5/22 → DS-027's `action` field), `View` = **two submenus** per
/// FR-017's O23 grouping — `Skins` (FR-014's exactly three skin checks) and
/// `Display` (FR-024's three layout checks, then the plain fullscreen item,
/// then the three plain zoom items and — since O36 — the Fit Width check,
/// split by two separators) — and `Help` = About (FR-026's placement,
/// DS-024's route) **+ Keyboard Shortcuts** (item 17 → DS-028's dialog
/// clause). That is W12 step 1's drawing as O36 amends it: **eleven leaf
/// entries across the two View submenus** (3 skins + 3 layout + 1
/// fullscreen + 3 zoom + Fit Width) + the File growth + the Edit trio +
/// the `Help` leaves, both mark sets built **from the settings
/// record** (W12 step 1 / W17 step 2: the record read at setup decides which
/// entries start checked — stored-or-system; an absent record marks System +
/// Infinite, FR-025's launch defaults), each set exclusive within itself.
/// **The four top-level labels carry their mnemonic markers** — `&File`,
/// `&Edit`, `&View`, `&Help` (item 4 → FR-017): muda passes the label text
/// through verbatim, so Win32 reads `&` as the underline marker, GTK gets
/// muda's own `&`→`_` conversion and macOS strips it (item 4's registry
/// evidence) — submenus and leaf labels take NO `&` (requirements fixes
/// exactly the top-level set). **No accelerators on any
/// entry** (W12 step 1): T-023's record stands and no menu feature depends on
/// one — chords belong to the frontend lanes (W10/W14/W16), not to this menu.
///
/// All three File entries **show** their chords as LABEL TEXT: FR-017's
/// menu-label rule (O22's visibility demand, T-036) puts the route in the
/// entry's label as TEXT — `Open…` TAB `Ctrl+O`, `Print…` TAB `Ctrl+P` and
/// `Reload` TAB `Ctrl+R`, the very tab column muda itself writes for a native
/// accelerator (`{text}\t{accelerator}`, so the chord lands right-aligned in
/// the accelerator column) — while the accelerator argument stays
/// `None::<&str>`: "The text is a label, never an accelerator: T-023's
/// measured finding stands". Open…'s previously declared `Some("CmdOrCtrl+O")`
/// retired here (W12 step 1 / T-034's design: it did not dispatch while the
/// page held focus, and it double-drew the chord beside a label).
/// **Superseded by O24/O25, same rule applied literally:** the rule binds
/// *any* entry whose feature has a keyboard route, so `Full Screen` carries
/// `F11` and the three zoom entries carry `Ctrl++` / `Ctrl+-` / `Ctrl+0` as
/// label TEXT with no declared accelerator either (the acting route stays the
/// frontend chord), while the skin, layout and About entries carry no chord
/// text at all — none of them has a keyboard route (FR-017's rule is
/// conditional on one existing).
/// **O36's own application of that rule (items 13/21 + AR-3, T-079):** the
/// Back and Close routes EXIST now — the bridge's `Alt+←` / `Ctrl+W` arms
/// ship with the granted sixth/seventh messages — so their labels carry
/// `Alt+←` and `Ctrl+W` as text (FR-017 shows routes that ARE; FR-031's
/// "no chord text WHILE no chord exists" flips with the arm), the Find /
/// Select All / Copy labels carry `Ctrl+F` / `Ctrl+A` / `Ctrl+C`, and
/// Properties / Fit Width / Keyboard Shortcuts / the recent entries carry
/// none — no keyboard route of their own.
fn build_open_menu(app: &tauri::App, record: &StoredSettings) -> tauri::Result<()> {
    let open_item = MenuItem::with_id(app, "open", "Open…\tCtrl+O", true, None::<&str>)?;
    let print_item = MenuItem::with_id(app, "print", "Print…\tCtrl+P", true, None::<&str>)?;
    let reload_item = MenuItem::with_id(app, "reload", "Reload\tCtrl+R", true, None::<&str>)?;
    // O36 items 12/23/16 → DS-028 (4): the three state-bearing entries,
    // built here and ENABLED from state by the sync at the end of this
    // function (one seam — the menu is rebuilt from the state it describes).
    // Their chord text is label-only, exactly like the three above.
    let file_nav_separator = PredefinedMenuItem::separator(app)?;
    let back_item = MenuItem::with_id(app, "back", "Back\tAlt+←", true, None::<&str>)?;
    let close_item = MenuItem::with_id(app, "close", "Close\tCtrl+W", true, None::<&str>)?;
    let forward_item = MenuItem::with_id(app, "forward", "Forward\tAlt+→", true, None::<&str>)?;
    let properties_item = MenuItem::with_id(app, "properties", "Properties", true, None::<&str>)?;
    // O43 / FR-040 (DS-033): File → Exit — the APPLICATION route, behind a
    // separator (quit last, separated), label PLAIN (no chord text —
    // Alt+F4 remains the OS quit chord), always enabled (a quit is not
    // document-gated). The arm is the shell's own edge (DS-033 (b)).
    let file_exit_separator = PredefinedMenuItem::separator(app)?;
    let exit_item = MenuItem::with_id(app, "exit", "Exit", true, None::<&str>)?;
    let file_menu = Submenu::with_items(
        app,
        "&File",
        true,
        &[
            &open_item,
            &print_item,
            &reload_item,
            &file_nav_separator,
            &back_item,
            &forward_item,
            &close_item,
            &properties_item,
            &file_exit_separator,
            &exit_item,
        ],
    )?;

    // O36's Edit home (items 5/22 → DS-027): three plain entries, chord
    // text as labels (FR-017's rule — the routes act in the frontend), no
    // accelerator objects, no marks (nothing here selects state).
    let find_item = MenuItem::with_id(app, "find", "Find\tCtrl+F", true, None::<&str>)?;
    let select_all_item =
        MenuItem::with_id(app, "select-all", "Select All\tCtrl+A", true, None::<&str>)?;
    let copy_item = MenuItem::with_id(app, "copy", "Copy\tCtrl+C", true, None::<&str>)?;
    let edit_menu = Submenu::with_items(
        app,
        "&Edit",
        true,
        &[&find_item, &select_all_item, &copy_item],
    )?;

    let marks = ViewMarks::build(app, record)?;
    let skins_menu = Submenu::with_items(
        app,
        "Skins",
        true,
        &[&marks.skins.dark, &marks.skins.bright, &marks.skins.system],
    )?;

    // W12 step 1's `Display` drawing: three layout checks, the layout | window
    // separator, the plain fullscreen item (DS-021 — a `MenuItem`, so no mark
    // exists to go stale), the window | zoom separator, the three plain
    // zoom items (DS-022 — no mark either: the scale is never reported
    // shell-side), then — since O36 (item 18 → DS-027) — the Fit Width check
    // (its mark reads the shell's session flag; the build mark is off,
    // FR-035(a)/(d)). The separators are muda's predefined items — this Tauri
    // ships no dedicated separator type.
    let layout_window_separator = PredefinedMenuItem::separator(app)?;
    let fullscreen_item =
        MenuItem::with_id(app, "fullscreen", "Full Screen\tF11", true, None::<&str>)?;
    let window_zoom_separator = PredefinedMenuItem::separator(app)?;
    let zoom_in_item = MenuItem::with_id(app, "zoom-in", "Zoom In\tCtrl++", true, None::<&str>)?;
    let zoom_out_item = MenuItem::with_id(app, "zoom-out", "Zoom Out\tCtrl+-", true, None::<&str>)?;
    let zoom_reset_item =
        MenuItem::with_id(app, "zoom-reset", "Reset\tCtrl+0", true, None::<&str>)?;
    let display_menu = Submenu::with_items(
        app,
        "Display",
        true,
        &[
            &marks.layouts.infinite,
            &marks.layouts.a4_portrait,
            &marks.layouts.a4_landscape,
            &layout_window_separator,
            &fullscreen_item,
            &window_zoom_separator,
            &zoom_in_item,
            &zoom_out_item,
            &zoom_reset_item,
            &marks.fit_width,
            &marks.remote_images_item,
        ],
    )?;
    let view_menu = Submenu::with_items(app, "&View", true, &[&skins_menu, &display_menu])?;

    // W12 step 1's third menu (FR-026's placement, O27 → DS-024), grown by
    // O36 item 17: About keeps its bare label (no keyboard route), and
    // Keyboard Shortcuts joins it — also bare (no chord of its own), the
    // static dialog's entry.
    let about_item = MenuItem::with_id(app, "about", "About", true, None::<&str>)?;
    let shortcuts_item =
        MenuItem::with_id(app, "shortcuts", "Keyboard Shortcuts", true, None::<&str>)?;
    let help_menu = Submenu::with_items(app, "&Help", true, &[&about_item, &shortcuts_item])?;

    app.set_menu(Menu::with_items(
        app,
        &[&file_menu, &edit_menu, &view_menu, &help_menu],
    )?)?;

    // The seam's handles (DS-028): filled exactly once, here, before any
    // route can present — then the build-time sync computes the three
    // enables AND the recent tail from the CURRENT state/record, so the menu
    // reads true before the owner can look (W17 step 2's rule carried into
    // the O36 entries).
    FILE_MENU
        .lock()
        .expect("file menu lock poisoned")
        .replace(FileMenuHandles {
            file: file_menu,
            back: back_item,
            forward: forward_item,
            close: close_item,
            properties: properties_item,
            tail_separator: None,
            tail: Vec::new(),
            tail_paths: Vec::new(),
        });
    {
        let shell = app.state::<state::SharedShellState>();
        let guard = shell.inner().lock().expect("shell state lock poisoned");
        sync_file_menu(
            app.handle(),
            guard.back_depth(),
            guard.forward_depth(),
            guard.current_path().is_some(),
        );
    }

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

/// Cold start (W1/W2): the document O38's intake produced at the top of
/// `main` — `launch::decide` + FR-002's first-document policy +
/// `launch::resolve` against the process's working directory, all before the
/// builder runs. `None` means the empty viewer with no document work before
/// the window shows (QA-001 / NFR-PERF-003), unchanged by O38/O39. A path's
/// open runs on its own thread so window show never waits on read or parse
/// (W2 step 3).
fn launch_from_cold_argv(app: &tauri::App, document: Option<PathBuf>) {
    if let Some(path) = document {
        let app_handle = app.handle().clone();
        std::thread::spawn(move || run_open(&app_handle, &path));
    }
}

/// The single-instance forward (W2 warm leg): focus the running window, then
/// re-enter the SAME argv intake — `launch::decide`, FR-002's first-document
/// policy, `launch::resolve` — and the open pipeline: no second window, no
/// dialog (FR-011, AD-003).
///
/// The plugin's argv carries the program name as element 0, exactly like
/// `env::args_os()` (its docs, lib.rs:41-43), so both routes feed the same
/// `launch::decide` unchanged — and its THIRD callback value is the second
/// process's working directory (lib.rs:43-44; sent from that process's own
/// `std::env::current_dir()`, windows.rs:122-125). O38's fix consumes BOTH:
/// a relative `MarkdownViewer bar.md` launched from another directory
/// resolves against THAT directory — the pre-O38 comment stood the other way
/// ("a *relative* forward resolves against this instance's working
/// directory", which is simply the wrong process). The association verb's
/// `"%1"` arrives absolute and passes straight through `launch::resolve`
/// — the association-with-the-app-running case (FR-011/AC-016).
///
/// A text decision cannot arrive here by construction: the second process
/// decides at the top of its own `main` and exits before the plugin ever
/// runs — logged defensively if one ever did.
fn forward_launch(app: &tauri::AppHandle, argv: Vec<String>, cwd: String) {
    if let Some(window) = app.get_webview_window("main") {
        if let Err(error) = window.set_focus() {
            eprintln!("shell: cannot focus the running window: {error}");
        }
    }
    let paths = match launch::decide(argv) {
        LaunchDecision::Open(paths) => paths,
        decision => {
            eprintln!(
                "shell: single-instance forward carried a non-open decision, ignored: {decision:?}"
            );
            return;
        }
    };
    let base = if cwd.is_empty() {
        // The plugin defaults an unreadable forwarding directory to "" — log
        // it and leave a relative path relative (std resolves it against this
        // instance, i.e. exactly the pre-O38 behaviour).
        eprintln!(
            "shell: single-instance forward carried no working directory; a relative \
             argument resolves against this instance"
        );
        PathBuf::new()
    } else {
        PathBuf::from(cwd)
    };
    if let Some(path) = launch::select_document(paths, &mut std::io::stderr()) {
        let path = launch::resolve(path, &base);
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

    /// The app's version is stated in THREE places: `tauri.conf.json`
    /// (which `gen-credits` embeds into credits.txt, i.e. what Help ->
    /// About shows), `package.json` (npm) and the workspace manifest
    /// (Cargo / the binary). They must agree, or About lies - observed
    /// live 2026-11-30: the dialog said v0.1.0 while the release was
    /// v0.4.0.
    #[test]
    fn the_three_version_sources_agree() {
        let tauri = read_json_config("tauri.conf.json");
        let tauri_version = tauri["version"]
            .as_str()
            .expect("tauri.conf.json must state a version");
        let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));
        let package: Value = serde_json::from_str(
            &std::fs::read_to_string(root.join("../package.json"))
                .unwrap_or_else(|e| panic!("cannot read package.json: {e}")),
        )
        .unwrap_or_else(|e| panic!("cannot parse package.json: {e}"));
        let package_version = package["version"]
            .as_str()
            .expect("package.json must state a version");
        assert_eq!(
            tauri_version, package_version,
            "tauri.conf.json (the About dialog's source) and package.json must agree"
        );
        let workspace = std::fs::read_to_string(root.join("../Cargo.toml"))
            .unwrap_or_else(|e| panic!("cannot read Cargo.toml: {e}"));
        let section_at = workspace
            .find("[workspace.package]")
            .expect("the workspace package section exists");
        assert!(
            workspace[section_at..].contains(&format!("version = \"{tauri_version}\"")),
            "the workspace manifest must state version = \"{tauri_version}\" so Cargo, \
             npm and the About dialog tell the same version (tauri.conf: {tauri_version}, \
             package.json: {package_version})",
        );
    }

    /// The CSP's two halves, pinned together (P0 item 4's lesson, the
    /// black-and-white diagrams root cause): Tauri's CSP asset-modification
    /// appends hashes to `style-src`, which INVALIDATES `'unsafe-inline'` per
    /// spec — and mermaid injects its theme CSS *inside* each SVG, so the
    /// diagrams rendered as unstyled black/white blobs. The fix is the
    /// VERBATIM CSP (`dangerousDisableAssetCspModification: true`), which is
    /// safe here because `withGlobalTauri: false` means Tauri injects no
    /// script needing a hash. The second half is the security floor: the
    /// directives themselves stay exactly as P0-2 set them — disabling the
    /// asset modification must never weaken the policy.
    #[test]
    fn the_csp_is_verbatim_and_its_security_directives_stay() {
        let config = read_json_config("tauri.conf.json");
        let security = &config["app"]["security"];
        assert_eq!(
            security.get("dangerousDisableAssetCspModification"),
            Some(&Value::Bool(true)),
            "the CSP must be VERBATIM (no Tauri hash injection): the hashes \
             invalidate 'unsafe-inline', which mermaid's inline SVG styles \
             need (the black-and-white-diagram regression)",
        );
        let csp = security
            .get("csp")
            .and_then(Value::as_str)
            .expect("tauri.conf.json must carry a csp string");
        for directive in [
            "script-src 'self'",
            "object-src 'none'",
            "base-uri 'self'",
            "form-action 'none'",
        ] {
            assert!(
                csp.contains(directive),
                "the security floor must stay in the CSP: {directive} (got: {csp})",
            );
        }
        assert!(
            csp.contains("style-src 'self' 'unsafe-inline'"),
            "style-src keeps 'unsafe-inline' - mermaid's SVG theme CSS is \
             inline (got: {csp})",
        );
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
        // core:default (the event channel the seven messages use — five
        // since AR-1's grant, T-039; seven since AR-3's, T-079 — a message
        // is not a capability, so the O36 envelope widening never touched
        // this file) plus exactly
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

    // O32 cut (T-067): two pins lived in this module and left with the
    // installer they watched — their subjects (`bundle.windows.nsis.*`,
    // `bundle.fileAssociations`) are gone from tauri.conf.json, so each of
    // their assertions now reads Null.
    //   * `nsis_compression_is_pinned_to_zlib_and_associations_stay_intact`
    //     (purpose: O9's compliance handoff — the NSIS compressor pinned to
    //     `zlib`, never the LZMA default whose CPL-1.0 is off the approved
    //     list, beside FR-010's single `.md` association declaration). The
    //     compression half dies with NSIS: no compressor remains to pin. What
    //     still guards the concern is gate command 6, `cargo deny check
    //     licenses bans sources`, which checks every dependency's license
    //     over the whole Cargo tree (deny.toml), and the association
    //     declaration now lives in registration/register.ps1 (FR-010 — the
    //     standalone script, not a bundler input).
    //   * `nsis_uninstall_cleanup_hook_is_wired` (purpose: T-019's
    //     uninstall-cleanup guarantee — nsis-hooks.nsh stays wired into
    //     installer.nsi while `bundle.windows.nsis.installerHooks` names it,
    //     because no other gate command read that wiring; a dropped key or
    //     file would silently resurrect the three post-uninstall residues
    //     T-016's F4 found). It evaporates because O32 rewrote the AC: with
    //     no installer built or installed (FR-010, portable executables)
    //     that NSIS-written association material can never exist, so there
    //     is no wiring left to guard — registration/unregister.ps1 owns the
    //     teardown of what register.ps1 writes.

    /// W12 step 8 / W9 step 1's headless half — T-038 re-cut, old/new in one
    /// place. OLD (pre-T-038) this pin claimed the whole relaunch leg:
    /// "`tauri.conf.json` carries no `theme` key anywhere … This is the
    /// relaunch leg of AC-019/AC-022 that headless evidence *can* show: the
    /// first derived skin on the next run comes from the OS preference
    /// alone" (test name `relaunch_starts_in_system_no_theme_key_in_config`).
    /// PERSISTENCE FLIPS THE CLAIM, NOT THIS FILE'S CONTENT: FR-025 makes
    /// launch = stored-or-system, so "the next run comes from the OS
    /// preference alone" is now only the ABSENT-RECORD case — and the live
    /// relaunch observation (stored skin restored, empty store ⇒ system) is
    /// the OWNER-RUN leg AC-019/AC-022 amended (design's W9 trace:
    /// "relaunch-restores-the-stored-skin (empty store ⇒ system) … AC-019's
    /// amended relaunch leg"). What headless evidence still owns and this
    /// pin still asserts: no CONFIGURED pin can ever exist — the config
    /// carries no `theme` key anywhere (top level, `app` or window entries),
    /// `set_theme` stays runtime window state, and the record is the only
    /// place a launch pin comes from (W17 step 2).
    #[test]
    fn no_theme_key_in_config_the_launch_pin_comes_only_from_the_record() {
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
            "W12 step 8 / W17 step 2: tauri.conf.json must carry no `theme` key — the launch \
             pin comes from the settings record read at setup, never from config (a configured \
             pin can never survive into a run)",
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
    use super::{
        exclusive_layout_marks, exclusive_marks, layout_id, layout_label, layout_marked_at_launch,
        marked_at_launch, menu_action, settings, MenuAction, Skin, Theme, LAYOUTS,
    };
    use ipc_contract::{LayoutMode, ZoomCommand};

    fn read_repo_file(relative: &str) -> String {
        let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join(relative);
        // Line-ending-immune by construction: a fresh clone on Windows
        // checks out CRLF (autocrlf), this repo stores LF - a needle that
        // spans a line must match EITHER tree (the v0.7.0 CI catch).
        std::fs::read_to_string(&path)
            .unwrap_or_else(|e| panic!("cannot read {}: {e}", path.display()))
            .replace("\r\n", "\n")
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

    /// One source region: from `start` (inclusive) to the next occurrence of
    /// `end` (exclusive) — so a structure assertion can only be satisfied by
    /// the declarations BETWEEN the two markers, never by a neighbouring
    /// block that happens to mention the same item.
    fn region<'a>(source: &'a str, start: &str, end: &str) -> &'a str {
        let start_at = source
            .find(start)
            .unwrap_or_else(|| panic!("main.rs: expected `{start}`"));
        let end_at = source[start_at + start.len()..]
            .find(end)
            .map(|offset| start_at + start.len() + offset)
            .unwrap_or_else(|| panic!("main.rs: expected `{end}` after `{start}`"));
        &source[start_at..end_at]
    }

    /// Design's split-table row (W12/DS-014/DS-020/DS-021/DS-022/DS-024):
    /// "each id routes to exactly one action … no path and no payload crosses
    /// for any of them" (the layout arm's view-only `Render` is that row's own
    /// wording — W12 step 3b; fullscreen's plain toggle and zoom's one-shot
    /// step are the O23–O27 rows — W12 steps 3c/3d; `about` reaches the
    /// dialog, W12 step 3e). One id, one action — the ids are distinct and the
    /// `Skin` / `LayoutMode` / `ZoomCommand` carries are pinned by id.
    #[test]
    fn every_menu_id_routes_to_exactly_one_action() {
        assert_eq!(menu_action("open"), Some(MenuAction::Open));
        assert_eq!(menu_action("print"), Some(MenuAction::Print));
        assert_eq!(menu_action("reload"), Some(MenuAction::Reload));
        assert_eq!(menu_action("fullscreen"), Some(MenuAction::Fullscreen));
        assert_eq!(
            menu_action("zoom-in"),
            Some(MenuAction::Zoom(ZoomCommand::In))
        );
        assert_eq!(
            menu_action("zoom-out"),
            Some(MenuAction::Zoom(ZoomCommand::Out))
        );
        assert_eq!(
            menu_action("zoom-reset"),
            Some(MenuAction::Zoom(ZoomCommand::Reset))
        );
        assert_eq!(menu_action("about"), Some(MenuAction::About));
        // O36's step 3f ids (items 5/11/12/16/17/18/22/23) — each maps to
        // exactly one action, `recent-{i}` carries its index.
        assert_eq!(menu_action("find"), Some(MenuAction::Find));
        assert_eq!(menu_action("select-all"), Some(MenuAction::SelectAll));
        assert_eq!(menu_action("copy"), Some(MenuAction::Copy));
        assert_eq!(menu_action("fit-width"), Some(MenuAction::FitWidth));
        assert_eq!(menu_action("back"), Some(MenuAction::Back));
        assert_eq!(menu_action("close"), Some(MenuAction::Close));
        assert_eq!(menu_action("properties"), Some(MenuAction::Properties));
        assert_eq!(menu_action("shortcuts"), Some(MenuAction::Shortcuts));
        // O43 / FR-040: File → Exit — the APPLICATION route, one id, one arm.
        assert_eq!(menu_action("exit"), Some(MenuAction::Exit));
        assert_eq!(menu_action("recent-0"), Some(MenuAction::Recent(0)));
        assert_eq!(menu_action("recent-9"), Some(MenuAction::Recent(9)));
        assert_eq!(menu_action("skin-dark"), Some(MenuAction::Skin(Skin::Dark)));
        assert_eq!(
            menu_action("skin-bright"),
            Some(MenuAction::Skin(Skin::Bright))
        );
        assert_eq!(
            menu_action("skin-system"),
            Some(MenuAction::Skin(Skin::System))
        );
        assert_eq!(
            menu_action("layout-infinite"),
            Some(MenuAction::Layout(LayoutMode::Infinite))
        );
        assert_eq!(
            menu_action("layout-a4-portrait"),
            Some(MenuAction::Layout(LayoutMode::A4Portrait))
        );
        assert_eq!(
            menu_action("layout-a4-landscape"),
            Some(MenuAction::Layout(LayoutMode::A4Landscape))
        );

        let mut ids: Vec<&str> = Skin::ALL
            .iter()
            .map(|skin| skin.id())
            .chain(LAYOUTS.iter().map(|layout| layout_id(*layout)))
            .chain([
                "fullscreen",
                "zoom-in",
                "zoom-out",
                "zoom-reset",
                "about",
                "find",
                "select-all",
                "copy",
                "fit-width",
                "back",
                "close",
                "properties",
                "shortcuts",
                "exit",
                "recent-0",
            ])
            .collect();
        let distinct = ids.len();
        ids.sort_unstable();
        ids.dedup();
        assert_eq!(
            ids.len(),
            distinct,
            "every skin, layout, fullscreen, zoom, about, O36 and recent entry \
             dispatches under its own id"
        );
    }

    /// The same row's "an unknown id is ignored" cell: ids this app never
    /// built (including look-alikes) reach no handler.
    #[test]
    fn unknown_menu_id_is_ignored() {
        assert_eq!(menu_action(""), None);
        assert_eq!(menu_action("view"), None);
        assert_eq!(menu_action("skin-purple"), None);
        assert_eq!(menu_action("layout-landscape"), None);
        assert_eq!(menu_action("print…"), None);
        // A STALE id may never dispatch (DS-023 (c)): `layout-a4` was the
        // two-entry era's id, superseded by the two orientation ids — pinned
        // beside the pre-existing look-alike above.
        assert_eq!(menu_action("layout-a4"), None);
        // Look-alikes of this round's ids: the submenu names are structure,
        // never dispatchable, and a bare `zoom` never names a step.
        assert_eq!(menu_action("skins"), None);
        assert_eq!(menu_action("display"), None);
        assert_eq!(menu_action("help"), None);
        assert_eq!(menu_action("zoom"), None);
        // O36's own look-alikes: a malformed recent id never indexes (the
        // `recent-{i}` shape needs a decimal index — `recent-` and
        // `recent-x` are plain unknown ids), and the new top-level /
        // dialog names stay structure.
        assert_eq!(menu_action("recent-"), None);
        assert_eq!(menu_action("recent-x"), None);
        assert_eq!(menu_action("edits"), None);
        assert_eq!(menu_action("keyboard-shortcuts"), None);
        assert_eq!(menu_action("Back"), None);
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

    #[test]
    fn fnv1a64_limb_math_matches_bigint_reference_and_known_vectors() {
        let surface = std::fs::read_to_string(
            std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
                .join("../frontend/render-surface/render-surface.ts"),
        )
        .expect("render-surface.ts readable")
        .replace("\r\n", "\n");
        let start = surface
            .find("function fnv1a64(")
            .expect("fnv1a64 defined in render-surface.ts");
        let tail = &surface[start..];
        let end = tail.find("\n}\n").expect("fnv1a64 ends at top-level brace") + 3;
        let fn_src = &tail[..end];
        // Independent oracle in the test script: direct BigInt FNV-1a loop,
        // run over fixed vectors + deterministic pseudo-random byte arrays,
        // plus a negative control proving the comparator rejects a mismatch.
        let script = format!(
            r#"
const fnSrc = {};
const impl = new Function(
  fnSrc
    .replace("function fnv1a64(bytes: Uint8Array): string", "function fnv1a64(bytes)")
    .replaceAll("(bytes[at] ?? 0)", "bytes[at]") + "\nreturn fnv1a64;"
)();
const OFF = 0xcbf29ce484222325n, PRIME = 0x100000001b3n, MASK = 0xffffffffffffffffn;
function fnvBigInt(bytes) {{
  let h = OFF;
  for (let i = 0; i < bytes.length; i++) {{ h ^= BigInt(bytes[i]); h = (h * PRIME) & MASK; }}
  return h.toString(16).padStart(16, "0");
}}
const checks = [
  new Uint8Array(0),
  new TextEncoder().encode("a"),
  new TextEncoder().encode("foobar"),
  new TextEncoder().encode("hello world"),
];
let seed = 0x12345678;
const next = () => {{ seed = (seed * 1103515245 + 12345) & 0x7fffffff; return seed >>> 0; }};
for (let t = 0; t < 60; t++) {{
  const n = 1 + (next() % 70000);
  const b = new Uint8Array(n);
  for (let i = 0; i < n; i++) b[i] = next() & 0xff;
  checks.push(b);
}}
for (const b of checks) {{
  const got = impl(b), want = fnvBigInt(b);
  if (got !== want) {{ console.error("MISMATCH len=" + b.length + " got=" + got + " want=" + want); process.exit(1); }}
}}
// Negative control: the comparison itself rejects a wrong result.
const wrong = impl(new TextEncoder().encode("b"));
const right = fnvBigInt(new TextEncoder().encode("a"));
if (wrong !== right) {{
  // Expected: wrong hash differs from right reference - negative control passes.
}} else {{
  console.error("NEGATIVE CONTROL FAILED: wrong hash equalled right reference");
  process.exit(2);
}}
"#,
            serde_json::to_string(fn_src).expect("fn source JSON string"),
        );
        let output = std::process::Command::new("node")
            .args(["-e", &script])
            .output()
            .expect("node must be on PATH - a documented gate prerequisite (system.md)");
        assert!(
            output.status.success(),
            "fnv1a64 limb/BigInt equivalence failed: {}",
            String::from_utf8_lossy(&output.stderr),
        );
    }

    /// Per-tab scroll offsets follow TABS, not ordinals (the companion to
    /// the 2027-01-01 close fix): closing a background tab shifts every
    /// later tab's Vec-index ordinal, and the page's session-only scroll
    /// map (`tabScrollOffsets`, DS-031 (b)) must re-key with the survivors -
    /// never hand a closed or neighbouring tab's offset to the active view.
    /// Runs the SHIPPED `nextTabScrollState` from `render-surface.ts` in
    /// `node` against an independent id-keyed model over hand-built edge
    /// cases and 400 seeded random strip sequences, with negative controls.
    #[test]
    fn tab_scroll_offsets_follow_tabs_across_closes_and_switches() {
        let surface = std::fs::read_to_string(
            std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
                .join("../frontend/render-surface/render-surface.ts"),
        )
        .expect("render-surface.ts readable")
        .replace("\r\n", "\n");
        let start = surface
            .find("function nextTabScrollState(")
            .expect("nextTabScrollState defined in render-surface.ts");
        let tail = &surface[start..];
        let end = tail
            .find("\n}\n")
            .expect("nextTabScrollState ends at top-level brace")
            + 3;
        let fn_src = &tail[..end];
        assert!(
            !fn_src.contains("localStorage") && !fn_src.contains("setItem("),
            "the helper never persists anything",
        );
        let script = r#"
const fnSrc = __FN_SRC__;
const impl = new Function(
  fnSrc
    .replace("previousTabs: readonly TabInfo[]", "previousTabs")
    .replace("nextTabs: readonly TabInfo[]", "nextTabs")
    .replace("previousOffsets: ReadonlyMap<number, number>", "previousOffsets")
    .replace("previousActive: number | null", "previousActive")
    .replace("currentScrollY: number", "currentScrollY")
    .replace(": { offsets: Map<number, number>; lastActiveTab: number | null; pendingTabRestore: number | null }", "")
    .replaceAll("new Map<number, number>()", "new Map()")
    .replaceAll("new Set<number>()", "new Set()") + "\nreturn nextTabScrollState;"
)();

function makeTab(ordinal, id, active) {
  return { tab: ordinal, label: id.split("/").pop(), active, back: 0, forward: 0, path: id };
}
function assertEq(actual, expected, msg) {
  const a = JSON.stringify(actual), e = JSON.stringify(expected);
  if (a !== e) throw new Error(msg + " got=" + a + " want=" + e);
}
function sortedEntries(m) {
  return Array.from(m.entries()).sort((a, b) => a[0] - b[0]);
}

// Independent oracle model keyed by document id (never by ordinal).
function modelCreate() {
  return { activeId: null, saved: new Map() };
}
function modelStep(m, ids, activeIdx, scrollY) {
  const prevId = m.activeId;
  const activeId = activeIdx === null ? null : ids[activeIdx];
  for (const k of Array.from(m.saved.keys())) {
    if (!ids.includes(k)) m.saved.delete(k);
  }
  let pending = null;
  if (activeIdx === null) {
    m.saved.clear();
  } else if (prevId !== null && ids.includes(prevId)) {
    m.saved.set(prevId, scrollY);
    if (prevId !== activeId) pending = m.saved.get(activeId) ?? null;
  } else if (prevId !== null) {
    // prevId closed: survivor keeps its own saved offset, never scrollY.
    pending = m.saved.get(activeId) ?? null;
  }
  m.activeId = activeId;
  return pending;
}
function checkAgainstModel(st, model, ids, activeIdx, expectedPending, label) {
  assertEq(st.lastActiveTab, activeIdx === null ? null : activeIdx, label + " lastActiveTab");
  assertEq(st.pendingTabRestore, expectedPending, label + " pendingTabRestore");
  const want = new Map();
  for (const [id, off] of model.saved) {
    const idx = ids.indexOf(id);
    if (idx >= 0) want.set(idx, off);
  }
  assertEq(sortedEntries(st.offsets), sortedEntries(want), label + " offsets map");
}

function runOne(implFn, st, ids, activeIdx, scrollY, model) {
  const nextTabs = ids.map((id, i) => makeTab(i, id, i === activeIdx));
  const r = implFn(st.prevTabs, nextTabs, st.offsets, st.lastActive, scrollY);
  const expectedPending = modelStep(model, ids, activeIdx, scrollY);
  checkAgainstModel(r, model, ids, activeIdx, expectedPending, `ids=[${ids.map((s) => s.split("/").pop())}]`);
  return { prevTabs: nextTabs, offsets: r.offsets, lastActive: r.lastActiveTab };
}

// 1) Background close before active tab: B keeps its LIVE scroll, never A's stale offset.
{
  const prev = [makeTab(0, "/d1/a.md", false), makeTab(1, "/d1/b.md", true), makeTab(2, "/d1/c.md", false)];
  const offsets = new Map([[0, 111], [1, 222], [2, 333]]);
  const r = impl(prev, [makeTab(0, "/d1/b.md", true), makeTab(1, "/d1/c.md", false)], offsets, 1, 999);
  assertEq(r.pendingTabRestore, null, "bg close before active restores nothing");
  assertEq(r.lastActiveTab, 0, "active B now at ordinal 0");
  assertEq(sortedEntries(r.offsets), [[0, 999], [1, 333]], "remapped survivor offsets");
  // Negative control on scenario sensitivity: pre-fix logic produced pending = offsets.get(0) = 111.
  if (111 === r.pendingTabRestore) throw new Error("scenario no longer distinguishes pre-fix bug");
}

// 2) Identical file NAME in two folders: label collision never mixes offsets.
{
  const prev = [makeTab(0, "/dir1/readme.md", false), makeTab(1, "/dir2/readme.md", true)];
  const offsets = new Map([[0, 50], [1, 700]]);
  const r = impl(prev, [makeTab(0, "/dir2/readme.md", true)], offsets, 1, 720);
  assertEq(r.pendingTabRestore, null, "same-label survivor keeps live scroll");
  assertEq(sortedEntries(r.offsets), [[0, 720]], "closed same-label tab's offset dropped");
}

// 3) Active tab closes: survivor's OWN remembered offset applies (or null).
{
  const prev = [makeTab(0, "/d/a.md", true), makeTab(1, "/d/b.md", false), makeTab(2, "/d/c.md", false)];
  const offsets = new Map([[0, 444], [1, 555], [2, 666]]);
  const r = impl(prev, [makeTab(0, "/d/b.md", true), makeTab(1, "/d/c.md", false)], offsets, 0, 999);
  assertEq(r.pendingTabRestore, 555, "closing active a restores b's own offset, not a's 999");
  assertEq(r.lastActiveTab, 0, "b active at ordinal 0");
}

// 4) Last tab closes -> Empty strip: all memory cleared.
{
  const r = impl([makeTab(0, "/d/only.md", true)], [], new Map([[0, 123]]), 0, 456);
  assertEq(r.offsets.size, 0, "empty strip clears offsets");
  assertEq(r.lastActiveTab, null, "empty strip lastActive null");
  assertEq(r.pendingTabRestore, null, "empty strip pending null");
}

// 5) Optional path field absent: label fallback still re-keys without throwing.
{
  const prev = [{ tab: 0, label: "a.md", active: false }, { tab: 1, label: "b.md", active: true }];
  const next = [{ tab: 0, label: "b.md", active: true }];
  const r = impl(prev, next, new Map([[0, 11], [1, 22]]), 1, 33);
  assertEq(r.pendingTabRestore, null, "pathless bg close keeps active scroll");
  assertEq(sortedEntries(r.offsets), [[0, 33]], "pathless remap by label");
}

// 6) 400 seeded random sequences (open/dedupe-activate/switch/close/re-present),
//    every single delivery checked against the independent id-keyed model.
let seed = 0x5eed1234;
const next = () => { seed = (Math.imul(seed, 1664525) + 1013904223) >>> 0; return seed >>> 0; };
for (let run = 0; run < 400; run++) {
  let openIds = [];
  let activeIdx = null;
  let model = modelCreate();
  let st = { prevTabs: [], offsets: new Map(), lastActive: null };
  for (let stepNo = 0; stepNo < 50; stepNo++) {
    const op = next() % 5;
    const scrollY = next() % 5000;
    if (op === 0 || openIds.length === 0) {
      const id = "/folder" + (next() % 4) + "/same" + (next() % 3) + ".md";
      const existing = openIds.indexOf(id);
      if (existing >= 0) activeIdx = existing;
      else { openIds.push(id); activeIdx = openIds.length - 1; }
    } else if (op === 1) {
      activeIdx = next() % openIds.length;
    } else if (op === 2 || op === 3) {
      const closeIdx = next() % openIds.length;
      openIds = openIds.filter((_, i) => i !== closeIdx);
      if (openIds.length === 0) activeIdx = null;
      else if (closeIdx < activeIdx) activeIdx -= 1;
      else if (closeIdx === activeIdx) activeIdx = Math.min(closeIdx, openIds.length - 1);
    }
    st = runOne(impl, st, openIds, activeIdx, scrollY, model);
  }
}

// 7) Negative control on the oracle: the PRE-FIX logic run through runOne MUST fail.
{
  const preFixLogic = (prevTabs, nextTabs, offsets, prevActive, scrollY) => {
    const m = new Map(offsets);
    if (prevActive !== null) m.set(prevActive, scrollY);
    const a = nextTabs.find((t) => t.active)?.tab ?? null;
    const nextLen = nextTabs.length;
    if (nextLen === 0) return { offsets: new Map(), lastActiveTab: null, pendingTabRestore: null };
    return {
      offsets: m,
      lastActiveTab: a,
      pendingTabRestore: a !== null && prevActive !== null && a !== prevActive ? (m.get(a) ?? null) : null,
    };
  };
  let caught = false;
  try {
    let st = { prevTabs: [], offsets: new Map(), lastActive: null };
    let model = modelCreate();
    st = runOne(preFixLogic, st, ["/d1/a.md", "/d1/b.md"], 0, 100, model);
    st = runOne(preFixLogic, st, ["/d1/b.md"], 0, 500, model);
  } catch (e) {
    caught = true;
  }
  if (!caught) { console.error("NEGATIVE CONTROL FAILED: pre-fix logic was NOT rejected by the model"); process.exit(2); }
}
console.log("nextTabScrollState: 5 edge cases + 400 random runs (20,000 deliveries) + pre-fix negative control passed");
"#.replace("__FN_SRC__", &serde_json::to_string(fn_src).expect("fn source JSON string"));
        let output = std::process::Command::new("node")
            .args(["-e", &script])
            .output()
            .expect("node must be on PATH - a documented gate prerequisite (system.md)");
        assert!(
            output.status.success(),
            "nextTabScrollState model/edge equivalence failed:\nstdout: {}\nstderr: {}",
            String::from_utf8_lossy(&output.stdout),
            String::from_utf8_lossy(&output.stderr),
        );
    }

    #[test]
    fn local_timestamp_formats_at_second_precision_in_the_given_zone() {
        // UNIX_EPOCH exact anchors (zero ambiguity in expected strings).
        assert_eq!(
            super::format_timestamp_in_zone(
                std::time::SystemTime::UNIX_EPOCH,
                jiff::tz::TimeZone::UTC
            ),
            Ok("1970-01-01 00:00:00".to_string()),
        );
        assert_eq!(
            super::format_timestamp_in_zone(
                std::time::SystemTime::UNIX_EPOCH,
                jiff::tz::TimeZone::fixed(jiff::tz::offset(-5)),
            ),
            Ok("1969-12-31 19:00:00".to_string()),
            "negative UTC offset crosses midnight backward correctly",
        );
        assert_eq!(
            super::format_timestamp_in_zone(
                std::time::SystemTime::UNIX_EPOCH + std::time::Duration::from_millis(987),
                jiff::tz::TimeZone::fixed(jiff::tz::offset(2)),
            ),
            Ok("1970-01-01 02:00:00".to_string()),
            "sub-second precision is dropped (second precision contract), +02:00 offset applied",
        );
        let local = super::format_local_timestamp(std::time::SystemTime::UNIX_EPOCH)
            .expect("system time zone formats epoch");
        assert_eq!(local.len(), 19, "YYYY-MM-DD HH:MM:SS is 19 chars: {local}");
    }

    #[test]
    fn caption_dwm_values_map_explicit_skins_and_leave_system_to_os() {
        assert_eq!(
            super::caption_dwm_values(Skin::Dark),
            Some((0, 1)),
            "Dark: opposite (0) write then target (1) write, frame-flushed between",
        );
        assert_eq!(
            super::caption_dwm_values(Skin::Bright),
            Some((1, 0)),
            "Bright: opposite (1) write then target (0) write, frame-flushed between",
        );
        assert_eq!(
            super::caption_dwm_values(Skin::System),
            None,
            "System follows the OS via set_theme(None) - never forced through explicit DWM values",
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

    /// W12 step 8 / W17 step 2 — T-038's flip of T-026's pin, old/new in one
    /// place. OLD (pre-T-038) this test was `launch_marks_system_only`,
    /// asserting `marked_at_launch(Skin::System)` / `!marked_at_launch(Dark)`
    /// / `!marked_at_launch(Bright)` under the doc "System, and only System,
    /// starts marked — launch is always system (no conf `theme` key, nothing
    /// persists)". NEW: the mark IS the record's stored skin — launch is
    /// stored-or-system (FR-025: "restored when remembered, system when not") —
    /// so the pin asserts the DEFAULT the old claim survives as (absent
    /// record ⇒ System, W17 step 1) AND the stored case the persistence arc
    /// adds (any stored skin ⇒ exactly that entry marked; the live relaunch
    /// observation of this leg is owner-run, AC-019/AC-022's amended relaunch
    /// steps — headless evidence is the record units in `settings` plus this
    /// mark-from-record pin).
    #[test]
    fn launch_marks_follow_the_settings_record() {
        // The launch default: an absent record marks System — the OLD pin's
        // surviving case, now expressed as W17 step 1's default.
        let default = settings::StoredSettings::LAUNCH_DEFAULT;
        assert_eq!(
            default.skin,
            Skin::System,
            "W17 step 1: an absent record reads the launch default"
        );
        assert!(marked_at_launch(Skin::System, &default));
        assert!(!marked_at_launch(Skin::Dark, &default));
        assert!(!marked_at_launch(Skin::Bright, &default));

        // A stored launch: exactly the stored skin is marked at build.
        for stored in Skin::ALL {
            let record = settings::StoredSettings {
                skin: stored,
                layout: default.layout,
                recent: default.recent.clone(),
                remote_images: default.remote_images,
                ..settings::StoredSettings::LAUNCH_DEFAULT
            };
            for skin in Skin::ALL {
                assert_eq!(
                    marked_at_launch(skin, &record),
                    skin == stored,
                    "stored {stored:?}: the {skin:?} entry's build mark is `skin == record.skin`",
                );
            }
        }
    }

    /// W12 step 3b's mark state machine over the three layout entries — the
    /// same rule the skins' `selection_marks_stay_exclusive` holds: exactly
    /// the chosen layout reads checked (no radio type in this Tauri), for
    /// every one of the three possible choices.
    #[test]
    fn layout_marks_stay_exclusive() {
        for chosen in LAYOUTS {
            let marked: Vec<LayoutMode> = exclusive_layout_marks(chosen)
                .into_iter()
                .filter(|(_, checked)| *checked)
                .map(|(layout, _)| layout)
                .collect();
            assert_eq!(
                marked,
                vec![chosen],
                "{chosen:?}: exactly the chosen layout entry is marked",
            );
        }
    }

    /// W12 step 8 / FR-025's launch mark for the layout set — T-038's flip of
    /// T-037's pin. OLD (pre-T-038) this was `launch_marks_infinite_only`,
    /// asserting `layout_marked_at_launch(Infinite)` /
    /// `!layout_marked_at_launch(A4)` ("Infinite, and only Infinite, starts
    /// marked"). NEW: the mark IS the record's stored layout — absent record ⇒
    /// Infinite (FR-025's launch default, the old claim's surviving case),
    /// stored DIN A4 ⇒ that entry marked at build (AC-030's "the menu's marks
    /// read dark and DIN A4", owner-run live; headless here), and neither A4
    /// orientation is marked by default (O26's third value joined the set —
    /// DS-023). The labels assertion below is T-037's, re-cut to FR-019's
    /// three names.
    #[test]
    fn launch_layout_marks_follow_the_settings_record() {
        let default = settings::StoredSettings::LAUNCH_DEFAULT;
        assert_eq!(
            default.layout,
            LayoutMode::Infinite,
            "W17 step 1: an absent record reads the launch default",
        );
        assert!(layout_marked_at_launch(LayoutMode::Infinite, &default));
        assert!(!layout_marked_at_launch(LayoutMode::A4Portrait, &default));
        assert!(!layout_marked_at_launch(LayoutMode::A4Landscape, &default));

        for stored in LAYOUTS {
            let record = settings::StoredSettings {
                skin: default.skin,
                layout: stored,
                recent: default.recent.clone(),
                remote_images: default.remote_images,
                ..settings::StoredSettings::LAUNCH_DEFAULT
            };
            for layout in LAYOUTS {
                assert_eq!(
                    layout_marked_at_launch(layout, &record),
                    layout == stored,
                    "stored {stored:?}: the {layout:?} entry's build mark is `layout == record.layout`",
                );
            }
        }
        assert_eq!(
            LAYOUTS.map(layout_label),
            ["Infinite", "DIN A4 Portrait", "DIN A4 Landscape"],
            "FR-019: exactly these three labels, in this order",
        );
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

    /// AC-029's headless source pin, markup half (design's split table:
    /// "frontend/index.html carries no `id="mv-layout"` control"): FR-024 /
    /// O20 moved the layout selector of record into the native View menu, so
    /// the header's toggle button and its click hook are gone from the
    /// markup — the same move FR-017 made for the skins.
    #[test]
    fn index_html_carries_no_layout_control() {
        let markup = read_repo_file("../frontend/index.html");
        assert!(
            !markup.contains("id=\"mv-layout\""),
            "AC-029/FR-024: the #mv-layout button left index.html — the View menu is the selector",
        );
        assert!(
            !markup.contains("data-mv-layout"),
            "AC-029/FR-024: no layout control hooks remain in the markup",
        );
    }

    /// AC-022's + AC-029's + AC-033's headless source pin, menu half — T-046's
    /// re-cut of T-026's flat-menu pin, old/new in one place, re-cut a THIRD
    /// time by T-082 (O36's menu growth, items 4/5/11/12/16/17/18/22/23).
    /// OLD (pre-T-046): the FLAT View row — `File` literals + six checks in
    /// ONE `View` submenu. NEW (T-046): FR-017's O23 grouping — `View` = the
    /// `Skins` + `Display` submenus, `Help` = the `About` leaf, ten leaves
    /// across View. **NEWER (this ticket): W12 step 1's drawing as O36 amends
    /// it** — the four mnemonic top-level labels (`&File`, `&Edit`, `&View`,
    /// `&Help` — item 4), the File growth (Back / Close / Properties after
    /// the document-I/O separator), the NEW `Edit` menu (Find / Select All /
    /// Copy), `Display` gaining Fit Width, `Help` gaining Keyboard
    /// Shortcuts, the bar carrying FOUR menus, and **eleven leaves across
    /// the two View submenus** — everything counted or sliced between two
    /// markers so an assertion can only be satisfied by its own block. The
    /// `set_theme` half stays T-026's unchanged.
    #[test]
    fn menu_source_declares_the_drawing_leaf_for_leaf() {
        let source = menu_source_without_tests();
        for literal in [
            // Item 4: the four top-level labels carry their mnemonic markers
            // (no plain-literal top level is left — the &-flip in one list).
            "\"&File\"",
            "\"&Edit\"",
            "\"&View\"",
            "\"&Help\"",
            "\"Open…\\tCtrl+O\"",
            "\"Print…\\tCtrl+P\"",
            "\"Reload\\tCtrl+R\"",
            "\"Skins\"",
            "\"Display\"",
            "\"About\"",
            // The O36 growth (labels pinned here so the DRAWING is complete;
            // their dispatch, enables and semantics are the pins below).
            "\"Back\\tAlt+←\"",
            "\"Close\\tCtrl+W\"",
            "\"Properties\"",
            "\"Block Remote Images\"",
            "\"Exit\"",
            "\"Keyboard Shortcuts\"",
            "\"Fit Width\"",
            "\"Find\\tCtrl+F\"",
            "\"Select All\\tCtrl+A\"",
            "\"Copy\\tCtrl+C\"",
        ] {
            assert!(
                source.contains(literal),
                "W12 step 1 (O36-amended): the menu source must declare the {literal} entry",
            );
        }
        for skin in ["Dark", "Bright", "System"] {
            let declared = format!("check_item(app, Skin::{skin}, record)");
            assert!(
                source.contains(&declared),
                "W12 step 1: the Skins submenu must declare its {skin} entry ({declared})",
            );
        }
        for layout in ["Infinite", "A4Portrait", "A4Landscape"] {
            let declared = format!("layout_check_item(app, LayoutMode::{layout}, record)");
            assert!(
                source.contains(&declared),
                "W12 step 1 / FR-019: the Display submenu must declare its {layout} layout entry \
                 ({declared})",
            );
        }
        for label in [
            "\"Infinite\"",
            "\"DIN A4 Portrait\"",
            "\"DIN A4 Landscape\"",
        ] {
            assert!(
                source.contains(label),
                "FR-019: the menu source must carry the {label} label text",
            );
        }

        // The drawing's STRUCTURE: the Skins and Display submenus inside View,
        // each slice taken between two markers so an assertion cannot be
        // satisfied by a neighbouring declaration.
        let skins = region(&source, "let skins_menu", "let layout_window_separator");
        for declared in [
            "&marks.skins.dark",
            "&marks.skins.bright",
            "&marks.skins.system",
        ] {
            assert!(
                skins.contains(declared),
                "W12 step 1's Skins drawing: the Skins submenu must list {declared} \
                 (got: {skins})",
            );
        }
        let display = region(&source, "let display_menu", "let view_menu");
        for declared in [
            "&marks.layouts.infinite",
            "&marks.layouts.a4_portrait",
            "&marks.layouts.a4_landscape",
            "&layout_window_separator",
            "&fullscreen_item",
            "&window_zoom_separator",
            "&zoom_in_item",
            "&zoom_out_item",
            "&zoom_reset_item",
            // O36 item 18: Fit Width is the Display submenu's ELEVENTH leaf.
            "&marks.fit_width",
            // O44's security toggle (FR-042, DS-034 (c)): the TWELFTH leaf.
            "&marks.remote_images_item",
        ] {
            assert!(
                display.contains(declared),
                "W12 step 1's Display drawing: the Display submenu must list {declared} \
                 (got: {display})",
            );
        }
        let view = region(&source, "let view_menu", "let about_item");
        assert!(
            view.contains("&skins_menu") && view.contains("&display_menu"),
            "W12 step 1: the View submenu must nest exactly the two submenus ({view})",
        );
        assert_eq!(
            source.matches("PredefinedMenuItem::separator(app)").count(),
            5,
            "O36's drawing + O43's: exactly five separator construction sites — two in \
             Display (layout | window, window | zoom), two in File (document I/O | \
             navigation, properties | exit) and one in the recents tail \
             (sync_file_menu)",
        );
        assert!(
            source.contains("&[&file_menu, &edit_menu, &view_menu, &help_menu]"),
            "O36's drawing: the bar carries FOUR menus — File, the new Edit home, View AND Help",
        );

        // The drawing's ELEVEN leaf entries across the two View submenus —
        // three skin checks + three layout checks + the plain fullscreen item
        // + the three plain zoom items + Fit Width (O36's own) — counted from
        // their construction sites (Fit Width by its quoted label: its
        // `CheckMenuItem::with_id` call wraps across lines, unlike the plain
        // entries' one-line sites); Help → About / Keyboard Shortcuts, the
        // File growth and the Edit trio are the bar's own leaves, pinned by
        // their literals above and by the dispatch pins below.
        let mut plain_view_leaves = ["fullscreen", "zoom-in", "zoom-out", "zoom-reset"]
            .iter()
            .filter(|id| source.contains(&format!("MenuItem::with_id(app, \"{id}\"")))
            .count();
        if source.contains("\"Fit Width\"") {
            plain_view_leaves += 1;
        }
        // O44's security toggle (FR-042, DS-034 (c)): a CheckMenuItem like
        // the marks above, counted by its quoted label (the Fit Width
        // precedent).
        if source.contains("\"Block Remote Images\"") {
            plain_view_leaves += 1;
        }
        assert_eq!(
            source.matches("check_item(app, Skin::").count()
                + source
                    .matches("layout_check_item(app, LayoutMode::")
                    .count()
                + plain_view_leaves,
            12,
            "W12 step 1 (O36) + O44: twelve leaf entries across Skins (3) + Display (3 \
             layout + 1 fullscreen + 3 zoom + Fit Width + the remote-images security \
             toggle)",
        );

        assert!(
            source.contains("window.set_theme("),
            "DS-013/DS-014: the skin arm pins the theme with a Rust-side `set_theme` \
             call - a plain method invocation needs no capability, so the floor stays \
             exactly its two entries",
        );
        // The caption frame mechanism (the owner's persistent title-bar
        // glitch, root-caused 2026-12-26): ONE `set_theme` to the target (no
        // unflushed `None` cycle) plus, on Windows, the DWM frame-flushed
        // `DWMWA_USE_IMMERSIVE_DARK_MODE` opposite/target refresh.
        let pin_fn = source
            .split("fn pin_theme(")
            .nth(1)
            .and_then(|tail| tail.split("\nfn ").next())
            .expect("pin_theme function body present");
        assert!(
            pin_fn.contains("window.set_theme(target)") && !pin_fn.contains("window.set_theme(None)"),
            "pin_theme calls window.set_theme exactly once for the target (no unflushed None cycle)",
        );
        assert!(
            pin_fn.contains("caption_dwm_values(skin)")
                && pin_fn.contains("refresh_caption_frame(&window, values)"),
            "pin_theme applies the Windows caption DWM frame-flushed refresh",
        );
        assert!(
            source.contains("DwmFlush") && source.contains("DwmSetWindowAttribute") && source.contains("dwm_flush();"),
            "the Windows caption refresh links public dwmapi DwmSetWindowAttribute + DwmFlush (no new crate edge)",
        );
    }

    /// W12 step 3b's shell-side half, pinned where it is written (design's
    /// split-table row: "layout ⇒ mark + a view-only `Render` with
    /// `payload: None`"). The mark is `LayoutMarks::apply` (pinned above);
    /// this pins the two lines that carry the crossing: the dispatch arm's
    /// call into the one emit path, and that path building the view-only
    /// `RenderView` — `payload: None`, no file read, no `ViewerState`
    /// transition. **T-079's five→seven flip (main.rs:1605's cross-file pin,
    /// named in AR-3's pin table):** the initializer now carries all FIVE
    /// `ViewSettings` fields and this pin asserts the layout update carries
    /// NO one-shot field — `zoom: None` (DS-022 invariant (i), unchanged)
    /// plus DS-027's three (`action` / `fit_width` / `drag`) — so the
    /// widened envelope still replays settled state on this path. The live
    /// click is AC-029's owner-run leg; everything a headless run can
    /// observe is asserted here.
    #[test]
    fn layout_menu_arm_emits_the_view_only_render() {
        let source = menu_source_without_tests();
        assert!(
            source.contains("pipeline::select_layout(app, layout)"),
            "W12 step 3b: the layout arm must record the choice and emit it through the \
             shell's one render emit path",
        );
        let pipeline = read_repo_file("src/pipeline.rs");
        let start = pipeline.find("pub fn select_layout").unwrap_or_else(|| {
            panic!("pipeline.rs: expected `pub fn select_layout` (W12 step 3b)")
        });
        let wiring: String = pipeline[start..].chars().take(600).collect();
        assert!(
            wiring.contains("payload: None")
                && wiring.contains("view: ViewSettings {")
                && wiring.contains("layout,")
                && wiring.contains("zoom: None")
                && wiring.contains("action: None")
                && wiring.contains("fit_width: None")
                && wiring.contains("drag: None"),
            "W12 step 3b/DS-020 (flipped five→seven by T-079): the emitted message is \
             `RenderView {{ payload: None, view: {{ layout, zoom: None, action: None, \
             fit_width: None, drag: None }} }}` — the layout view-only update carries NO \
             one-shot field (DS-022 invariant (i) plus DS-027's three, whose invariants \
             are `zoom`'s verbatim) (got: {wiring})",
        );
    }

    /// W12 step 3c / DS-021 — the fullscreen entry's PLAIN-ACTION answer,
    /// pinned where it is written. The ruling quoted: "the menu entry is a
    /// plain `MenuItem` — an action, NO check mark", because the observation
    /// surface for a chord-driven change does not exist (no window-state
    /// event, no about-to-show hook) — so a mark could only go stale. Both
    /// halves are pinned: the ENTRY is built as a `MenuItem` carrying its
    /// chord as label text (no accelerator object), and the ARM routes to the
    /// shell-side read-then-toggle (`is_fullscreen` → `set_fullscreen`) with
    /// **no mark, no record write and no message** anywhere on it.
    #[test]
    fn fullscreen_entry_is_plain_and_its_arm_toggles_without_mark_or_write() {
        let source = menu_source_without_tests();
        assert_eq!(
            menu_action("fullscreen"),
            Some(MenuAction::Fullscreen),
            "DS-021: the Full Screen entry dispatches under its own id",
        );
        let entry = region(&source, "MenuItem::with_id(app, \"fullscreen\"", "\n");
        assert!(
            entry.contains("\"Full Screen\\tF11\"") && entry.contains("None::<&str>"),
            "FR-016/FR-017: the fullscreen label carries `F11` as TEXT and no declared \
             accelerator (got: {entry})",
        );

        let arm = region(&source, "MenuAction::Fullscreen =>", "MenuAction::Zoom");
        assert!(
            arm.contains("toggle_fullscreen(app)"),
            "W12 step 3c: the fullscreen arm routes to the shell-side toggle ({arm})",
        );
        let toggle = region(&source, "fn toggle_fullscreen", "const CREDITS");
        assert!(
            toggle.contains("window.is_fullscreen()")
                && toggle.contains("set_fullscreen(!current)"),
            "DS-021: the handler performs the same read-then-toggle the chord performs — \
             the getter is consulted immediately before the write (got: {toggle})",
        );
        for forbidden in [
            "set_checked",
            "store_view_settings",
            "persist_view_settings",
            ".emit(",
            "SHELL_TO_WEBVIEW",
        ] {
            assert!(
                !toggle.contains(forbidden),
                "DS-021: the fullscreen route adds no mark, no record write and NO message — \
                 `{forbidden}` must not appear in it (got: {toggle})",
            );
        }
    }

    /// DS-026 / W10 step 4a — THE MENU-HIDE SYNC: the positive pin plus the
    /// design's three negatives in ONE source pin (pin plan (e), the name it
    /// proposes). POSITIVE: the window-event arm matches BOTH `Resized` and
    /// `Moved` and calls the sync (T-032's trace probe rides the same
    /// closure, its logging pinned beside it by T-035's pin); the sync body
    /// derives from the two authoritative getters and acts at the VISIBILITY
    /// level; `toggle_fullscreen` applies the same sync AFTER
    /// `set_fullscreen` (state-first); and exactly TWO call sites exist — the
    /// chord route can have none (a shell entry point for it would cost a
    /// crossing, DS-026 (b) option 3), so the frontend bridge stays out of
    /// this by construction. NEGATIVES: (n1) no mirror — no stored
    /// fullscreen/menu boolean anywhere on the path; (n2) no timer — no
    /// interval/timeout polling cadence (DS-021's new-number fence in source
    /// form); (n3) no crossing — no `.emit(` / `emit_to(` / `invoke(` in the
    /// sync or the toggle, with the window-event ARMS covered for `invoke(`
    /// too by the extended `drop_arms_add_no_new_crossing_route` (T-053's
    /// review follow-up (3): no existing pin scanned `invoke(` inside those
    /// arms).
    #[test]
    fn menu_fullscreen_sync() {
        let source = menu_source_without_tests();

        // TRIGGER 1 — both observables on the existing arm.
        let arm = region(
            &source,
            ".on_window_event(|",
            ".run(tauri::generate_context!())",
        );
        assert!(
            arm.contains("tauri::WindowEvent::Resized")
                && arm.contains("tauri::WindowEvent::Moved"),
            "DS-026 TRIGGER 1: the window-event arm must match BOTH `Resized` and `Moved` — \
             the two observables the narrowed residual leaves (got: {arm})",
        );
        assert!(
            arm.contains("sync_menu_bar(window)"),
            "DS-026 TRIGGER 1: the arm re-derives through the one stateless sync ({arm})",
        );
        assert!(
            arm.contains("trace_drag(\"on_window_event\""),
            "T-032/T-035: the trace probe keeps riding this arm — its logging stays put \
             beside the new sync (got: {arm})",
        );

        // The sync body: derives from BOTH getters, acts at visibility level.
        let sync = region(
            &source,
            "fn sync_menu_bar(window: &tauri::Window<tauri::Wry>",
            "/// W12 step 3c",
        );
        for call in [
            "is_fullscreen()",
            "is_menu_visible()",
            "hide_menu()",
            "show_menu()",
        ] {
            assert!(
                sync.contains(call),
                "DS-026 (c): the sync must derive from `{call}` (got: {sync})",
            );
        }
        assert!(
            !sync.contains("remove_menu"),
            "DS-026 (c): visibility level, NOT `remove_menu` — removal would disturb the \
             menu object the skin theme pin reads (got: {sync})",
        );

        // TRIGGER 2 — the menu route's direct apply, AFTER `set_fullscreen`.
        let toggle = region(&source, "fn toggle_fullscreen", "const CREDITS");
        let set_at = toggle
            .find("set_fullscreen(!current)")
            .expect("DS-021: the menu route still toggles through the authoritative getter");
        let sync_at = toggle
            .find("sync_menu_bar(")
            .expect("DS-026 TRIGGER 2: the menu route applies the sync directly");
        assert!(
            set_at < sync_at,
            "DS-026 (a): state-first — the sync call follows `set_fullscreen`, so the getter \
             already reads the NEW value (set@{set_at}, sync@{sync_at})",
        );
        assert_eq!(
            source.matches("sync_menu_bar(").count(),
            3,
            "DS-026 (c): the definition plus EXACTLY TWO call sites — the window-event arm \
             and the menu toggle; the chord route gets none (it would cost a crossing, \
             option 3)",
        );

        // n1 (no mirror) + n2 (no timer): nothing on the path stores state or
        // polls. n3's arm half rides the extended drop_arms pin; its sync and
        // toggle halves are checked here.
        for (name, path) in [
            ("the sync body", sync),
            ("toggle_fullscreen", toggle),
            ("the window-event arm", arm),
        ] {
            for token in [
                "static",
                "AtomicBool",
                "Mutex<bool>",
                "OnceLock",
                "once_cell",
            ] {
                assert!(
                    !path.contains(token),
                    "DS-026 (e) negative control 1 — no MIRROR: {name} stores nothing \
                     between calls — `{token}` must not appear (got: {path})",
                );
            }
            for token in [
                "setInterval",
                "setTimeout",
                "std::time",
                "sleep",
                "Duration",
                "interval",
            ] {
                assert!(
                    !path.contains(token),
                    "DS-026 (e) negative control 2 — no TIMER: {name} polls nothing — \
                     `{token}` must not appear (got: {path})",
                );
            }
        }
        for (name, path) in [("the sync body", sync), ("toggle_fullscreen", toggle)] {
            for token in [".emit(", "emit_to(", "invoke("] {
                assert!(
                    !path.contains(token),
                    "DS-026 (e) negative control 3 — no CROSSING: {name} reaches the \
                     frontend through no route — `{token}` must not appear (got: {path})",
                );
            }
        }
    }

    /// W12 step 3d / DS-022 — the three zoom entries: plain `MenuItem`s (no
    /// mark: "the scale is never reported shell-side") whose arm emits the
    /// one-shot step through the shell's ONE render emit path. The ids carry
    /// their chord text as label (`Ctrl++` / `Ctrl+-` / `Ctrl+0`), the arm
    /// writes nothing, and the emission carries `layout` unchanged beside
    /// `zoom: Some(step)` — `Some` ONLY here (DS-022 invariant (i)).
    #[test]
    fn zoom_entries_emit_the_one_shot_step_through_the_single_emit_path() {
        let source = menu_source_without_tests();
        assert_eq!(
            menu_action("zoom-in"),
            Some(MenuAction::Zoom(ZoomCommand::In)),
        );
        assert_eq!(
            menu_action("zoom-out"),
            Some(MenuAction::Zoom(ZoomCommand::Out)),
        );
        assert_eq!(
            menu_action("zoom-reset"),
            Some(MenuAction::Zoom(ZoomCommand::Reset)),
        );
        for id in ["zoom-in", "zoom-out", "zoom-reset"] {
            let entry = region(&source, &format!("MenuItem::with_id(app, \"{id}\""), "\n");
            assert!(
                entry.contains("None::<&str>"),
                "FR-017: a zoom entry declares no accelerator — the chord text is a label \
                 (got: {entry})",
            );
        }

        let arm = region(&source, "MenuAction::Zoom(zoom) =>", "MenuAction::About");
        assert!(
            arm.contains("pipeline::menu_zoom(app, zoom)"),
            "W12 step 3d: the zoom arm routes into the shell's one render emit path ({arm})",
        );
        for forbidden in ["set_checked", "store_view_settings", "pin_theme"] {
            assert!(
                !arm.contains(forbidden),
                "DS-022: a zoom click writes nothing — no mark, no record, no theme \
                 (`{forbidden}` must not appear in the arm; got: {arm})",
            );
        }

        let pipeline = read_repo_file("src/pipeline.rs");
        let emission = region(&pipeline, "pub fn menu_zoom", "/// Emit one");
        assert!(
            emission.contains("payload: None")
                && emission.contains("layout: current_layout()")
                && emission.contains("zoom: Some(zoom)"),
            "DS-022: the zoom emission is `RenderView {{ payload: None, view: {{ layout: \
             <record>, zoom: Some(step) }} }}` — the record's layout rides along unchanged \
             (got: {emission})",
        );
        // T-079's five→seven flip: the same emission carries DS-027's three
        // one-shot fields as `None` — a zoom click asks for a ZOOM, never
        // for an action, a fit-width command or a drag acknowledgment.
        for absent in ["action: None", "fit_width: None", "drag: None"] {
            assert!(
                emission.contains(absent),
                "DS-027: the zoom path never carries another one-shot field — \
                 `{absent}` must appear (got: {emission})",
            );
        }
        assert!(
            emission.contains("emit_render("),
            "DS-022: the zoom emission rides the SAME emit path every other render takes \
             (no second crossing route is added)",
        );
    }

    /// W12 step 1 + 3e / DS-024 / AC-033's command-4 source pins — the three
    /// declarations that must exist, plus the arm's NO-CROSSING half: the bar
    /// carries `Help` with its `About` leaf (id `about`, bare label — About
    /// has no keyboard route), `menu_action("about")` ⇒ `Some(MenuAction::About)`,
    /// and the arm shows the committed credits in the dialog plugin's native
    /// message dialog with **no `emit`, no channel write and no record** —
    /// the dialog is a native shell window, so the **seven** messages, the
    /// two-entry capability floor and the six commands stand untouched.
    #[test]
    fn help_menu_declares_about_and_the_arm_shows_the_dialog_without_crossing() {
        let source = menu_source_without_tests();
        assert!(
            source.contains("MenuItem::with_id(app, \"about\", \"About\""),
            "W12 step 1: the Help submenu's single leaf is the bare label `About`",
        );
        assert!(
            source.contains("Submenu::with_items(app, \"&Help\""),
            "W12 step 1 (O36 item 4): the bar's third menu `Help` is declared with its \
             mnemonic marker",
        );
        assert!(
            source.contains("MenuItem::with_id(app, \"shortcuts\", \"Keyboard Shortcuts\""),
            "O36 item 17: Help carries the Keyboard Shortcuts leaf beside About",
        );
        assert_eq!(
            menu_action("shortcuts"),
            Some(MenuAction::Shortcuts),
            "O36 item 17: `shortcuts` routes to exactly one action",
        );
        assert_eq!(
            menu_action("about"),
            Some(MenuAction::About),
            "DS-024: `about` routes to exactly one action",
        );

        // The arm itself: it routes to the dialog helper and crosses nothing.
        let arm = region(
            &source,
            "MenuAction::About =>",
            "/// W17 step 4's write-on-select",
        );
        assert!(
            arm.contains("MenuAction::About => show_about(app)"),
            "W12 step 3e: the About arm routes to the shell's dialog helper ({arm})",
        );
        for forbidden in [
            ".emit(",
            "emit_to(",
            "SHELL_TO_WEBVIEW",
            "store_view_settings",
        ] {
            assert!(
                !arm.contains(forbidden),
                "DS-024: the About arm crosses nothing — `{forbidden}` must not appear in it \
                 (got: {arm})",
            );
        }

        // The embed: the credits are compiled in, never read at runtime.
        let embed = region(&source, "const CREDITS", "/// W12 step 3e");
        assert!(
            embed.contains("include_str!(\"../credits.txt\")"),
            "W18 step 2: the credits are compiled in with `include_str!` — compile-time data, \
             no runtime read (got: {embed})",
        );
        // The helper body: the dialog plugin's message dialog, SANCTIONED form.
        let dialog = region(&source, "fn show_about", "fn open_file_dialog");
        assert!(
            dialog.contains("app.dialog()") && dialog.contains(".message(CREDITS)"),
            "DS-024: the arm drives the ALREADY-installed dialog plugin's message dialog \
             (got: {dialog})",
        );
        assert!(
            dialog.contains(".show(|_| {})") && !dialog.contains("blocking_show"),
            "DS-024: the async `show` is the sanctioned main-thread form — `blocking_show` \
             never appears (got: {dialog})",
        );
        for forbidden in [".emit(", "emit_to(", "SHELL_TO_WEBVIEW", "eval("] {
            assert!(
                !dialog.contains(forbidden),
                "DS-024: no crossing of any kind in the About path — `{forbidden}` absent \
                 (got: {dialog})",
            );
        }
    }

    /// AR-1's granted fifth message (T-039), W3 step 1: the `OpenDialog` arm
    /// runs the SAME dialog flow File→Open runs — one pick path, two triggers
    /// — so the keyboard route adds no duplicate dialog code, no path and no
    /// capability. Both halves are pinned where they are written: the arm in
    /// `pipeline.rs`, the menu's Open entry in this file's menu source.
    #[test]
    fn open_dialog_arm_reuses_the_menu_open_pick_path() {
        let pipeline = read_repo_file("src/pipeline.rs");
        assert!(
            pipeline.contains("WebviewToShell::OpenDialog =>"),
            "AR-1/T-039: `handle_webview_message` must carry the granted fifth variant's arm",
        );
        assert!(
            pipeline.contains("crate::open_file_dialog(app)"),
            "AR-1/W3 step 1: the arm must call main.rs's one pick path — no second dialog",
        );
        let source = menu_source_without_tests();
        assert!(
            source.contains("MenuAction::Open => open_file_dialog(app)"),
            "W3/DS-006: the menu's Open entry still routes into that same pick path",
        );
    }

    /// W17 step 2 / AC1's read-at-setup pin — the ORDER design verified
    /// against the registry (measured at this ticket: tauri-2.12.7
    /// `app.rs:2691` builds the config windows, `:2697` runs the setup
    /// closure, both from the `Ready` arm at `:1443`, i.e. before any frame
    /// can paint). The setup closure must: read the record FIRST, seed the
    /// session copies, build the menu (both mark sets from the record), apply
    /// the stored pin — and all of it before the first possible render
    /// (`launch_from_cold_argv`, which can spawn the open thread). Sliced
    /// from the SAME non-self-satisfying source the sibling pins use.
    #[test]
    fn setup_reads_the_record_builds_marks_from_it_then_pins_the_theme() {
        let source = menu_source_without_tests();
        let start = source
            .find(".setup(|app|")
            .unwrap_or_else(|| panic!("main.rs: expected the `.setup(|app|` closure"));
        let setup_end = source[start..]
            .find(".on_page_load(")
            .map(|offset| start + offset)
            .unwrap_or_else(|| panic!("main.rs: expected `.on_page_load(` after setup"));
        let setup = &source[start..setup_end];

        let read = setup
            .find("settings::view_settings(app.handle())")
            .expect("W17 step 1: setup reads the record");
        let marks = setup
            .find("build_open_menu(app, &stored)")
            .expect("W17 step 2: both mark sets are built from the record");
        let pin = setup
            .find("pin_theme(app.handle(), stored.skin)")
            .expect("W17 step 2: the stored skin pin is applied via set_theme");
        assert!(
            read < marks && marks < pin,
            "W17 step 2's order — read the record, build the marks from it, then pin \
             (read@{read}, marks@{marks}, pin@{pin})",
        );

        // The session copies seed inside the same closure, and everything is
        // in place before anything can render: `launch_from_cold_argv` is the
        // first path that may emit (the open thread), so it comes last.
        assert!(
            setup.contains("settings::seed(&stored)"),
            "W17 step 4's session copies (skin +, since O36, recents) are seeded from the \
             record at setup",
        );
        let seed_layout = setup
            .find("pipeline::seed_layout(stored.layout)")
            .expect("T-037's hand-off: the record seeds the shell's current layout");
        // AR-11 / P1 item 3 (FR-048): the geometry applies shell-side and
        // the session restores lazily - both BEFORE the first possible
        // render, and the argv document still wins the launch (the
        // session's active path is the fallback).
        let geometry = setup
            .find("apply_window_geometry(app.handle(), &stored)")
            .expect("P1 item 3: the stored geometry applies at setup");
        let session = setup
            .find("restore_session(app.handle(), &stored)")
            .expect("P1 item 3: the session restores at setup");
        let launch = setup
            .find("launch_from_cold_argv(app, document.or(session_active))")
            .expect("setup cold-starts the argv intake (the session's active is the fallback)");
        assert!(
            pin < launch && seed_layout < launch && geometry < launch && session < launch,
            "marks, pin, the seeded layout, the geometry and the session all land before \
             the first possible render",
        );
    }

    /// W17 step 4 / the dispatch row's write cell (design's split table,
    /// "skin ⇒ mark + record write + `set_theme`; layout ⇒ mark + record
    /// write + a view-only `Render`"): BOTH selection arms write the record
    /// in the same motion that moves the mark — write-on-SELECT, never a quit
    /// hook (W17 step 5: "Quit: writes nothing"). Each arm composes the
    /// record's two keys from the session copy it does NOT own (skin arm ←
    /// `pipeline::current_layout`, layout arm ← `settings::current_skin`), so
    /// neither value is ever written from two sources. The arms are sliced
    /// apart so each assertion can only be satisfied by ITS arm.
    #[test]
    fn both_menu_selection_arms_write_the_settings_record() {
        let source = menu_source_without_tests();
        let start = source
            .find("fn dispatch_menu_action(")
            .unwrap_or_else(|| panic!("main.rs: expected `fn dispatch_menu_action(`"));
        let end = source[start..]
            .find("fn persist_view_settings(")
            .map(|offset| start + offset)
            .unwrap_or_else(|| {
                panic!("main.rs: expected `fn persist_view_settings(` after dispatch")
            });
        let dispatch = &source[start..end];
        let layout_arm_at = dispatch
            .find("MenuAction::Layout(layout) =>")
            .expect("the dispatch covers FR-024's layout ids");
        let (skin_arm, layout_arm) = dispatch.split_at(layout_arm_at);

        assert_eq!(
            skin_arm
                .matches("persist_view_settings(app, record)")
                .count(),
            1,
            "W12 step 3 / W17 step 4: the SKIN arm writes the record",
        );
        assert!(
            skin_arm.contains("marks.skins.apply(skin)")
                && skin_arm.contains("pin_theme(app, skin)")
                && skin_arm.contains("layout: pipeline::current_layout()"),
            "W12 step 3: the skin arm marks, writes (chosen skin + the shell's current \
             layout) and pins",
        );

        assert_eq!(
            layout_arm
                .matches("persist_view_settings(app, record)")
                .count(),
            2,
            "W12 step 3b / W17 step 4 + O44: the LAYOUT arm writes the record - its \
             own compose AND the security toggle's (both arms persist through the \
             same call)",
        );
        assert!(
            layout_arm.contains("skin: settings::current_skin()")
                && layout_arm.contains("pipeline::select_layout(app, layout)"),
            "W12 step 3b: the layout arm marks, writes (the shell's current skin + chosen \
             layout) and emits the view-only render",
        );
    }

    /// AR-7's webview-side pins (DS-035): the link-tooltip pass, the viewer
    /// context menu shipping (branch B), the link row's tab-marker swap,
    /// and the payload-anchor landing - source pins over the ONE surface,
    /// headless per the row's wording.
    #[test]
    fn the_link_affordances_and_the_anchor_landing_are_pinned_in_the_surface_source() {
        let surface = read_repo_file("../frontend/render-surface/render-surface.ts");
        assert!(
            surface.contains("function applyLinkPresentation("),
            "FR-043 (+ O48's visual half): the link presentation pass exists at the \
             present seam - tooltips AND the external-link classification",
        );
        assert!(
            surface.contains("\"mv-link-external\"") && surface.contains("href.includes(\"://\")"),
            "O48: EXTERNAL links (scheme-carrying, unmarked) wear the skin's external \
             tone; local (marked) links keep the default",
        );
        assert!(
            surface.contains("a[href^='#']") && surface.contains("scrollToHeading(destination)"),
            "FR-045's same-page half: fragment links jump IN THE PAGE through the \
             paginator-aware scroll (never a native fragment navigation)",
        );
        // The math render's DELIMITER STRIP (the regression this pin exists
        // for): `data-mv-source` carries the ORIGINAL markup with its `$`/
        // `$$` delimiters (mdcore's copy contract - FR-013(iii)), and KaTeX
        // (every version) rejects `$` inside math mode - so the render arm
        // MUST strip one wrapper pair before katex.render. A "simplification"
        // that passes `source` through unstripped fails HERE, at the gate,
        // instead of silently badging every formula in the app.
        assert!(
            surface.contains(r#"source.replace(/^\$\$([\s\S]*)\$\$$/, "$1")"#)
                && surface.contains(r#"source.replace(/^\$([\s\S]*)\$$/, "$1")"#),
            "the math arm strips one delimiter pair (display $$..$$ and inline $..$) \
             before KaTeX - the copy attribute keeps the original markup",
        );
        {
            // The BACKSLASH forms live in mdcore now (the established
            // practice: normalize before parse - the parser CONSUMES the
            // escape backslashes, so post-parse detection cannot see the
            // pair). The pin follows the behavior to its home.
            let core = read_repo_file("../mdcore/src/lib.rs");
            assert!(
                core.contains("fn normalize_backslash_math(")
                    && core.contains("Some(b'(') | Some(b')')"),
                "the backslash math delimiters (\\(..\\) / \\[..\\]) are normalized \
                 in mdcore before parse (C-009's established solution)",
            );
        }
        // P0 item 4 - lazy mermaid: the engine is NOT a launch script (the
        // 2.6 MB parse is owed only by documents that contain diagrams), and
        // the surface injects it on first use.
        assert!(
            surface.contains("function ensureMermaid(")
                && surface.contains("script.src = \"./assets/mermaid.min.js\""),
            "the mermaid engine is injected on first use (the established lazy \
             pattern), never loaded at launch",
        );
        assert!(
            surface.contains("let mermaidQueue: Promise<unknown>")
                && surface.contains("mermaidQueue.then("),
            "mermaid renders are SERIALIZED (the established pattern - render is \
             not reentrant; concurrent calls corrupt each other's diagrams)",
        );
        {
            let html = read_repo_file("../frontend/index.html");
            assert!(
                !html.contains("assets/mermaid.min.js"),
                "index.html carries NO static mermaid script tag (the lazy-load \
                 contract: a diagram-less document never parses the engine)",
            );
            assert!(
                !html.contains("assets/katex.min.js") && html.contains("katex.min.css"),
                "index.html carries NO static katex.min.js script tag (lazy JS on first \
                 math block) while katex.min.css stays linked for math layout",
            );
            assert!(
                surface.contains("function ensureKatex(")
                    && surface.contains("script.src = \"./assets/katex.min.js\""),
                "KaTeX JS is injected on first math block through one single-flight helper",
            );
        }
        assert!(
            surface.contains("katex.render(formula,") && !surface.contains("katex.render(source,"),
            "KaTeX renders the STRIPPED formula, never the raw placeholder source",
        );
        assert!(
            surface.contains("findSlugTolerantAnchor")
                && surface.contains(r#"replace(/-+/g, "-")"#),
            "the fragment jump forgives slug drift (punctuation-run differences) - \
             exact ids win first, then the normalized match",
        );
        assert!(
            surface.contains("decodeURIComponent(href.slice"),
            "FR-043: the marked target is shown DECODED - the verbatim markdown target, \
             never the marker bytes",
        );
        assert!(
            surface.contains("const VIEWER_CONTEXT_MENU: boolean = true;"),
            "FR-044: branch B ships - the viewer's menu replaces the engine's over the \
             document (the owner's removal decree)",
        );
        assert!(
            surface.contains("`/__mv_open_tab/?h=${"),
            "FR-044: the link row navigates the tab-marker form - the encoded target \
             rides unchanged",
        );
        assert!(
            surface.contains("function jumpToPayloadAnchor("),
            "AC-053: the payload's optional anchor lands on the heading after the paint",
        );
    }

    /// W14 step 4's headless home (design's webview-side row: "headless =
    /// lint/typecheck counted zero with the handler present, plus the
    /// `localStorage` key's presence in the source"): the zoom value lives in
    /// the webview's own `localStorage` key `zoom` — restored at module load
    /// and written on every applied step (DS-020's ownership row: the one
    /// value only the page ever sees is the one value the page stores). The
    /// live restore/chord observations are AC-023's owner-run step.
    #[test]
    fn zoom_restores_from_and_writes_the_webview_localstorage_key() {
        let surface = read_repo_file("../frontend/render-surface/render-surface.ts");
        assert!(
            surface.contains("const ZOOM_STORAGE_KEY = \"zoom\""),
            "DS-020: the page's store is the `localStorage` key `zoom` (exactly one key)",
        );
        assert!(
            surface.contains("window.localStorage.getItem(ZOOM_STORAGE_KEY)"),
            "W14 step 4: the module READS the key at load, before any content can exist",
        );
        assert!(
            surface.contains("window.localStorage.setItem(ZOOM_STORAGE_KEY"),
            "W14 step 4: every applied zoom step WRITES the key back",
        );
    }

    /// DS-022's step relay, headless half — design's webview-side W14 row:
    /// "headless = lint/typecheck counted zero **with the handler present**,
    /// plus the `localStorage` key's presence in the source … and the
    /// round-trip samples pinning `view.zoom`" (the samples are the
    /// contract's own half, pinned in `ipc-contract`; this is the handler
    /// presence check). The view-only `view.zoom` step reaches the page
    /// through `present` and runs the SAME functions the chords run —
    /// `in`/`out` ⇒ `stepZoom(±1)`, `reset` ⇒ `resetZoom()` — so FR-018's
    /// "two routes, one behavior" holds by construction and FR-025's single
    /// persisted value follows from the step functions' own write (the
    /// sibling test above pins that write).
    #[test]
    fn the_view_zoom_step_relays_into_the_chord_step_functions() {
        let surface = read_repo_file("../frontend/render-surface/render-surface.ts");
        assert!(
            surface.contains("applyViewZoom(settings.zoom)"),
            "DS-022: `present` must apply the one-shot `view.zoom` step whenever a message \
             carries one (view-only or document render)",
        );
        let start = surface
            .find("function applyViewZoom(")
            .expect("DS-022: the surface carries the menu zoom-step relay");
        let body: String = surface[start..].chars().take(500).collect();
        assert!(
            body.contains("if (step === undefined) return;"),
            "DS-022 invariant (i): an ABSENT step is a no-op — a state delivery or a re-render \
             replays no step (got: {body})",
        );
        assert!(
            body.contains("resetZoom()") && body.contains("stepZoom(step === \"in\" ? 1 : -1)"),
            "DS-022 (b): the relay routes into the SAME step functions the chords run — \
             one implementation, two triggers (got: {body})",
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
    /// calls — no contract, capability or floor line moved with it. The
    /// **seven** crossing messages are pinned where they are declared
    /// (command 4's ipc-contract lane); what is pinned here is that no
    /// further `emit`/`invoke` route appeared in the drop path: both arms
    /// reach `run_drop`, and `run_drop` is the module that already owned the
    /// chain. O36 item 24's acknowledgment rides these arms WITHOUT adding a
    /// route: the `drag_ack` calls go through `pipeline`'s one emit path, so
    /// the `.emit(` scan below stays green and gains nothing. T-055 extends
    /// the scan to `invoke(` — the doc comment below always named it, the
    /// assertion only ever checked the two emits (T-053's review follow-up
    /// (3): no pin scanned `invoke(` inside the window-event arms), and the
    /// DS-026 sync now rides those arms.
    #[test]
    fn drop_arms_add_no_new_crossing_route() {
        let source = builder_source();
        for (start, end) in [
            (".on_window_event(|", ".run(tauri::generate_context!())"),
            (".on_webview_event(|", ".on_window_event(|"),
        ] {
            let arm = arm_body(&source, start, end);
            assert!(
                !arm.contains("emit_to(") && !arm.contains(".emit(") && !arm.contains("invoke("),
                "T-035/AD-009 (invoke( extension: T-053's review follow-up (3) / T-055): a \
                 drop arm must not reach the frontend — no `.emit(`, `emit_to(` or `invoke(` \
                 route; the drop re-enters `run_drop` only (contract stays SEVEN, \
                 AR-3/T-079 — and item 24's `drag_ack` rides pipeline's existing emit \
                 path, never one of these arms)",
            );
        }
    }
}

// T-036's pin lane — FR-017's menu-label rule (O22's visibility demand):
// a File entry whose feature has a keyboard route DISPLAYS that route in its
// label, as TEXT. Both halves are pinned together: the chord text sits in all
// THREE File labels (`Open…\tCtrl+O` since T-037 / W12 step 1, plus
// `Print…\tCtrl+P` and `Reload\tCtrl+R`) AND their accelerator argument stays
// `None::<&str>` — "The text is a label, never an accelerator: T-023's
// measured finding stands" — so this pin fails both when a chord text leaves a
// label and when someone converts a label into an accelerator object. Same
// non-self-satisfying slice T-026 (`menu_dispatch`) and T-035 (`drop_listener`)
// use: the assertions read only the builder code above the first
// `#[cfg(test)]`.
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

    /// FR-017's menu-label rule, both halves in one pin (T-036, extended by
    /// T-037): ALL THREE File entries carry their chord IN THE LABEL —
    /// `"Open…\tCtrl+O"` (W12 step 1's retirement of Open's accelerator —
    /// T-034's design), `"Print…\tCtrl+P"` and `"Reload\tCtrl+R"`, the tab
    /// column muda itself writes for a native accelerator, so the chord lands
    /// right-aligned in the accelerator column — and no entry carries an
    /// accelerator object (`None::<&str>` everywhere): the label informs, the
    /// frontend chord acts (T-023's measured finding stands). Open…'s former
    /// `Some("CmdOrCtrl+O")` is now a FAILING shape here, which is the point
    /// of moving it in the same motion.
    #[test]
    fn file_entry_labels_carry_the_chord_and_no_accelerator_object_is_added() {
        let source = builder_source();
        for (id, label) in [
            ("open", "\"Open…\\tCtrl+O\""),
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
            assert!(
                !entry.contains("Some(\"CmdOrCtrl+O\")"),
                "W12 step 1 / T-034: Open…'s declared accelerator retired — its chord \
                 rides the label as text now (got: {entry})",
            );
        }
    }

    /// O24/O25's half of the same rule, extended by T-046 — W12 step 1's
    /// supersession: the label rule binds *any* entry whose feature has a
    /// keyboard route, so the plain fullscreen and zoom entries carry their
    /// chord as LABEL TEXT (`F11`, `Ctrl++`, `Ctrl+-`, `Ctrl+0`) with no
    /// declared accelerator — while `About` (no keyboard route at all) and
    /// the skin/layout entries (no route either) carry no chord text. The two
    /// halves fail together: a chord that moves into an accelerator object,
    /// or a chord that leaves a label, breaks here.
    #[test]
    fn fullscreen_and_zoom_labels_carry_their_chord_text_and_about_carries_none() {
        let source = builder_source();
        for (id, label) in [
            ("fullscreen", "\"Full Screen\\tF11\""),
            ("zoom-in", "\"Zoom In\\tCtrl++\""),
            ("zoom-out", "\"Zoom Out\\tCtrl+-\""),
            ("zoom-reset", "\"Reset\\tCtrl+0\""),
        ] {
            let entry = entry_line(&source, id);
            assert!(
                entry.contains(label),
                "FR-017/FR-016: the {id} entry's label must carry its chord as TEXT \
                 (expected {label} in: {entry})",
            );
            assert!(
                entry.contains("None::<&str>"),
                "FR-017: the {id} entry keeps no accelerator object — the text is a label, \
                 never an accelerator (got: {entry})",
            );
        }

        let about = entry_line(&source, "about");
        assert!(
            about.contains("\"About\"") && !about.contains('\t'),
            "FR-017: About has no keyboard route, so its label is bare — no chord text \
             (got: {about})",
        );
    }

    /// O36 items 13/21 → AR-3 (T-079) — the two labels whose chord text
    /// FLEW with the grant: `Back\tAlt+←` and `Close\tCtrl+W`. FR-017 shows
    /// routes that ARE, and FR-031's own clause ("Back's menu entry carries
    /// NO chord text **while no chord exists**") flips exactly when the arm
    /// exists — so this pin asserts BOTH halves together: the label carries
    /// the chord **and** the bridge ships the arm that acts on it (the
    /// `Alt+ArrowLeft` → `"back"` and Ctrl+W → `"close_document"` keydown
    /// arms, T-081's wire lane). The accelerator argument stays
    /// `None::<&str>` (T-023: the text informs, the frontend chord acts).
    #[test]
    fn back_and_close_labels_carry_their_chords_and_the_bridge_arms_act_on_them() {
        let source = builder_source();
        for (id, label) in [
            ("back", "\"Back\\tAlt+←\""),
            ("close", "\"Close\\tCtrl+W\""),
        ] {
            let entry = entry_line(&source, id);
            assert!(
                entry.contains(label),
                "FR-017 (label truth, flipped by AR-3's grant): the {id} entry must carry \
                 its NOW-EXISTING chord as TEXT (expected {label} in: {entry})",
            );
            assert!(
                entry.contains("None::<&str>"),
                "FR-017: the {id} entry keeps no accelerator object (got: {entry})",
            );
        }

        let bridge_path =
            std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../frontend/bridge/bridge.ts");
        let bridge = std::fs::read_to_string(&bridge_path)
            .unwrap_or_else(|e| panic!("cannot read {}: {e}", bridge_path.display()));
        assert!(
            bridge.contains("keyboardEvent.key === \"ArrowLeft\"") && bridge.contains("\"back\""),
            "the label's truth half: the bridge ships the Alt+ArrowLeft arm emitting the \
             field-less `back` message (AR-3's sixth)",
        );
        assert!(
            bridge.contains("close_document"),
            "the label's truth half: the bridge ships the Ctrl+W arm emitting \
             `close_document` (AR-3's seventh)",
        );
    }
}

// ---------------------------------------------------------------------------
// T-082's own pin lane — the O36 shell rows this ticket builds (design rows
// 1 / 4 / 5+22 / 11 / 12+13 / 16 / 17 / 18 / 21+23 / 24 → DS-027 + DS-028).
// Same non-self-satisfying slice discipline as `menu_dispatch` /
// `drop_listener` / `menu_labels`: the assertions read the builder code above
// the first `#[cfg(test)]`, plus the sibling files each row's seam names
// (pipeline.rs, state.rs, settings.rs, messages.ts, bridge.ts, Cargo.toml,
// tauri.conf.json) — never the test modules themselves.
// ---------------------------------------------------------------------------
#[cfg(test)]
mod o36_shell_pins {
    use super::MenuAction;

    fn read_repo_file(relative: &str) -> String {
        let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join(relative);
        // Line-ending-immune by construction: a fresh clone on Windows
        // checks out CRLF (autocrlf), this repo stores LF - a needle that
        // spans a line must match EITHER tree (the v0.7.0 CI catch).
        std::fs::read_to_string(&path)
            .unwrap_or_else(|e| panic!("cannot read {}: {e}", path.display()))
            .replace("\r\n", "\n")
    }

    /// `main.rs`'s source before the first `#[cfg(test)]` — the code the app
    /// actually runs (the slice the sibling pins use).
    fn menu_source_without_tests() -> String {
        let source = read_repo_file("src/main.rs");
        let tests_at = source
            .find("#[cfg(test)]")
            .unwrap_or_else(|| panic!("main.rs: expected a `#[cfg(test)]` module"));
        source[..tests_at].to_string()
    }

    /// One source region, `start` inclusive to the next `end` (exclusive) —
    /// so an assertion can only be satisfied by the block between them.
    fn region<'a>(source: &'a str, start: &str, end: &str) -> &'a str {
        let start_at = source
            .find(start)
            .unwrap_or_else(|| panic!("main.rs: expected `{start}`"));
        let end_at = source[start_at + start.len()..]
            .find(end)
            .map(|offset| start_at + start.len() + offset)
            .unwrap_or_else(|| panic!("main.rs: expected `{end}` after `{start}`"));
        &source[start_at..end_at]
    }

    /// A sibling file's region (same start/end rule) — for pipeline.rs /
    /// state.rs seams whose body the row pins.
    fn sibling_region(file: &str, start: &str, end: &str) -> String {
        let source = read_repo_file(file);
        let start_at = source
            .find(start)
            .unwrap_or_else(|| panic!("{file}: expected `{start}`"));
        let end_at = source[start_at + start.len()..]
            .find(end)
            .map(|offset| start_at + start.len() + offset)
            .unwrap_or_else(|| panic!("{file}: expected `{end}` after `{start}`"));
        source[start_at..end_at].to_string()
    }

    /// Every `<Type>::<Ident>` the shell source uses for one contract type —
    /// the SET of wire values this side can ever emit, as identifiers.
    fn variants_in(source: &str, type_name: &str) -> Vec<String> {
        let needle = format!("{type_name}::");
        let mut found = Vec::new();
        let mut from = 0;
        while let Some(at) = source[from..].find(&needle) {
            let start = from + at + needle.len();
            let ident: String = source[start..]
                .chars()
                .take_while(|ch| ch.is_alphabetic() || *ch == '_')
                .collect();
            if !ident.is_empty() {
                found.push(wire_name(&ident));
            }
            from = start + ident.len();
        }
        found.sort();
        found.dedup();
        found
    }

    /// `SelectAll` → `select_all` (serde's snake_case — the same spelling the
    /// wire uses, derived so the comparison cannot hard-code both sides).
    fn wire_name(ident: &str) -> String {
        let mut out = String::new();
        for (index, ch) in ident.char_indices() {
            if ch.is_uppercase() {
                if index > 0 {
                    out.push('_');
                }
                out.extend(ch.to_lowercase());
            } else {
                out.push(ch);
            }
        }
        out
    }

    /// The quoted values of one `export type X = "a" | "b";` line in
    /// `messages.ts` — the MIRROR's declared vocabulary, parsed not quoted.
    fn ts_union(source: &str, type_name: &str) -> Vec<String> {
        let at = source
            .find(&format!("export type {type_name}"))
            .unwrap_or_else(|| panic!("messages.ts: expected `export type {type_name}`"));
        let end = source[at..]
            .find(';')
            .map(|offset| at + offset)
            .unwrap_or_else(|| panic!("messages.ts: unterminated `{type_name}` declaration"));
        let line = &source[at..end];
        let mut values = Vec::new();
        let mut rest = line;
        while let Some(quote) = rest.find('"') {
            rest = &rest[quote + 1..];
            let close = rest
                .find('"')
                .unwrap_or_else(|| panic!("messages.ts: unterminated string in {type_name}"));
            values.push(rest[..close].to_string());
            rest = &rest[close + 1..];
        }
        values.sort();
        values
    }

    /// Walk every file under `frontend/` (the negative pin's scope — row 1
    /// pin (c): "no `document.title` write anywhere in `frontend/`").
    fn frontend_files() -> Vec<std::path::PathBuf> {
        fn walk(dir: &std::path::Path, out: &mut Vec<std::path::PathBuf>) {
            let entries = std::fs::read_dir(dir)
                .unwrap_or_else(|e| panic!("cannot read {}: {e}", dir.display()));
            for entry in entries.flatten() {
                let path = entry.path();
                if path.is_dir() {
                    walk(&path, out);
                } else {
                    out.push(path);
                }
            }
        }
        let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../frontend");
        let mut files = Vec::new();
        walk(&root, &mut files);
        files
    }

    /// Item 4 — the four mnemonic markers, both halves in one pin (row 4's
    /// (a) + (b)): every TOP-LEVEL submenu is built with its `&`, no
    /// plain-literal top level survives anywhere, no leaf/submenu label
    /// below the top level carries a `&` (requirements fixes exactly the
    /// top-level set), and no declared accelerator object reappeared (the
    /// negative T-023's record buys).
    #[test]
    fn the_four_top_level_labels_carry_mnemonics_and_no_accelerator_came_back() {
        let source = menu_source_without_tests();
        for marker in ["&File", "&Edit", "&View", "&Help"] {
            let declared = format!("\"{marker}\"");
            assert!(
                source.contains(&declared),
                "item 4: the top-level submenu is built with its mnemonic marker \
                 ({declared}) — the label itself, wherever rustfmt puts it",
            );
            let plain = format!("\"{}\"", marker.strip_prefix('&').expect("& marker"));
            assert!(
                !source.contains(&plain),
                "item 4: the plain-literal top level is GONE — {plain} must not appear \
                 (the & is the declaration now)",
            );
        }
        for sub_label in ["\"&Skins\"", "\"&Display\"", "\"&About\"", "\"&Find\""] {
            assert!(
                !source.contains(sub_label),
                "item 4: submenus and leaf labels take NO `&` — {sub_label} must not appear",
            );
        }
        // The negative (row 4 pin (b)) over CODE only: the build docs quote
        // the retired `Some("CmdOrCtrl+O")` as history, so comment lines are
        // filtered out and the assertion lands on what the app builds.
        let code: String = source
            .lines()
            .filter(|line| !line.trim_start().starts_with("//"))
            .collect::<Vec<&str>>()
            .join("\n");
        assert!(
            !code.contains("Some(\"CmdOrCtrl+"),
            "item 4 pin (b): no declared accelerator argument reappears anywhere — \
             the label carries the chord, the frontend chord acts (T-023)",
        );
    }

    /// Items 5 + 22 — the Edit menu's envelope sends, and AC2's exactness
    /// requirement (the shell's action set MUST equal the wire's, never an
    /// invented value): the three arms route through the one view-only emit
    /// path with `ViewAction::{OpenFind, SelectAll, Copy}`, and the SET of
    /// wire names this side can emit is compared against `messages.ts`'s
    /// own unions — parsed from the mirror, not quoted from memory — for all
    /// THREE one-shot field types (DS-027's whole vocabulary: `action`,
    /// `fit_width`, `drag`).
    #[test]
    fn the_edit_menu_sends_exactly_the_wires_action_set() {
        let source = menu_source_without_tests();
        let pipeline = read_repo_file("src/pipeline.rs");
        let combined = format!("{source}\n{pipeline}");

        let arms = region(&source, "MenuAction::Find =>", "MenuAction::FitWidth =>");
        for call in [
            "pipeline::ViewField::Action(ViewAction::OpenFind)",
            "pipeline::ViewField::Action(ViewAction::SelectAll)",
            "pipeline::ViewField::Action(ViewAction::Copy)",
        ] {
            assert!(
                arms.contains(call),
                "items 5/22: the Edit dispatch must emit {call} through the view-only path \
                 (got: {arms})",
            );
        }
        for forbidden in [
            "set_checked",
            "store_view_settings",
            "persist_view_settings",
        ] {
            assert!(
                !arms.contains(forbidden),
                "DS-027: an Edit click writes nothing — no mark, no record \
                 (`{forbidden}` must not appear; got: {arms})",
            );
        }

        // THE EXACT-SET COMPARISON (AC2): derived snake_case on our side,
        // parsed union on the mirror's — set equality, both directions.
        let mirror = read_repo_file("../frontend/contract/messages.ts");
        for type_name in ["ViewAction", "FitCommand", "DragCommand"] {
            let shell = variants_in(&combined, type_name);
            let wire = ts_union(&mirror, type_name);
            assert_eq!(
                shell, wire,
                "the shell's `{type_name}` values must EQUAL messages.ts's union, byte \
                 for byte (no invented value, none missing)",
            );
            assert!(
                !shell.is_empty(),
                "`{type_name}` must actually be used shell-side"
            );
        }
    }

    /// Items 1/11/12/16/23 — DS-028's ONE seam, in full: `present` titles
    /// the window INSIDE the transition section (before `stage`, so a held
    /// first payload still titles), syncs the File menu from the same state,
    /// and takes the pending recents write; `sync_file_menu` writes the
    /// three enable flags through ONE helper (row 12 pin (d): no other
    /// `set_enabled` call exists anywhere, so the flags cannot go stale
    /// outside the seam) and rebuilds the recent tail from the SESSION list
    /// (row 11 pin (b): built from the store, `recent-{i}` ids, bounded by
    /// the cap); `persist_recent` composes all THREE record keys so a
    /// skin/layout write can never drop the list.
    /// Items 1/11/12/16/23 - DS-028's ONE seam, in full: `present` captures
    /// the window title and the File menu's inputs from the transitioned
    /// state INSIDE the lock section (before `stage`, so a held first
    /// payload still titles), then performs the cross-thread UI writes only
    /// AFTER the state guard is released - the v0.4.0 freeze fix:
    /// `set_title` waits for the UI thread (WM_SETTEXT), and the UI thread
    /// takes this very lock in `flush_pending_after_page_load`, so holding
    /// the lock across the write is the cold-start double-click deadlock
    /// (the 2026-11-30 freeze: the intake trace stopped at `read OK`,
    /// behind the block). `sync_file_menu` writes the three enable flags
    /// through ONE helper (row 12 pin (d): no other `set_enabled` call
    /// exists anywhere, so the flags cannot go stale outside the seam) and
    /// rebuilds the recent tail from the SESSION list (row 11 pin (b):
    /// built from the store, `recent-{i}` ids, bounded by the cap);
    /// `persist_recent` composes all THREE record keys so a skin/layout
    /// write can never drop the list.
    #[test]
    fn present_titles_and_syncs_the_menu_at_the_seam_the_design_names() {
        let source = menu_source_without_tests();

        // The seam itself is pipeline.rs's (row 1's seam line: "present() →
        // shell.title() in state.rs" + the sync call beside it).
        let present = sibling_region("src/pipeline.rs", "fn present(", "/// The watcher's sink");
        let capture_at = present
            .find("let title = shell.title()")
            .expect("item 1: present captures the title from the transitioned state");
        let stage_at = present
            .find("shell.stage(payload)")
            .expect("the presentation gate's stage call");
        let apply_at = present
            .find(".set_title(&title)")
            .expect("item 1: present's body carries the set_title call");
        let arms_at = present
            .find("match staged {")
            .expect("present matches the staging verdict");
        assert!(
            capture_at < stage_at && stage_at < apply_at && apply_at < arms_at,
            "the freeze fix (v0.4.0): title captured before stage (a held first \
             payload still titles) but WRITTEN only after the state section has \
             closed and before the staged arms - no lock is held across the \
             cross-thread set_title (capture@{capture_at}, stage@{stage_at}, \
             apply@{apply_at}, arms@{arms_at})",
        );
        // O44 / AR-6: the asset route's resolve root is the DOCUMENT
        // DIRECTORY (the parent of the presented file), never the file
        // itself - the live defect behind "README.md\images\...".
        assert!(
            present.contains("as_deref()\n                .and_then(std::path::Path::parent)"),
            "the asset route resolves against the document's PARENT directory \
             (the seam feeds the dir, never the file)",
        );
        for seam in [
            "shell.title()",
            "crate::sync_file_menu(app, menu_back_depth, menu_forward_depth, menu_presented)",
            "shell.take_recent_change()",
            "crate::persist_recent(app)",
        ] {
            assert!(
                present.contains(seam) || source.contains(seam),
                "DS-028's seam must carry `{seam}` (present: {present})",
            );
        }

        let sync = region(&source, "fn sync_file_menu(", "/// One enable write");
        for entry in ["&menu.back", "&menu.close", "&menu.properties"] {
            assert!(
                sync.contains(&format!("set_entry_enabled({entry}")),
                "DS-028 (4): sync_file_menu computes the enable for {entry} \
                 (flags are built at the one seam as the state itself)",
            );
        }
        assert_eq!(
            source.matches("set_entry_enabled(&menu.").count(),
            4,
            "DS-028 (4): exactly four enable writes (Back, Forward, Close, \
             Properties), all inside the seam",
        );
        assert_eq!(
            source.matches(".set_enabled(").count(),
            1,
            "row 12 pin (d): the ONE helper's own call — no other set_enabled site \
             exists, so an enable flag can never be written outside sync_file_menu",
        );
        for tail in [
            "settings::recent()",
            "format!(\"recent-{index}\")",
            "take(settings::RECENT_CAP)",
            "menu.file.append(&item)",
        ] {
            assert!(
                sync.contains(tail),
                "item 11 pin (b): the File menu's recent tail is built from the store \
                 with `{tail}` (got: {sync})",
            );
        }

        let recent_arm = region(
            &source,
            "MenuAction::Recent(index) =>",
            "/// W17 step 4's write-on-select",
        );
        assert!(
            recent_arm.contains("recent.get(index)")
                && recent_arm.contains("run_open(app, std::path::Path::new(path))"),
            "item 11: `recent-{{i}}` is bounds-checked against the session list and \
             re-enters the ONE open pipeline (got: {recent_arm})",
        );

        let persist = region(&source, "fn persist_recent(", "/// The menu bar");
        for key in [
            "skin: settings::current_skin()",
            "layout: pipeline::current_layout()",
            "recent: settings::recent()",
            "remote_images: settings::remote_images()",
        ] {
            assert!(
                persist.contains(key),
                "DS-028 (3) + O44: the write composes `{key}` - the record always carries \
                 all four keys (got: {persist})",
            );
        }

        // The pipeline/state halves of the same seam: the pop + Keep mode,
        // the close transition, and the departure rule live where the design
        // names them.
        let open_back = sibling_region(
            "src/pipeline.rs",
            "pub fn open_back(",
            "/// AR-8's granted NINTH",
        );
        assert!(
            open_back.contains("step_back()")
                && open_back.contains("run_navigate_in_tab(app, &target, None, false)"),
            "items 12/13 (restated per tab by FR-045/O47): Back pops the ACTIVE tab's own \
             stack and navigates THAT TAB IN PLACE (never a new tab, never a \
             sibling teleport; no departure note - stepping back never grows \
             the back stack) (got: {open_back})",
        );
        let open_forward = sibling_region(
            "src/pipeline.rs",
            "pub fn open_forward(",
            "/// AR-4's eighth message's dispatch",
        );
        assert!(
            open_forward.contains("step_forward()")
                && open_forward.contains("run_navigate_in_tab(app, &target, None, false)"),
            "O47: Forward is the MIRROR step on the ACTIVE tab's own forward stack \
             (got: {open_forward})",
        );
        let close = sibling_region(
            "src/pipeline.rs",
            "pub fn close_document(",
            "/// The state-transition",
        );
        assert!(
            close.contains("shell.close_document()") && close.contains("RenderPayload::Empty"),
            "items 21/23: Close runs the close transition and stages DS-027's `Empty` \
             re-present through the same gate (got: {close})",
        );
        let state = read_repo_file("src/state.rs");
        for seam in [
            "pub fn note_departure(",
            "pub fn step_back(",
            "pub fn step_forward(",
            "pub fn back_depth(",
            "pub fn forward_depth(",
            "pub fn close_document(",
            "settings::note_recent(&path)",
        ] {
            assert!(
                state.contains(seam),
                "state.rs carries the history/close/recents seam `{seam}` \
                 (row 11/12/23's state halves)",
            );
        }
    }

    /// Item 1, both remaining halves: (b) the config pin — `APP_TITLE` equals
    /// `tauri.conf.json`'s window title (the two spellings cannot drift);
    /// (c) the frontend negative — NOTHING under `frontend/` writes
    /// `document.title` (NAME out to the title bar, never the name into the
    /// webview). The title's derivation half (file_name only) is state.rs's
    /// unit.
    #[test]
    fn the_app_title_matches_the_config_and_the_frontend_never_titles() {
        let config = read_repo_file("tauri.conf.json");
        let title_at = config
            .find("\"title\":")
            .expect("tauri.conf.json: the window carries a title");
        let title_line = &config[title_at
            ..config[title_at..]
                .find('\n')
                .map_or(config.len(), |o| title_at + o)];
        assert!(
            title_line.contains(&format!("\"{}\"", super::APP_TITLE)),
            "item 1 pin (b): APP_TITLE must equal tauri.conf.json's window title — \
             one constant, one config value, no drift (got: {title_line})",
        );

        let mut offenders = Vec::new();
        for file in frontend_files() {
            let bytes = std::fs::read(&file).unwrap_or_default();
            let text = String::from_utf8_lossy(&bytes);
            if text.contains("document.title") {
                offenders.push(file.display().to_string());
            }
        }
        assert!(
            offenders.is_empty(),
            "item 1 pin (c): no `document.title` write anywhere in frontend/ \
             (the title is the shell's alone) — offenders: {offenders:?}",
        );
    }

    /// Items 16 + 17 — the two About-pattern dialogs, each shell-side and
    /// each crossing nothing (the DS-024 sibling rule), plus row 16 pin (c)'s
    /// dependency: `chrono` is declared in `src-tauri/Cargo.toml` (its
    /// license work is gate 6's: already in Cargo.lock, ids 1–2 of the
    /// approved sixteen, credits regenerated with the manifest edit).
    #[test]
    fn the_properties_and_shortcuts_dialogs_are_shell_side_and_cross_nothing() {
        let source = menu_source_without_tests();

        let properties = region(&source, "fn show_properties", "fn show_shortcuts");
        for required in [
            "std::fs::metadata(&path)",
            "format_local_timestamp(modified)",
            ".title(\"Properties\")",
            ".show(|_| {})",
        ] {
            assert!(
                properties.contains(required),
                "item 16: show_properties must carry `{required}` (got: {properties})",
            );
        }
        assert!(
            !properties.contains("blocking_show"),
            "DS-024: the async `show` is the sanctioned form (got: {properties})",
        );

        let shortcuts = region(&source, "fn show_shortcuts", "fn shell_document_path");
        assert!(
            shortcuts.contains(".message(SHORTCUTS_HELP)")
                && shortcuts.contains(".show(|_| {})")
                && !shortcuts.contains("blocking_show"),
            "item 17: show_shortcuts drives the static constant through the same async \
             dialog (got: {shortcuts})",
        );
        for (name, path) in [
            ("show_properties", properties),
            ("show_shortcuts", shortcuts),
        ] {
            for forbidden in [
                ".emit(",
                "emit_to(",
                "SHELL_TO_WEBVIEW",
                "eval(",
                "menu_view_action",
            ] {
                assert!(
                    !path.contains(forbidden),
                    "DS-028's dialog clause: {name} crosses nothing — `{forbidden}` must \
                     not appear (got: {path})",
                );
            }
        }

        let manifest = read_repo_file("Cargo.toml");
        assert!(
            manifest.contains("jiff =") && !manifest.contains("\nchrono ="),
            "row 16 pin (c): maintained jiff is a declared direct dependency of src-tauri \
             (chrono retired under RUSTSEC-2026-0543; gate 6 keeps credits.txt honest)",
        );
    }

    /// Item 17's two floors, headless half: COMPLETENESS — every chord of
    /// FR-034's floor list appears as a `Chord — action` line (plus the two
    /// native fall-through routes the design lists beside them); TRUTH —
    /// the two GRANTED chords are listed precisely because their arms ship
    /// (the bridge's `Alt+←` → `back` and Ctrl+W → `close_document`), and
    /// the two labels that show the same routes carry the same chord text
    /// (FR-017's rule, flipped with the arms).
    #[test]
    fn shortcuts_help_lists_the_whole_floor_and_the_granted_chords_have_shipping_arms() {
        let source = read_repo_file("src/main.rs");
        let help = region(&source, "const SHORTCUTS_HELP", "fn show_about");

        // FR-034's floor list, line by line (each line `Chord — action`).
        for line in [
            "Ctrl+O — Open a file",
            "Ctrl+F — Find in document",
            "F3 / Ctrl+G — Find: open / repeat the search",
            "Esc — Close the find bar first, then leave full screen",
            "F11 / Ctrl+Cmd+F — Toggle full screen",
            "Ctrl++ — Zoom in",
            "Ctrl+- — Zoom out",
            "Ctrl+0 — Reset zoom",
            "Ctrl+wheel — Zoom with the mouse wheel",
            "Ctrl+P — Print",
            "Ctrl+R / F5 — Reload the document",
            "Home — Start of the document",
            "End — End of the document",
            "PageUp / PageDown — One step",
            "Ctrl+Home / Ctrl+End — Document start / end",
            // The two native fall-through routes FR-034/FR-013(i) name (the
            // design's option above the floor, taken: they ACT).
            "Ctrl+A — Select the whole document",
            "Ctrl+C — Copy the selection",
            // The GRANTED set - listed because the arms SHIP (FR-034's
            // truth floor: "the entry grows when the grants land").
            "Alt+← — Back to the previously displayed document",
            "Alt+→ — Forward to the next displayed document",
            "Ctrl+Tab / Ctrl+Shift+Tab — Next / previous tab",
            "Ctrl+Shift+T — Reopen the last closed tab",
            "Middle-click / Ctrl+click — Open a link in a new tab",
            "Ctrl+W — Close the document (the window stays open)",
        ] {
            assert!(
                help.contains(line),
                "item 17 completeness: SHORTCUTS_HELP must carry the line `{line}` \
                 (FR-034's floor)",
            );
        }

        // Truth half: the arms the granted lines advertise exist.
        let bridge = read_repo_file("../frontend/bridge/bridge.ts");
        assert!(
            bridge.contains("backChord") && bridge.contains("\"back\""),
            "item 17 truth: the Alt+← line advertises a shipping bridge arm (`back`)",
        );
        assert!(
            bridge.contains("forwardChord") && bridge.contains("\"forward\""),
            "item 17 truth: the Alt+→ line advertises a shipping bridge arm (`forward`)",
        );
        assert!(
            bridge.contains("closeChord") && bridge.contains("\"close_document\""),
            "item 17 truth: the Ctrl+W line advertises a shipping bridge arm \
             (`close_document`)",
        );
        assert!(
            bridge.contains("reopenChord") && bridge.contains("\"reopen_closed_tab\""),
            "item 17 truth: the Ctrl+Shift+T line advertises a shipping bridge arm \
             (`reopen_closed_tab`)",
        );
        {
            // The two surface-side arms: the Ctrl+Tab cycle (its own keydown
            // arm dispatching the existing TabAction) and the link gesture
            // family (the marker swap) - both in render-surface, not the
            // bridge (the tab ordinals and the links live there).
            let surface = read_repo_file("../frontend/render-surface/render-surface.ts");
            assert!(
                surface.contains("onTabCycleKeydown") && surface.contains("dispatchTabAction"),
                "item 17 truth: the Ctrl+Tab line advertises a shipping surface arm \
                 (the tab cycle through `mv:tab-action`)",
            );
            assert!(
                surface.contains("swapMarkedLinkToNewTab")
                    && surface.contains("onDocumentAuxClick"),
                "item 17 truth: the middle-click / Ctrl+click line advertises shipping \
                 surface arms (the marker swap on both gesture routes)",
            );
        }
        assert!(
            menu_labels_source_has("back", "\"Back\\tAlt+←\"")
                && menu_labels_source_has("close", "\"Close\\tCtrl+W\""),
            "FR-017's half of the same truth: the two entries carry the chords as label text",
        );
    }

    /// P1 item 2 (the roadmap's diagram zoom/pan + dark diagrams): the
    /// diagram viewer's arms and the dark-retheme wiring - source pins over
    /// the surface and the static chrome, headless like its siblings.
    #[test]
    fn the_diagram_viewer_and_the_dark_retheme_are_pinned() {
        let surface = read_repo_file("../frontend/render-surface/render-surface.ts");
        // The zoom/pan viewer (the established lightbox pattern): open on a
        // rendered diagram (the figure CLONE - the document keeps its own),
        // wheel-zoom toward the cursor, drag-pan, double-click reset, and
        // the close routes (the capture-phase Esc, the scrim, the button).
        for needle in [
            "function openDiagramViewer(",
            "function fitViewerFigure(",
            "function onViewerWheel(",
            "function onViewerPointerDown(",
            "function onViewerDoubleClick(",
            "function onViewerKeydown(",
            "function closeDiagramViewer(",
            "event.stopPropagation()",
        ] {
            assert!(
                surface.contains(needle),
                "P1 item 2: the diagram viewer's arm `{needle}` ships in the surface",
            );
        }
        // The dark diagrams (mermaid's own `theme: "dark"` - the established
        // solution): the theme is read at RENDER time from the effective
        // skin, and a skin flip re-renders every filled diagram through the
        // ONE fill path (fillMermaid: resolveBlock and rethemeDiagrams share
        // it, so the copy corners return identically either way).
        assert!(
            surface.contains("mermaid.initialize({ startOnLoad: false, theme: diagramTheme() })")
                && surface.contains("dataset.skin === \"dark\" ? \"dark\" : \"default\""),
            "P1 item 2: the mermaid theme derives from the effective skin at render time",
        );
        assert!(
            surface.matches("fillMermaid(").count() >= 3,
            "P1 item 2: ONE fill path (the definition plus the resolve and retheme call sites)",
        );
        let flip = region(
            &surface,
            "function onSystemColorSchemeChange(",
            "a lazily built, single-copy",
        );
        assert!(
            flip.contains("rethemeDiagrams();") && flip.contains("closeDiagramViewer();"),
            "P1 item 2: the skin flip re-themes the diagrams and closes the viewer \
             (its clone carries the old theme's pixels)",
        );
        // The static chrome (the context-menu family) and its print-hide.
        let html = read_repo_file("../frontend/index.html");
        assert!(
            html.contains("id=\"mv-diagram-viewer\"")
                && html.contains("mv-diagram-stage")
                && html.contains("mv-diagram-figure"),
            "P1 item 2: the viewer's static chrome exists",
        );
        let print = region(&html, "@media print {", "[data-skin=\"dark\"]");
        assert!(
            print.contains("#mv-diagram-viewer"),
            "P1 item 2: the viewer never prints (FR-020's hide list grows with the chrome)",
        );
    }

    /// AR-11 / P1 item 3 (FR-048): the restore clamp keeps a strip of the
    /// window inside the monitor - an on-screen rect stays exactly where
    /// the user put it, far-off rects clamp to reachability, and a window
    /// larger than the monitor lands with its strip visible (the manual
    /// max/min order is what keeps the reversed range from panicking).
    #[test]
    fn the_geometry_clamp_keeps_the_window_reachable() {
        assert_eq!(super::clamp_axis(500, 800, 0, 1920), 500, "on-screen stays");
        assert_eq!(
            super::clamp_axis(-5000, 800, 0, 1920),
            -720,
            "far left clamps"
        );
        assert_eq!(
            super::clamp_axis(9000, 800, 0, 1920),
            1840,
            "far right clamps"
        );
        assert_eq!(
            super::clamp_axis(-9000, 4000, 0, 1920),
            -3920,
            "an oversized window keeps its strip reachable",
        );
    }

    /// AR-11 / P1 item 3 (FR-048): the session + geometry wiring - the
    /// save sides (the throttled window-event save, the two exit flushes),
    /// the restore sides (setup applies the geometry, restores the session
    /// lazily, and prefers the argv document) and the ONE compose (every
    /// record write carries every key through `session_side`).
    #[test]
    fn the_session_and_geometry_wiring_is_pinned() {
        let source = read_repo_file("src/main.rs");
        for needle in [
            "save_geometry(window, false)",
            "save_geometry(window, true)",
            "save_geometry(&webview.as_ref().window(), true)",
            "apply_window_geometry(app.handle(), &stored)",
            "document.or(session_active)",
            // The small-window fix (the owner's 2026-12-20 report): the
            // saver arms after the restore, pre-layout noise never saves,
            // and a sub-minimum stored size keeps the config default.
            "GEOMETRY_ARMED.store(true",
            "geometry.width < 200 || geometry.height < 150",
            "geometry.width >= 400 && geometry.height >= 300",
        ] {
            assert!(
                source.contains(needle),
                "P1 item 3: the wiring needle `{needle}` ships in main.rs",
            );
        }
        let pipeline = read_repo_file("src/pipeline.rs");
        assert!(
            pipeline.contains("shell.session_snapshot()")
                && pipeline.contains("settings::set_session"),
            "P1 item 3: the seam captures the session in-lock and the copy's \
             compare is the write-on-change gate",
        );
        assert!(
            pipeline.contains("shell.tab_read_target(index)")
                && pipeline.contains("run_open(app, &path)"),
            "P1 item 3: the lazy tab activation reads through the ONE open pipeline",
        );
        // FR-048 x FR-032 (the owner's 2027-01-01 "have to close others
        // first" report): closing an in-range tab NEVER depends on a
        // neighbour's cached payload, `close_document` never swallows a
        // close outcome, and every close route hands `CloseOutcome` to the
        // one seam/read tail (`finish_close`).
        let state_src = read_repo_file("src/state.rs");
        assert!(
            state_src.contains("pub fn close_tab(&mut self, index: usize) -> Option<CloseOutcome>")
                && state_src.contains("pub fn close_document(&mut self) -> Option<CloseOutcome>")
                && state_src.contains("self.close_tab(active)")
                && !state_src.contains("let _ = self.close_tab(")
                && state_src.contains("CloseOutcome::ReadSurvivor("),
            "a close removes every in-range tab and names an unread lazy survivor \
             as a ReadSurvivor (never `None` because a neighbour is uncached)",
        );
        let close_doc = sibling_region(
            "src/pipeline.rs",
            "pub fn close_document(",
            "/// The state-transition",
        );
        assert!(
            close_doc.contains("shell.close_document()")
                && close_doc.contains("finish_close(app, outcome)")
                && pipeline.contains("CloseOutcome::ReadSurvivor(path) => run_open(app, &path)"),
            "every close route presents cached outcomes and reads lazy survivors \
             through the ONE open pipeline",
        );
        let settings = read_repo_file("src/settings.rs");
        assert!(
            settings.contains("pub fn session_side(")
                && settings.contains("\"geometry\"")
                && settings.contains("\"session\""),
            "P1 item 3: the one compose carries geometry + session into every write",
        );
    }

    /// AR-11 / P1 item 4 (FR-049): the About versions are the LOCKED
    /// versions - the generated credits line names the three bundled
    /// engines with exactly the versions the resolved lock carries (the
    /// promise's face: what the dialog shows IS what ships), and the
    /// generator derives them from the tree and refuses to render without
    /// one (never a hardcoded version, never a silent gap).
    #[test]
    fn bundled_engine_versions_are_pinned_in_the_credits() {
        let credits = read_repo_file("credits.txt");
        assert!(
            credits.starts_with("MarkdownViewer ") && credits.contains("Bundled engines: mermaid "),
            "FR-049: About names the bundled engines at its top",
        );
        let lock: serde_json::Value = serde_json::from_str(&read_repo_file("../package-lock.json"))
            .expect("package-lock.json is JSON");
        for engine in ["mermaid", "katex", "highlight.js"] {
            let version = lock["packages"][&format!("node_modules/{engine}")]["version"]
                .as_str()
                .unwrap_or_else(|| panic!("the lock resolves {engine}"));
            assert!(
                credits.contains(&format!("{engine} {version}")),
                "FR-049: About's {engine} version is the locked one ({version})",
            );
        }
        let generator = read_repo_file("../tools/gen-credits.mjs");
        assert!(
            generator.contains("\"mermaid\", \"katex\", \"highlight.js\"")
                && generator.contains("is missing from the locked tree"),
            "FR-049: the generator derives the line from the tree and refuses to \
             render without an engine (never a hardcoded version)",
        );
    }

    /// AR-11 / P2 item 1 (the give-back map's offline-bundler row, C-007):
    /// the npm-ready offline-embed package is PINNED - the trio it ships,
    /// the locked-tree-only rule (no network, never "latest"), the
    /// deterministic manifest with checksums, and the copy API/CLI both
    /// present. Generated parts stay build products (gitignored).
    #[test]
    fn the_offline_embed_package_is_pinned() {
        let package = read_repo_file("../packages/offline-embed/package.json");
        assert!(
            package.contains("\"@mcnopper/offline-embed\"")
                && package.contains("\"embed.mjs\"")
                && package.contains("\"manifest.json\"")
                && package.contains("\"NOTICE.md\""),
            "P2 item 1: the package names itself and ships the API + manifest + notices",
        );
        let embed = read_repo_file("../packages/offline-embed/embed.mjs");
        assert!(
            embed.contains("export function copyEmbed(")
                && embed.contains("export function manifest(")
                && embed.contains("process.argv[2]"),
            "P2 item 1: the copy API and the CLI both ship (the invoked-vs-imported split)",
        );
        let generator = read_repo_file("../tools/gen-offline-embed.mjs");
        assert!(
            generator.contains("\"mermaid\", license: \"MIT\"")
                && generator.contains("node_modules")
                && generator.contains("sha256")
                && generator.contains("resolveDir: repoRoot"),
            "P2 item 1: the assembler reads the LOCKED tree only and checksums \
             every shipped file (the SLA's downstream face)",
        );
        // The generated parts are build products, never content.
        let gitignore = read_repo_file("../.gitignore");
        for entry in [
            "packages/offline-embed/assets/",
            "packages/offline-embed/manifest.json",
            "packages/offline-embed/NOTICE.md",
        ] {
            assert!(
                gitignore.contains(entry),
                "P2 item 1: `{entry}` is a build product, not a committed file",
            );
        }
    }

    /// AR-11 / P2 item 2 (the give-back map's mdcore row, C-007): the
    /// crate is crates.io-READY - the metadata a registry demands, the
    /// headless CLI (the thinnest wrapper, std-only args - the dependency
    /// tree stays pulldown-cmark alone), and the readiness markers. The
    /// proof runs outside the gate: `cargo package` verifies the .crate
    /// compiles standalone and `cargo publish --dry-run` reaches the
    /// upload step and aborts (prepared, published NOWHERE - the rule).
    #[test]
    fn the_mdcore_crate_is_crates_io_ready() {
        let manifest = read_repo_file("../mdcore/Cargo.toml");
        assert!(
            manifest.contains("publish = true")
                && manifest.contains("repository = \"https://github.com/McNopper/MarkdownViewer\"")
                && manifest.contains("readme = \"README.md\"")
                && manifest.contains("keywords")
                && manifest.contains("categories"),
            "P2 item 2: the manifest carries the registry's demanded metadata",
        );
        let deps = manifest
            .split("[dependencies]")
            .nth(1)
            .expect("the manifest carries a dependencies section");
        assert!(
            deps.contains("pulldown-cmark") && !deps.contains("clap") && !deps.contains("serde"),
            "P2 item 2: the dependency tree stays pulldown-cmark + std (D2) - \
             the CLI adds no parsing dependency",
        );
        let cli = read_repo_file("../mdcore/src/main.rs");
        assert!(
            cli.contains("fn parse_args(")
                && cli.contains("fn wrap_page(")
                && cli.contains("render_document")
                && cli.contains("render_mermaid_document"),
            "P2 item 2: the headless CLI wraps both render entry points",
        );
        let readme = read_repo_file("../mdcore/README.md");
        assert!(
            readme.contains("render_document") && readme.contains("mdcore --fragment"),
            "P2 item 2: the crate README shows the library and the CLI",
        );
    }

    /// AR-11 / P2 item 3 (the give-back map's verification-gate row,
    /// C-007): the counted-zero gate is reusable tooling - the doctrine
    /// (no message-text suppression, the iff-exit verdict, the
    /// safety-floor), the config-driven steps, the license inventory that
    /// counts BY LICENSE VALUE with the project's approved list (never a
    /// policy in the driver), and the licence-scrubbed corpus (CC0,
    /// synthetic only).
    #[test]
    fn the_verify_gate_package_is_pinned() {
        let driver = read_repo_file("../packages/verify-gate/verify.mjs");
        for needle in [
            "export const counters",
            "export function runGate",
            "export function npmLicenseInventory",
            "// The safety floor",
            "no message-text suppression",
            "config.approvedLicenses",
        ] {
            assert!(
                driver.contains(needle),
                "P2 item 3: the gate driver's doctrine needle `{needle}` ships",
            );
        }
        assert!(
            driver.contains("a diagnostic is never ignored by CONTENT")
                && driver.contains("counted zero/zero must never pass"),
            "P2 item 3: the doctrine's two absolutes are stated in the driver itself",
        );
        let config = read_repo_file("../packages/verify-gate/gate.config.example.json");
        assert!(
            config.contains("\"approvedLicenses\"") && config.contains("\"count\": \""),
            "P2 item 3: the steps and the license policy are CONFIG, not code",
        );
        let corpus_license = read_repo_file("../packages/verify-gate/corpus/LICENSE");
        assert!(
            corpus_license.contains("CC0 1.0") && corpus_license.contains("SYNTHETIC"),
            "P2 item 3: the corpus is licence-scrubbed (CC0) and synthetic-only",
        );
        let corpus_manifest = read_repo_file("../packages/verify-gate/corpus/manifest.json");
        for name in [
            "plain.md",
            "math.md",
            "mermaid.md",
            "alerts.md",
            "frontmatter.md",
            "hostile.md",
        ] {
            assert!(
                corpus_manifest.contains(name),
                "P2 item 3: the corpus manifest names `{name}` (the known-answer set)",
            );
        }
    }

    /// The Contents bar (the TOC drawer), verified OFFLINE (the owner's
    /// 2026-12-20 ask - synthetic GUI input races the live machine, so the
    /// contract is pinned headless): ONE body attribute drives BOTH the
    /// drawer's translate-in and the document's push; the toggle flips it
    /// BOTH ways (extend and close), the drawer is hidden by default, and
    /// the markup + click wiring exist. The owner-run leg is one click
    /// (Contents) and one more (again) on a quiet machine.
    #[test]
    fn the_contents_bar_opens_and_closes_is_pinned() {
        let surface = read_repo_file("../frontend/render-surface/render-surface.ts");
        let html = read_repo_file("../frontend/index.html");
        assert!(
            surface.contains("function toggleToc(")
                && surface.contains("document.body.setAttribute(\"data-mv-toc\", \"\")")
                && surface.contains("document.body.removeAttribute(\"data-mv-toc\")"),
            "the toggle EXTENDS (sets the attribute) and CLOSES (removes it) - \
             both halves in the one function",
        );
        assert!(
            surface.contains("const tocToggle = target.closest(\"[data-mv-toc-toggle]\")")
                && surface.contains("toggleToc()"),
            "the Contents button's click route reaches the toggle (the delegation seam)",
        );
        // The owner's 2026-12-20 rulings: the panel closes its own way -
        // the toggle (always reachable, the panel being below the menu bar)
        // and Esc - and NO close button rides the panel itself.
        assert!(
            surface.contains("function closeToc(")
                && surface.contains("function onTocKeydown(")
                && surface.contains("document.addEventListener(\"keydown\", onTocKeydown, true)")
                && !html.contains("data-mv-toc-close"),
            "the close routes are the toggle and Esc; the panel carries no \
             close button (the owner's ruling)",
        );
        assert!(
            html.contains("#mv-toc {")
                && html.contains("body[data-mv-toc] #mv-toc")
                && html.contains("body[data-mv-toc] #mv-document"),
            "the panel is gated on the attribute: hidden by default (the \
             translate-away rule), extended under the attribute, and the \
             document sits NEXT to it (the push), never covered",
        );
        assert!(
            html.contains("transform: translateX(-100%)")
                && html.contains("transform: translateX(0)")
                && html.contains("id=\"mv-toc\""),
            "the closed default, the open position and the panel markup all ship",
        );
        // The owner's same-report rulings: a LEFT PANEL below the chrome
        // (the tabs and navbar stay visible), never an overlay - it starts
        // below the MEASURED top bar (observed, never constant).
        assert!(
            html.contains("top: var(--mv-top-height, 0)")
                && surface.contains("new ResizeObserver(publishTopBarHeight)")
                && surface.contains("\"--mv-top-height\""),
            "the panel sits below the measured top bar (a ResizeObserver keeps \
             the variable current) - beside the document, under the chrome",
        );
        // The owner: "the contents is per markdown" - the list re-derives
        // from the PRESENTED document on every delivery (a tab switch can
        // never show a stale list), and the empty case renders empty.
        assert!(
            surface.contains("function deriveToc(root: HTMLElement)")
                && surface.matches("deriveToc(root)").count() >= 2
                && surface.contains("tocEntries = entries"),
            "the contents is PER DOCUMENT: derived from the presented root on \
             every delivery, never a global or stale list",
        );
    }

    /// Item 18 - Fit Width: the dispatch flips the shell's SESSION flag,
    /// moves the mark to match, emits the EXPLICIT `on`/`off` command, and
    /// writes NOTHING (FR-035(d): no record key, session-only on both
    /// sides); the build mark starts FALSE (O26's default stays the default
    /// — a relaunch marks it off) and the pipeline flag is the one writer's
    /// home beside it.
    #[test]
    fn fit_width_flips_the_session_flag_emits_an_explicit_command_and_writes_nothing() {
        let source = menu_source_without_tests();
        let arm = region(&source, "MenuAction::FitWidth =>", "MenuAction::Back =>");
        for required in [
            "pipeline::toggle_fit_width()",
            "set_checked(command == FitCommand::On)",
            "pipeline::ViewField::FitWidth(command)",
        ] {
            assert!(
                arm.contains(required),
                "item 18: the Fit Width arm must carry `{required}` (got: {arm})",
            );
        }
        for forbidden in ["store_view_settings", "persist_view_settings", "pin_theme"] {
            assert!(
                !arm.contains(forbidden),
                "FR-035(d): a fit-width click writes NOTHING — `{forbidden}` must not \
                 appear (got: {arm})",
            );
        }

        // The build mark: the entry exists as a check item and starts false
        // (window-width default on every launch). Anchored on the LABEL —
        // the id string also appears in the dispatch table.
        let build_at = source
            .find("\"Fit Width\"")
            .expect("item 18: the View menu declares the entry");
        let build_window: String = source[build_at..].chars().take(300).collect();
        assert!(
            build_window.contains("false"),
            "FR-035(a)/(d): the mark builds FALSE (session-only, nothing persists it) \
             (got: {build_window})",
        );

        // The pipeline halves: the one writer flips and returns the command.
        let toggle = sibling_region(
            "src/pipeline.rs",
            "pub fn toggle_fit_width()",
            "/// O36 item 24",
        );
        assert!(
            toggle.contains("*flag = !*flag")
                && toggle.contains("FitCommand::On")
                && toggle.contains("FitCommand::Off"),
            "DS-027: the flip returns the EXPLICIT command — `on`/`off` on the wire, \
             never a toggle (got: {toggle})",
        );
        let emission = sibling_region(
            "src/pipeline.rs",
            "pub fn menu_view_action(",
            "/// [`FIT_WIDTH`]",
        );
        assert!(
            emission.contains("view: ViewSettings {")
                && emission.contains("payload: None")
                && emission.contains("action,")
                && emission.contains("fit_width,")
                && emission.contains("drag,"),
            "DS-027: the ONE view-only path stamps exactly the asked-for field and leaves \
             the others to `None` (got: {emission})",
        );
    }

    /// Item 24 (branch A) — the drag acknowledgment's shell half, both
    /// halves of the row in one pin: the emit sits in the `Enter`/`Leave`/
    /// `Drop` arms of BOTH listener callbacks (six calls, three each), and
    /// `Over` is NEVER forwarded — the source does not even match that event
    /// for emission (row 24's no-`Over`-emit negative) — while the existing
    /// gesture trace keeps its own early return for the mouse-move step.
    #[test]
    fn the_drag_acknowledgment_emits_from_the_three_arms_and_never_from_over() {
        let source = menu_source_without_tests();
        assert_eq!(
            source.matches("pipeline::drag_ack(").count(),
            6,
            "item 24: exactly six drag_ack calls — Enter, Leave and Drop in EACH of the \
             two listener callbacks (one event set each)",
        );
        assert!(
            !source.contains("DragDropEvent::Over"),
            "item 24: `Over` is deliberately never forwarded — the builder must not even \
             match that event",
        );
        let window_arm = region(
            &source,
            ".on_window_event(|",
            ".run(tauri::generate_context!())",
        );
        let webview_arm = region(&source, ".on_webview_event(|", ".on_window_event(|");
        for (name, arm) in [("window", window_arm), ("webview", webview_arm)] {
            for step in [
                "tauri::DragDropEvent::Enter { .. }",
                "tauri::DragDropEvent::Leave",
                "tauri::DragDropEvent::Drop { paths, .. }",
            ] {
                assert!(
                    arm.contains(step),
                    "item 24: the {name} arm must handle `{step}` (got: {arm})",
                );
            }
            assert!(
                arm.contains("DragCommand::Leave, true"),
                "item 24: the {name} arm's Drop FORCES the `leave` (clears even where no \
                 `Leave` follows) (got: {arm})",
            );
        }

        let ack = sibling_region(
            "src/pipeline.rs",
            "pub fn drag_ack(",
            "/// Emit one `RenderView`",
        );
        assert!(
            ack.contains("note_drag(command, force)")
                && ack.contains("menu_view_action(app, ViewField::Drag(command))"),
            "item 24: the guard decides, the ONE emit path delivers (got: {ack})",
        );
        let pipeline = read_repo_file("src/pipeline.rs");
        assert!(
            pipeline.contains("DragDropEvent::Over { .. } => return"),
            "the pre-existing trace keeps skipping `Over` (its mouse-move rate would bury \
             the verdict lines)",
        );
    }

    /// Items 5/11/12/16/17/18/21/22/23 — dispatch completeness for the O36
    /// ids at the ARM level (the id→action mapping itself is pinned by
    /// `every_menu_id_routes_to_exactly_one_action`): each state-bearing
    /// arm routes to exactly the function the row names, and the two granted
    /// message arms in `pipeline.rs` route to those SAME functions (the
    /// "two routes, ONE ruling" construction).
    #[test]
    fn the_o36_arms_route_to_the_functions_the_rows_name() {
        let source = menu_source_without_tests();
        let pipeline = read_repo_file("src/pipeline.rs");

        for (arm_at, arm_to, call, row) in [
            (
                "MenuAction::Back =>",
                "MenuAction::Close =>",
                "pipeline::open_back(app)",
                "item 12 (File → Back)",
            ),
            (
                "MenuAction::Close =>",
                "MenuAction::Properties =>",
                "pipeline::close_document(app)",
                "item 23 (File → Close)",
            ),
            (
                "MenuAction::Properties =>",
                "MenuAction::Shortcuts =>",
                "show_properties(app)",
                "item 16 (File → Properties)",
            ),
            (
                "MenuAction::Shortcuts =>",
                "MenuAction::Recent(index) =>",
                "show_shortcuts(app)",
                "item 17 (Help → Keyboard Shortcuts)",
            ),
        ] {
            let arm = region(&source, arm_at, arm_to);
            assert!(
                arm.contains(call),
                "{row}: the arm routes to `{call}` (got: {arm})",
            );
        }

        // The granted messages re-run THE SAME functions (AR-3's spec:
        // "the shell re-runs the history step File→Back runs" / "the same
        // close step File→Close runs").
        assert!(
            pipeline.contains("WebviewToShell::Back => open_back(app)"),
            "AR-3's sixth: the `back` message and the menu entry are ONE implementation",
        );
        assert!(
            pipeline.contains("WebviewToShell::CloseDocument => close_document(app)"),
            "AR-3's seventh: the `close_document` message and File→Close are \
             ONE implementation",
        );
        assert!(
            pipeline.contains("WebviewToShell::ReopenClosedTab => reopen_closed_tab(app)"),
            "AR-10's tenth: the `reopen_closed_tab` message runs the closed-tab \
             stack's one pop-and-open arm",
        );

        // Closed-set arm completeness: all nine webview→shell variant
        // dispatch arms are matched, none
        // skipped with a wildcard (T-079's pin-table row for this file,
        // extended by AR-4's `TabAction` (T-095), AR-8's `Forward` (O47)
        // and AR-10's `ReopenClosedTab` (P1)).
        let dispatch = region(
            &pipeline,
            "pub fn handle_webview_message(",
            "/// The page-load hook",
        );
        for variant in [
            "Refresh",
            "BlockError",
            "WriteClipboard",
            "OpenDialog",
            "Back",
            "CloseDocument",
            "TabAction",
            "Forward",
            "ReopenClosedTab",
        ] {
            assert!(
                dispatch.contains(&format!("WebviewToShell::{variant}")),
                "the ten-message dispatch must carry the `{variant}` arm \
                 (T-079's five→seven flip for pipeline.rs; AR-4's seven→eight, T-095)",
            );
        }
        assert!(
            !dispatch.contains("=> todo!()") && !dispatch.contains("_ => "),
            "every variant is matched explicitly — no wildcard stands in for the new arms",
        );

        // And the menu's own id coverage: all nine O36 ids exist somewhere
        // (mapping + declaration), with `recent_index` guarding the tail.
        assert_eq!(super::menu_action("recent-0"), Some(MenuAction::Recent(0)));
        assert_eq!(super::menu_action("recent-abc"), None);
    }

    /// STEER 1 (T-081's review follow-up 3 — the coordinator's 12:47 comment
    /// on this ticket): **pin custody for DS-030 (1)'s seam 3.** No test read
    /// `bridge.ts`, so design's test row (design:7877 — its three clauses:
    /// "bridge: the listener + isFullscreen gate, no new import") had no
    /// owner; this pin is it now.
    /// Three halves: the `mv:escape` listener EXISTS, the arm GATES the
    /// fullscreen exit on `isFullscreen()` BEFORE `setFullscreen(false)`
    /// (row 2's ordering — the bridge never "exits" an already-windowed
    /// window), and the import surface stays EXACTLY C6's four entries
    /// (no fifth `import` line rode in with the arm — the "no new import"
    /// clause, checked as both the module-specifier SET and the statement
    /// count so a second import from an existing module fails too).
    #[test]
    fn the_bridge_escape_arm_carries_the_listener_the_gate_and_no_new_import() {
        let bridge = read_repo_file("../frontend/bridge/bridge.ts");

        let listener_at = bridge
            .find("document.addEventListener(\"mv:escape\"")
            .expect("design:7877 / DS-030 (1) seam 3: bridge declares the mv:escape listener");
        let arm: String = bridge[listener_at..].chars().take(700).collect();
        let gate_at = arm
            .find("currentWindow.isFullscreen()")
            .expect("the escape arm gates on isFullscreen() (find bar first, fullscreen second)");
        let exit_at = arm
            .find("currentWindow.setFullscreen(false)")
            .expect("the escape arm's fullscreen exit call exists");
        assert!(
            gate_at < exit_at,
            "DS-030 (1) seam 3: the isFullscreen() GATE precedes setFullscreen(false) — the \
             exit runs only while fullscreen (gate@{gate_at}, exit@{exit_at}; arm: {arm})",
        );

        // "no new import" (design:7877): the module-specifier set is EXACTLY
        // C6's allowed surface — @tauri-apps/api/event, @tauri-apps/api/window,
        // the contract mirror, render-surface — and exactly four `import`
        // statements carry them.
        let mut specs: Vec<String> = Vec::new();
        let mut rest = bridge.as_str();
        while let Some(from) = rest.find("from \"") {
            rest = &rest[from + "from \"".len()..];
            let close = rest
                .find('"')
                .unwrap_or_else(|| panic!("bridge.ts: unterminated import specifier"));
            specs.push(rest[..close].to_string());
            rest = &rest[close + 1..];
        }
        specs.sort();
        let mut expected = vec![
            "../contract/messages".to_string(),
            "../render-surface/render-surface".to_string(),
            "@tauri-apps/api/event".to_string(),
            "@tauri-apps/api/window".to_string(),
        ];
        expected.sort();
        assert_eq!(
            specs, expected,
            "design:7877's 'no new import': bridge keeps exactly C6's four module edges",
        );
        let import_lines = bridge
            .lines()
            .filter(|line| line.trim_start().starts_with("import "))
            .count();
        assert_eq!(
            import_lines, 4,
            "…and exactly four import STATEMENTS carry them — no fifth line joined with \
             the escape arm",
        );
    }

    /// Helper for the truth pin above: one entry's construction line from the
    /// SHIPPED menu source (same `MenuItem::with_id(app, "<id>"` rule the
    /// `menu_labels` module uses).
    fn menu_labels_source_has(id: &str, label: &str) -> bool {
        let source = menu_source_without_tests();
        let marker = format!("MenuItem::with_id(app, \"{id}\"");
        source
            .find(&marker)
            .map(|at| source[at..].lines().next().unwrap_or("").contains(label))
            .unwrap_or(false)
    }
}
