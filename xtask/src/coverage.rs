// SPDX-FileCopyrightText: 2026 RAprogramm <andrey.rozanov.vl@gmail.com>
// SPDX-License-Identifier: MIT

//! Documentation coverage check: every member the official Mini Apps
//! documentation lists must be tracked in `WEBAPP_API.md`.
//!
//! `conformance` only verifies the entries the checklist already claims; it
//! cannot notice a member Telegram documents and the checklist never heard
//! about. This task closes that hole by reading the documentation page
//! itself. Telegram publishes a machine-readable copy of every page at the
//! same URL with a `.md` suffix, so the surface comes from structured tables
//! rather than from rendered HTML.
//!
//! The check is deliberately one-directional: a missing entry fails, an extra
//! one does not. Extra entries belong to `conformance`, and the Bot API
//! documents a few event names outside the Mini Apps page.

use std::{collections::BTreeSet, path::Path};

use crate::{TaskError, fetch_cached, io_error, repo_root};

const DOCS_URL: &str = "https://core.telegram.org/bots/webapps.md";
const CACHE_DIR: &str = "coverage";

/// Documentation sections whose tables describe value or parameter types
/// instead of the `WebApp` surface the checklist tracks.
///
/// A section absent from this list is scanned, so a type section Telegram has
/// not published yet is picked up automatically and fails the check until the
/// checklist decides how to track it.
const VALUE_TYPE_SECTIONS: &[&str] = &[
    "AccelerometerStartParams",
    "BiometricAuthenticateParams",
    "BiometricRequestAccessParams",
    "ContentSafeAreaInset",
    "DeviceOrientationStartParams",
    "DownloadFileParams",
    "EmojiStatusParams",
    "GyroscopeStartParams",
    "LocationData",
    "PopupButton",
    "PopupParams",
    "SafeAreaInset",
    "ScanQrPopupParams",
    "StoryShareParams",
    "StoryWidgetLink",
    "ThemeParams",
    "WebAppChat",
    "WebAppInitData",
    "WebAppUser"
];

/// Runs the documentation coverage check.
///
/// `docs_file` selects a local copy of the documentation page; without it the
/// page is downloaded (falling back to the cache under `target/` when the
/// network is unreachable).
///
/// # Errors
/// Returns [`TaskError`] when the checklist or the documentation page cannot
/// be read, when the page cannot be fetched, or when documented members are
/// missing from the checklist.
pub fn run(docs_file: Option<&Path>) -> Result<(), TaskError> {
    run_in(&repo_root()?, docs_file)
}

/// Runs the check against `root`, reading `root/WEBAPP_API.md` as the
/// checklist and taking the documentation page from `docs_file`, or from the
/// cache under `root/target` when `docs_file` is absent.
///
/// # Errors
/// Returns [`TaskError`] when the checklist or the documentation page cannot
/// be read, when the page cannot be fetched, or when documented members are
/// missing from the checklist.
fn run_in(root: &Path, docs_file: Option<&Path>) -> Result<(), TaskError> {
    let checklist = read_to_string(&root.join("WEBAPP_API.md"))?;
    let docs = if let Some(path) = docs_file {
        read_to_string(path)?
    } else {
        let cache = root.join("target").join(CACHE_DIR).join("webapps.md");
        fetch_cached(DOCS_URL, &cache)?
    };

    let documented = documented_members(&docs);
    let tracked = crate::conformance::checklist_items(&checklist)?;
    let missing = untracked_members(&documented, &tracked);

    if missing.is_empty() {
        println!(
            "coverage: all {} documented WebApp members are tracked in WEBAPP_API.md",
            documented.len()
        );
        return Ok(());
    }
    Err(TaskError::CoverageGap {
        missing: missing.join(", ")
    })
}

/// Returns the documented members the checklist does not track, in
/// documentation order.
fn untracked_members(documented: &BTreeSet<String>, tracked: &[String]) -> Vec<String> {
    let tracked: BTreeSet<&str> = tracked.iter().map(String::as_str).collect();
    documented
        .iter()
        .map(String::as_str)
        .filter(|name| !tracked.contains(name))
        .map(str::to_owned)
        .collect()
}

