#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

fn main() {
    tauri::Builder::default()
        .run(tauri::generate_context!())
        .expect("error while running MarkdownViewer");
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
        // DS-002's capability floor: the window gets core:default (the event
        // channel the three messages use) and nothing else — no dialog:*
        // (DS-006 keeps the dialog Rust-side), no http:* (Q-003), no fs:*.
        let capability = read_json_config("capabilities/default.json");
        let permissions = capability["permissions"]
            .as_array()
            .unwrap_or_else(|| panic!("capabilities/default.json: permissions must be an array"));
        let names: Vec<&str> = permissions.iter().filter_map(|p| p.as_str()).collect();
        assert_eq!(
            names,
            ["core:default"],
            "DS-002: the window capability must be exactly core:default",
        );
    }
}
