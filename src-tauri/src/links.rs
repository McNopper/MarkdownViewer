//! DS-015 / W13 — links (FR-022, O18): ONE shell-side navigation handler
//! decides **every** navigation, fed by mdcore's render-time href marker and
//! resolved against the source document's directory held in shell state.
//!
//! Surface (registry-verified at this ticket): an inline Tauri plugin with
//! `on_navigation` — `tauri-2.12.7/src/plugin.rs:442-463`, whose own docs say
//! "Returning false cancels the navigation" (the example's allow-rule quoted
//! there: `url.scheme() == "tauri" || (cfg!(dev) && url.host_str() ==
//! Some("localhost"))`). The manager installs the wrapper on **every** webview
//! regardless of creation path — `manager/webview.rs:601-629` wraps
//! `pending.navigation_handler` so the builder handler and the plugin hooks
//! both decide (the config-created main window included, no rebuild needed).
//!
//! The split (W13 steps 2–3): mdcore *marks* (pure, path-free — D2/C1), the
//! shell *resolves and routes* at activation. The marker's **query form** is
//! what keeps the author's raw href intact: left raw, the browser would
//! resolve it against the APPLICATION's origin and clamp `..` against *that*
//! origin root (wry's `with_https_scheme` doc — Windows `http://<scheme>.path`,
//! macOS/Linux `<scheme>://path`), destroying the source-relative meaning
//! before any shell code ever saw it. The app origin itself is measured here:
//! `http://tauri.localhost/` on Windows (wry's default `use_https: false`),
//! `tauri://localhost` elsewhere (tauri `manager/mod.rs:334-338`), and
//! `tauri.conf.json` carries **no `devUrl`**, so there is no localhost dev
//! origin to allow — every other URL is decided.
//!
//! C4's no-path rule holds throughout: the payload carries only the author's
//! own link text (the marker), the filesystem path never leaves shell state,
//! and nothing crosses the contract — `ipc-contract` stays its five messages
//! and `capabilities/default.json` stays exactly its two entries. No message,
//! no capability, no frontend relay: T-003's rejected class stays unbuilt.
//!
//! External opens enter with **no dependency** (W13 step 4 / architecture
//! D1's enumerated allow-list: the shell may depend on mdcore, watcher,
//! ipc-contract, serde_json, Tauri APIs and the three Tauri plugin crates) —
//! `std::process` per OS, argument-array spawn, no shell string, no crate:
//! `std` is not an edge, so neither tree grows and O9's license-row motion
//! stays vacuous.

use std::path::{Path, PathBuf};
use std::process::Command;

use ipc_contract::ReadError;
use tauri::plugin::{Builder as PluginBuilder, TauriPlugin};
use tauri::{Manager, Url, Webview, Wry};
use tauri_plugin_dialog::DialogExt;

use crate::open::drop_intake;
use crate::pipeline::{run_navigate, run_open_with_anchor};
use crate::state::SharedShellState;

/// The marker path mdcore writes (DS-015):
/// `"/__mv_open/?h=" + encodeURIComponent(raw_href)`.
const MARKER_PATH: &str = "/__mv_open/";
/// AR-7 (FR-044): the tab-marker form — the context menu's "Open in New
/// Tab" assigns this path (the encoded `h` value rides unchanged); the
/// decision table routes it into `run_open` (dedupe: FR-002). Protocol
/// surface, not a message — the count stands at EIGHT.
const MARKER_TAB_PATH: &str = "/__mv_open_tab/";

/// The marker's query key — mdcore's encoding never emits `&` or `=` raw, so
/// an intact marker's query is exactly `h=<encoded>`.
const MARKER_KEY: &str = "h=";

