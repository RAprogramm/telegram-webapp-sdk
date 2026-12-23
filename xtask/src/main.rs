// SPDX-FileCopyrightText: 2026 RAprogramm <andrey.rozanov.vl@gmail.com>
// SPDX-License-Identifier: MIT

//! Development task runner for the telegram-webapp-sdk workspace.
//!
//! Repository maintenance tasks that used to live in throwaway scripts live
//! here instead, so they are compiled, linted, and versioned together with
//! the SDK.
//!
//! Usage:
//!
//! ```text
//! cargo run -p xtask -- check-all
//! cargo run -p xtask -- site [--out DIR]
//! cargo run -p xtask -- help
//! ```

use std::{
    env,
    ffi::OsString,
    fs,
    path::{Path, PathBuf},
    time::Duration
};

use masterror::Error;
use reqwest::blocking::Client;

const CONNECT_TIMEOUT: Duration = Duration::from_secs(5);
const REQUEST_TIMEOUT: Duration = Duration::from_secs(15);

mod check_all;
mod conformance;
mod coverage;
mod docs_check;
mod site;

/// Errors surfaced by the development tasks.
#[derive(Debug, Error)]
pub enum TaskError {
    #[error("unknown command `{command}`; expected one of: check-all, conformance, site, help")]
    UnknownCommand { command: String },
    #[error("unknown option `{option}`")]
    UnknownOption { option: String },
    #[error("missing value for option `{option}`")]
    MissingOptionValue { option: String },
    #[error("environment variable CARGO_MANIFEST_DIR not set: {0}")]
    ManifestDir(env::VarError),
    #[error("could not locate the workspace root above the xtask package")]
    WorkspaceRootMissing,
    #[error("failed to spawn `{command}`: {error}")]
    Spawn {
        command: String,
        #[source]
        error:   std::io::Error
    },
    #[error("failed to {action} `{path}`: {error}")]
    Io {
        action: String,
        path:   String,
        #[source]
        error:  std::io::Error
    },
    #[error("failed to percent-decode `{value}`: {error}")]
    SlugDecode {
        value: String,
        error: std::str::Utf8Error
    },
    #[error("failed to build regex `{pattern}`: {error}")]
    RegexBuild {
        pattern: String,
        error:   regex::Error
    },
    #[error("languages missing from wiki/_Sidebar.md: {missing}")]
    LanguagesMissing { missing: String },
    #[error("failed to create a temporary working directory: {0}")]
    TempDir(std::io::Error),
    #[error("failed to spawn `mdbook` (install it with `cargo install mdbook`): {error}")]
    MdbookSpawn {
        #[source]
        error: std::io::Error
    },
    #[error("`mdbook build` for language `{lang}` exited with {status}")]
    MdbookFailed { lang: String, status: String },
    #[error("verification steps failed: {failed}")]
    ChecksFailed { failed: String },
    #[error("WEBAPP_API.md lists entries absent from the official bridge: {missing}")]
    ConformanceDrift { missing: String },
    #[error("WEBAPP_API.md misses members the official documentation lists: {missing}")]
    CoverageGap { missing: String },
    #[error("failed to fetch {url}: {error}")]
    Fetch {
        url:   String,
        #[source]
        error: reqwest::Error
    },
    #[error("docs reference API paths that do not exist: {missing}")]
    DocsApiDrift { missing: String },
    #[error("wiki/_Sidebar.md is inconsistent: {detail}")]
    DocsSidebar { detail: String }
}

fn main() -> Result<(), TaskError> {
    dispatch(env::args_os().skip(1))
}

