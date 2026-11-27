//! T-016 (test-system, AC1) unit-level pipeline timing harness.
//!
//! What this measures: `mdcore::render_document` - the PARSE + project half of
//! NFR-PERF-001 (2.0 s first render) and NFR-PERF-002 (300 ms re-render), on
//! this reference machine, without a GUI. The other halves (IPC, DOM swap,
//! paint, the watcher's 100 ms debounce) are only observable live and are
//! measured by `tools/measure-perf.mjs` against the real app; between the two
//! the whole budget path carries numbers.
//!
//! Scope note (D2): the mdcore LIBRARY stays pure - `render_document(&str)`
//! reads no files and depends on pulldown-cmark + std only. This *example* is
//! build-plane measurement tooling (like `tools/`): it reads the generated
//! fixtures with plain std and feeds the pure function.
//!
//! Run (from the repository root, after `node tools/gen-fixtures.mjs`):
//!
//! ```text
//! cargo run --release -p mdcore --example pipeline_perf
//! ```
//!
//! Output: one row per fixture - bytes, iterations (n), min/median/max wall
//! time of one `render_document` call, plus the produced HTML size as a
//! sanity check that real work happened.

use std::fs;
use std::time::Instant;

use mdcore::render_document;

/// One fixture's timing row.
struct Row {
    label: &'static str,
    bytes: usize,
    html_chars: usize,
    samples_ms: Vec<f64>,
}

impl Row {
    fn stats(&self) -> (f64, f64, f64) {
        let mut sorted = self.samples_ms.clone();
        sorted.sort_by(|a, b| a.partial_cmp(b).expect("finite sample"));
        let min = sorted[0];
        let max = sorted[sorted.len() - 1];
        let median = if sorted.len() % 2 == 1 {
            sorted[sorted.len() / 2]
        } else {
            (sorted[sorted.len() / 2 - 1] + sorted[sorted.len() / 2]) / 2.0
        };
        (min, median, max)
    }
}

/// Time `iters` calls of the pipeline over `source` (one warm-up first, so
/// the row is a warm-cache number; the warm-up is stated in the output).
fn time_fixture(label: &'static str, path: &str, iters: usize) -> Row {
    let source =
        fs::read_to_string(path).unwrap_or_else(|error| panic!("cannot read {path}: {error}"));
    let bytes = source.len();

    // Warm-up call (excluded): touches the parser's cold paths once.
    let warm = render_document(&source);
    let html_chars = warm.html.len();

    let mut samples_ms = Vec::with_capacity(iters);
    for _ in 0..iters {
        let started = Instant::now();
        let rendered = render_document(&source);
        let elapsed = started.elapsed();
        assert_eq!(
            rendered.html.len(),
            html_chars,
            "deterministic output: every run must project the same HTML size",
        );
        samples_ms.push(elapsed.as_secs_f64() * 1000.0);
    }

    Row {
        label,
        bytes,
        html_chars,
        samples_ms,
    }
}

fn main() {
    let fixtures = std::env::args()
        .nth(1)
        .unwrap_or_else(|| "fixtures".to_string());
    let plan: [(&'static str, &'static str, usize); 3] = [
        ("100kb", "100kb.md", 50),
        ("1mb", "1mb.md", 20),
        ("10mb", "10mb.md", 5),
    ];

    println!(
        "mdcore::render_document timing (T-016 AC1, unit-level; warm = 1 warm-up call excluded)"
    );
    println!(
        "{:<8} {:>10} {:>6} {:>10} {:>10} {:>10} {:>12}",
        "fixture", "bytes", "n", "min ms", "median ms", "max ms", "html chars"
    );
    for (label, file, iters) in plan {
        let path = format!("{fixtures}/{file}");
        let row = time_fixture(label, &path, iters);
        let (min, median, max) = row.stats();
        println!(
            "{:<8} {:>10} {:>6} {:>10.3} {:>10.3} {:>10.3} {:>12}",
            row.label,
            row.bytes,
            row.samples_ms.len(),
            min,
            median,
            max,
            row.html_chars,
        );
    }
    println!();
    println!("Bounds for context: NFR-PERF-002 = 300 ms total (parse ~ one row above + 100 ms debounce + IPC + DOM swap + paint)");
    println!("                     NFR-PERF-001 = 2000 ms total (parse of 1 MB + first paint incl. mermaid/KaTeX resolution)");
}