/// W13 step 3's decision — the design's pure row of the decision table
/// (`url, state ⇒ Allow | OpenLocal | OpenExternal | Cancel`, QA-003: the
/// decision logic is Rust and headlessly testable; this module's glue only
/// executes it).
#[derive(Debug, Clone, PartialEq, Eq)]
enum Decision {
    /// The app's own document URL (the initial load): the navigation proceeds.
    Allow,
    /// A marker href: the raw href resolved against the held source document's
    /// directory, plus its fragment half (AR-7's split - `page.md#section`
    /// resolves the path and carries `section` for the post-paint landing);
    /// gate and re-entry into the one pipeline happen in the glue.
    OpenLocal(PathBuf, Option<String>),
    /// AR-7 (FR-044): the tab-marker form's target - the same resolution, routed
    /// into `run_open` (FR-002's dedupe: an already-open target activates its
    /// tab, never a duplicate); the fragment lands with the tab's payload.
    OpenLocalTab(PathBuf, Option<String>),
    /// An `http(s)` link, a gate-refused local target, or any other scheme:
    /// cancel the navigation and hand the target to the system default.
    OpenExternal(String),
    /// An anchor (routing only — FR-022) or a malformed marker: cancel with
    /// no side effect.
    Cancel,
}

/// The application's own origin — W13 step 3's "App origin (the initial
/// document load) ⇒ allow". Windows serves the bundle from wry's workaround
/// URL `http://tauri.localhost/`, macOS/Linux from `tauri://localhost`
/// (registry-measured: tauri `manager/mod.rs:334-338` and the
/// `get_app_url` assertions at `799-814`; wry's `with_https_scheme` doc for
/// the `http://<scheme>.path` shape). Anything else — including a doc-authored
/// link that merely *names* one of these hosts under a foreign scheme — is
/// decided below: the page never navigates away.
fn is_app_origin(url: &Url) -> bool {
    match url.host_str() {
        Some("tauri.localhost") => matches!(url.scheme(), "http" | "https"),
        Some("localhost") => url.scheme() == "tauri",
        _ => false,
    }
}

/// The marker's still-encoded `h` value (`?h=<encoded>`), `None` when the URL
/// is no marker at all.
fn raw_marker_href(url: &Url) -> Option<&str> {
    url.query()?.strip_prefix(MARKER_KEY)
}

/// Strict percent-decode of the marker's `h` value (W13 step 3's
/// "percent-decode the raw href"): `%XX` hex pairs (either case) collapse to
/// their byte, every other byte passes literally — `+` included, because this
/// is RFC 3986 decoding, not form-encoding (mdcore's `encodeURIComponent`
/// never leaves a raw `+` anyway). Invalid hex or a non-UTF-8 result is
/// `None`: a malformed marker is refused, never half-resolved.
fn percent_decode(value: &str) -> Option<String> {
    let bytes = value.as_bytes();
    let mut out = Vec::with_capacity(bytes.len());
    let mut index = 0;
    while index < bytes.len() {
        match bytes[index] {
            b'%' => {
                let hex = bytes.get(index + 1..index + 3)?;
                let high = char::from(hex[0]).to_digit(16)?;
                let low = char::from(hex[1]).to_digit(16)?;
                out.push(u8::try_from(high * 16 + low).unwrap_or(u8::MAX));
                index += 3;
            }
            byte => {
                out.push(byte);
                index += 1;
            }
        }
    }
    String::from_utf8(out).ok()
}

/// W13 step 3: percent-decode the raw href and join it onto the source
/// document's directory — the SHELL's half of the split (mdcore never sees a
/// path, so C4's no-path rule holds: the payload carries only the author's own
/// link text). Segments resolve lexically: `.` is a no-op, `..` pops —
/// **clamped** at the directory's root, so `../x` reaches the parent of the
/// source directory (where origin-resolution would have clamped it against the
/// application's origin root instead) and a chain that overflows can never
/// leave the volume. A leading `/` roots at the source directory itself
/// (requirements folds leading-`/` hrefs into "local hrefs … resolved against
/// the source document's directory"). `None` = nothing to resolve (an empty
/// href) — refused, not guessed. The caller percent-decodes FIRST (AR-7: the
/// fragment split needs the decoded bytes, and a double decode would corrupt
/// a literal `%` in a filename), so this walk takes the decoded href.
fn resolve_href(source_dir: &Path, decoded: &str) -> Option<PathBuf> {
    if decoded.is_empty() {
        return None;
    }
    let mut resolved = source_dir.to_path_buf();
    for segment in decoded.split('/') {
        match segment {
            "" | "." => {}
            ".." => {
                resolved.pop();
            }
            segment => resolved.push(segment),
        }
    }
    Some(resolved)
}