/// Runs the subcommand named by the first argument, falling back to `help`
/// when no argument is present.
///
/// # Errors
/// Returns [`TaskError::UnknownCommand`] for an unknown subcommand,
/// [`TaskError::UnknownOption`] or [`TaskError::MissingOptionValue`] for a
/// malformed option, and whatever the selected task returns.
fn dispatch<I: Iterator<Item = OsString>>(mut args: I) -> Result<(), TaskError> {
    let command = args.next().map_or_else(
        || "help".to_string(),
        |arg| arg.to_string_lossy().into_owned()
    );
    match command.as_str() {
        "check-all" => check_all::run(),
        "conformance" => conformance::run(parse_conformance_js(args)?.as_deref()),
        "coverage" => coverage::run(parse_coverage_docs(args)?.as_deref()),
        "docs-check" => docs_check::run(),
        "site" => site::run(parse_site_out(args)?.as_deref()),
        "help" | "--help" | "-h" => {
            print_usage();
            Ok(())
        }
        other => Err(TaskError::UnknownCommand {
            command: other.to_string()
        })
    }
}

/// Parses the optional `--out DIR` option of the `site` subcommand.
///
/// Returns the explicit output directory, or `None` when the caller should
/// fall back to the default location under `target/`.
fn parse_site_out<I: Iterator<Item = OsString>>(args: I) -> Result<Option<PathBuf>, TaskError> {
    let mut iter = args;
    let mut out: Option<PathBuf> = None;
    while let Some(arg) = iter.next() {
        let text = arg.to_string_lossy().into_owned();
        if text == "--out" {
            let value = iter.next().ok_or_else(|| TaskError::MissingOptionValue {
                option: "--out".to_string()
            })?;
            out = Some(PathBuf::from(value));
        } else {
            return Err(TaskError::UnknownOption {
                option: text
            });
        }
    }
    Ok(out)
}

/// Parses the optional `--js FILE` option of the `conformance` subcommand.
///
/// Returns the explicit bridge-script path, or `None` when the script should
/// be downloaded (with cache fallback).
fn parse_conformance_js<I: Iterator<Item = OsString>>(
    args: I
) -> Result<Option<PathBuf>, TaskError> {
    let mut iter = args;
    let mut js: Option<PathBuf> = None;
    while let Some(arg) = iter.next() {
        let text = arg.to_string_lossy().into_owned();
        if text == "--js" {
            let value = iter.next().ok_or_else(|| TaskError::MissingOptionValue {
                option: "--js".to_string()
            })?;
            js = Some(PathBuf::from(value));
        } else {
            return Err(TaskError::UnknownOption {
                option: text
            });
        }
    }
    Ok(js)
}

/// Parses the optional `--docs FILE` option of the `coverage` subcommand.
///
/// Returns the explicit documentation path, or `None` when the page should be
/// downloaded (with cache fallback).
fn parse_coverage_docs<I: Iterator<Item = OsString>>(
    args: I
) -> Result<Option<PathBuf>, TaskError> {
    let mut iter = args;
    let mut docs: Option<PathBuf> = None;
    while let Some(arg) = iter.next() {
        let text = arg.to_string_lossy().into_owned();
        if text == "--docs" {
            let value = iter.next().ok_or_else(|| TaskError::MissingOptionValue {
                option: "--docs".to_string()
            })?;
            docs = Some(PathBuf::from(value));
        } else {
            return Err(TaskError::UnknownOption {
                option: text
            });
        }
    }
    Ok(docs)
}

/// Returns the workspace root directory (the parent of the xtask package).
///
/// Relies on `CARGO_MANIFEST_DIR`, which cargo sets for the running binary.
///
/// # Errors
/// Returns [`TaskError::ManifestDir`] when `CARGO_MANIFEST_DIR` is not set,
/// or [`TaskError::WorkspaceRootMissing`] when the manifest directory has no
/// parent.
pub fn repo_root() -> Result<PathBuf, TaskError> {
    let manifest = env::var("CARGO_MANIFEST_DIR").map_err(TaskError::ManifestDir)?;
    Path::new(&manifest)
        .parent()
        .map(Path::to_path_buf)
        .ok_or(TaskError::WorkspaceRootMissing)
}

/// Wraps an I/O failure with the action and path that produced it.
#[must_use]
pub fn io_error(action: &str, path: &Path, error: std::io::Error) -> TaskError {
    TaskError::Io {
        action: action.to_string(),
        path: path.display().to_string(),
        error
    }
}