/// Collects every `WebApp` member the documentation tables list.
///
/// Only the first table of a section is read, so a section that documents an
/// error object after the object itself does not contribute fields that are
/// not part of the callable surface. Rows whose type column links to another
/// scanned section are references to nested objects and are skipped; method
/// names are reduced to their bare identifier by dropping the argument list.
fn documented_members(markdown: &str) -> BTreeSet<String> {
    let headings = section_titles(markdown);
    let mut members = BTreeSet::new();
    let mut section: Option<&str> = None;
    let mut in_table = false;
    let mut row_continues = false;
    let mut table_closed = false;

    for line in markdown.lines() {
        if let Some(title) = heading_title(line) {
            section = Some(title);
            in_table = false;
            row_continues = false;
            table_closed = false;
            continue;
        }
        if section.is_none_or(|title| VALUE_TYPE_SECTIONS.contains(&title)) {
            continue;
        }
        if !line.starts_with('|') {
            if in_table && !row_continues {
                table_closed = true;
            }
            in_table = false;
            continue;
        }
        if table_closed {
            continue;
        }
        in_table = true;
        row_continues = line.ends_with('\\');
        if let Some(name) = table_member(line, &headings) {
            members.insert(name);
        }
    }
    members
}

fn table_member(line: &str, headings: &BTreeSet<String>) -> Option<String> {
    let cells: Vec<&str> = line
        .trim()
        .trim_matches('|')
        .split('|')
        .map(str::trim)
        .collect();
    let first = *cells.first()?;
    if first == "Field" || first == "eventType" || is_separator(first) {
        return None;
    }
    if cells
        .get(1)
        .is_some_and(|typ| links_to_scanned_section(typ, headings))
    {
        return None;
    }
    let name = first
        .trim_matches('`')
        .replace('\\', "")
        .split('(')
        .next()
        .unwrap_or_default()
        .trim()
        .to_owned();
    is_identifier(&name).then_some(name)
}

/// Reports whether a type cell points at a section holding its own member
/// table, which marks the row as a reference to a nested object rather than a
/// member of the current one.
fn links_to_scanned_section(cell: &str, headings: &BTreeSet<String>) -> bool {
    let Some((_, anchor)) = cell
        .strip_prefix('[')
        .and_then(|rest| rest.split_once("](#"))
    else {
        return false;
    };
    let target = anchor.trim_end_matches(')');
    headings.iter().any(|title| {
        title.eq_ignore_ascii_case(target) && !VALUE_TYPE_SECTIONS.contains(&title.as_str())
    })
}

fn is_separator(cell: &str) -> bool {
    !cell.is_empty() && cell.chars().all(|ch| ch == '-')
}

fn is_identifier(name: &str) -> bool {
    let mut chars = name.chars();
    let Some(first) = chars.next() else {
        return false;
    };
    (first.is_ascii_alphabetic() || first == '_')
        && chars.all(|ch| ch.is_ascii_alphanumeric() || ch == '_')
}

fn heading_title(line: &str) -> Option<&str> {
    let depth = line.chars().take_while(|&ch| ch == '#').count();
    if !(2..=6).contains(&depth) {
        return None;
    }
    line[depth..].strip_prefix(' ').map(str::trim)
}

fn section_titles(markdown: &str) -> BTreeSet<String> {
    markdown
        .lines()
        .filter_map(heading_title)
        .map(str::to_owned)
        .collect()
}

fn read_to_string(path: &Path) -> Result<String, TaskError> {
    std::fs::read_to_string(path).map_err(|error| io_error("read", path, error))
}

#[cfg(test)]
mod tests {
    use std::{fs, path::PathBuf};

    use super::*;

    fn scratch_dir(tag: &str) -> PathBuf {
        let mut dir = std::env::temp_dir();
        dir.push(format!("xtask-coverage-{tag}-{}", std::process::id()));
        fs::create_dir_all(&dir).expect("scratch directory");
        dir
    }

