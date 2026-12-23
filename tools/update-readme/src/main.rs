// SPDX-FileCopyrightText: 2025 RAprogramm <andrey.rozanov.vl@gmail.com>
// SPDX-License-Identifier: MIT

#![allow(
    non_shorthand_field_patterns,
    reason = "derive-generated source access needs renames"
)]

mod version_probe;

use std::{
    env, fmt, fs,
    path::{Path, PathBuf}
};

use masterror::Error;
use percent_encoding::{AsciiSet, NON_ALPHANUMERIC, utf8_percent_encode};
use regex::Regex;
use serde::{
    Deserialize, Deserializer,
    de::{self, Error as _, MapAccess, Visitor}
};
use version_probe::discover_latest_version;

const BADGES_START: &str = "<!-- webapp_api_badges:start -->";
const BADGES_END: &str = "<!-- webapp_api_badges:end -->";
const SUMMARY_START: &str = "<!-- webapp_api_summary:start -->";
const SUMMARY_END: &str = "<!-- webapp_api_summary:end -->";
const MSRV_START: &str = "<!-- msrv_badge:start -->";
const MSRV_END: &str = "<!-- msrv_badge:end -->";

/// Docs outside `README.md` that pin the crate version in install examples;
/// their `telegram-webapp-sdk = "…"` lines are rewritten from `Cargo.toml`.
const VERSION_SYNCED_DOCS: &[&str] = &[
    "skills/telegram-miniapp-rust/SKILL.md",
    "skills/telegram-miniapp-rust/scripts/scaffold.sh"
];
const DEFAULT_SOURCE_URL: &str = "https://core.telegram.org/bots/webapps";

/// Probed for the latest `WebApp` API version: the machine-readable copy of
/// the Mini Apps documentation, whose "Recent changes" section lists every
/// release that changed the Mini App surface. The Bot API release counter is
/// deliberately not used — it advances on backend changes that never reach
/// Mini Apps.
const DEFAULT_VERSION_PROBE_URL: &str = "https://core.telegram.org/bots/webapps.md";
const BADGE_LINK_LABEL: &str = "Telegram WebApp API";

const BADGE_ENCODE_SET: &AsciiSet = &NON_ALPHANUMERIC.remove(b'-').remove(b'_').remove(b'.');

#[derive(Debug, Error)]
enum ReadmeUpdateError {
    #[error("WEBAPP_API.md comment with [webapp_api_status] not found")]
    MetadataCommentMissing,
    #[error("failed to parse webapp_api_status comment: {0}")]
    MetadataParse(toml::de::Error),
    #[error("environment variable CARGO_MANIFEST_DIR not set: {0}")]
    ManifestDir(env::VarError),
    #[error("could not locate the workspace root (Cargo.toml with [workspace])")]
    WorkspaceRootMissing,
    #[error("failed to read file {path}: {error}")]
    ReadFile {
        path:  String,
        #[source]
        error: std::io::Error
    },
    #[error("commit {commit} declared in metadata not found in WEBAPP_API.md")]
    CommitNotReferenced { commit: String },
    #[error("README.md marker {marker} not found")]
    MarkerMissing { marker: String },
    #[error("failed to parse repository url from Cargo.toml: {0}")]
    RepositoryParse(toml::de::Error),
    #[error("repository field missing in Cargo.toml")]
    RepositoryMissing,
    #[error("rust-version field missing in Cargo.toml")]
    RustVersionMissing,
    #[error("version field missing in Cargo.toml")]
    PackageVersionMissing,
    #[error("{field} inherits from workspace, but [workspace.package] is missing")]
    InheritanceSourceMissing { field: String },
    #[error("{field} inherits from workspace, but [workspace.package].{field} is missing")]
    InheritanceValueMissing { field: String },
    #[error("failed to write README.md: {0}")]
    WriteReadme(std::io::Error),
    #[error("failed to write file {path}: {error}")]
    WriteFile {
        path:  String,
        #[source]
        error: std::io::Error
    }
}

#[derive(Debug, Deserialize)]
struct WebAppApiStatusTable {
    #[serde(rename = "webapp_api_status")]
    status: WebAppApiStatusRaw
}