/// Fetches `url`, storing the body at `cache` and falling back to that cache
/// when the network is unreachable.
///
/// Every successful fetch rewrites the cache, so an offline run still sees the
/// body the last online run downloaded.
///
/// # Errors
/// Returns [`TaskError::Fetch`] when the request fails and no cached body
/// exists, or [`TaskError::Io`] when the cache cannot be written.
pub(crate) fn fetch_cached(url: &str, cache: &Path) -> Result<String, TaskError> {
    let client = Client::builder()
        .user_agent(format!(
            "{}/{} (+https://github.com/RAprogramm/telegram-webapp-sdk)",
            env!("CARGO_PKG_NAME"),
            env!("CARGO_PKG_VERSION")
        ))
        .connect_timeout(CONNECT_TIMEOUT)
        .timeout(REQUEST_TIMEOUT)
        .build()
        .map_err(|error| TaskError::Fetch {
            url: url.to_string(),
            error
        })?;
    match client
        .get(url)
        .send()
        .and_then(reqwest::blocking::Response::error_for_status)
    {
        Ok(response) => match response.text() {
            Ok(body) => {
                write_cache(cache, &body)?;
                Ok(body)
            }
            Err(error) => Err(TaskError::Fetch {
                url: url.to_string(),
                error
            })
        },
        Err(error) => match fs::read_to_string(cache) {
            Ok(cached) => {
                eprintln!(
                    "could not fetch {url} ({error}); using cached copy at {}",
                    cache.display()
                );
                Ok(cached)
            }
            Err(_) => Err(TaskError::Fetch {
                url: url.to_string(),
                error
            })
        }
    }
}

fn write_cache(cache: &Path, body: &str) -> Result<(), TaskError> {
    if let Some(parent) = cache.parent() {
        fs::create_dir_all(parent).map_err(|error| io_error("create", parent, error))?;
    }
    fs::write(cache, body).map_err(|error| io_error("write", cache, error))
}

/// The `help` message listing every subcommand and its options.
fn usage() -> String {
    String::from(
        "xtask — development tasks for telegram-webapp-sdk

Commands:
  check-all             run the full local mirror of the CI verification suite
  conformance [--js F]  verify every WEBAPP_API.md entry exists in the official
                        telegram-web-app.js bridge (F: local bridge copy)
  coverage [--docs F]   verify every member the official Mini Apps
                        documentation lists is tracked in WEBAPP_API.md
                        (F: local copy of the documentation page)
  docs-check            verify API paths referenced in README/wiki/skills exist
                        in the crate and the wiki sidebar is symmetric
  site [--out DIR]      build the multilingual docs site from wiki/ with mdBook
                        (default output: <workspace>/target/site)
  help                  show this message
"
    )
}

fn print_usage() {
    println!("{}", usage());
}

#[cfg(test)]
mod tests {
    use std::{
        ffi::OsString,
        fs,
        path::PathBuf,
        process,
        time::{SystemTime, UNIX_EPOCH}
    };

    use super::{
        TaskError, dispatch, fetch_cached, io_error, parse_conformance_js, parse_coverage_docs,
        parse_site_out, print_usage, repo_root, usage, write_cache
    };

    fn args(items: &[&str]) -> std::vec::IntoIter<OsString> {
        items
            .iter()
            .map(|item| OsString::from(*item))
            .collect::<Vec<OsString>>()
            .into_iter()
    }

