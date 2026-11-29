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
mod settings;
mod state;

use std::path::PathBuf;
use std::sync::Mutex;

use ipc_contract::{LayoutMode, WebviewToShell, ZoomCommand};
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
            settings::seed(stored); // the session's skin copy for the write half
            build_open_menu(app, &stored)?; // both mark sets from the record
            pipeline::seed_layout(stored.layout); // the first render stamps the stored layout (T-037's hand-off)
            pin_theme(app.handle(), stored.skin); // the stored pin — System included (None = follow the OS)
            listen_to_webview(app)?;
            launch_from_cold_argv(app, document);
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
        // sixth crossing message (five since AR-1's grant, T-039). Nothing is shown mid-drag:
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
            // DS-026 TRIGGER 1 (W10 step 4a): both fullscreen routes resize
            // the window, so menu visibility re-derives here — the SAME
            // stateless action the menu route applies directly (its body
            // carries the disclosed residual's wording). Equal state ⇒ no-op
            // fixed point, so no event can start a loop; no message crosses.
            if let tauri::WindowEvent::Resized(_) | tauri::WindowEvent::Moved(_) = event {
                sync_menu_bar(window);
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
// five since AR-1's grant (T-039), and `capabilities/default.json` stays
// exactly its two entries (the view-only render rides `core:default` like
// every other message). File→Print runs `Webview::print()` and File→Reload
// re-runs the existing state-derived refresh arm.
//
// Since O23–O27 (FR-017's grouping + DS-021/DS-022/DS-024) the bar carries
// THREE menus: `File`, `View` (two submenus — `Skins`, `Display`) and `Help`.
// The fullscreen entry is a plain `MenuItem` reading and toggling the window
// shell-side (`is_fullscreen` → `set_fullscreen`, NO mark — DS-021's ruling),
// the three zoom entries are plain `MenuItem`s emitting DS-022's one-shot
// `view.zoom` step through the one render emit path, and `Help → About` shows
// the committed credits in the dialog plugin's native message dialog
// (W18 step 4 / DS-024) — an arm that crosses nothing at all, so the message
// set, the capability floor and the command set are untouched by it.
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
/// action … an unknown id is ignored". The id vocabulary is fixed: the three
/// File ids carry their shell-side effect, the skin ids carry a `Skin`, the
/// layout ids a `LayoutMode`, `fullscreen` the plain window toggle (W12 step
/// 3c / DS-021), the `zoom-*` ids DS-022's one-shot step (W12 step 3d), and
/// `about` the dialog arm (W12 step 3e / DS-024) — and anything this app never
/// built comes back `None` and reaches no handler.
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
        id => Skin::ALL
            .into_iter()
            .find(|skin| skin.id() == id)
            .map(MenuAction::Skin)
            .or_else(|| {
                LAYOUTS
                    .into_iter()
                    .find(|layout| layout_id(*layout) == id)
                    .map(MenuAction::Layout)
            }),
    }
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
struct ViewMarks {
    skins: SkinMarks,
    layouts: LayoutMarks,
}

