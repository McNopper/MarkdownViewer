//! O44 / FR-041 / FR-042 / AR-6 (DS-034) — the document-scoped read-only
//! asset route and the remote-content gate.
//!
//! The page requests images BY NAME (`mv-asset:///<relative-name>`); the
//! shell resolves the name against the CURRENTLY OPEN document's directory
//! and serves the bytes. The document's location never crosses to the page
//! (C4's no-path rule as AR-5/AR-6 bound it), the route is READ-ONLY
//! (C-003), fail-closed against traversal, and size-capped. REMOTE
//! references are governed by FR-042's security setting: the page strips
//! them while the setting blocks (the delivery default) and the operating
//! system's own webview network stack fetches them when the user allows it
//! — no HTTP crate, no shell fetch, no capability (AR-6's amended G2: the
//! trusted page enforces the policy before anything loads).
//!
//! THE FREEZE DISCIPLINE (the 2026-11-30 deadlock, v0.4.0): the protocol
//! handler runs OFF the UI thread (responder pattern — tauri-2.12.7's own
//! doc example) and touches NO state lock: the resolve root is a plain
//! RwLock mirror and the security gate is an AtomicBool, both written at
//! their own seams. No lock is ever held across the response.

use std::path::{Component, Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::RwLock;

use tauri::http;
use tauri::UriSchemeResponder;

/// FR-041 / AR-6 (G1): per-file byte cap — a SECURITY cap set by DS-034
/// (b), not a performance envelope.
pub const MAX_ASSET_BYTES: u64 = 10 * 1024 * 1024;

/// The CURRENTLY OPEN document's DIRECTORY — the route's resolve root,
/// mirrored at the presentation seam (`pipeline::present`, inside the
/// freeze-fix's lock section: a plain Option swap, released with the
/// section like the title/menu snapshots). `None` ⇔ nothing open ⇔ the
/// route serves nothing.
static CURRENT_DOCUMENT_DIR: RwLock<Option<PathBuf>> = RwLock::new(None);

/// FR-042's session mirror of the security setting — the fetch policy's
/// gate. An AtomicBool on purpose: the protocol handler reads it OFF the
/// state lock (the freeze discipline — never hold the state lock for a
/// page-driven request path).
static REMOTE_ALLOWED: AtomicBool = AtomicBool::new(false);

/// The presentation seam's mirror write: the open document's directory
/// (`Some`) or nothing-open (`None`, which fail-closes the whole route).
pub fn set_current_document_dir(dir: Option<&Path>) {
    let mut slot = CURRENT_DOCUMENT_DIR
        .write()
        .expect("document dir lock poisoned");
    *slot = dir.map(Path::to_path_buf);
}

/// The route's resolve root — read by the protocol handler (off the UI
/// thread; a plain clone, no state lock in the request path).
pub fn current_document_dir() -> Option<PathBuf> {
    CURRENT_DOCUMENT_DIR
        .read()
        .expect("document dir lock poisoned")
        .clone()
}

/// FR-042's gate write - the View-menu arm sets it together with the
/// settings record (the session copy and the record move as one). The READ
/// side is the page's own policy application (the strip while blocked); a
/// Rust-side read returns only with the fetch-carrier ruling (the module
/// note above).
pub fn set_remote_allowed(allowed: bool) {
    REMOTE_ALLOWED.store(allowed, Ordering::SeqCst);
}

/// Why the route refused a request - every variant is a fail-closed branch
/// (logged by the caller, never an error surface; the `<img>` keeps its alt
/// text, which is FR-041's "never silent" judgment at resource scale).
#[derive(Debug, PartialEq, Eq)]
pub enum AssetError {
    /// Nothing is open — the route serves nothing.
    NoDocument,
    /// Empty name, an absolute path, or a `..`/root component — traversal.
    Traversal,
    /// The resolved file does not exist (or is not a file).
    Missing,
    /// Larger than [`MAX_ASSET_BYTES`].
    TooLarge,
}

/// Resolve a requested NAME against the open document's directory — the
/// fail-closed rule as one pure function (the unit's home): the name must
/// be relative and carry only normal/cur-dir components (no `..`, no root,
/// no prefix), so a crafted reference can never escape the document tree.
pub fn resolve_document_asset(name: &str) -> Result<PathBuf, AssetError> {
    let Some(dir) = current_document_dir() else {
        return Err(AssetError::NoDocument);
    };
    if name.is_empty() {
        return Err(AssetError::Traversal);
    }
    let relative = Path::new(name);
    if relative.is_absolute() {
        return Err(AssetError::Traversal);
    }
    let escapes = relative
        .components()
        .any(|component| !matches!(component, Component::Normal(_) | Component::CurDir));
    if escapes {
        return Err(AssetError::Traversal);
    }
    Ok(dir.join(relative))
}

/// Read the resolved file, size-capped (the cap is checked against the
/// metadata BEFORE the read, so an oversized file is refused without
/// allocating).
pub fn read_asset_capped(path: &Path) -> Result<Vec<u8>, AssetError> {
    let meta = std::fs::metadata(path).map_err(|_| AssetError::Missing)?;
    if !meta.is_file() {
        return Err(AssetError::Missing);
    }
    if meta.len() > MAX_ASSET_BYTES {
        return Err(AssetError::TooLarge);
    }
    std::fs::read(path).map_err(|_| AssetError::Missing)
}

/// The served content type, by extension — images only in practice (the
/// strip rule below only routes image-bearing references; everything else
/// answers as octet-stream and the page's `<img>` shows its alt text).
pub fn content_type_for(path: &Path) -> &'static str {
    match path
        .extension()
        .and_then(|extension| extension.to_str())
        .map(|extension| extension.to_ascii_lowercase())
        .as_deref()
    {
        Some("png") => "image/png",
        Some("jpg") | Some("jpeg") => "image/jpeg",
        Some("gif") => "image/gif",
        Some("webp") => "image/webp",
        Some("svg") => "image/svg+xml",
        Some("bmp") => "image/bmp",
        Some("ico") => "image/x-icon",
        Some("avif") => "image/avif",
        _ => "application/octet-stream",
    }
}