    fn scratch_dir(tag: &str) -> PathBuf {
        let unique = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map_or_else(|_| 0, |elapsed| elapsed.as_nanos());
        let dir = std::env::temp_dir().join(format!("xtask-{tag}-{}-{unique}", process::id()));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).expect("scratch dir");
        dir
    }

    #[test]
    fn site_out_reads_the_option_value() {
        let out = parse_site_out(args(&["--out", "/tmp/site"])).expect("parsed");
        assert_eq!(out, Some(PathBuf::from("/tmp/site")));
    }

    #[test]
    fn site_out_without_the_option_falls_back_to_the_default() {
        assert_eq!(parse_site_out(args(&[])).expect("no option"), None);
    }

    #[test]
    fn site_out_rejects_an_unknown_option() {
        assert!(matches!(
            parse_site_out(args(&["--outdir", "/tmp"])),
            Err(TaskError::UnknownOption { option }) if option == "--outdir"
        ));
    }

    #[test]
    fn site_out_requires_a_value_after_the_option() {
        assert!(matches!(
            parse_site_out(args(&["--out"])),
            Err(TaskError::MissingOptionValue { option }) if option == "--out"
        ));
    }

    #[test]
    fn conformance_js_reads_the_option_value() {
        let js = parse_conformance_js(args(&["--js", "bridge.js"])).expect("parsed");
        assert_eq!(js, Some(PathBuf::from("bridge.js")));
    }

    #[test]
    fn conformance_js_without_the_option_is_downloaded() {
        assert_eq!(parse_conformance_js(args(&[])).expect("no option"), None);
    }

    #[test]
    fn conformance_js_rejects_an_unknown_option() {
        assert!(matches!(
            parse_conformance_js(args(&["-j"])),
            Err(TaskError::UnknownOption { option }) if option == "-j"
        ));
    }

    #[test]
    fn conformance_js_requires_a_value_after_the_option() {
        assert!(matches!(
            parse_conformance_js(args(&["--js"])),
            Err(TaskError::MissingOptionValue { option }) if option == "--js"
        ));
    }

    #[test]
    fn coverage_docs_reads_the_option_value() {
        let docs = parse_coverage_docs(args(&["--docs", "page.html"])).expect("parsed");
        assert_eq!(docs, Some(PathBuf::from("page.html")));
    }

    #[test]
    fn coverage_docs_without_the_option_is_downloaded() {
        assert_eq!(parse_coverage_docs(args(&[])).expect("no option"), None);
    }

    #[test]
    fn coverage_docs_rejects_an_unknown_option() {
        assert!(matches!(
            parse_coverage_docs(args(&["--doc"])),
            Err(TaskError::UnknownOption { option }) if option == "--doc"
        ));
    }

    #[test]
    fn coverage_docs_requires_a_value_after_the_option() {
        assert!(matches!(
            parse_coverage_docs(args(&["--docs"])),
            Err(TaskError::MissingOptionValue { option }) if option == "--docs"
        ));
    }

    #[test]
    fn repo_root_is_the_directory_above_the_package() {
        let root = repo_root().expect("workspace root");
        assert!(
            root.join("Cargo.toml").is_file(),
            "{} has no manifest",
            root.display()
        );
    }

    #[test]
    fn io_error_keeps_the_action_and_the_path() {
        let error = io_error(
            "read",
            std::path::Path::new("WEBAPP_API.md"),
            std::io::Error::new(std::io::ErrorKind::NotFound, "gone")
        );
        match error {
            TaskError::Io {
                action,
                path,
                ..
            } => {
                assert_eq!(action, "read");
                assert_eq!(path, "WEBAPP_API.md");
            }
            other => panic!("unexpected error: {other:?}")
        }
    }

    #[test]
    fn write_cache_creates_the_parent_directory() {
        let dir = scratch_dir("write-cache");
        let cache = dir.join("nested").join("body.txt");
        write_cache(&cache, "cached body").expect("written");
        assert_eq!(fs::read_to_string(&cache).expect("read"), "cached body");
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn fetch_cached_falls_back_to_the_cache_when_the_url_fails() {
        let dir = scratch_dir("fetch-cached");
        let cache = dir.join("bridge.js");
        write_cache(&cache, "cached bridge").expect("written");

        let body =
            fetch_cached("http://127.0.0.1:1/telegram-web-app.js", &cache).expect("cached body");
        assert_eq!(body, "cached bridge");
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn fetch_cached_reports_a_failure_without_a_cache() {
        let dir = scratch_dir("fetch-missing");
        let cache = dir.join("absent.js");
        let error = fetch_cached("http://127.0.0.1:1/telegram-web-app.js", &cache)
            .expect_err("unreachable");
        assert!(matches!(error, TaskError::Fetch { .. }));
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn usage_lists_every_subcommand() {
        let text = usage();
        for command in [
            "check-all",
            "conformance",
            "coverage",
            "docs-check",
            "site",
            "help"
        ] {
            assert!(
                text.contains(command),
                "missing {command} from the help text"
            );
        }
        assert!(
            text.contains("--out DIR"),
            "the site output option is missing"
        );
        assert!(
            text.contains("--js F"),
            "the conformance bridge option is missing"
        );
        assert!(
            text.contains("--docs F"),
            "the coverage docs option is missing"
        );
    }

    #[test]
    fn write_cache_reports_a_directory_as_the_target() {
        let dir = scratch_dir("write-cache-bad");
        let error = write_cache(&dir, "body").expect_err("directory target");
        assert!(matches!(error, TaskError::Io { action, .. } if action == "write"));
        let _ = fs::remove_dir_all(&dir);
    }

    fn serve_once(status: &str, content_type: &str, declared: usize, body: &[u8]) -> String {
        use std::io::{Read, Write};

        let listener = std::net::TcpListener::bind("127.0.0.1:0").expect("listener bound");
        let address = listener.local_addr().expect("listener address");
        let head = format!(
            "HTTP/1.1 {status}\r\nContent-Type: {content_type}\r\n\
             Content-Length: {declared}\r\nConnection: close\r\n\r\n"
        );
        let head = head.into_bytes();
        let body = body.to_vec();
        std::thread::spawn(move || {
            if let Ok((mut stream, _peer)) = listener.accept() {
                let mut buffer = [0u8; 1024];
                let _ = stream.read(&mut buffer);
                let _ = stream.write_all(&head);
                let _ = stream.write_all(&body);
                let _ = stream.flush();
            }
        });
        format!("http://{address}/telegram-web-app.js")
    }

    #[test]
    fn dispatch_without_arguments_shows_the_help() {
        assert!(dispatch(args(&[])).is_ok());
    }

    #[test]
    fn dispatch_runs_every_help_alias() {
        for command in ["help", "--help", "-h"] {
            assert!(
                dispatch(args(&[command])).is_ok(),
                "{command} must print the usage"
            );
        }
    }

    #[test]
    fn dispatch_rejects_an_unknown_command() {
        assert!(matches!(
            dispatch(args(&["nope"])),
            Err(TaskError::UnknownCommand { command }) if command == "nope"
        ));
    }

    #[test]
    fn dispatch_reports_a_malformed_option_of_every_task() {
        let cases = [
            vec!["conformance", "-j"],
            vec!["coverage", "--doc"],
            vec!["site", "--outdir"]
        ];
        for argv in cases {
            let option = argv[1];
            assert!(
                matches!(
                    dispatch(args(&argv)),
                    Err(TaskError::UnknownOption { option: found }) if found == option
                ),
                "{argv:?} must reject {option}"
            );
        }
    }

    #[test]
    fn dispatch_runs_the_docs_check_task() {
        assert!(dispatch(args(&["docs-check"])).is_ok());
    }

    #[test]
    fn print_usage_writes_the_help_text() {
        print_usage();
    }

    #[test]
    fn fetch_cached_stores_and_returns_a_successful_body() {
        let dir = scratch_dir("fetch-ok");
        let cache = dir.join("bridge.js");
        let url = serve_once("200 OK", "application/javascript", 11, b"live bridge");

        let body = fetch_cached(&url, &cache).expect("fetched body");

        assert_eq!(body, "live bridge");
        assert_eq!(
            fs::read_to_string(&cache).expect("cache read"),
            "live bridge",
            "the body was not cached"
        );
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn fetch_cached_reports_a_body_that_ends_early() {
        let dir = scratch_dir("fetch-truncated");
        let cache = dir.join("absent.js");
        let url = serve_once("200 OK", "application/javascript", 100, b"partial");

        let error = fetch_cached(&url, &cache).expect_err("the body is truncated");

        assert!(matches!(error, TaskError::Fetch { .. }));
        let _ = fs::remove_dir_all(&dir);
    }
}