/// W13 step 3 — the decision table (DS-015), pure over `(url, state)`:
///
/// - marker (same-origin) ⇒ resolve against the source document's directory;
/// - app origin + `#…` ⇒ Cancel (anchor — routing only);
/// - app origin ⇒ Allow (the initial document load);
/// - `http(s)` ⇒ cancel + the default browser;
/// - any other scheme ⇒ cancel + the system handler;
///
/// and every other navigation is decided — the page never navigates away.
fn route_navigation(url: &Url, source: Option<&Path>) -> Decision {
    if is_app_origin(url) && (url.path() == MARKER_PATH || url.path() == MARKER_TAB_PATH) {
        let new_tab = url.path() == MARKER_TAB_PATH;
        return match (raw_marker_href(url), source.and_then(Path::parent)) {
            (Some(raw), Some(source_dir)) => {
                // AR-7: percent-decode FIRST, then split at the first `#` -
                // the fragment never enters the path resolution (the owner's
                // live repro died at the gate with `other.md#section` as
                // literal filename bytes). An empty fragment is no fragment.
                match percent_decode(raw) {
                    Some(decoded) => {
                        let (path_part, fragment) = match decoded.split_once('#') {
                            Some((path, "")) => (path, None),
                            Some((path, frag)) => (path, Some(frag.to_string())),
                            None => (decoded.as_str(), None),
                        };
                        match resolve_href(source_dir, path_part) {
                            Some(target) => {
                                if new_tab {
                                    Decision::OpenLocalTab(target, fragment)
                                } else {
                                    Decision::OpenLocal(target, fragment)
                                }
                            }
                            None => Decision::Cancel,
                        }
                    }
                    None => Decision::Cancel,
                }
            }
            // No `h`, or no held document to resolve against - the marker
            // cannot do its job, so nothing happens (logged by the glue).
            _ => Decision::Cancel,
        };
    }
    if is_app_origin(url) {
        // W13 step 5: anchors are routing-only — cancel where the platform
        // delivers the same-document navigation; where it doesn't, no heading
        // id exists (Scope's fence (vi)), so nothing scrolls, nothing re-reads,
        // nothing re-renders: observably identical, view unchanged. The app's
        // own document URL (the initial load) is the one navigation allowed.
        return match url.fragment() {
            Some(_) => Decision::Cancel,
            None => Decision::Allow,
        };
    }
    // `http(s)` ⇒ the default browser; any other scheme ⇒ the system handler
    // (FR-022's recorded default; W13 step 3) — one branch in the table, two
    // requirements riding it.
    Decision::OpenExternal(url.to_string())
}

/// W13 step 3's gate routing, pure over the gate's verdict so the branch is
/// pinned headlessly: pass ⇒ the one pipeline; refusal ⇒ cancel + the external
/// default (FR-022: a target the open path does not accept "follows the
/// external default below"). The gate itself is W11's [`drop_intake`] — the
/// same accepted set the dialog and the drop share, whose units live beside
/// it — reused rather than re-implemented, so there is exactly one gate.
#[derive(Debug, Clone, PartialEq, Eq)]
enum LocalRoute {
    Reread(PathBuf),
    External(PathBuf),
}

fn local_route(target: PathBuf, gate: Result<PathBuf, ReadError>) -> LocalRoute {
    match gate {
        Ok(accepted) => LocalRoute::Reread(accepted),
        Err(_) => LocalRoute::External(target),
    }
}

/// W13 step 4's per-OS opener — the design's own enumeration, returned as a
/// plain `(program, args)` pair so the argument **array** (never a joined
/// shell line — a document-authored URL cannot inject commands) is pinned
/// headlessly without spawning anything.
#[cfg(target_os = "windows")]
fn opener_invocation(target: &str) -> (&'static str, Vec<&str>) {
    ("rundll32", vec!["url.dll,FileProtocolHandler", target])
}