#[derive(Debug, Deserialize)]
struct WebAppApiStatusRaw {
    latest_version:           String,
    covered_version:          String,
    coverage_commit:          String,
    #[serde(default)]
    coverage_date:            Option<String>,
    #[serde(default)]
    source_url:               Option<String>,
    #[serde(default)]
    coverage_commit_url:      Option<String>,
    #[serde(default)]
    latest_version_probe_url: Option<String>
}

#[derive(Debug)]
struct WebAppApiStatus {
    latest_version:           String,
    covered_version:          String,
    coverage_commit:          String,
    coverage_date:            Option<String>,
    source_url:               String,
    coverage_commit_url:      Option<String>,
    latest_version_probe_url: String
}

/// A `[package]` field that may hold a literal value or inherit it from the
/// workspace through `field.workspace = true`.
///
/// Cargo lets inheritable manifest keys (`version`, `rust-version`, ...) be
/// written either as a plain string or as a `{ workspace = true }` table. This
/// type deserializes both shapes so inherited values can be resolved from
/// `[workspace.package]`.
///
/// ```text
/// rust-version = "1.99"          // Inheritable::Value("1.99")
/// rust-version.workspace = true  // Inheritable::Workspace
/// ```
#[derive(Debug, Clone, PartialEq, Eq)]
enum Inheritable {
    /// A literal value written directly in `[package]`.
    Value(String),
    /// A `{ workspace = true }` marker delegating to `[workspace.package]`.
    Workspace
}

impl<'de> Deserialize<'de> for Inheritable {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: Deserializer<'de>
    {
        deserializer.deserialize_any(InheritableVisitor)
    }
}

/// Accepts either a string (a literal value) or a `{ workspace = true }` table
/// (inheritance), rejecting any other shape.
struct InheritableVisitor;

impl<'de> Visitor<'de> for InheritableVisitor {
    type Value = Inheritable;

    fn expecting(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str("a version string or a table with `workspace = true`")
    }

    fn visit_str<E>(self, value: &str) -> Result<Self::Value, E>
    where
        E: de::Error
    {
        Ok(Inheritable::Value(value.to_owned()))
    }

    fn visit_map<A>(self, mut map: A) -> Result<Self::Value, A::Error>
    where
        A: MapAccess<'de>
    {
        let mut inherited = None;
        while let Some(key) = map.next_key::<String>()? {
            if key == "workspace" {
                inherited = Some(map.next_value::<bool>()?);
            } else {
                let _ = map.next_value::<de::IgnoredAny>()?;
            }
        }
        match inherited {
            Some(true) => Ok(Inheritable::Workspace),
            Some(false) => Err(A::Error::custom(
                "inheritable field sets `workspace = false`, expected `true`"
            )),
            None => Err(A::Error::missing_field("workspace"))
        }
    }
}

#[derive(Debug, Deserialize)]
struct CargoPackage {
    version:      Option<Inheritable>,
    repository:   Option<String>,
    #[serde(rename = "rust-version")]
    rust_version: Option<Inheritable>
}

#[derive(Debug, Deserialize)]
struct CargoWorkspacePackage {
    version:      Option<String>,
    #[serde(rename = "rust-version")]
    rust_version: Option<String>
}

#[derive(Debug, Deserialize)]
struct CargoWorkspace {
    #[serde(rename = "package")]
    package: Option<CargoWorkspacePackage>
}

#[derive(Debug, Deserialize)]
struct CargoToml {
    package:   CargoPackage,
    workspace: Option<CargoWorkspace>
}

fn main() -> Result<(), ReadmeUpdateError> {
    run()
}

