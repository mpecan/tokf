//! Integration tests for the project-shell guard (#476).
//!
//! The `make`/`just` wrappers replace the project's shell, so they are
//! withheld when the project sets one; with no shell configured they apply
//! exactly as before.

#![allow(clippy::unwrap_used, clippy::expect_used)]

use std::fs;
use std::path::{Path, PathBuf};

use tempfile::TempDir;

use super::*;

/// A filter directory with one ordinary filter, so compound commands show
/// that the other segments keep filtering.
fn filters() -> (TempDir, Vec<PathBuf>) {
    let dir = TempDir::new().unwrap();
    fs::write(
        dir.path().join("cargo-test.toml"),
        "command = \"cargo test\"",
    )
    .unwrap();
    let paths = vec![dir.path().to_path_buf()];
    (dir, paths)
}

fn rewrite_at(command: &str, cwd: &Path) -> String {
    let (_f, dirs) = filters();
    rewrite_in_cwd(
        command,
        &RewriteConfig::default(),
        &dirs,
        cwd,
        &RewriteOptions::default(),
    )
}

fn project(file: &str, contents: &str) -> TempDir {
    let dir = TempDir::new().unwrap();
    fs::write(dir.path().join(file), contents).unwrap();
    dir
}

const BASH_JUSTFILE: &str =
    "set shell := [\"bash\", \"-euo\", \"pipefail\", \"-c\"]\n\npipe:\n    false | true\n";

#[test]
fn just_with_its_own_shell_is_left_alone() {
    let p = project("justfile", BASH_JUSTFILE);
    assert_eq!(rewrite_at("just pipe", p.path()), "just pipe");
}

#[test]
fn just_with_the_default_shell_is_still_wrapped() {
    let p = project("justfile", "test:\n    cargo test\n");
    assert_eq!(
        rewrite_at("just test", p.path()),
        "just --shell tokf --shell-arg -cu test"
    );
}

#[test]
fn just_without_a_justfile_is_still_wrapped() {
    let p = TempDir::new().unwrap();
    assert_eq!(
        rewrite_at("just test", p.path()),
        "just --shell tokf --shell-arg -cu test"
    );
}

#[test]
fn make_with_its_own_shell_is_left_alone() {
    let p = project(
        "Makefile",
        "SHELL := bash\n.SHELLFLAGS := -euo pipefail -c\npipe:\n\tfalse | true\n",
    );
    assert_eq!(rewrite_at("make pipe", p.path()), "make pipe");
}

#[test]
fn make_with_the_default_shell_is_still_wrapped() {
    let p = project("Makefile", "check:\n\tcargo test\n");
    assert_eq!(rewrite_at("make check", p.path()), "make SHELL=tokf check");
}

#[test]
fn env_prefix_is_kept_on_a_withheld_wrapper() {
    let p = project("justfile", BASH_JUSTFILE);
    assert_eq!(rewrite_at("CI=1 just pipe", p.path()), "CI=1 just pipe");
}

#[test]
fn other_segments_keep_filtering() {
    let p = project("justfile", BASH_JUSTFILE);
    assert_eq!(
        rewrite_at("just pipe && cargo test", p.path()),
        "just pipe && tokf run cargo test"
    );
}

#[test]
fn piped_runner_is_still_captured_but_not_wrapped() {
    // Capture still surfaces the swallowed exit code of `just check`; only
    // the shell override inside it is withheld.
    let p = project("justfile", BASH_JUSTFILE);
    let (_f, dirs) = filters();
    let config = RewriteConfig {
        pipe: Some(PipeConfig {
            capture: true,
            ..Default::default()
        }),
        ..Default::default()
    };
    let got = rewrite_in_cwd(
        "just check | tail -5",
        &config,
        &dirs,
        p.path(),
        &RewriteOptions::default(),
    );
    assert_eq!(got, "tokf run --pipe-through 'tail -5' just check");
}

