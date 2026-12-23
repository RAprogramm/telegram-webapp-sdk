// SPDX-FileCopyrightText: 2026 RAprogramm <andrey.rozanov.vl@gmail.com>
// SPDX-License-Identifier: MIT

//! Full local verification suite mirroring the CI pipeline.

use std::process::Command;

use crate::TaskError;

const STEPS: &[(&str, &str, &[&str])] = &[
    ("rustfmt", "cargo", &["+nightly", "fmt", "--all", "--check"]),
    (
        "clippy",
        "cargo",
        &[
            "clippy",
            "--workspace",
            "--all-targets",
            "--all-features",
            "--",
            "-D",
            "warnings"
        ]
    ),
    (
        "tests",
        "cargo",
        &["nextest", "run", "--workspace", "--all-features"]
    ),
    (
        "doctests",
        "cargo",
        &["test", "--doc", "--workspace", "--all-features"]
    ),
    (
        "wasm check",
        "cargo",
        &[
            "check",
            "--target",
            "wasm32-unknown-unknown",
            "--all-features"
        ]
    ),
    (
        "conformance",
        "cargo",
        &["run", "-p", "xtask", "--", "conformance"]
    ),
    (
        "coverage",
        "cargo",
        &["run", "-p", "xtask", "--", "coverage"]
    ),
    (
        "docs-check",
        "cargo",
        &["run", "-p", "xtask", "--", "docs-check"]
    ),
    ("msrv sync", "cargo", &["make", "check-msrv"]),
    ("readme refresh", "cargo", &["run", "-p", "update-readme"]),
    ("readme sync", "git", &["diff", "--exit-code", "README.md"])
];

/// Runs every verification step and reports all failures at once.
///
/// Each step runs even when an earlier one failed, so a single invocation
/// shows the complete state of the workspace. The README sync step refreshes
/// `README.md` via `update-readme` and then fails when the file changed,
/// mirroring the CI job.
///
/// Returns [`TaskError::ChecksFailed`] listing every failed step, or `Ok(())`
/// when all steps pass.
///
/// Example: `cargo run -p xtask -- check-all`.
pub fn run() -> Result<(), TaskError> {
    run_steps(STEPS)
}

/// Runs every step of `steps`, letting each one run even when an earlier step
/// failed, and reports all failures together.
///
/// # Errors
/// Returns [`TaskError::Spawn`] when a step cannot be started or waited for,
/// and [`TaskError::ChecksFailed`] listing every step that exited non-zero.
fn run_steps(steps: &[(&str, &str, &[&str])]) -> Result<(), TaskError> {
    let mut failed: Vec<&str> = Vec::new();
    for &(name, program, args) in steps {
        println!("==> {name}");
        let status = Command::new(program)
            .args(args)
            .spawn()
            .map_err(|error| TaskError::Spawn {
                command: (*program).to_string(),
                error
            })?
            .wait()
            .map_err(|error| TaskError::Spawn {
                command: (*program).to_string(),
                error
            })?;
        if !status.success() {
            println!("FAIL: {name} exited with {status}");
            failed.push(name);
        }
    }
    if failed.is_empty() {
        println!("check-all: all steps passed");
        return Ok(());
    }
    Err(TaskError::ChecksFailed {
        failed: failed.join(", ")
    })
}

#[cfg(test)]
mod tests {
    use super::{TaskError, run_steps};

    fn passing(name: &'static str) -> (&'static str, &'static str, Vec<&'static str>) {
        (name, "cargo", vec!["--version"])
    }

    fn failing(name: &'static str) -> (&'static str, &'static str, Vec<&'static str>) {
        (name, "cargo", vec!["--definitely-not-a-flag"])
    }

    fn borrow<'a>(
        steps: &'a [(&'static str, &'static str, Vec<&'static str>)]
    ) -> Vec<(&'static str, &'static str, &'a [&'static str])> {
        steps
            .iter()
            .map(|(name, program, args)| (*name, *program, args.as_slice()))
            .collect()
    }

    #[test]
    fn run_steps_passes_when_every_step_succeeds() {
        let steps = vec![passing("rustfmt"), passing("clippy")];

        run_steps(&borrow(&steps)).expect("every step succeeds");
    }

    #[test]
    fn run_steps_reports_every_failing_step_together() {
        let steps = vec![
            passing("rustfmt"),
            failing("clippy"),
            passing("tests"),
            failing("doctests"),
        ];

        let error = run_steps(&borrow(&steps)).expect_err("two steps fail");

        match error {
            TaskError::ChecksFailed {
                failed
            } => {
                assert!(
                    failed == "clippy, doctests",
                    "unexpected failures: {failed}"
                );
            }
            other => panic!("unexpected error: {other:?}")
        }
    }

    #[test]
    fn run_steps_reports_a_program_that_cannot_be_started() {
        let steps: Vec<(&str, &str, &[&str])> = vec![("missing", "/nonexistent/xtask-step", &[])];

        let error = run_steps(&steps).expect_err("the program is missing");

        match error {
            TaskError::Spawn {
                command, ..
            } => {
                assert!(
                    command.contains("xtask-step"),
                    "unexpected command: {command}"
                );
            }
            other => panic!("unexpected error: {other:?}")
        }
    }
}