#[cfg(target_os = "macos")]
fn opener_invocation(target: &str) -> (&'static str, Vec<&str>) {
    ("open", vec![target])
}

#[cfg(all(unix, not(target_os = "macos")))]
fn opener_invocation(target: &str) -> (&'static str, Vec<&str>) {
    ("xdg-open", vec![target])
}

/// W13 step 4's external default — `std::process`, argument-array spawn, no
/// crate: `std` is not an edge under architecture D1's allow-list, so no
/// dependency enters either tree and O9's one-motion license-row rule stays
/// vacuous (no `deny.toml` / `system.md` / `tools/verify.mjs` change). A
/// spawn failure logs and ends the workflow — no invented error UI (Q-006;
/// FR-022 defines no failure oracle).
fn open_externally(target: &str) {
    let (program, args) = opener_invocation(target);
    if let Err(error) = Command::new(program).args(args).spawn() {
        eprintln!("shell: external open of {target:?} failed: {error}");
    }
}

/// P0 / the link-safety gate (the owner's roadmap decision, 2026-12-20;
/// the research round's finding: a document link could launch
/// `setup.bat` / `ms-settings:` / `file://host/share` with no prompt).
/// What a DOCUMENT link may do, classified PURE over the URL so the
/// units pin the table:
///
/// * `Browser` - `http`/`https`: the default browser, exactly as FR-022
///   always did (external links are the viewer's one outbound surface).
/// * `Refuse` - script- and data-carrying schemes (`javascript:`,
///   `data:`, `vbscript:`, `blob:`, `about:`, `view-source:`, `file:`,
///   `search-ms:`): no handler ever sees them; the click is cancelled and
///   logged (browsers block the same class).
/// * `Confirm` - everything else (`mailto:`, `ms-settings:`, unknown
///   custom schemes) and every gate-refused local target: one native
///   question before the OS handler is ever reached.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum LinkSafety {
    Browser,
    Confirm,
    Refuse,
}

pub(crate) fn link_safety(url: &Url) -> LinkSafety {
    match url.scheme() {
        "http" | "https" => LinkSafety::Browser,
        "javascript" | "data" | "vbscript" | "blob" | "about" | "view-source" | "file"
        | "search-ms" => LinkSafety::Refuse,
        _ => LinkSafety::Confirm,
    }
}

/// The confirm step (P0): one native question before the OS handler ever
/// sees a non-document target. OK -> [`open_externally`]; Cancel ->
/// nothing happens (the document stays displayed; the click is refused
/// and logged - every non-success outcome is logged where it happens).
fn confirm_then_open(app: tauri::AppHandle, target: String, why: &str) {
    let question = format!("{why}\n\nOpen it?\n\n{target}");
    app.dialog()
        .message(question)
        .title("Open this target?")
        .buttons(tauri_plugin_dialog::MessageDialogButtons::OkCancel)
        .show(move |confirmed| {
            if confirmed {
                open_externally(&target);
            } else {
                eprintln!("shell: external open of {target:?} refused by the user");
            }
        });
}

/// W13 step 3's local branch: gate the target **like W11's drop** (a file,
/// `.md` — [`drop_intake`], not a second gate), then pass or fall to the
/// external default.
///
/// Pass ⇒ [`run_open`] — the ONE pipeline: the old path's watch is released
/// and the new one is watched (FR-022's watch-switch rule; W3's switches
/// ride it unchanged). It runs on its own thread exactly like the cold-start
/// argv intake and the single-instance forward, so the navigation callback
/// never blocks on read/parse and the state lock is never held across it.
fn activate_local(webview: &Webview<Wry>, target: PathBuf, fragment: Option<String>) {
    match local_route(target.clone(), drop_intake(vec![target])) {
        LocalRoute::Reread(accepted) => {
            let app = webview.app_handle().clone();
            std::thread::spawn(move || run_navigate(&app, &accepted, fragment.as_deref()));
        }
        LocalRoute::External(target) => {
            eprintln!(
                "shell: link target refused by the document gate: {}",
                target.display()
            );
            // P0 / the link-safety gate: a gate-refused local target is NOT
            // a document - it is never silently launched (the `setup.bat`
            // hole from the research round); one confirm, then the OS
            // handler - or a refusal.
            let app = webview.app_handle().clone();
            confirm_then_open(
                app,
                target.to_string_lossy().into_owned(),
                "This link points at a file that is not a markdown document:",
            );
        }
    }
}