/// The protocol glue (AR-6's responder pattern - tauri-2.12.7's own
/// `register_asynchronous_uri_scheme_protocol` doc example): resolve, read,
/// respond - all OFF the UI thread, no state lock anywhere in the path.
pub fn handle_asset_request(request: http::Request<Vec<u8>>, responder: UriSchemeResponder) {
    std::thread::spawn(move || {
        // The path after the scheme host, percent-decoded; the query is
        // dropped (the route takes names, not parameters).
        let raw = percent_decode(request.uri().path().trim_start_matches('/'));
        match resolve_document_asset(&raw) {
            Ok(path) => match read_asset_capped(&path) {
                Ok(bytes) => {
                    eprintln!("assets: served {} ({} bytes)", path.display(), bytes.len());
                    respond(responder, 200, content_type_for(&path), bytes);
                }
                Err(error) => {
                    eprintln!("assets: read failed for {}: {error:?}", path.display());
                    respond(responder, 404, "text/plain", b"asset unavailable".to_vec());
                }
            },
            Err(error) => {
                eprintln!("assets: request refused ({error:?}): {raw}");
                respond(responder, 404, "text/plain", b"not found".to_vec());
            }
        }
    });
}

fn respond(responder: UriSchemeResponder, status: u16, content_type: &str, body: Vec<u8>) {
    let response = http::Response::builder()
        .status(status)
        .header(http::header::CONTENT_TYPE, content_type)
        .body(body)
        .expect("static response parts");
    responder.respond(response);
}

