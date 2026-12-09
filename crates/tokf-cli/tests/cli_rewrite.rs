#![allow(clippy::unwrap_used, clippy::expect_used)]

mod common;
use common::tokf;

/// Helper: run `tokf rewrite` from a fresh tempdir.
/// Embedded stdlib is always available, so no filters need to be copied.
fn rewrite_with_stdlib(command: &str) -> String {
    let dir = tempfile::TempDir::new().unwrap();

    let output = tokf()
        .args(["rewrite", command])
        .current_dir(dir.path())
        .output()
        .unwrap();
    assert!(
        output.status.success(),
        "tokf rewrite failed: {}",
        String::from_utf8_lossy(&output.stderr)
    );
    String::from_utf8_lossy(&output.stdout).trim().to_string()
}

// --- Filter-derived rewrites ---

#[test]
fn rewrite_git_status() {
    let result = rewrite_with_stdlib("git status");
    assert_eq!(result, "tokf run git status");
}

#[test]
fn rewrite_git_status_with_args() {
    let result = rewrite_with_stdlib("git status --short");
    assert_eq!(result, "tokf run git status --short");
}

#[test]
fn rewrite_cargo_test() {
    let result = rewrite_with_stdlib("cargo test");
    assert_eq!(result, "tokf run cargo test");
}

#[test]
fn rewrite_cargo_test_with_args() {
    let result = rewrite_with_stdlib("cargo test --lib");
    assert_eq!(result, "tokf run cargo test --lib");
}

#[test]
fn rewrite_git_push() {
    let result = rewrite_with_stdlib("git push");
    assert_eq!(result, "tokf run git push");
}

#[test]
fn rewrite_git_diff() {
    let result = rewrite_with_stdlib("git diff");
    assert_eq!(result, "tokf run git diff");
}

#[test]
fn rewrite_git_log() {
    let result = rewrite_with_stdlib("git log");
    assert_eq!(result, "tokf run git log");
}

#[test]
fn rewrite_git_add() {
    let result = rewrite_with_stdlib("git add");
    assert_eq!(result, "tokf run git add");
}

#[test]
fn rewrite_git_commit() {
    let result = rewrite_with_stdlib("git commit");
    assert_eq!(result, "tokf run git commit");
}

#[test]
fn rewrite_cargo_build() {
    let result = rewrite_with_stdlib("cargo build");
    assert_eq!(result, "tokf run cargo build");
}

#[test]
fn rewrite_cargo_clippy() {
    let result = rewrite_with_stdlib("cargo clippy");
    assert_eq!(result, "tokf run cargo clippy");
}

#[test]
fn rewrite_ls() {
    let result = rewrite_with_stdlib("ls -la");
    assert_eq!(result, "tokf run ls -la");
}

// --- Built-in skip patterns ---

#[test]
fn rewrite_tokf_command_unchanged() {
    let result = rewrite_with_stdlib("tokf run git status");
    assert_eq!(result, "tokf run git status");
}

#[test]
fn rewrite_heredoc_unchanged() {
    let result = rewrite_with_stdlib("cat <<EOF");
    assert_eq!(result, "cat <<EOF");
}

// --- No matching filter ---

#[test]
fn rewrite_unknown_command_passthrough() {
    let result = rewrite_with_stdlib("unknown-cmd foo bar");
    assert_eq!(result, "unknown-cmd foo bar");
}

// --- With user rewrites.toml ---

#[test]
fn rewrite_user_override() {
    let dir = tempfile::TempDir::new().unwrap();

    // Set up stdlib filters
    let filters_dir = dir.path().join(".tokf/filters");
    std::fs::create_dir_all(&filters_dir).unwrap();
    std::fs::write(
        filters_dir.join("git-status.toml"),
        "command = \"git status\"",
    )
    .unwrap();

    // Set up user rewrites.toml with a custom rule
    std::fs::write(
        dir.path().join(".tokf/rewrites.toml"),
        r#"
[[rewrite]]
match = "^git status"
replace = "custom-wrapper {0}"
"#,
    )
    .unwrap();

    let output = tokf()
        .args(["rewrite", "git status"])
        .current_dir(dir.path())
        .output()
        .unwrap();
    assert!(output.status.success());
    let stdout = String::from_utf8_lossy(&output.stdout);
    assert_eq!(stdout.trim(), "custom-wrapper git status");
}