fn run() -> Result<(), ReadmeUpdateError> {
    let manifest_dir = env::var("CARGO_MANIFEST_DIR").map_err(ReadmeUpdateError::ManifestDir)?;
    let root =
        workspace_root(Path::new(&manifest_dir)).ok_or(ReadmeUpdateError::WorkspaceRootMissing)?;

    let webapp_api_path = root.join("WEBAPP_API.md");
    let readme_path = root.join("README.md");
    let cargo_toml_path = root.join("Cargo.toml");

    let webapp_api_content =
        fs::read_to_string(&webapp_api_path).map_err(|error| ReadmeUpdateError::ReadFile {
            path: webapp_api_path.display().to_string(),
            error
        })?;
    let readme_content =
        fs::read_to_string(&readme_path).map_err(|error| ReadmeUpdateError::ReadFile {
            path: readme_path.display().to_string(),
            error
        })?;
    let cargo_toml_content =
        fs::read_to_string(&cargo_toml_path).map_err(|error| ReadmeUpdateError::ReadFile {
            path: cargo_toml_path.display().to_string(),
            error
        })?;

    let mut status = parse_status(&webapp_api_content)?;
    status.latest_version = resolve_latest_version(
        &status.latest_version,
        discover_latest_version(status.latest_version_probe_url.as_str())
    );
    let cargo = parse_cargo_toml(&cargo_toml_content)?;
    let repository = cargo
        .package
        .repository
        .ok_or(ReadmeUpdateError::RepositoryMissing)?;
    let workspace_package = cargo
        .workspace
        .as_ref()
        .and_then(|workspace| workspace.package.as_ref());
    let rust_version = resolve_inheritable(
        "rust-version",
        cargo.package.rust_version,
        workspace_package,
        |package| package.rust_version.clone()
    )?
    .ok_or(ReadmeUpdateError::RustVersionMissing)?;
    let package_version = resolve_inheritable(
        "version",
        cargo.package.version,
        workspace_package,
        |package| package.version.clone()
    )?
    .ok_or(ReadmeUpdateError::PackageVersionMissing)?;

    let updated = assemble_readme(
        &readme_content,
        &status,
        &repository,
        &rust_version,
        &package_version
    )?;

    if updated != readme_content {
        fs::write(&readme_path, updated).map_err(ReadmeUpdateError::WriteReadme)?;
    }

    let dependency_version = major_minor(&package_version);
    for relative in VERSION_SYNCED_DOCS {
        let path = root.join(relative);
        let content = fs::read_to_string(&path).map_err(|error| ReadmeUpdateError::ReadFile {
            path: path.display().to_string(),
            error
        })?;
        let synced = rewrite_crate_version(&content, &dependency_version);
        if synced != content {
            fs::write(&path, synced).map_err(|error| ReadmeUpdateError::WriteFile {
                path: path.display().to_string(),
                error
            })?;
        }
    }

    Ok(())
}

/// Walks up from `start` until it finds a `Cargo.toml` declaring `[workspace]`,
/// returning that directory. Lets the tool locate the repository root
/// regardless of which workspace member it is invoked from.
fn workspace_root(start: &Path) -> Option<PathBuf> {
    let mut current = Some(start);
    while let Some(dir) = current {
        let manifest = dir.join("Cargo.toml");
        if let Ok(content) = fs::read_to_string(&manifest)
            && content.contains("[workspace]")
        {
            return Some(dir.to_path_buf());
        }
        current = dir.parent();
    }
    None
}

/// Picks the `WebApp` API version to advertise: the probed value when it
/// differs from the declared one, otherwise the declared value. A failed probe
/// (e.g. no network) is non-fatal and falls back to the declared version.
fn resolve_latest_version<E: std::fmt::Display>(
    declared: &str,
    probed: Result<String, E>
) -> String {
    match probed {
        Ok(latest) => {
            if latest == declared {
                declared.to_owned()
            } else {
                eprintln!(
                    "WEBAPP_API.md declares latest version {declared} but source reports {latest}. Using source version."
                );
                latest
            }
        }
        Err(error) => {
            eprintln!(
                "Could not probe latest WebApp version ({error}); using declared version {declared} from WEBAPP_API.md."
            );
            declared.to_owned()
        }
    }
}