/// Percent-decode a request path (`%XX` → byte; `+` stays a literal plus —
/// this is a PATH, not a form field).
fn percent_decode(text: &str) -> String {
    let bytes = text.as_bytes();
    let mut decoded = Vec::with_capacity(bytes.len());
    let mut index = 0;
    while index < bytes.len() {
        if bytes[index] == b'%' && index + 2 < bytes.len() {
            let high = (bytes[index + 1] as char).to_digit(16);
            let low = (bytes[index + 2] as char).to_digit(16);
            if let (Some(high), Some(low)) = (high, low) {
                decoded.push((high * 16 + low) as u8);
                index += 3;
                continue;
            }
        }
        decoded.push(bytes[index]);
        index += 1;
    }
    String::from_utf8_lossy(&decoded).into_owned()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn temp_tree(tag: &str) -> (PathBuf, PathBuf, PathBuf) {
        static COUNTER: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);
        let dir = std::env::temp_dir().join(format!(
            "mv-assets-{tag}-{}-{}",
            std::process::id(),
            COUNTER.fetch_add(1, std::sync::atomic::Ordering::SeqCst)
        ));
        std::fs::create_dir_all(dir.join("sub")).expect("temp tree");
        std::fs::write(dir.join("doc.md"), "# x\n").expect("temp doc");
        std::fs::write(dir.join("sub").join("inner.png"), b"png").expect("temp image");
        let doc = dir.join("doc.md");
        let inner = dir.join("sub").join("inner.png");
        (dir, doc, inner)
    }

    /// The route's resolve root is a process-global (the production seam) -
    /// the tests that set it SERIALIZE on this lock. The macOS CI run caught
    /// two of them racing it (one test's assertion saw the OTHER test's
    /// temp tree in the global); poisoned locks re-enter so one panicking
    /// test never blocks the rest.
    fn route_test_lock() -> std::sync::MutexGuard<'static, ()> {
        static LOCK: std::sync::Mutex<()> = std::sync::Mutex::new(());
        LOCK.lock().unwrap_or_else(|poison| poison.into_inner())
    }

    /// FR-041 / AR-6: the asset route serves relative names (including
    /// subdirectories like `images/…`) against the DOCUMENT DIRECTORY —
    /// and never against the document's file path (the live defect the
    /// owner hit: `README.md\images\…`).
    #[test]
    fn the_route_serves_subdirectory_names_against_the_document_directory() {
        let _route = route_test_lock();
        let (dir, _doc, _inner) = temp_tree("subname");
        set_current_document_dir(Some(&dir));
        let served = read_asset_capped(
            &resolve_document_asset("sub/inner.png").expect("a subdirectory name resolves"),
        )
        .expect("the resolved file reads");
        assert_eq!(served, b"png", "the image bytes are served by name");
    }

    /// FR-041 / AR-6 (G1): the route serves names INSIDE the open
    /// document's tree and refuses EVERYTHING else — `..` traversal,
    /// absolute paths, empty names, missing files — never crashing, always
    /// fail-closed (AC-049's traversal leg).
    #[test]
    fn the_asset_route_serves_within_the_tree_and_fails_closed() {
        let _route = route_test_lock();
        let (dir, _doc, inner) = temp_tree("route");
        set_current_document_dir(Some(&dir));

        assert_eq!(
            resolve_document_asset("sub/inner.png").expect("within the tree"),
            inner,
            "a nested name resolves inside the document tree",
        );
        assert_eq!(
            resolve_document_asset("./doc.md").expect("cur-dir components are fine"),
            dir.join("doc.md"),
            "./name resolves to the document tree root",
        );
        // An ABSOLUTE name is refused on EVERY platform - built portably
        // (the OS temp dir is absolute everywhere), so this bound is
        // CI-proven on all three targets, not just the host.
        let absolute = std::env::temp_dir().join("evil.png");
        assert_eq!(
            resolve_document_asset(absolute.to_string_lossy().as_ref()),
            Err(AssetError::Traversal),
            "an absolute name is refused outright",
        );
        assert_eq!(
            resolve_document_asset("/etc/passwd"),
            Err(AssetError::Traversal),
            "a leading-slash name is refused (POSIX form; on Windows the RootDir \
             component makes it escape)",
        );
        assert_eq!(
            resolve_document_asset("../escape.md"),
            Err(AssetError::Traversal),
            "a parent segment is refused outright - the core traversal bound",
        );
        assert_eq!(resolve_document_asset(""), Err(AssetError::Traversal));

        // A missing-but-harmless name: the RESOLUTION still succeeds (the
        // route is path-only) and the READ is what reports Missing - the
        // protocol answers 404-class and the <img> keeps its alt text.
        let ghost = resolve_document_asset("ghost.png").expect("a harmless name resolves");
        assert_eq!(read_asset_capped(&ghost), Err(AssetError::Missing));

        set_current_document_dir(None);
        assert_eq!(
            resolve_document_asset("sub/inner.png"),
            Err(AssetError::NoDocument),
            "with nothing open the route serves nothing (fail-closed)",
        );
        set_current_document_dir(Some(&dir));

        let _ = std::fs::remove_dir_all(&dir);
    }

    /// FR-041's read cap: a file larger than MAX_ASSET_BYTES is refused
    /// without being read (the SECURity cap from DS-034 (b)).
    #[test]
    fn oversized_assets_are_refused_without_a_read() {
        let _route = route_test_lock();
        let (dir, _doc, big) = temp_tree("cap");
        std::fs::write(&big, vec![0u8; (MAX_ASSET_BYTES + 1) as usize]).expect("big temp file");
        set_current_document_dir(Some(&dir));
        assert_eq!(
            read_asset_capped(&big),
            Err(AssetError::TooLarge),
            "the byte cap is the security bound, applied before any read",
        );
        let _ = std::fs::remove_dir_all(&dir);
    }

    /// The content types and the remote classification (FR-042's gate).
    #[test]
    fn content_types_by_extension() {
        assert_eq!(content_type_for(Path::new("x.PNG")), "image/png");
        assert_eq!(content_type_for(Path::new("x.JPG")), "image/jpeg");
        assert_eq!(content_type_for(Path::new("x.svg")), "image/svg+xml");
        assert_eq!(
            content_type_for(Path::new("x.bin")),
            "application/octet-stream"
        );
    }
}
