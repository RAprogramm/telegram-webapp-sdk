// SPDX-FileCopyrightText: 2026 RAprogramm <andrey.rozanov.vl@gmail.com>
// SPDX-License-Identifier: MIT

//! `WebApp` API conformance check: every entry of `WEBAPP_API.md` must exist
//! in the official `telegram-web-app.js` bridge script.
//!
//! The checklist is the public coverage claim of the SDK. When Telegram
//! renames or drops a bridge member, the checklist silently rots; this task
//! fails (locally and in CI) as soon as a listed name disappears from the
//! bridge, pointing at exactly which entries drifted.

use std::{collections::HashSet, fs, path::Path};

use regex::Regex;

use crate::{TaskError, fetch_cached, io_error, repo_root};

const BRIDGE_URL: &str = "https://telegram.org/js/telegram-web-app.js";

/// Runs the conformance check.
///
/// `js_file` selects a local copy of the bridge script; without it the
/// script is downloaded (falling back to the cache under `target/` when the
/// network is unreachable).
///
/// # Errors
/// Returns [`TaskError`] when the checklist or bridge cannot be read, or when
/// checklist entries are missing from the bridge.
pub fn run(js_file: Option<&Path>) -> Result<(), TaskError> {
    run_in(&repo_root()?, js_file)
}

/// Runs the check against `root`, reading `root/WEBAPP_API.md` as the
/// checklist and taking the bridge script from `js_file`, or from the cache
/// under `root/target` when `js_file` is absent.
///
/// # Errors
/// Returns [`TaskError`] when the checklist or bridge cannot be read, or when
/// checklist entries are missing from the bridge.
fn run_in(root: &Path, js_file: Option<&Path>) -> Result<(), TaskError> {
    let checklist = read_to_string(&root.join("WEBAPP_API.md"))?;
    let bridge = match js_file {
        Some(path) => read_to_string(path)?,
        None => fetch_bridge(root)?
    };

    let items = checklist_items(&checklist)?;
    let names = bridge_names(&bridge)?;
    let mut missing: Vec<&str> = items
        .iter()
        .map(String::as_str)
        .filter(|name| !names.contains(*name))
        .collect();
    missing.sort_unstable();

    if missing.is_empty() {
        println!(
            "conformance: all {} WEBAPP_API.md entries exist in the official bridge",
            items.len()
        );
        return Ok(());
    }
    Err(TaskError::ConformanceDrift {
        missing: missing.join(", ")
    })
}

/// Collects every API name claimed by the checklist: `- [x] name` entries
/// (skipping the `WebAppInitData` section, whose fields the bridge parses
/// generically and never names) and the event names of the event tables.
pub fn checklist_items(markdown: &str) -> Result<Vec<String>, TaskError> {
    let entry = build_regex(r"^- \[[x ]\] (?P<name>[A-Za-z_][A-Za-z0-9_]*)")?;
    let event = build_regex(r"^\| `(?P<name>[A-Za-z_][A-Za-z0-9_]*)` \|")?;
    let mut items = Vec::new();
    let mut in_init_data_section = false;
    for line in markdown.lines() {
        if line.starts_with('#') {
            in_init_data_section = line.contains("WebAppInitData");
            continue;
        }
        if in_init_data_section {
            continue;
        }
        if let Some(captures) = entry.captures(line).or_else(|| event.captures(line))
            && let Some(name) = captures.name("name")
        {
            items.push(name.as_str().to_string());
        }
    }
    Ok(items)
}

/// Collects every identifier the bridge script exposes: assigned properties
/// (`WebApp.ready =`, `bottomButton.show =`), `defineProperty` names,
/// quoted event and field names, function declarations, and object-literal
/// methods.
fn bridge_names(script: &str) -> Result<HashSet<String>, TaskError> {
    let patterns = [
        r"\.([A-Za-z_$][A-Za-z0-9_$]*)\s*=",
        r"defineProperty\([^,]+,\s*'([A-Za-z_$][A-Za-z0-9_$]*)'",
        r"'([A-Za-z_$][A-Za-z0-9_$]*)'",
        r#""([A-Za-z_$][A-Za-z0-9_$]*)""#,
        r"\bfunction\s+([A-Za-z_$][A-Za-z0-9_$]*)\s*\(",
        r"(?m)(?:^\s*|[{,]\s*)([A-Za-z_$][A-Za-z0-9_$]*)\s*:\s*function"
    ];
    let mut names = HashSet::new();
    for pattern in patterns {
        let regex = build_regex(pattern)?;
        for captures in regex.captures_iter(script) {
            if let Some(name) = captures.get(1) {
                names.insert(name.as_str().to_string());
            }
        }
    }
    Ok(names)
}

/// Downloads the bridge script, caching it under `target/conformance/` and
/// falling back to that cache when the network is unreachable.
fn fetch_bridge(root: &Path) -> Result<String, TaskError> {
    let cache = root
        .join("target")
        .join("conformance")
        .join("telegram-web-app.js");
    fetch_cached(BRIDGE_URL, &cache)
}

fn read_to_string(path: &Path) -> Result<String, TaskError> {
    fs::read_to_string(path).map_err(|error| io_error("read", path, error))
}