/// Applies every managed section (MSRV badge, `WebApp` API badges, coverage
/// summary) and rewrites the crate version in dependency examples, returning
/// the updated README contents.
fn assemble_readme(
    readme_content: &str,
    status: &WebAppApiStatus,
    repository: &str,
    rust_version: &str,
    package_version: &str
) -> Result<String, ReadmeUpdateError> {
    let commit_url = status.coverage_commit_url.clone().unwrap_or_else(|| {
        format!(
            "{}/commit/{}",
            repository.trim_end_matches('/'),
            status.coverage_commit
        )
    });

    let badges_block = render_badges(status, &commit_url);
    let summary_block = render_summary(status, &commit_url);
    let msrv_block = render_msrv_badge(rust_version);
    let dependency_version = major_minor(package_version);

    let with_msrv = replace_section(readme_content, MSRV_START, MSRV_END, &msrv_block)?;
    let with_badges = replace_section(&with_msrv, BADGES_START, BADGES_END, &badges_block)?;
    let with_summary = replace_section(&with_badges, SUMMARY_START, SUMMARY_END, &summary_block)?;
    Ok(rewrite_crate_version(&with_summary, &dependency_version))
}

fn parse_status(content: &str) -> Result<WebAppApiStatus, ReadmeUpdateError> {
    let mut search = content;
    while let Some(start) = search.find("<!--") {
        let after_start = &search[start + 4..];
        if let Some(end_offset) = after_start.find("-->") {
            let comment = &after_start[..end_offset];
            if comment.contains("[webapp_api_status]") {
                let trimmed = comment.trim();
                let table: WebAppApiStatusTable =
                    toml::from_str(trimmed).map_err(ReadmeUpdateError::MetadataParse)?;
                let status_raw = table.status;
                if !content.contains(&status_raw.coverage_commit) {
                    return Err(ReadmeUpdateError::CommitNotReferenced {
                        commit: status_raw.coverage_commit
                    });
                }
                return Ok(WebAppApiStatus {
                    latest_version:           status_raw.latest_version,
                    covered_version:          status_raw.covered_version,
                    coverage_commit:          status_raw.coverage_commit,
                    coverage_date:            status_raw.coverage_date,
                    source_url:               status_raw
                        .source_url
                        .unwrap_or_else(|| DEFAULT_SOURCE_URL.to_owned()),
                    coverage_commit_url:      status_raw.coverage_commit_url,
                    latest_version_probe_url: status_raw
                        .latest_version_probe_url
                        .unwrap_or_else(|| DEFAULT_VERSION_PROBE_URL.to_owned())
                });
            }
            search = &after_start[end_offset + 3..];
        } else {
            break;
        }
    }

    Err(ReadmeUpdateError::MetadataCommentMissing)
}

fn parse_cargo_toml(cargo_toml: &str) -> Result<CargoToml, ReadmeUpdateError> {
    toml::from_str(cargo_toml).map_err(ReadmeUpdateError::RepositoryParse)
}

/// Resolves an inheritable `[package]` field to its concrete string value.
///
/// A literal value is returned unchanged. A `workspace = true` marker is looked
/// up in `[workspace.package]` through `select`; a missing workspace section or
/// a missing key there yields a descriptive error rather than a panic. A field
/// absent from `[package]` resolves to `None`, preserving the previous optional
/// behaviour.
///
/// `field` is the manifest key name, used only to build error messages.
fn resolve_inheritable(
    field: &str,
    value: Option<Inheritable>,
    workspace: Option<&CargoWorkspacePackage>,
    select: impl FnOnce(&CargoWorkspacePackage) -> Option<String>
) -> Result<Option<String>, ReadmeUpdateError> {
    match value {
        None => Ok(None),
        Some(Inheritable::Value(text)) => Ok(Some(text)),
        Some(Inheritable::Workspace) => {
            let package =
                workspace.ok_or_else(|| ReadmeUpdateError::InheritanceSourceMissing {
                    field: field.to_owned()
                })?;
            select(package)
                .map(Some)
                .ok_or_else(|| ReadmeUpdateError::InheritanceValueMissing {
                    field: field.to_owned()
                })
        }
    }
}

