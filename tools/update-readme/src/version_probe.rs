// SPDX-FileCopyrightText: 2025 RAprogramm <andrey.rozanov.vl@gmail.com>
// SPDX-License-Identifier: MIT

#![allow(
    non_shorthand_field_patterns,
    reason = "derive-generated source access needs renames"
)]

use std::time::Duration;

use masterror::Error;
use regex::Regex;
use reqwest::{blocking::Client, header::ACCEPT};

const CONNECT_TIMEOUT: Duration = Duration::from_secs(5);
const REQUEST_TIMEOUT: Duration = Duration::from_secs(10);

/// Captures the version of the newest entry of the `WebApp` documentation
/// "Recent changes" section.
///
/// Telegram publishes a machine-readable copy of every documentation page at
/// the same URL with a `.md` suffix. That section lists only the releases
/// which changed the Mini App surface, so its newest entry is the latest
/// `WebApp` API version. Reading the Bot API release counter instead would
/// report every backend release, most of which never reach Mini Apps.
const VERSION_PATTERN: &str =
    r"(?s)#+ *Recent changes.*?\*\*Bot API (?P<version>\d+(?:\.\d+)*)\*\*";

#[derive(Debug, Error)]
pub enum VersionDiscoveryError {
    #[error("latest version probe url is empty")]
    EmptyUrl,
    #[error("failed to build HTTP client: {0}")]
    ClientBuild(reqwest::Error),
    #[error("failed to fetch {url}: {error}")]
    Request {
        url:   String,
        #[source]
        error: reqwest::Error
    },
    #[error("failed to read body from {url}: {error}")]
    BodyRead {
        url:   String,
        #[source]
        error: reqwest::Error
    },
    #[error("failed to compile latest version pattern: {0}")]
    Pattern(regex::Error),
    #[error("latest version marker not found in {url}")]
    VersionNotFound { url: String }
}

pub fn discover_latest_version(probe_url: &str) -> Result<String, VersionDiscoveryError> {
    if probe_url.trim().is_empty() {
        return Err(VersionDiscoveryError::EmptyUrl);
    }

    let client = Client::builder()
        .user_agent(format!(
            "{}/{} (+https://github.com/RAprogramm/telegram-webapp-sdk)",
            env!("CARGO_PKG_NAME"),
            env!("CARGO_PKG_VERSION")
        ))
        .connect_timeout(CONNECT_TIMEOUT)
        .timeout(REQUEST_TIMEOUT)
        .build()
        .map_err(VersionDiscoveryError::ClientBuild)?;

    let response = client
        .get(probe_url)
        .header(ACCEPT, "text/markdown, text/plain")
        .send()
        .map_err(|error| VersionDiscoveryError::Request {
            url: probe_url.to_owned(),
            error
        })?
        .error_for_status()
        .map_err(|error| VersionDiscoveryError::Request {
            url: probe_url.to_owned(),
            error
        })?;

    let body = response
        .text()
        .map_err(|error| VersionDiscoveryError::BodyRead {
            url: probe_url.to_owned(),
            error
        })?;

    extract_version(probe_url, &body)
}

fn extract_version(probe_url: &str, body: &str) -> Result<String, VersionDiscoveryError> {
    let regex = Regex::new(VERSION_PATTERN).map_err(VersionDiscoveryError::Pattern)?;
    let captures = regex
        .captures(body)
        .ok_or_else(|| VersionDiscoveryError::VersionNotFound {
            url: probe_url.to_owned()
        })?;
    let version = captures
        .name("version")
        .ok_or_else(|| VersionDiscoveryError::VersionNotFound {
            url: probe_url.to_owned()
        })?
        .as_str()
        .to_owned();

    Ok(version)
}

#[cfg(test)]
mod tests {
    use super::*;

    const PAGE: &str = r"### Recent changes

#### June 11, 2026

**Bot API 10.1**

- Added the field *chat_join_request_query_id* to the class [WebAppInitData](#webappinitdata).

#### April 3, 2026

**Bot API 9.6**

- Added the method *requestChat* to the class [WebApp](#initializing-mini-apps).";

    #[test]
    fn extract_version_reads_the_newest_recent_changes_entry() {
        let result = extract_version("https://example.com", PAGE).expect("version");
        assert_eq!(result, "10.1");
    }

    #[test]
    fn extract_version_supports_versions_with_three_segments() {
        let input = PAGE.replace("Bot API 10.1", "Bot API 10.1.2");
        let result = extract_version("https://example.com", &input).expect("version");
        assert_eq!(result, "10.1.2");
    }

    #[test]
    fn extract_version_ignores_annotations_outside_the_section() {
        let input = format!("Mini Apps require Bot API 8.0+, see Bot API 9.0.\n\n{PAGE}");
        let result = extract_version("https://example.com", &input).expect("version");
        assert_eq!(result, "10.1");
    }

    #[test]
    fn extract_version_tolerates_a_different_heading_depth() {
        let input = PAGE.replacen("### Recent changes", "## Recent changes", 1);
        let result = extract_version("https://example.com", &input).expect("version");
        assert_eq!(result, "10.1");
    }

    #[test]
    fn extract_version_reports_missing_marker() {
        let error = extract_version("https://example.com", "### Recent changes")
            .expect_err("missing version");
        match error {
            VersionDiscoveryError::VersionNotFound {
                url
            } => {
                assert_eq!(url, "https://example.com");
            }
            other => panic!("unexpected error: {other:?}")
        }
    }
}