#[test]
fn rewrite_user_skip_pattern() {
    let dir = tempfile::TempDir::new().unwrap();

    // Set up stdlib filters
    let filters_dir = dir.path().join(".tokf/filters");
    std::fs::create_dir_all(&filters_dir).unwrap();
    std::fs::write(
        filters_dir.join("git-status.toml"),
        "command = \"git status\"",
    )
    .unwrap();

    // Set up user rewrites.toml with a skip pattern
    std::fs::write(
        dir.path().join(".tokf/rewrites.toml"),
        r#"
[skip]
patterns = ["^git status"]
"#,
    )
    .unwrap();

    let output = tokf()
        .args(["rewrite", "git status"])
        .current_dir(dir.path())
        .output()
        .unwrap();
    assert!(output.status.success());
    let stdout = String::from_utf8_lossy(&output.stdout);
    assert_eq!(stdout.trim(), "git status");
}

// --- CommandPattern::Multiple (both patterns rewrite) ---

#[test]
fn rewrite_multiple_patterns_first_variant() {
    let dir = tempfile::TempDir::new().unwrap();
    let filters_dir = dir.path().join(".tokf/filters");
    std::fs::create_dir_all(&filters_dir).unwrap();
    std::fs::write(
        filters_dir.join("test-runner.toml"),
        r#"command = ["pnpm test", "npm test"]"#,
    )
    .unwrap();

    let output = tokf()
        .args(["rewrite", "pnpm test"])
        .current_dir(dir.path())
        .output()
        .unwrap();
    assert!(output.status.success());
    assert_eq!(
        String::from_utf8_lossy(&output.stdout).trim(),
        "tokf run pnpm test"
    );
}

#[test]
fn rewrite_multiple_patterns_second_variant() {
    let dir = tempfile::TempDir::new().unwrap();
    let filters_dir = dir.path().join(".tokf/filters");
    std::fs::create_dir_all(&filters_dir).unwrap();
    std::fs::write(
        filters_dir.join("test-runner.toml"),
        r#"command = ["pnpm test", "npm test"]"#,
    )
    .unwrap();

    let output = tokf()
        .args(["rewrite", "npm test"])
        .current_dir(dir.path())
        .output()
        .unwrap();
    assert!(output.status.success());
    assert_eq!(
        String::from_utf8_lossy(&output.stdout).trim(),
        "tokf run npm test"
    );
}

#[test]
fn rewrite_multiple_patterns_non_variant_passthrough() {
    let dir = tempfile::TempDir::new().unwrap();
    let filters_dir = dir.path().join(".tokf/filters");
    std::fs::create_dir_all(&filters_dir).unwrap();
    std::fs::write(
        filters_dir.join("test-runner.toml"),
        r#"command = ["pnpm test", "npm test"]"#,
    )
    .unwrap();

    let output = tokf()
        .args(["rewrite", "tokf_test_sentinel_cmd test"])
        .current_dir(dir.path())
        .output()
        .unwrap();
    assert!(output.status.success());
    assert_eq!(
        String::from_utf8_lossy(&output.stdout).trim(),
        "tokf_test_sentinel_cmd test"
    );
}

// --- Wildcard pattern rewrites ---