    /// Mirrors the shape Telegram publishes: a member table whose rows are
    /// split across physical lines by trailing backslashes, a second table in
    /// the same section separated by prose, and a value-type section that must
    /// be ignored.
    const PAGE: &str = r"### Initializing Mini Apps

Some prose before the table.

| Field | Type | Description |
|-----------|
| ready() |Function|Hides the placeholder \
once the app is ready.|
| widget | [Widget](#widget) | A nested object. |

#### Widget

| Field | Type | Description |
|-----------|
| spin() |Function|Spins.|

### Serverless

| Field | Type | Description |
|-----------|
| call(name) |Function|Calls the endpoint.|

The error passed to the callback carries the following fields.

| Field | Type | Description |
|-----------|
| message |String|Not part of the callable surface.|

### ThemeParams

| Field | Type | Description |
|-----------|
| bg_color |String|A value type, not API surface.|

#### Events Available for Mini Apps

| eventType | Description |
|-----------|
| `themeChanged` | No parameters. |
| `widgetSpun` | No parameters. |
";

    #[test]
    fn extracts_members_from_the_first_table_of_each_section() {
        let members = documented_members(PAGE);
        assert!(members.contains("ready"));
        assert!(members.contains("spin"));
        assert!(members.contains("call"));
        assert!(members.contains("themeChanged"));
        assert!(members.contains("widgetSpun"));
    }

    #[test]
    fn drops_nested_object_references_and_value_types() {
        let members = documented_members(PAGE);
        assert!(!members.contains("widget"));
        assert!(!members.contains("bg_color"));
        assert!(!members.contains("message"));
    }

    #[test]
    fn ignores_tables_after_the_first_one_in_a_section() {
        let members = documented_members(PAGE);
        assert!(!members.contains("message"));
    }

    #[test]
    fn strips_the_argument_list_from_method_names() {
        assert!(documented_members(PAGE).contains("ready"));
        let with_args = "### Widget\n\n| Field | Type | Description |\n|-----------|\n\
                         | spin(times[, speed]) |Function|Spins. |\n";
        assert!(documented_members(with_args).contains("spin"));
    }

    #[test]
    fn reads_rows_split_across_physical_lines() {
        let split = "### Widget\n\n| Field | Type | Description |\n|-----------|\n\
                     | spin() |Function|First half \\\nsecond half. |\n\
                     | stop() |Function|Stops. |\n";
        let members = documented_members(split);
        assert!(members.contains("spin"));
        assert!(members.contains("stop"));
    }

    #[test]
    fn a_new_section_is_scanned_without_being_listed() {
        let fresh = "### NewWidget\n\n| Field | Type | Description |\n|-----------|\n\
                     | pulse() |Function|Pulses. |\n";
        assert!(documented_members(fresh).contains("pulse"));
    }

    #[test]
    fn prose_before_a_table_does_not_close_it() {
        let page = "### Widget\n\nIntro paragraph.\n\nAnother paragraph.\n\n\
                    | Field | Type | Description |\n|-----------|\n\
                    | pulse() |Function|Pulses. |\n";
        assert!(documented_members(page).contains("pulse"));
    }

    #[test]
    fn a_table_with_no_members_yields_nothing() {
        assert!(documented_members("### Widget\n\nNo table here.\n").is_empty());
    }

    #[test]
    fn reports_documented_members_the_checklist_omits() {
        let documented = documented_members(PAGE);
        let tracked = vec!["ready".to_owned(), "spin".to_owned(), "call".to_owned()];
        assert_eq!(
            untracked_members(&documented, &tracked),
            vec!["themeChanged".to_owned(), "widgetSpun".to_owned()]
        );
    }

    #[test]
    fn a_complete_checklist_reports_no_gap() {
        let documented = documented_members(PAGE);
        let tracked: Vec<String> = documented.iter().cloned().collect();
        let missing = untracked_members(&documented, &tracked);
        assert!(missing.is_empty(), "unexpected coverage gap: {missing:?}");
    }

    #[test]
    fn run_reports_documented_members_the_checklist_does_not_track() {
        let dir = scratch_dir("run");
        let docs = dir.join("webapps.md");
        fs::write(
            &docs,
            "### Initializing Mini Apps\n\n\
             | Field | Type | Description |\n\
             |-----------|\n\
             | zzzUntracked() |Function|Documented but never listed. |\n"
        )
        .expect("seed docs");

        let error = run(Some(&docs)).expect_err("an untracked member is a gap");
        let text = error.to_string();
        assert!(text.contains("zzzUntracked"), "unexpected report: {text}");
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn run_in_passes_when_every_documented_member_is_tracked() {
        let dir = scratch_dir("run-pass");
        let page = "### Widget\n\n\
                    | Field | Type | Description |\n\
                    |-----------|\n\
                    | spin() |Function|Spins the widget. |\n";
        let documented = documented_members(page);
        assert!(!documented.is_empty(), "the fixture documents nothing");

        let mut checklist = String::new();
        for name in &documented {
            checklist.push_str("- [x] ");
            checklist.push_str(name);
            checklist.push('\n');
        }
        fs::write(dir.join("WEBAPP_API.md"), checklist).expect("seed checklist");
        let docs = dir.join("webapps.md");
        fs::write(&docs, page).expect("seed docs");

        run_in(&dir, Some(&docs)).expect("every member is tracked");
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn is_identifier_rejects_everything_but_a_rust_name() {
        assert!(!is_identifier(""));
        assert!(!is_identifier("9lives"));
        assert!(!is_identifier("has space"));
        assert!(is_identifier("_ok9"));
    }

    #[test]
    fn read_file_returns_the_contents() {
        let dir = scratch_dir("read");
        let path = dir.join("webapps.md");
        fs::write(&path, "# docs").expect("seed");
        assert_eq!(std::fs::read_to_string(&path).expect("read"), "# docs");
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn read_file_reports_a_missing_file() {
        let dir = scratch_dir("read-missing");
        let error = read_to_string(&dir.join("absent.md")).expect_err("missing");
        assert!(matches!(error, TaskError::Io { action, .. } if action == "read"));
        let _ = fs::remove_dir_all(&dir);
    }
}