fn build_regex(pattern: &str) -> Result<Regex, TaskError> {
    Regex::new(pattern).map_err(|error| TaskError::RegexBuild {
        pattern: pattern.to_string(),
        error
    })
}

#[cfg(test)]
mod tests {
    use std::{collections::BTreeSet, path::PathBuf};

    use super::*;

    fn scratch_dir(tag: &str) -> PathBuf {
        let mut dir = std::env::temp_dir();
        dir.push(format!("xtask-conformance-{tag}-{}", std::process::id()));
        fs::create_dir_all(&dir).expect("scratch directory");
        dir
    }

    const MARKDOWN: &str = "## Methods\n\n\
        - [x] ready ([abc](https://example.com))\n\
        - [ ] brandNewMethod\n\n\
        ### WebAppInitData\n\
        - [x] hidden_field\n\n\
        ## Background events\n\n\
        | Event | Payload |\n\
        |-------|---------|\n\
        | `themeChanged` | none |\n";

    const SCRIPT: &str = "WebApp.ready = function () {};\n\
        Object.defineProperty(bottomButton, 'isVisible', { get: function(){ return true; } });\n\
        receiveWebViewEvent('themeChanged');\n\
        function onLocationRequested(eventType) {}\n\
        var Serverless = { call: function () {} };\n";

    #[test]
    fn checklist_items_collect_entries_and_events_and_skip_init_data_section() {
        let items = checklist_items(MARKDOWN).expect("regexes build");
        assert!(items.contains(&"ready".to_string()));
        assert!(items.contains(&"brandNewMethod".to_string()));
        assert!(items.contains(&"themeChanged".to_string()));
        assert!(!items.contains(&"hidden_field".to_string()));
    }

    #[test]
    fn checklist_items_without_entries_yields_nothing() {
        let items = checklist_items("# Title\n\nprose only\n").expect("regexes build");
        assert_eq!(items, Vec::<String>::new());
    }

    #[test]
    fn bridge_names_collects_assignments_properties_strings_and_functions() {
        let names = bridge_names(SCRIPT).expect("regexes build");
        for expected in [
            "ready",
            "isVisible",
            "themeChanged",
            "onLocationRequested",
            "call"
        ] {
            assert!(names.contains(expected), "missing {expected}");
        }
    }

    #[test]
    fn bridge_names_of_empty_script_is_empty() {
        assert!(bridge_names("").expect("regexes build").is_empty());
    }

    #[test]
    fn drift_is_detected_for_names_absent_from_the_bridge() {
        let items = checklist_items(MARKDOWN).expect("regexes build");
        let names = bridge_names(SCRIPT).expect("regexes build");
        let missing: Vec<&str> = items
            .iter()
            .map(String::as_str)
            .filter(|name| !names.contains(*name))
            .collect();
        assert_eq!(missing, ["brandNewMethod"]);
    }

    #[test]
    fn run_reports_every_checklist_entry_missing_from_the_bridge() {
        let dir = scratch_dir("run");
        let bridge = dir.join("bridge.js");
        fs::write(&bridge, "").expect("seed bridge");

        let root = repo_root().expect("repo root");
        let checklist = fs::read_to_string(root.join("WEBAPP_API.md")).expect("checklist");
        let items = checklist_items(&checklist).expect("checklist items");
        let expected: BTreeSet<&str> = items.iter().map(String::as_str).collect();
        assert!(!expected.is_empty());

        let error = run(Some(&bridge)).expect_err("an empty bridge drifts");
        let message = error.to_string();
        assert_eq!(missing_listed(&message), expected);
        let _ = fs::remove_dir_all(&dir);
    }

    fn missing_listed(message: &str) -> BTreeSet<&str> {
        message
            .split_once("bridge: ")
            .map_or_else(BTreeSet::new, |(_, missing)| {
                missing.split(',').map(str::trim).collect()
            })
    }

    #[test]
    fn run_in_passes_when_every_checklist_entry_exists_in_the_bridge() {
        let dir = scratch_dir("run-pass");
        fs::write(dir.join("WEBAPP_API.md"), MARKDOWN).expect("seed checklist");
        let bridge = dir.join("bridge.js");
        fs::write(
            &bridge,
            "WebApp.ready = function () {};\n\
             WebApp.brandNewMethod = function () {};\n\
             receiveWebViewEvent('themeChanged');\n"
        )
        .expect("seed bridge");

        run_in(&dir, Some(&bridge)).expect("every entry exists");
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn read_file_returns_the_contents() {
        let dir = scratch_dir("read");
        let path = dir.join("checklist.md");
        fs::write(&path, "# checklist").expect("seed");
        assert_eq!(read_to_string(&path).expect("read"), "# checklist");
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn read_file_reports_a_missing_file() {
        let dir = scratch_dir("read-missing");
        let error = read_to_string(&dir.join("absent.md")).expect_err("missing");
        assert!(matches!(error, TaskError::Io { action, .. } if action == "read"));
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn build_regex_reports_an_invalid_pattern() {
        assert!(matches!(
            build_regex("*invalid("),
            Err(TaskError::RegexBuild { pattern, .. }) if pattern == "*invalid("
        ));
    }
}