/// AR-7 (FR-044): the tab-marker form's glue - the SAME gate, then
/// [`run_open_with_anchor`] (the one open pipeline: FR-002's dedupe clause
/// activates an already-open target, a fresh one pushes a new tab). Its own
/// thread for the same reason as [`activate_local`]: the navigation callback
/// never blocks on read/parse, the state lock is never held across it.
fn open_local_tab(webview: &Webview<Wry>, target: PathBuf, fragment: Option<String>) {
    match local_route(target.clone(), drop_intake(vec![target])) {
        LocalRoute::Reread(accepted) => {
            let app = webview.app_handle().clone();
            std::thread::spawn(move || run_open_with_anchor(&app, &accepted, fragment.as_deref()));
        }
        LocalRoute::External(target) => {
            eprintln!(
                "shell: link target refused by the document gate: {}",
                target.display()
            );
            // P0 / the link-safety gate: a gate-refused local target is NOT
            // a document - it is never silently launched (the `setup.bat`
            // hole from the research round); one confirm, then the OS
            // handler - or a refusal.
            let app = webview.app_handle().clone();
            confirm_then_open(
                app,
                target.to_string_lossy().into_owned(),
                "This link points at a file that is not a markdown document:",
            );
        }
    }
}

/// The plugin — DS-015's inline `on_navigation` registration, the surface the
/// design quotes and this ticket re-verified in the local registry
/// (`tauri-2.12.7/src/plugin.rs:442-463`, "Returning false cancels the
/// navigation"; installed on every webview by `manager/webview.rs:601-629`).
pub(super) fn navigation_plugin() -> TauriPlugin<Wry> {
    PluginBuilder::new("navigation")
        .on_navigation(handle_navigation)
        .build()
}

/// One navigation, decided and executed: read the held source path (C3's
/// state, released before any effect), run the pure decision, perform its
/// shell-side effect, and return whether the webview may proceed — `false`
/// cancels it (the registry's wording). Every non-success outcome is logged
/// where it happens (W13 step 4's spawn-failure rule; the decision table's
/// refusals).
fn handle_navigation(webview: &Webview<Wry>, url: &Url) -> bool {
    // The held source path (C3's state): read it, release the lock, then act —
    // no effect runs while the state lock is held.
    let source = webview
        .state::<SharedShellState>()
        .lock()
        .expect("shell state lock poisoned")
        .current_path();
    match route_navigation(url, source.as_deref()) {
        Decision::Allow => true,
        Decision::Cancel => {
            eprintln!("shell: navigation cancelled: {url}");
            false
        }
        Decision::OpenExternal(target) => {
            // P0 / the link-safety gate: the URL's scheme decides - http(s)
            // opens the browser as ever; script/data schemes are REFUSED;
            // anything else is confirmed first (never silently handed over).
            match link_safety(url) {
                LinkSafety::Browser => {
                    open_externally(&target);
                }
                LinkSafety::Confirm => {
                    let app = webview.app_handle().clone();
                    confirm_then_open(
                        app,
                        target,
                        "This link wants to open a target outside the viewer:",
                    );
                }
                LinkSafety::Refuse => {
                    eprintln!("shell: link refused by the link-safety gate: {url}");
                }
            }
            false
        }
        Decision::OpenLocal(target, fragment) => {
            activate_local(webview, target, fragment);
            false
        }
        Decision::OpenLocalTab(target, fragment) => {
            open_local_tab(webview, target, fragment);
            false
        }
    }
}