impl ViewMarks {
    fn build(app: &tauri::App, record: &StoredSettings) -> tauri::Result<Self> {
        Ok(Self {
            skins: SkinMarks::build(app, record)?,
            layouts: LayoutMarks::build(app, record)?,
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
    if let Err(error) = window.set_theme(skin.theme_pin()) {
        eprintln!("shell: set_theme({}) failed: {error}", skin.label());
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

/// The credits `Help → About` shows — W18 step 2's embed: compile-time data,
/// never runtime state (no file read at launch, no path, no packaging
/// resource, no fourth store; C-003's fence untouched — these are dependency
/// names and licenses, never a path and never document content). A missing
/// file fails at compile time — "the honest failure point, before any dialog
/// can lie" (DS-024).
const CREDITS: &str = include_str!("../credits.txt");

/// W12 step 3e / W18 step 4 (O27 → DS-024): `Help → About` routes to the
/// dialog plugin's **message** dialog — the very plugin File→Open already
/// drives (`DialogExt`), `kind: Info` + `buttons: Ok` by the plugin's own
/// defaults. The async `show` is the sanctioned main-thread form (the
/// plugin's own doc: `blocking_show` "cannot be executed on the main thread
/// as it will freeze your application"), so this arm calls `show`, never
/// `blocking_show`. About is pure display: **no `emit`, no channel write, no
/// record, no mark** — the page is untouched (a presented document stays
/// displayed, `Empty` stays empty), and the five-message set, the two-entry
/// capability floor and the six commands stand unchanged (DS-024's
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
/// Print… + Reload (unchanged), `View` = **two submenus** per FR-017's O23
/// grouping — `Skins` (FR-014's exactly three skin checks) and `Display`
/// (FR-024's three layout checks, then the plain fullscreen item, then the
/// three plain zoom items, split by two separators) — and the bar's third
/// menu, `Help` = About (FR-026's placement, DS-024's route). That is W12
/// step 1's drawing: **ten leaf entries across the two View submenus**
/// (3 skins + 3 layout + 1 fullscreen + 3 zoom) + the `Help`/`About` leaf,
/// both mark sets built **from the settings
/// record** (W12 step 1 / W17 step 2: the record read at setup decides which
/// entries start checked — stored-or-system; an absent record marks System +
/// Infinite, FR-025's launch defaults), each set exclusive within itself.
/// **No accelerators on any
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
fn build_open_menu(app: &tauri::App, record: &StoredSettings) -> tauri::Result<()> {
    let open_item = MenuItem::with_id(app, "open", "Open…\tCtrl+O", true, None::<&str>)?;
    let print_item = MenuItem::with_id(app, "print", "Print…\tCtrl+P", true, None::<&str>)?;
    let reload_item = MenuItem::with_id(app, "reload", "Reload\tCtrl+R", true, None::<&str>)?;
    let file_menu =
        Submenu::with_items(app, "File", true, &[&open_item, &print_item, &reload_item])?;

    let marks = ViewMarks::build(app, record)?;
    let skins_menu = Submenu::with_items(
        app,
        "Skins",
        true,
        &[&marks.skins.dark, &marks.skins.bright, &marks.skins.system],
    )?;

    // W12 step 1's `Display` drawing: three layout checks, the layout | window
    // separator, the plain fullscreen item (DS-021 — a `MenuItem`, so no mark
    // exists to go stale), the window | zoom separator, then the three plain
    // zoom items (DS-022 — no mark either: the scale is never reported
    // shell-side). The separators are muda's predefined items — this Tauri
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
        ],
    )?;
    let view_menu = Submenu::with_items(app, "View", true, &[&skins_menu, &display_menu])?;

    // W12 step 1's third menu (FR-026's placement, O27 → DS-024): one leaf,
    // bare label — About has no keyboard route, so FR-017's rule yields no
    // chord text; it carries no mark and no record value (About displays,
    // never selects).
    let about_item = MenuItem::with_id(app, "about", "About", true, None::<&str>)?;
    let help_menu = Submenu::with_items(app, "Help", true, &[&about_item])?;

    app.set_menu(Menu::with_items(
        app,
        &[&file_menu, &view_menu, &help_menu],
    )?)?;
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
        // core:default (the event channel the five messages use) plus exactly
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
            .chain(["fullscreen", "zoom-in", "zoom-out", "zoom-reset", "about"])
            .collect();
        let distinct = ids.len();
        ids.sort_unstable();
        ids.dedup();
        assert_eq!(
            ids.len(),
            distinct,
            "every skin, layout, fullscreen, zoom and about entry dispatches under its own id"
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
                ..default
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
                layout: stored,
                ..default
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
    /// re-cut of T-026's flat-menu pin, old/new in one place. OLD (pre-T-046)
    /// this test was `menu_source_declares_the_file_and_view_entries`,
    /// asserting the FLAT View row: the `File` literals plus `check_item(app,
    /// Skin::…, record)` / `layout_check_item(app, LayoutMode::…, record)`
    /// inside ONE `View` submenu — six entries, no submenus, no fullscreen,
    /// zoom or Help (the note it carried said so: "The View menu's
    /// RESTRUCTURE into submenus … is the menu round's own cut"). NEW (W12
    /// step 1's drawing — FR-017's O23 grouping, O26's three-mode set,
    /// O24/O25's plain entries, O27's third menu): the same construction
    /// sites PLUS the structure around them — `View` = the `Skins` and
    /// `Display` submenus, `Display` = three layout checks, TWO separators,
    /// the plain fullscreen item and the three plain zoom items, `Help` = the
    /// `About` leaf — plus the drawing's **ten leaf entries across the two
    /// View submenus**, counted from their construction sites. The File
    /// literals and `set_theme` half are T-026's unchanged (T-036's chord-text
    /// pin holds the labels below).
    #[test]
    fn menu_source_declares_the_drawing_leaf_for_leaf() {
        let source = menu_source_without_tests();
        for literal in [
            "\"File\"",
            "\"Open…\\tCtrl+O\"",
            "\"Print…\\tCtrl+P\"",
            "\"Reload\\tCtrl+R\"",
            "\"View\"",
            "\"Skins\"",
            "\"Display\"",
            "\"Help\"",
            "\"About\"",
        ] {
            assert!(
                source.contains(literal),
                "W12 step 1: the menu source must declare the {literal} entry",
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
            2,
            "W12 step 1's drawing: exactly two separators (layout | window, window | zoom)",
        );
        assert!(
            source.contains("&[&file_menu, &view_menu, &help_menu]"),
            "W12 step 1: the bar carries File, View AND the third menu Help",
        );

        // The drawing's TEN leaf entries across the two View submenus —
        // three skin checks + three layout checks + the plain fullscreen item
        // + the three plain zoom items — counted from their construction
        // sites; Help → About is the bar's own (eleventh) leaf, pinned by its
        // literals above and by its dispatch below.
        let plain_view_leaves = ["fullscreen", "zoom-in", "zoom-out", "zoom-reset"]
            .iter()
            .filter(|id| source.contains(&format!("MenuItem::with_id(app, \"{id}\"")))
            .count();
        assert_eq!(
            source.matches("check_item(app, Skin::").count()
                + source
                    .matches("layout_check_item(app, LayoutMode::")
                    .count()
                + plain_view_leaves,
            10,
            "W12 step 1: ten leaf entries across Skins (3) + Display (3 layout + 1 fullscreen \
             + 3 zoom)",
        );

        assert!(
            source.contains("window.set_theme("),
            "DS-013/DS-014: the skin arm pins the theme with a Rust-side `set_theme` \
             call — a plain method invocation needs no capability, so the floor stays \
             exactly its two entries",
        );
    }

    /// W12 step 3b's shell-side half, pinned where it is written (design's
    /// split-table row: "layout ⇒ mark + a view-only `Render` with
    /// `payload: None`"). The mark is `LayoutMarks::apply` (pinned above);
    /// this pins the two lines that carry the crossing: the dispatch arm's
    /// call into the one emit path, and that path building the view-only
    /// `RenderView` — `payload: None`, no file read, no `ViewerState`
    /// transition. The live click is AC-029's owner-run leg; everything a
    /// headless run can observe is asserted here.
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
                && wiring.contains("view: ViewSettings { layout, zoom: None }"),
            "W12 step 3b/DS-020: the emitted message is `RenderView {{ payload: None, \
             view: {{ layout, zoom: None }} }}` — the layout view-only update carries NO zoom \
             step (DS-022 invariant (i): the field is one-shot and menu-emitted only) (got: \
             {wiring})",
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
    /// the dialog is a native shell window, so the five messages, the
    /// two-entry capability floor and the six commands stand untouched.
    #[test]
    fn help_menu_declares_about_and_the_arm_shows_the_dialog_without_crossing() {
        let source = menu_source_without_tests();
        assert!(
            source.contains("MenuItem::with_id(app, \"about\", \"About\""),
            "W12 step 1: the Help submenu's single leaf is the bare label `About`",
        );
        assert!(
            source.contains("Submenu::with_items(app, \"Help\""),
            "W12 step 1: the bar's third menu `Help` is declared",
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
            setup.contains("settings::seed(stored)"),
            "W17 step 4's session copy is seeded from the record at setup",
        );
        let seed_layout = setup
            .find("pipeline::seed_layout(stored.layout)")
            .expect("T-037's hand-off: the record seeds the shell's current layout");
        let launch = setup
            .find("launch_from_cold_argv(app, document)")
            .expect("setup cold-starts the argv intake");
        assert!(
            pin < launch && seed_layout < launch,
            "marks, pin and the seeded layout all land before the first possible render",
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
            1,
            "W12 step 3b / W17 step 4: the LAYOUT arm writes the record",
        );
        assert!(
            layout_arm.contains("skin: settings::current_skin()")
                && layout_arm.contains("pipeline::select_layout(app, layout)"),
            "W12 step 3b: the layout arm marks, writes (the shell's current skin + chosen \
             layout) and emits the view-only render",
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
    /// calls — no contract, capability or floor line moved with it. The five
    /// crossing messages are pinned where they are declared (command 4's
    /// ipc-contract lane); what is pinned here is that no further `emit`/`invoke`
    /// route appeared in the drop path: both arms reach `run_drop`, and
    /// `run_drop` is the module that already owned the chain. T-055 extends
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
                 route; the drop re-enters `run_drop` only (contract stays FIVE)",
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
}