fn render_badges(status: &WebAppApiStatus, commit_url: &str) -> String {
    let latest_encoded = encode_badge_component(&status.latest_version);
    let badge_label = encode_badge_component(BADGE_LINK_LABEL);
    let coverage_label = encode_badge_component("Coverage");
    let commit_short: String = status.coverage_commit.chars().take(7).collect();
    let is_up_to_date = status.covered_version == status.latest_version;
    let status_text = if is_up_to_date {
        format!("up to date ({commit_short})")
    } else {
        format!("update needed ({commit_short})")
    };
    let coverage_message = encode_badge_component(&status_text);
    let coverage_colour = if is_up_to_date {
        "brightgreen"
    } else {
        "orange"
    };

    format!(
        "[![{alt_label}](https://img.shields.io/badge/{badge_label}-{latest_encoded}-blue)]({source})
[![Coverage](https://img.shields.io/badge/{coverage_label}-{coverage_message}-{coverage_colour})]({commit_url})
",
        alt_label = BADGE_LINK_LABEL,
        badge_label = badge_label,
        latest_encoded = latest_encoded,
        source = status.source_url,
        coverage_label = coverage_label,
        coverage_message = coverage_message,
        coverage_colour = coverage_colour,
        commit_url = commit_url
    )
}

fn render_msrv_badge(rust_version: &str) -> String {
    let version_encoded = encode_badge_component(rust_version);
    format!("![MSRV](https://img.shields.io/badge/MSRV-{version_encoded}-blue)\n")
}

/// Reduces a full semantic version to its `major.minor` prefix used in README
/// dependency examples. Versions with fewer than two components are returned
/// unchanged.
fn major_minor(version: &str) -> String {
    let mut parts = version.split('.');
    match (parts.next(), parts.next()) {
        (Some(major), Some(minor)) => format!("{major}.{minor}"),
        _ => version.to_owned()
    }
}

/// Rewrites every `telegram-webapp-sdk = "…"` / `telegram-webapp-sdk = {
/// version = "…" … }` dependency example in the README to the given
/// `major.minor` version, keeping Cargo.toml the single source of truth for the
/// version.
fn rewrite_crate_version(readme: &str, dependency_version: &str) -> String {
    let pattern = Regex::new(r#"(telegram-webapp-sdk = (?:\{\s*version\s*=\s*)?")[0-9][0-9.]*"#)
        .expect("crate version regex is valid");
    pattern
        .replace_all(readme, |caps: &regex::Captures<'_>| {
            format!("{}{}", &caps[1], dependency_version)
        })
        .into_owned()
}

fn render_summary(status: &WebAppApiStatus, commit_url: &str) -> String {
    let commit_short: String = status.coverage_commit.chars().take(7).collect();
    let relation = if status.covered_version == status.latest_version {
        format!(
            "matches the latest Telegram `WebApp` API release `{}`",
            status.latest_version
        )
    } else {
        format!(
            "lags behind the latest Telegram `WebApp` API release `{}`",
            status.latest_version
        )
    };
    let date_suffix = status
        .coverage_date
        .as_deref()
        .map_or_default(|date| format!(" (recorded on {date})"));

    format!(
        "**`WebApp` API coverage:** version `{covered}` {relation}. Synced in commit [{commit_short}]({commit_url}){date_suffix}.
",
        covered = status.covered_version,
        relation = relation,
        commit_short = commit_short,
        commit_url = commit_url,
        date_suffix = date_suffix
    )
}

fn replace_section(
    content: &str,
    start_marker: &str,
    end_marker: &str,
    replacement: &str
) -> Result<String, ReadmeUpdateError> {
    let start = content
        .find(start_marker)
        .ok_or_else(|| ReadmeUpdateError::MarkerMissing {
            marker: start_marker.to_owned()
        })?;
    let after_start = start + start_marker.len();
    let tail = &content[after_start..];
    let end_offset = tail
        .find(end_marker)
        .ok_or_else(|| ReadmeUpdateError::MarkerMissing {
            marker: end_marker.to_owned()
        })?;
    let end = after_start + end_offset;

    let mut output = String::with_capacity(content.len() + replacement.len());
    output.push_str(&content[..after_start]);
    output.push('\n');
    let trimmed = replacement.trim_matches('\n');
    if !trimmed.is_empty() {
        output.push_str(trimmed);
        output.push('\n');
    }
    output.push_str(&content[end..]);
    Ok(output)
}

fn encode_badge_component(value: &str) -> String {
    utf8_percent_encode(value, BADGE_ENCODE_SET).to_string()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parse_status_extracts_metadata() {
        let markdown = "<!--
[webapp_api_status]
latest_version = \"7.10\"
covered_version = \"7.10\"
coverage_commit = \"7a2555c\"
coverage_date = \"2025-09-11\"
source_url = \"https://example.com\"
-->
other content 7a2555c";
        let status = parse_status(markdown).expect("status");
        assert_eq!(status.latest_version, "7.10");
        assert_eq!(status.covered_version, "7.10");
        assert_eq!(status.coverage_commit, "7a2555c");
        assert_eq!(status.coverage_date.as_deref(), Some("2025-09-11"));
        assert_eq!(status.source_url, "https://example.com");
        assert_eq!(status.latest_version_probe_url, DEFAULT_VERSION_PROBE_URL);
    }

    #[test]
    fn parse_status_reads_custom_probe_url() {
        let markdown = "<!--
[webapp_api_status]
latest_version = \"7.10\"
covered_version = \"7.10\"
coverage_commit = \"7a2555c\"
latest_version_probe_url = \"https://example.com/version.txt\"
-->
7a2555c";
        let status = parse_status(markdown).expect("status");
        assert_eq!(
            status.latest_version_probe_url,
            "https://example.com/version.txt"
        );
    }

    #[test]
    fn replace_section_substitutes_between_markers() {
        let original = "start<!-- webapp_api_badges:start --><!-- webapp_api_badges:end -->end";
        let updated = replace_section(
            original,
            "<!-- webapp_api_badges:start -->",
            "<!-- webapp_api_badges:end -->",
            "line"
        )
        .expect("replace");
        assert_eq!(
            updated,
            "start<!-- webapp_api_badges:start -->
line
<!-- webapp_api_badges:end -->end"
        );
    }

    #[test]
    fn render_badges_encodes_values() {
        let status = WebAppApiStatus {
            latest_version:           "7.10".to_owned(),
            covered_version:          "7.10".to_owned(),
            coverage_commit:          "abcdef123456".to_owned(),
            coverage_date:            None,
            source_url:               "https://example.com".to_owned(),
            coverage_commit_url:      None,
            latest_version_probe_url: DEFAULT_VERSION_PROBE_URL.to_owned()
        };
        let badges = render_badges(&status, "https://repo/commit/abcdef1");
        assert!(badges.contains("abcdef1"));
        assert!(badges.contains("7.10"));
    }

    #[test]
    fn parse_cargo_toml_extracts_fields() {
        let toml = r#"
[package]
name = "test"
version = "1.0.0"
rust-version = "1.91"
repository = "https://github.com/test/test"
"#;
        let cargo = parse_cargo_toml(toml).expect("parse");
        assert_eq!(
            cargo.package.rust_version.as_ref(),
            Some(&Inheritable::Value("1.91".to_owned()))
        );
        assert_eq!(
            cargo.package.repository.as_deref(),
            Some("https://github.com/test/test")
        );
    }

    #[test]
    fn parse_cargo_toml_handles_missing_optional_fields() {
        let toml = r#"
[package]
name = "test"
version = "1.0.0"
"#;
        let cargo = parse_cargo_toml(toml).expect("parse");
        assert!(cargo.package.rust_version.is_none());
        assert!(cargo.package.repository.is_none());
    }

    fn resolve_rust_version(cargo_toml: &str) -> Result<Option<String>, ReadmeUpdateError> {
        let cargo = parse_cargo_toml(cargo_toml)?;
        let workspace = cargo
            .workspace
            .as_ref()
            .and_then(|workspace| workspace.package.as_ref());
        resolve_inheritable(
            "rust-version",
            cargo.package.rust_version,
            workspace,
            |package| package.rust_version.clone()
        )
    }

    #[test]
    fn resolve_rust_version_keeps_plain_string() {
        let toml = r#"
[package]
name = "test"
version = "0.12.0"
rust-version = "1.91"
repository = "https://github.com/test/test"
"#;
        let resolved = resolve_rust_version(toml).expect("resolve");
        assert_eq!(resolved.as_deref(), Some("1.91"));
    }

    #[test]
    fn resolve_rust_version_reads_workspace_package() {
        let toml = r#"
[package]
name = "test"
version = "0.12.0"
rust-version.workspace = true
repository = "https://github.com/test/test"

[workspace.package]
rust-version = "1.99"
"#;
        let resolved = resolve_rust_version(toml).expect("resolve");
        assert_eq!(resolved.as_deref(), Some("1.99"));
    }

    #[test]
    fn resolve_rust_version_missing_workspace_section_errors() {
        let toml = r#"
[package]
name = "test"
version = "0.12.0"
rust-version.workspace = true
repository = "https://github.com/test/test"
"#;
        let error = resolve_rust_version(toml).expect_err("missing workspace section");
        assert!(matches!(
            error,
            ReadmeUpdateError::InheritanceSourceMissing { .. }
        ));
    }

    #[test]
    fn resolve_rust_version_missing_workspace_key_errors() {
        let toml = r#"
[package]
name = "test"
version = "0.12.0"
rust-version.workspace = true
repository = "https://github.com/test/test"

[workspace.package]
version = "1.0.0"
"#;
        let error = resolve_rust_version(toml).expect_err("missing workspace key");
        assert!(matches!(
            error,
            ReadmeUpdateError::InheritanceValueMissing { .. }
        ));
    }

    #[test]
    fn resolve_rust_version_absent_field_is_none() {
        let toml = r#"
[package]
name = "test"
version = "0.12.0"
repository = "https://github.com/test/test"
"#;
        let resolved = resolve_rust_version(toml).expect("resolve");
        assert!(resolved.is_none());
    }

    #[test]
    fn resolve_inheritable_rejects_workspace_false() {
        let toml = r#"
[package]
name = "test"
version = "0.12.0"
rust-version.workspace = false
repository = "https://github.com/test/test"
"#;
        let error = parse_cargo_toml(toml).expect_err("workspace = false is invalid");
        let message = error.to_string();
        assert!(
            message.contains("invalid type") || message.contains("workspace"),
            "unexpected error: {message}"
        );
    }

    #[test]
    fn workspace_root_finds_marker_ancestor() {
        let base = std::env::temp_dir().join(format!("update-readme-ws-{}", std::process::id()));
        let nested = base.join("tools/update-readme/src");
        fs::create_dir_all(&nested).expect("create dirs");
        fs::write(base.join("Cargo.toml"), "[workspace]\nmembers = []\n").expect("ws manifest");
        let found = workspace_root(&nested).expect("root");
        assert_eq!(found, base);
        fs::remove_dir_all(&base).ok();
    }

    #[test]
    fn resolve_latest_version_prefers_differing_probe() {
        let resolved = resolve_latest_version::<std::io::Error>("9.6", Ok("9.7".to_owned()));
        assert_eq!(resolved, "9.7");
    }

    #[test]
    fn resolve_latest_version_keeps_declared_when_equal() {
        let resolved = resolve_latest_version::<std::io::Error>("9.6", Ok("9.6".to_owned()));
        assert_eq!(resolved, "9.6");
    }

    #[test]
    fn resolve_latest_version_falls_back_on_error() {
        let resolved: String =
            resolve_latest_version("9.6", Err(std::io::Error::other("offline")));
        assert_eq!(resolved, "9.6");
    }

    #[test]
    fn assemble_readme_applies_all_sections() {
        let status = WebAppApiStatus {
            latest_version:           "9.6".to_owned(),
            covered_version:          "9.6".to_owned(),
            coverage_commit:          "abc1234567".to_owned(),
            coverage_date:            None,
            source_url:               "https://example.com".to_owned(),
            coverage_commit_url:      None,
            latest_version_probe_url: DEFAULT_VERSION_PROBE_URL.to_owned()
        };
        let readme = "<!-- msrv_badge:start -->
old
<!-- msrv_badge:end -->
<!-- webapp_api_badges:start -->
old
<!-- webapp_api_badges:end -->
<!-- webapp_api_summary:start -->
old
<!-- webapp_api_summary:end -->
telegram-webapp-sdk = \"0.9\"
";
        let updated = assemble_readme(readme, &status, "https://github.com/o/r", "1.96", "0.11.0")
            .expect("assemble");
        assert!(updated.contains("MSRV-1.96"));
        assert!(updated.contains("9.6"));
        assert!(updated.contains("abc1234"));
        assert!(updated.contains("telegram-webapp-sdk = \"0.11\""));
    }

    #[test]
    fn major_minor_reduces_full_version() {
        assert_eq!(major_minor("0.11.0"), "0.11");
        assert_eq!(major_minor("1.2.3"), "1.2");
        assert_eq!(major_minor("0.9"), "0.9");
        assert_eq!(major_minor("2"), "2");
    }

    #[test]
    fn rewrite_crate_version_updates_both_forms() {
        let readme = r#"
telegram-webapp-sdk = "0.9"
telegram-webapp-sdk = { version = "0.9", features = ["macros"] }
See https://docs.rs/telegram-webapp-sdk for details.
"#;
        let updated = rewrite_crate_version(readme, "0.11");
        assert!(updated.contains(r#"telegram-webapp-sdk = "0.11""#));
        assert!(
            updated
                .contains(r#"telegram-webapp-sdk = { version = "0.11", features = ["macros"] }"#)
        );
        assert!(updated.contains("https://docs.rs/telegram-webapp-sdk for details."));
    }

    #[test]
    fn version_synced_docs_exist_in_the_repository() {
        let manifest_dir = std::env::var("CARGO_MANIFEST_DIR").unwrap();
        let root = workspace_root(Path::new(&manifest_dir)).unwrap();
        for relative in VERSION_SYNCED_DOCS {
            assert!(root.join(relative).is_file(), "missing {relative}");
        }
    }

    #[test]
    fn render_msrv_badge_formats_correctly() {
        let badge = render_msrv_badge("1.91");
        assert!(badge.contains("MSRV"));
        assert!(badge.contains("1.91"));
        assert!(badge.contains("img.shields.io"));
    }

    #[test]
    fn render_msrv_badge_encodes_special_chars() {
        let badge = render_msrv_badge("1.91.0");
        assert!(badge.contains("1.91.0"));
    }

    #[test]
    fn render_summary_up_to_date() {
        let status = WebAppApiStatus {
            latest_version:           "9.0".to_owned(),
            covered_version:          "9.0".to_owned(),
            coverage_commit:          "abc1234567".to_owned(),
            coverage_date:            Some("2025-01-01".to_owned()),
            source_url:               "https://example.com".to_owned(),
            coverage_commit_url:      None,
            latest_version_probe_url: DEFAULT_VERSION_PROBE_URL.to_owned()
        };
        let summary = render_summary(&status, "https://repo/commit/abc1234");
        assert!(summary.contains("matches the latest"));
        assert!(summary.contains("9.0"));
        assert!(summary.contains("abc1234"));
        assert!(summary.contains("recorded on 2025-01-01"));
    }

    #[test]
    fn render_summary_lags_behind() {
        let status = WebAppApiStatus {
            latest_version:           "9.1".to_owned(),
            covered_version:          "9.0".to_owned(),
            coverage_commit:          "def5678901".to_owned(),
            coverage_date:            None,
            source_url:               "https://example.com".to_owned(),
            coverage_commit_url:      None,
            latest_version_probe_url: DEFAULT_VERSION_PROBE_URL.to_owned()
        };
        let summary = render_summary(&status, "https://repo/commit/def5678");
        assert!(summary.contains("lags behind"));
        assert!(summary.contains("9.1"));
        assert!(!summary.contains("recorded on"));
    }

    #[test]
    fn render_badges_update_needed() {
        let status = WebAppApiStatus {
            latest_version:           "9.1".to_owned(),
            covered_version:          "9.0".to_owned(),
            coverage_commit:          "xyz9876543".to_owned(),
            coverage_date:            None,
            source_url:               "https://example.com".to_owned(),
            coverage_commit_url:      None,
            latest_version_probe_url: DEFAULT_VERSION_PROBE_URL.to_owned()
        };
        let badges = render_badges(&status, "https://repo/commit/xyz9876");
        assert!(badges.contains("update%20needed"));
        assert!(badges.contains("orange"));
    }

    #[test]
    fn replace_section_missing_start_marker() {
        let result = replace_section("no markers here", "<!-- start -->", "<!-- end -->", "test");
        assert!(result.is_err());
    }

    #[test]
    fn replace_section_missing_end_marker() {
        let result = replace_section(
            "<!-- start -->no end",
            "<!-- start -->",
            "<!-- end -->",
            "test"
        );
        assert!(result.is_err());
    }
}