#[cfg(test)]
mod tests {
    //! Headless units for W13's pure rows (design's trace: "the resolution
    //! side's unit … and mdcore's marking unit ⇒ headless command 4
    //! (AC-027's exact headless legs); the decision table ⇒ step 3's shell
    //! unit"). Nothing here builds a Tauri app, opens a window, spawns a
    //! process or touches a file: the live legs (click opens, browser spawns,
    //! anchor leaves the view unchanged) are AC-027's OWNER-RUN step.

    use super::*;

    const SOURCE: &str = "/docs/notes/page.md";

    fn url(raw: &str) -> Url {
        Url::parse(raw).expect("test URL must parse")
    }

    /// AC-027 leg: a relative href resolves against the SOURCE document's
    /// directory — `sibling.md`, `./x`, `../x` and `docs/x` all land right,
    /// and the result is absolute on every platform (expected values are
    /// written root-relative, which `Path` equality resolves by components).
    #[test]
    fn relative_hrefs_resolve_against_the_source_directory() {
        let source_dir = Path::new("/docs/notes");
        for (raw, expected) in [
            ("sibling.md", "/docs/notes/sibling.md"),
            ("./sibling.md", "/docs/notes/sibling.md"),
            ("deep/x.md", "/docs/notes/deep/x.md"),
            ("../other.md", "/docs/other.md"),
            ("/root.md", "/docs/notes/root.md"),
        ] {
            assert_eq!(
                resolve_href(source_dir, raw).as_deref(),
                Some(Path::new(expected)),
                "raw href {raw:?}"
            );
        }
    }

    /// The `..`-clamping case (design: "*including `..`, which
    /// origin-resolution would have clamped*"): `../x` reaches the PARENT of
    /// the source directory — the source-relative meaning the page-origin
    /// resolution would have destroyed — and a chain that overflows the root
    /// clamps there instead of climbing further.
    #[test]
    fn parent_segments_land_on_the_parent_and_clamp_at_the_root() {
        let source_dir = Path::new("/docs/notes");
        assert_eq!(
            resolve_href(source_dir, "../../escape.md").as_deref(),
            Some(Path::new("/escape.md"))
        );
        assert_eq!(
            resolve_href(source_dir, "../../../../../../escape.md").as_deref(),
            Some(Path::new("/escape.md")),
            "no amount of .. can leave the root"
        );
        assert_eq!(resolve_href(source_dir, "").as_deref(), None, "empty href");
        // AR-7: the percent-decode moved to the ROUTE (the fragment split
        // needs the decoded bytes first), so the invalid-UTF-8 refusal lives
        // there now - refused at the decision table, never half-resolved.
        assert_eq!(
            route_navigation(
                &url("http://tauri.localhost/__mv_open/?h=%C3"),
                Some(source_dir)
            ),
            Decision::Cancel,
            "invalid UTF-8 is refused, not guessed"
        );
    }

    /// The marker's `h` value is percent-decoded strictly — RFC 3986
    /// semantics (`+` literal, never a space), invalid hex or invalid UTF-8
    /// refused.
    #[test]
    fn percent_decode_recovers_the_author_href_strictly() {
        assert_eq!(
            percent_decode("docs%2Fa%20b.md").as_deref(),
            Some("docs/a b.md")
        );
        assert_eq!(
            percent_decode("caf%C3%A9.md").as_deref(),
            Some("caf\u{e9}.md")
        );
        assert_eq!(
            percent_decode("raw+plus.md").as_deref(),
            Some("raw+plus.md")
        );
        assert_eq!(percent_decode("%zz"), None, "bad hex");
        assert_eq!(percent_decode("%2"), None, "truncated escape");
        assert_eq!(percent_decode("%C3"), None, "lone continuation byte");
    }

    /// The round trip across the component split: mdcore's marker (D2-pure)
    /// hands the shell back exactly the author's href — the payload the
    /// browser delivers is `?h=<encoded>`, and the shell's decode inverts
    /// mdcore's `encodeURIComponent` byte-for-byte.
    #[test]
    fn the_marker_round_trips_from_mdcore_render_to_shell_decode() {
        let document = mdcore::render_document("[x](<docs/a b.md>)");
        let marker = document
            .html
            .split("href=\"")
            .nth(1)
            .and_then(|rest| rest.split('"').next())
            .expect("the rendered link carries an href");
        let raw = marker
            .strip_prefix("/__mv_open/?h=")
            .expect("scheme-less hrefs are marked");
        assert_eq!(percent_decode(raw).as_deref(), Some("docs/a b.md"));
    }