#[test]
fn piped_runner_without_capture_is_left_alone() {
    let p = project("Makefile", "SHELL := bash\ncheck:\n\tcargo test\n");
    assert_eq!(
        rewrite_at("make check | tee log.txt", p.path()),
        "make check | tee log.txt"
    );
}

#[test]
fn a_runner_filter_still_applies_when_the_wrapper_is_withheld() {
    // Withholding the wrapper falls through to ordinary matching, so a filter
    // for the runner's whole output is not lost.
    let p = project("justfile", BASH_JUSTFILE);
    let dir = TempDir::new().unwrap();
    fs::write(dir.path().join("just.toml"), "command = \"just\"").unwrap();
    let got = rewrite_in_cwd(
        "just pipe",
        &RewriteConfig::default(),
        &[dir.path().to_path_buf()],
        p.path(),
        &RewriteOptions::default(),
    );
    assert_eq!(got, "tokf run just pipe");
}

#[test]
fn user_rewrite_rules_are_not_guarded() {
    // A user `[[rewrite]]` rule is an explicit choice, and the documented way
    // to keep a shell override for a project that sets its own shell.
    let p = project("justfile", BASH_JUSTFILE);
    let (_f, dirs) = filters();
    let config = RewriteConfig {
        rewrite: vec![RewriteRule {
            match_pattern: r"^just(\s.*)?$".to_string(),
            replace: "just --shell tokf --shell-arg -cu{1}".to_string(),
        }],
        ..Default::default()
    };
    let got = rewrite_in_cwd(
        "just pipe",
        &config,
        &dirs,
        p.path(),
        &RewriteOptions::default(),
    );
    assert_eq!(got, "just --shell tokf --shell-arg -cu pipe");
}

#[test]
fn a_cd_earlier_in_the_command_withholds() {
    // `make` runs in `sub`, not the directory the guard can see.
    let p = TempDir::new().unwrap();
    let sub = p.path().join("sub");
    fs::create_dir_all(&sub).unwrap();
    fs::write(
        sub.join("Makefile"),
        "SHELL := bash\npipe:\n\tfalse | true\n",
    )
    .unwrap();
    for cmd in [
        "cd sub && make pipe",
        "pushd sub; make pipe",
        "command cd sub && make pipe",
        "builtin cd sub && make pipe",
        "{ cd sub; } && make pipe",
        "if [ -d sub ]; then cd sub; fi && make pipe",
    ] {
        assert_eq!(rewrite_at(cmd, p.path()), cmd, "{cmd}");
    }
}

#[test]
fn a_cd_keeps_other_segments_filtering() {
    let p = TempDir::new().unwrap();
    assert_eq!(
        rewrite_at("cd sub && make check && cargo test", p.path()),
        "cd sub && make check && tokf run cargo test"
    );
}

#[test]
fn malformed_runner_options_do_not_crash_the_rewrite() {
    let p = project("Makefile", "all:\n\ttrue\n");
    for cmd in ["make -C", "make --directory", "make check -C", "just -f"] {
        assert_eq!(rewrite_at(cmd, p.path()), cmd, "{cmd}");
    }
}

#[test]
fn shell_expanded_paths_withhold() {
    let p = project("Makefile", "all:\n\ttrue\n");
    for cmd in [r#"make -C "$DIR" all"#, r#"just -f "$JF" test"#] {
        assert_eq!(rewrite_at(cmd, p.path()), cmd, "{cmd}");
    }
}

#[test]
fn makefiles_variable_withholds_make() {
    // make reads `MAKEFILES` before the makefile; the guard does not follow it.
    let p = project("Makefile", "all:\n\ttrue\n");
    for cmd in [
        "MAKEFILES=shell.mk make all",
        "export MAKEFILES=shell.mk; make all",
    ] {
        assert_eq!(rewrite_at(cmd, p.path()), cmd, "{cmd}");
    }
    // `just` is not affected by `MAKEFILES`.
    let j = project("justfile", "t:\n    true\n");
    assert_eq!(
        rewrite_at("MAKEFILES=x just t", j.path()),
        "MAKEFILES=x just --shell tokf --shell-arg -cu t"
    );
}