#[test]
fn rewrite_wildcard_pattern_matches_any_subcommand() {
    let dir = tempfile::TempDir::new().unwrap();
    let filters_dir = dir.path().join(".tokf/filters");
    std::fs::create_dir_all(&filters_dir).unwrap();
    std::fs::write(filters_dir.join("npm-run.toml"), r#"command = "npm run *""#).unwrap();

    let output = tokf()
        .args(["rewrite", "npm run build"])
        .current_dir(dir.path())
        .output()
        .unwrap();
    assert!(output.status.success());
    assert_eq!(
        String::from_utf8_lossy(&output.stdout).trim(),
        "tokf run npm run build"
    );
}

#[test]
fn rewrite_wildcard_pattern_no_match_without_wildcard_arg() {
    let dir = tempfile::TempDir::new().unwrap();
    let filters_dir = dir.path().join(".tokf/filters");
    std::fs::create_dir_all(&filters_dir).unwrap();
    std::fs::write(filters_dir.join("npm-run.toml"), r#"command = "npm run *""#).unwrap();

    // "npm run" without a subcommand should NOT match the wildcard pattern
    let output = tokf()
        .args(["rewrite", "npm run"])
        .current_dir(dir.path())
        .output()
        .unwrap();
    assert!(output.status.success());
    assert_eq!(String::from_utf8_lossy(&output.stdout).trim(), "npm run");
}

// --- Golangci-lint disambiguation ---

#[test]
fn rewrite_golangci_lint_run_matches() {
    let dir = tempfile::TempDir::new().unwrap();
    let filters_dir = dir.path().join(".tokf/filters");
    std::fs::create_dir_all(&filters_dir).unwrap();
    std::fs::write(
        filters_dir.join("golangci-lint.toml"),
        r#"command = "golangci-lint run""#,
    )
    .unwrap();

    let output = tokf()
        .args(["rewrite", "golangci-lint run"])
        .current_dir(dir.path())
        .output()
        .unwrap();
    assert!(output.status.success());
    assert_eq!(
        String::from_utf8_lossy(&output.stdout).trim(),
        "tokf run golangci-lint run"
    );
}

#[test]
fn rewrite_golangci_lint_alone_passthrough() {
    let dir = tempfile::TempDir::new().unwrap();
    let filters_dir = dir.path().join(".tokf/filters");
    std::fs::create_dir_all(&filters_dir).unwrap();
    std::fs::write(
        filters_dir.join("golangci-lint.toml"),
        r#"command = "golangci-lint run""#,
    )
    .unwrap();

    // Bare "golangci-lint" should NOT match "golangci-lint run"
    let output = tokf()
        .args(["rewrite", "golangci-lint"])
        .current_dir(dir.path())
        .output()
        .unwrap();
    assert!(output.status.success());
    assert_eq!(
        String::from_utf8_lossy(&output.stdout).trim(),
        "golangci-lint"
    );
}

// --- Pipe stripping (simple pipes stripped when filter matches) ---

#[test]
fn rewrite_pipe_grep_stripped() {
    // cargo/test filter matches — pipe to grep is stripped.
    let result = rewrite_with_stdlib("cargo test | grep FAILED");
    assert_eq!(result, "tokf run --baseline-pipe 'grep FAILED' cargo test");
}

#[test]
fn rewrite_pipe_head_stripped() {
    let result = rewrite_with_stdlib("git diff HEAD | head -5");
    assert_eq!(result, "tokf run --baseline-pipe 'head -5' git diff HEAD");
}

#[test]
fn rewrite_pipe_tail_stripped() {
    let result = rewrite_with_stdlib("cargo test | tail -n 5");
    assert_eq!(result, "tokf run --baseline-pipe 'tail -n 5' cargo test");
}

#[test]
fn rewrite_pipe_grep_pattern_stripped() {
    let result = rewrite_with_stdlib("git status | grep modified");
    assert_eq!(
        result,
        "tokf run --baseline-pipe 'grep modified' git status"
    );
}

// --- Pipes that are NOT stripped ---

#[test]
fn rewrite_pipe_tail_follow_passes_through() {
    let result = rewrite_with_stdlib("cargo test | tail -f");
    assert_eq!(result, "cargo test | tail -f");
}

#[test]
fn rewrite_pipe_wc_passes_through() {
    let result = rewrite_with_stdlib("git status | wc -l");
    assert_eq!(result, "git status | wc -l");
}

#[test]
fn rewrite_pipe_no_filter_preserves_pipe() {
    let result = rewrite_with_stdlib("unknown-cmd | tail -5");
    assert_eq!(result, "unknown-cmd | tail -5");
}

#[test]
fn rewrite_multi_pipe_chain_passes_through() {
    let result = rewrite_with_stdlib("git status | grep M | wc -l");
    assert_eq!(result, "git status | grep M | wc -l");
}

#[test]
fn rewrite_multi_pipe_with_tail_passes_through() {
    let result = rewrite_with_stdlib("cargo test | grep x | tail -5");
    assert_eq!(result, "cargo test | grep x | tail -5");
}

// --- Compound + pipe ---

#[test]
fn rewrite_compound_then_tail_stripped() {
    let result = rewrite_with_stdlib("git add . && cargo test | tail -5");
    assert_eq!(
        result,
        "tokf run git add . && tokf run --baseline-pipe 'tail -5' cargo test"
    );
}

#[test]
fn rewrite_compound_multibyte_emoji_not_corrupted() {
    // Regression (#383): end-to-end through the real binary an LLM hook
    // invokes. A multibyte echo mixed with chain operators and a stripped
    // pipe previously emitted invalid shell (`| ||`, dropped `; `).
    let result = rewrite_with_stdlib("echo \"✓ valid\" || echo \"✗ bad\"; git diff | head -5");
    assert_eq!(
        result,
        "echo \"✓ valid\" || echo \"✗ bad\"; tokf run --baseline-pipe 'head -5' git diff"
    );
}

#[test]
fn rewrite_logical_or_still_rewritten_integration() {
    let result = rewrite_with_stdlib("cargo test || echo failed");
    assert_eq!(result, "tokf run cargo test || echo failed");
}

#[test]
fn rewrite_logical_or_then_pipe_stripped() {
    // Mixed: || followed by |. The compound splitter handles each segment independently.
    // Second segment "cargo test | grep ok" gets pipe stripped because cargo test has a filter.
    let result = rewrite_with_stdlib("cargo test || cargo test | grep ok");
    assert_eq!(
        result,
        "tokf run cargo test || tokf run --baseline-pipe 'grep ok' cargo test"
    );
}

#[test]
fn rewrite_quoted_pipe_not_treated_as_pipe() {
    // A pipe inside single quotes is not a shell pipe operator — the command should be rewritten.
    // git/log has a stdlib filter and the | is inside quotes so no bare pipe is detected.
    let result = rewrite_with_stdlib("git log --grep='feat|fix'");
    assert_eq!(result, "tokf run git log --grep='feat|fix'");
}

// --- Additional pipe edge cases ---

#[test]
fn rewrite_pipe_head_bytes_passes_through() {
    // head -c (byte mode) is not strippable — different semantic.
    let result = rewrite_with_stdlib("cargo test | head -c 50");
    assert_eq!(result, "cargo test | head -c 50");
}

#[test]
fn rewrite_compound_non_strippable_pipe_passes_through() {
    // First segment rewritten, second has a non-strippable pipe (wc) — preserved.
    let result = rewrite_with_stdlib("git add . && cargo test | wc -l");
    assert_eq!(result, "tokf run git add . && cargo test | wc -l");
}

#[test]
fn rewrite_compound_pipe_no_filter_preserves_pipe() {
    // First segment rewritten, second has a strippable pipe but no filter — preserved.
    let result = rewrite_with_stdlib("git add . && unknown-cmd | tail -5");
    assert_eq!(result, "tokf run git add . && unknown-cmd | tail -5");
}

#[test]
fn rewrite_semicolon_compound() {
    let result = rewrite_with_stdlib("git add .; git status");
    assert_eq!(result, "tokf run git add .; tokf run git status");
}

// --- Quoted grep patterns with baseline-pipe escaping ---

#[test]
fn rewrite_pipe_grep_quoted_pattern_escaped() {
    // Single quotes in grep suffix are escaped in the --baseline-pipe value.
    let result = rewrite_with_stdlib("cargo test | grep -E 'fail|error'");
    assert_eq!(
        result,
        "tokf run --baseline-pipe 'grep -E '\\''fail|error'\\''' cargo test"
    );
}

// --- Variant filter integration tests ---

#[test]
fn rewrite_variant_parent_rewrites_npm_test() {
    // npm/test.toml from stdlib should match "npm test"
    let result = rewrite_with_stdlib("npm test");
    assert_eq!(result, "tokf run npm test");
}

#[test]
fn rewrite_variant_parent_rewrites_pnpm_test() {
    let result = rewrite_with_stdlib("pnpm test");
    assert_eq!(result, "tokf run pnpm test");
}

#[test]
fn rewrite_variant_parent_rewrites_yarn_test() {
    let result = rewrite_with_stdlib("yarn test");
    assert_eq!(result, "tokf run yarn test");
}

#[test]
fn which_shows_variant_info() {
    let dir = tempfile::TempDir::new().unwrap();

    let output = tokf()
        .args(["which", "npm test"])
        .current_dir(dir.path())
        .output()
        .unwrap();
    assert!(output.status.success());

    let stdout = String::from_utf8_lossy(&output.stdout);
    // Should mention variants since npm/test.toml has them
    assert!(
        stdout.contains("variant") || stdout.contains("npm/test"),
        "expected variant info or filter name, got: {stdout}"
    );
}

#[test]
fn which_reports_filter_through_nix_wrapper() {
    let dir = tempfile::TempDir::new().unwrap();

    let output = tokf()
        .args(["which", "nix develop -c cargo test"])
        .current_dir(dir.path())
        .output()
        .unwrap();
    assert!(
        output.status.success(),
        "which should report a filter through the nix wrapper, stderr: {}",
        String::from_utf8_lossy(&output.stderr)
    );

    let stdout = String::from_utf8_lossy(&output.stdout);
    assert!(
        stdout.contains("cargo/test"),
        "expected the cargo test filter to be reported, got: {stdout}"
    );
}

#[test]
fn which_variant_file_match() {
    let dir = tempfile::TempDir::new().unwrap();
    // Create a vitest config file so the variant resolves
    std::fs::write(dir.path().join("vitest.config.ts"), "").unwrap();

    let output = tokf()
        .args(["which", "npm test", "--verbose"])
        .current_dir(dir.path())
        .output()
        .unwrap();
    assert!(output.status.success());

    let stdout = String::from_utf8_lossy(&output.stdout);
    let stderr = String::from_utf8_lossy(&output.stderr);
    let combined = format!("{stdout}{stderr}");
    // Should show variant resolution to vitest
    assert!(
        combined.contains("vitest") || combined.contains("variant"),
        "expected vitest variant resolution, got stdout={stdout}, stderr={stderr}"
    );
}

// --- Built-in wrapper rewrites ---

#[test]
fn rewrite_make_check() {
    let r = rewrite_with_stdlib("make check");
    assert_eq!(r, "make SHELL=tokf check");
}

#[test]
fn rewrite_make_bare() {
    let r = rewrite_with_stdlib("make");
    assert_eq!(r, "make SHELL=tokf");
}

#[test]
fn rewrite_just_test() {
    let r = rewrite_with_stdlib("just test");
    assert_eq!(r, "just --shell tokf --shell-arg -cu test");
}

#[test]
fn rewrite_just_bare() {
    let r = rewrite_with_stdlib("just");
    assert_eq!(r, "just --shell tokf --shell-arg -cu");
}

#[test]
fn rewrite_cmake_not_wrapper() {
    let r = rewrite_with_stdlib("cmake --build .");
    // cmake should NOT match the make wrapper.
    assert_eq!(r, "cmake --build .");
}

#[test]
fn rewrite_make_compound_with_git() {
    let r = rewrite_with_stdlib("make check && git status");
    assert_eq!(r, "make SHELL=tokf check && tokf run git status");
}

// --- Exit code ---

#[test]
fn rewrite_always_exits_zero() {
    let output = tokf().args(["rewrite", "anything"]).output().unwrap();
    assert!(output.status.success());
    assert_eq!(output.status.code(), Some(0));
}

// --- Debug: log_parse_failures ---

/// Helper: run `tokf rewrite` with a `rewrites.toml` that enables
/// `[debug] log_parse_failures = true`.
fn rewrite_with_debug_logging(command: &str) -> (String, String) {
    let dir = tempfile::TempDir::new().unwrap();
    let tokf_dir = dir.path().join(".tokf");
    std::fs::create_dir_all(&tokf_dir).unwrap();
    std::fs::write(
        tokf_dir.join("rewrites.toml"),
        "[debug]\nlog_parse_failures = true\n",
    )
    .unwrap();

    let output = tokf()
        .args(["rewrite", command])
        .current_dir(dir.path())
        .output()
        .unwrap();
    assert!(
        output.status.success(),
        "tokf rewrite failed: {}",
        String::from_utf8_lossy(&output.stderr)
    );
    let stdout = String::from_utf8_lossy(&output.stdout).trim().to_string();
    let stderr = String::from_utf8_lossy(&output.stderr).to_string();
    (stdout, stderr)
}

#[test]
fn debug_log_parse_failure_on_malformed_syntax() {
    // A bare `(` is a syntax error that makes rable fail.
    let (stdout, stderr) = rewrite_with_debug_logging("git commit (");
    assert!(
        stderr.contains("bash parser failed to parse"),
        "expected parse failure log, got stderr: {stderr}"
    );
    // The command should still be rewritten via string fallback.
    assert!(stdout.starts_with("tokf run"));
}

#[test]
fn debug_log_silent_when_disabled() {
    // Without the debug flag, parse failures should be silent.
    let dir = tempfile::TempDir::new().unwrap();
    let output = tokf()
        .args(["rewrite", "git commit ("])
        .current_dir(dir.path())
        .output()
        .unwrap();
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert!(
        !stderr.contains("bash parser failed"),
        "expected no parse failure log without debug flag, got stderr: {stderr}"
    );
}

#[test]
fn debug_log_no_false_positive_on_valid_command() {
    // A valid command should not trigger a parse failure log.
    let (_stdout, stderr) = rewrite_with_debug_logging("git status");
    assert!(
        !stderr.contains("bash parser failed"),
        "valid command should not trigger parse failure log, got stderr: {stderr}"
    );
}

// --- Regression: rable#26 heredoc with unmatched parens in body ---

#[test]
fn rewrite_heredoc_commit_with_unmatched_parens_not_mangled() {
    // Real-world command that was destructively rewritten before rable 0.1.14:
    // the `(recommended, review, autopilot)` line has parens that previously
    // confused the paren-depth tracker, producing `tokf run git commit -m`
    // without the message value.
    let cmd = "git add . && git commit -m \"$(cat <<'EOF'\n\
               docs: test\n\
               \n\
               (see issue for details\n\
               EOF\n\
               )\"";
    let result = rewrite_with_stdlib(cmd);
    assert!(
        !result.contains("tokf run git commit"),
        "heredoc commit must not be wrapped with tokf run, got: {result}"
    );
}

// --- Project shell guard (#476) ---

/// Rewrite `command` in `dir`, as the hook would for a project there.
fn rewrite_in(dir: &std::path::Path, command: &str) -> String {
    let output = tokf()
        .args(["rewrite", command])
        .current_dir(dir)
        .output()
        .unwrap();
    assert!(output.status.success());
    String::from_utf8_lossy(&output.stdout).trim().to_string()
}

fn just_available() -> bool {
    std::process::Command::new("just")
        .arg("--version")
        .output()
        .is_ok_and(|o| o.status.success())
}

#[test]
fn rewrite_just_keeps_a_justfile_shell_end_to_end() {
    // The issue's reproduction: under the old rewrite `false | true` passed,
    // because `pipefail` (and bash itself) were replaced by `sh`.
    if !just_available() {
        eprintln!("skipping: `just` is not installed");
        return;
    }
    let dir = tempfile::TempDir::new().unwrap();
    std::fs::write(
        dir.path().join("justfile"),
        "set shell := [\"bash\", \"-euo\", \"pipefail\", \"-c\"]\n\n\
         shell:\n    echo \"$0\"\n\n\
         pipe:\n    false | true\n    echo reached\n",
    )
    .unwrap();

    let run = |command: &str| {
        std::process::Command::new("sh")
            .args(["-c", command])
            .current_dir(dir.path())
            .output()
            .unwrap()
    };

    let pipe = rewrite_in(dir.path(), "just pipe");
    assert_eq!(pipe, "just pipe");
    let out = run(&pipe);
    assert!(!out.status.success(), "pipefail must still fail the recipe");
    assert!(!String::from_utf8_lossy(&out.stdout).contains("reached"));

    let shell = rewrite_in(dir.path(), "just shell");
    let out = run(&shell);
    assert_eq!(String::from_utf8_lossy(&out.stdout).trim(), "bash");
}

#[test]
fn rewrite_just_reads_shell_from_an_imported_file() {
    let dir = tempfile::TempDir::new().unwrap();
    std::fs::write(
        dir.path().join("justfile"),
        "import 'shell.just'\n\nt:\n    true\n",
    )
    .unwrap();
    std::fs::write(
        dir.path().join("shell.just"),
        "set shell := [\"bash\", \"-c\"]\n",
    )
    .unwrap();
    assert_eq!(rewrite_in(dir.path(), "just t"), "just t");

    // The same import without a shell setting keeps the wrapper.
    std::fs::write(dir.path().join("shell.just"), "u:\n    true\n").unwrap();
    assert_eq!(
        rewrite_in(dir.path(), "just t"),
        "just --shell tokf --shell-arg -cu t"
    );
}

#[cfg(unix)]
#[test]
fn rewrite_never_executes_a_project_just() {
    // Rewriting runs in a hook, before the command is approved. A project's
    // own `./just` must not run while tokf inspects the justfile.
    use std::os::unix::fs::PermissionsExt;
    let dir = tempfile::TempDir::new().unwrap();
    std::fs::write(
        dir.path().join("justfile"),
        "import? 'x.just'\nt:\n    true\n",
    )
    .unwrap();
    let marker = dir.path().join("executed");
    let script = dir.path().join("just");
    std::fs::write(
        &script,
        format!("#!/bin/sh\ntouch '{}'\n", marker.display()),
    )
    .unwrap();
    std::fs::set_permissions(&script, std::fs::Permissions::from_mode(0o755)).unwrap();

    for cmd in ["./just t", "false && ./just t", "bin/../just t"] {
        rewrite_in(dir.path(), cmd);
    }
    assert!(!marker.exists(), "tokf executed the project's ./just");
}

#[test]
fn rewrite_make_keeps_a_makefile_shell() {
    let dir = tempfile::TempDir::new().unwrap();
    std::fs::write(
        dir.path().join("Makefile"),
        "SHELL := bash\n.SHELLFLAGS := -euo pipefail -c\npipe:\n\tfalse | true\n",
    )
    .unwrap();
    assert_eq!(rewrite_in(dir.path(), "make pipe"), "make pipe");
}