    /// Decision row 1: a same-origin marker resolves against the held source
    /// document's directory and routes to the ONE pipeline (`OpenLocal`).
    /// AR-7's split: the marker's `h` value may carry a fragment
    /// (`other.md%23section`) - the PATH resolves without it, the fragment
    /// is carried for the post-paint landing (the owner's live repro died
    /// at the gate with the fragment as literal filename bytes); and the
    /// tab-marker form routes to `OpenLocalTab` (FR-044's new-tab ask).
    /// P0 / the link-safety gate (the owner's roadmap decision, 2026-12-20):
    /// the scheme classification table, pinned as a pure function -
    /// http(s) opens the browser as FR-022 always did, the script/data
    /// class is REFUSED outright (no handler ever sees it), and everything
    /// else is CONFIRMED before any OS handler is reached. The
    /// `setup.bat`-class hole from the research round closes here.
    #[test]
    fn the_link_safety_gate_classifies_every_scheme_class() {
        let classify = |u: &str| link_safety(&url(u));
        assert_eq!(classify("https://example.com/doc"), LinkSafety::Browser);
        assert_eq!(classify("http://example.com/"), LinkSafety::Browser);
        assert_eq!(classify("javascript:alert(1)"), LinkSafety::Refuse);
        assert_eq!(classify("data:text/html,x"), LinkSafety::Refuse);
        assert_eq!(classify("vbscript:x"), LinkSafety::Refuse);
        assert_eq!(
            classify("file:///C:/Windows/System32/calc.exe"),
            LinkSafety::Refuse
        );
        assert_eq!(classify("mailto:a@b.c"), LinkSafety::Confirm);
        assert_eq!(classify("ms-settings:display"), LinkSafety::Confirm);
        assert_eq!(classify("weird-unknown:thing"), LinkSafety::Confirm);
    }

    #[test]
    fn the_marker_routes_relative_links_with_and_without_fragments() {
        let source = Some(Path::new("/docs/page.md"));
        assert_eq!(
            route_navigation(&url("http://tauri.localhost/__mv_open/?h=other.md"), source),
            Decision::OpenLocal(PathBuf::from("/docs/other.md"), None)
        );
        assert_eq!(
            route_navigation(
                &url("http://tauri.localhost/__mv_open/?h=other.md%23section"),
                source
            ),
            Decision::OpenLocal(PathBuf::from("/docs/other.md"), Some("section".into()))
        );
        assert_eq!(
            route_navigation(
                &url("http://tauri.localhost/__mv_open_tab/?h=..%2Fnotes%2Fsibling.md"),
                source
            ),
            Decision::OpenLocalTab(PathBuf::from("/notes/sibling.md"), None)
        );
        // The bare tab-marker path (no `h`) still cancels, exactly like the
        // in-tab form.
        assert_eq!(
            route_navigation(&url("http://tauri.localhost/__mv_open_tab/"), source),
            Decision::Cancel
        );
    }

    #[test]
    fn a_marker_resolves_against_the_held_document_and_routes_local() {
        let source = Path::new(SOURCE);
        assert_eq!(
            route_navigation(
                &url("http://tauri.localhost/__mv_open/?h=..%2Fother.md"),
                Some(source)
            ),
            Decision::OpenLocal(PathBuf::from("/docs/other.md"), None),
            "../other.md from /docs/notes lands on /docs"
        );
        assert_eq!(
            route_navigation(
                &url("http://tauri.localhost/__mv_open/?h=sibling.md"),
                Some(source)
            ),
            Decision::OpenLocal(PathBuf::from("/docs/notes/sibling.md"), None)
        );
    }

