//! mdcore's headless CLI (P2 item 2, the give-back map's mdcore row).
//! Read Markdown (a file or stdin), write rendered HTML (stdout or a
//! file). The LIB does the work — `render_document` /
//! `render_mermaid_document` — and this binary is the thinnest possible
//! wrapper: std-only argument parsing, no clap, no new dependency. The
//! crate's D2 promise at its purest — the dependency tree stays
//! pulldown-cmark alone.
//!
//! Usage: `mdcore [--fragment] [--mermaid] [-o <out.html>] [<input.md>]`
//! (no input, or `-`: stdin; diagnostics - contained, never fatal - go to
//! stderr).

use std::io::Read;
use std::path::PathBuf;

use mdcore::{render_document, render_mermaid_document, RenderedDocument};

/// The parsed command line - pure data, no I/O (the unit's home).
struct Cli {
    /// `None` = read stdin.
    input: Option<PathBuf>,
    /// `None` = write stdout.
    output: Option<PathBuf>,
    /// The bare fragment instead of a self-contained page.
    fragment: bool,
    /// The input is ONE mermaid diagram (the `.mmd` / `.mermaid` case).
    mermaid: bool,
}

/// Parse the arguments (everything after the program name). Unknown flags
/// and a missing `-o` value are usage errors; more than one input path is
/// a usage error too - the tool does exactly one document per run.
fn parse_args(args: &[String]) -> Result<Cli, String> {
    let mut cli = Cli {
        input: None,
        output: None,
        fragment: false,
        mermaid: false,
    };
    let mut index = 0;
    while index < args.len() {
        match args[index].as_str() {
            "--fragment" => cli.fragment = true,
            "--mermaid" => cli.mermaid = true,
            "-o" => {
                index += 1;
                let value = args
                    .get(index)
                    .ok_or_else(|| "-o needs a file path".to_string())?;
                cli.output = Some(PathBuf::from(value));
            }
            "-" => {
                if cli.input.is_some() {
                    return Err("only one input document per run".to_string());
                }
                cli.input = None; // explicit stdin
            }
            flag if flag.starts_with('-') => {
                return Err(format!("unknown flag `{flag}`"));
            }
            path => {
                if cli.input.is_some() {
                    return Err("only one input document per run".to_string());
                }
                cli.input = Some(PathBuf::from(path));
            }
        }
        index += 1;
    }
    Ok(cli)
}

/// The self-contained page wrapper - pure (the unit's host): a minimal
/// document around the rendered fragment. The fragment is mdcore's
/// contract ("nothing in it may reference anything outside the bundle"),
/// so the page adds only a charset and a title.
fn wrap_page(title: &str, fragment: &str) -> String {
    let mut escaped = String::with_capacity(title.len());
    for character in title.chars() {
        match character {
            '&' => escaped.push_str("&amp;"),
            '<' => escaped.push_str("&lt;"),
            '>' => escaped.push_str("&gt;"),
            other => escaped.push(other),
        }
    }
    format!(
        "<!DOCTYPE html>\n<html>\n<head>\n<meta charset=\"utf-8\">\n<title>{escaped}</title>\n</head>\n<body>\n{fragment}\n</body>\n</html>\n"
    )
}

/// Read the input (a file, or stdin when `None` / `-`).
fn read_input(input: Option<&PathBuf>) -> Result<String, String> {
    match input {
        Some(path) => {
            std::fs::read_to_string(path).map_err(|error| format!("{}: {error}", path.display()))
        }
        None => {
            let mut text = String::new();
            std::io::stdin()
                .read_to_string(&mut text)
                .map_err(|error| format!("stdin: {error}"))?;
            Ok(text)
        }
    }
}

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let cli = match parse_args(&args) {
        Ok(cli) => cli,
        Err(usage) => {
            eprintln!("mdcore: {usage}");
            eprintln!("usage: mdcore [--fragment] [--mermaid] [-o <out.html>] [<input.md>]");
            std::process::exit(2);
        }
    };
    let source = match read_input(cli.input.as_ref()) {
        Ok(source) => source,
        Err(error) => {
            eprintln!("mdcore: {error}");
            std::process::exit(1);
        }
    };
    let document: RenderedDocument = if cli.mermaid {
        render_mermaid_document(&source)
    } else {
        render_document(&source)
    };
    // Contained diagnostics are DATA (the total contract) - reported where
    // a human looks, never a failure exit.
    for diagnostic in &document.diagnostics {
        eprintln!(
            "mdcore: diagnostic {:?} in block {}",
            diagnostic.kind, diagnostic.block
        );
    }
    let title = cli
        .input
        .as_deref()
        .and_then(|path| path.file_name())
        .map(|name| name.to_string_lossy().into_owned())
        .unwrap_or_else(|| "Markdown".to_string());
    let out = if cli.fragment {
        document.html
    } else {
        wrap_page(&title, &document.html)
    };
    match cli.output {
        Some(path) => {
            if let Err(error) = std::fs::write(&path, out) {
                eprintln!("mdcore: {}: {error}", path.display());
                std::process::exit(1);
            }
        }
        None => {
            use std::io::Write;
            let mut stdout = std::io::stdout();
            if let Err(error) = stdout.write_all(out.as_bytes()) {
                eprintln!("mdcore: stdout: {error}");
                std::process::exit(1);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn args(list: &[&str]) -> Vec<String> {
        list.iter().map(|item| item.to_string()).collect()
    }

    /// The CLI surface (P2 item 2): defaults read stdin and write stdout;
    /// the flags flip exactly their named behavior; unknown flags, a
    /// missing `-o` value and a second input are USAGE errors - the tool
    /// does one document per run and nothing else.
    #[test]
    fn parse_args_is_the_one_document_contract() {
        let cli = parse_args(&args(&[])).expect("no args parses");
        assert!(cli.input.is_none() && cli.output.is_none());
        assert!(!cli.fragment && !cli.mermaid);

        let cli = parse_args(&args(&[
            "--fragment",
            "--mermaid",
            "-o",
            "out.html",
            "in.md",
        ]))
        .expect("the full form parses");
        assert!(cli.fragment && cli.mermaid);
        assert_eq!(cli.output, Some(PathBuf::from("out.html")));
        assert_eq!(cli.input, Some(PathBuf::from("in.md")));

        assert!(
            parse_args(&args(&["--nope"])).is_err(),
            "an unknown flag is a usage error",
        );
        assert!(
            parse_args(&args(&["-o"])).is_err(),
            "-o without a value is a usage error",
        );
        assert!(
            parse_args(&args(&["a.md", "b.md"])).is_err(),
            "two documents are a usage error (one document per run)",
        );
    }

    /// The page wrapper (P2 item 2): the fragment lands inside a minimal
    /// self-contained page, and the title escapes (a file name is
    /// attacker-supplied text like any other).
    #[test]
    fn wrap_page_is_a_minimal_self_contained_shell() {
        let page = wrap_page("a<b>&c", "<p>body</p>");
        assert!(
            page.starts_with("<!DOCTYPE html>"),
            "a real page, not a fragment"
        );
        assert!(page.contains("<p>body</p>"), "the fragment IS the body");
        assert!(
            page.contains("<title>a&lt;b&gt;&amp;c</title>"),
            "the title escapes (got: {page})",
        );
    }
}