    /// Decision row 1's refusals: no `h`, or no held document to resolve
    /// against ⇒ cancel (the marker cannot do its job, nothing happens).
    #[test]
    fn a_marker_without_an_h_or_without_a_document_is_cancelled() {
        let source = Path::new(SOURCE);
        assert_eq!(
            route_navigation(&url("http://tauri.localhost/__mv_open/"), Some(source)),
            Decision::Cancel
        );
        assert_eq!(
            route_navigation(&url("http://tauri.localhost/__mv_open/?h=other.md"), None),
            Decision::Cancel
        );
        assert_eq!(
            route_navigation(&url("http://tauri.localhost/__mv_open/?h="), Some(source)),
            Decision::Cancel
        );
    }

    /// Decision rows 2–3: the app origin's initial load is the ONE allowed
    /// navigation (both the Windows shape and its query-less root), while an
    /// in-page anchor on that same origin is routing-only — cancelled, view
    /// unchanged (FR-022: no navigation, no re-read, no re-render; no heading
    /// id exists to scroll to — Scope's fence (vi)).
    #[test]
    fn the_app_origin_load_is_allowed_and_anchors_cancel() {
        let source = Path::new(SOURCE);
        for load in [
            "http://tauri.localhost/",
            "http://tauri.localhost/index.html",
            "tauri://localhost",
        ] {
            assert_eq!(
                route_navigation(&url(load), Some(source)),
                Decision::Allow,
                "{load} is the app's own document URL"
            );
        }
        for anchor in [
            "http://tauri.localhost/#heading",
            "http://tauri.localhost/index.html#top",
        ] {
            assert_eq!(
                route_navigation(&url(anchor), Some(source)),
                Decision::Cancel,
                "{anchor} is an in-page anchor: routing-only"
            );
        }
    }

    /// Decision row 4: an absolute http/https href cancels the in-app
    /// navigation and goes to the system default browser
    /// (`OpenExternal` carries the exact URL).
    #[test]
    fn http_links_cancel_and_route_to_the_default_browser() {
        for target in ["https://example.com/docs", "http://example.com/"] {
            assert_eq!(
                route_navigation(&url(target), Some(Path::new(SOURCE))),
                Decision::OpenExternal(target.to_string()),
                "{target}"
            );
        }
    }

    /// Decision row 5: any other scheme — `mailto:` and the like, FR-022's
    /// recorded external default — cancels and goes to the system handler.
    #[test]
    fn other_schemes_cancel_and_route_to_the_system_handler() {
        for target in [
            "mailto:docs@example.com",
            "ftp://example.com/x",
            "file:///tmp/sample.txt",
        ] {
            assert_eq!(
                route_navigation(&url(target), None),
                Decision::OpenExternal(target.to_string()),
                "{target}"
            );
        }
    }

    /// The local branch: the gate's verdict alone decides — a pass re-enters
    /// the ONE pipeline, a refusal falls to the external default (the gate is
    /// W11's `drop_intake`, whose own units cover the shape checks).
    #[test]
    fn the_gate_verdict_routes_to_the_pipeline_or_the_external_default() {
        let target = PathBuf::from("/docs/notes/report.md");
        assert_eq!(
            local_route(target.clone(), Ok(target.clone())),
            LocalRoute::Reread(target.clone())
        );
        assert_eq!(
            local_route(
                target.clone(),
                Err(ReadError {
                    kind: ipc_contract::ReadErrorKind::NotTextFile
                })
            ),
            LocalRoute::External(target)
        );
    }

    /// W13 step 4's spawn shape: the opener is an argument **array** — the
    /// target travels as one element, never spliced into a shell line, so a
    /// document-authored URL cannot inject commands. Pinned per OS without
    /// spawning anything (no popup, no process).
    #[test]
    fn opener_invocation_is_an_argument_array() {
        let target = "https://example.com/a b";
        let (program, args) = opener_invocation(target);
        #[cfg(target_os = "windows")]
        assert_eq!(
            (program, args),
            ("rundll32", vec!["url.dll,FileProtocolHandler", target])
        );
        #[cfg(target_os = "macos")]
        assert_eq!((program, args), ("open", vec![target]));
        #[cfg(all(unix, not(target_os = "macos")))]
        assert_eq!((program, args), ("xdg-open", vec![target]));
    }
}
