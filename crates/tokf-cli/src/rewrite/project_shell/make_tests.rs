#![allow(clippy::unwrap_used)]

use std::fs;

use tempfile::TempDir;

use super::*;

fn args(s: &str) -> Vec<String> {
    s.split_whitespace().map(str::to_string).collect()
}

fn withheld(dir: &Path, cmd_args: &str) -> bool {
    own_shell(dir, &args(cmd_args)).is_some()
}

fn project(makefile: &str) -> TempDir {
    let d = TempDir::new().unwrap();
    fs::write(d.path().join("Makefile"), makefile).unwrap();
    d
}

#[test]
fn assignment_shapes() {
    for line in [
        "SHELL := bash",
        "SHELL=/bin/bash",
        "SHELL ?= bash",
        "SHELL ::= bash",
        "SHELL :::= bash",
        "SHELL != which bash",
        ".SHELLFLAGS := -euo pipefail -c",
        ".SHELLFLAGS += -e",
        "override SHELL := bash",
        "export SHELL = bash",
        "lint: SHELL := bash",
        "lint:SHELL:=bash",
        "\tSHELL := /bin/bash",
    ] {
        assert!(SHELL_ASSIGNMENT.is_match(line), "{line}");
    }
    for line in [
        "define SHELL",
        "define .SHELLFLAGS =",
        "override define SHELL :=",
        "export define SHELL",
    ] {
        assert!(SHELL_DEFINE.is_match(line), "{line}");
    }
    for line in ["define SHELLCHECK", "define MYSHELL", "# define SHELL"] {
        assert!(
            !SHELL_DEFINE.is_match(line.split('#').next().unwrap()),
            "{line}"
        );
    }
    for line in [
        "MYSHELL := zsh",
        "SHELLCHECK := shellcheck",
        "run: ; $(SHELL) script.sh",
        "export SHELL",
        "FOO := $(SHELL)",
    ] {
        assert!(!SHELL_ASSIGNMENT.is_match(line), "{line}");
    }
}

#[test]
fn makefile_without_shell_is_default() {
    let d = project("check:\n\tcargo test\n");
    assert!(!withheld(d.path(), "check"));
}

#[test]
fn no_makefile_is_default() {
    let d = TempDir::new().unwrap();
    assert!(!withheld(d.path(), "check"));
}

#[test]
fn shell_assignment_is_detected() {
    let d = project("SHELL := bash\ncheck:\n\ttrue\n");
    assert!(withheld(d.path(), "check"));
}

#[test]
fn define_shell_is_detected() {
    let d = project("define SHELL\n/bin/bash\nendef\nall:\n\ttrue\n");
    assert!(withheld(d.path(), "all"));
}

#[test]
fn stdin_makefile_withholds() {
    let d = project("all:\n\ttrue\n");
    assert!(withheld(d.path(), "-f - all"));
    assert!(withheld(d.path(), "--file=- all"));
}

#[test]
fn quoted_option_values_withhold() {
    let d = project("all:\n\ttrue\n");
    fs::write(d.path().join("build.mk"), "all:\n\ttrue\n").unwrap();
    // As `command_words` leaves them: quotes inside the word survive.
    assert!(withheld(d.path(), "--file=\"build.mk\" all"));
    assert!(withheld(d.path(), "-f'build.mk' all"));
}

#[test]
fn escaped_space_include_withholds() {
    let d = project("include mk/shell\\ config.mk\nall:\n");
    assert!(withheld(d.path(), ""));
}

#[test]
fn shellflags_alone_is_detected() {
    let d = TempDir::new().unwrap();
    fs::write(d.path().join("makefile"), ".SHELLFLAGS := -ec\n").unwrap();
    assert!(withheld(d.path(), ""));
}

#[test]
fn tab_indented_conditional_assignment_is_detected() {
    let d = project("ifeq (1,1)\n\tSHELL := /bin/bash\nendif\nall:\n\ttrue\n");
    assert!(withheld(d.path(), "all"));
}

#[test]
fn continued_assignment_is_detected() {
    let d = project("SHELL \\\n  := bash\nall:\n\ttrue\n");
    assert!(withheld(d.path(), "all"));
}

#[test]
fn commented_assignment_is_ignored() {
    let d = project("# SHELL := bash\nrun:\n\t./x\n");
    assert!(!withheld(d.path(), "run"));
}

#[test]
fn non_utf8_makefile_is_still_scanned() {
    let d = TempDir::new().unwrap();
    fs::write(d.path().join("Makefile"), b"# caf\xe9\nSHELL := bash\n").unwrap();
    assert!(withheld(d.path(), ""));
}

#[test]
fn gnumakefile_takes_precedence() {
    let d = project("SHELL := bash\n");
    fs::write(d.path().join("GNUmakefile"), "all:\n\ttrue\n").unwrap();
    assert!(!withheld(d.path(), ""));
}

#[test]
fn reason_names_the_file_as_spelled() {
    let d = project("SHELL := bash\n");
    let reason = own_shell(d.path(), &[]).unwrap();
    assert!(reason.contains("Makefile"), "{reason}");
}

#[test]
fn directory_and_file_options_are_followed() {
    let d = TempDir::new().unwrap();
    let sub = d.path().join("sub");
    fs::create_dir_all(&sub).unwrap();
    fs::write(sub.join("Makefile"), "SHELL := bash\n").unwrap();
    fs::write(sub.join("build.mk"), "all:\n\ttrue\n").unwrap();
    assert!(withheld(d.path(), "-C sub check"));
    assert!(withheld(d.path(), "--directory=sub"));
    assert!(!withheld(d.path(), "-C sub -f build.mk"));
    assert!(withheld(d.path(), "-f sub/Makefile"));
}

#[test]
fn options_after_double_dash_are_targets() {
    let d = project("all:\n\ttrue\n");
    assert!(!withheld(d.path(), "-- -C"));
}

#[test]
fn missing_option_values_withhold_without_panicking() {
    let d = project("all:\n\ttrue\n");
    for cmd in ["-C", "--directory", "-f", "check -C", "-I"] {
        assert!(withheld(d.path(), cmd), "{cmd}");
    }
}

#[test]
fn shell_expanded_paths_withhold() {
    let d = project("all:\n\ttrue\n");
    for cmd in [
        "-C $DIR all",
        "-f ${MK}",
        "-I ~/mk",
        "-C `pwd`",
        "-C build-* check",
    ] {
        assert!(withheld(d.path(), cmd), "{cmd}");
    }
}

#[test]
fn unfollowed_option_spellings_withhold() {
    let d = project("all:\n\ttrue\n");
    for cmd in ["-sC sub all", "-kf other.mk", "--dir=sub", "--fi other.mk"] {
        assert!(withheld(d.path(), cmd), "{cmd}");
    }
    for cmd in ["-j4 all", "-s all", "--keep-going", "-k", "-é", "-ßx"] {
        assert!(!withheld(d.path(), cmd), "{cmd}");
    }
}

#[test]
fn literal_includes_are_followed() {
    let d = project("include mk/common.mk\nall:\n");
    fs::create_dir_all(d.path().join("mk")).unwrap();
    fs::write(d.path().join("mk/common.mk"), "-include mk/shell.mk\n").unwrap();
    fs::write(d.path().join("mk/shell.mk"), "SHELL := bash\n").unwrap();
    assert!(withheld(d.path(), ""));
}

#[test]
fn continued_include_is_followed() {
    let d = project("include \\\n  mk/shell.mk\nall:\n");
    fs::create_dir_all(d.path().join("mk")).unwrap();
    fs::write(d.path().join("mk/shell.mk"), "SHELL := bash\n").unwrap();
    assert!(withheld(d.path(), ""));
}

#[test]
fn include_dirs_are_searched() {
    let d = project("include shell.mk\nall:\n");
    fs::create_dir_all(d.path().join("mk")).unwrap();
    fs::write(d.path().join("mk/shell.mk"), "SHELL := bash\n").unwrap();
    assert!(withheld(d.path(), "-I mk all"));
    assert!(withheld(d.path(), "--include-dir=mk all"));
}

#[test]
fn missing_required_include_withholds() {
    // make must generate a missing `include` from a rule (or fail), so its
    // contents are unknown.
    let d = project("include shell.mk\nshell.mk: ; @printf 'SHELL:=bash' > $@\nall:\n");
    assert!(withheld(d.path(), ""));
}

#[test]
fn missing_optional_include_is_skipped() {
    // A dependency file that is not there yet must not stop filtering.
    for inc in ["-include .depend", "sinclude .env"] {
        let d = project(&format!("{inc}\nall:\n"));
        assert!(!withheld(d.path(), "all"), "{inc}");
    }
}

#[test]
fn shell_expanded_targets_withhold() {
    // `$MAKE_ARGS` may expand to `-f shell.mk`.
    let d = project("all:\n");
    assert!(withheld(d.path(), "$MAKE_ARGS all"));
    assert!(withheld(d.path(), "${TARGET}"));
    // Assignments and plain options cannot select a makefile.
    assert!(!withheld(d.path(), "test ARGS=$X"));
    assert!(!withheld(d.path(), "-j$(nproc) all"));
    assert!(!withheld(d.path(), "all CFLAGS=-O2"));
}

#[test]
fn variable_and_glob_includes_withhold() {
    for inc in [
        "include $(ROOT)/mk/x.mk",
        "-include *.mk",
        "include c?.mk",
        "include ~/shell.mk",
    ] {
        let d = project(&format!("{inc}\nall:\n"));
        assert!(withheld(d.path(), ""), "{inc}");
    }
}

#[test]
fn include_cycles_terminate() {
    let d = project("include a.mk\n");
    fs::write(d.path().join("a.mk"), "include Makefile\n").unwrap();
    assert!(!withheld(d.path(), ""));
}

#[test]
fn an_included_directory_withholds() {
    let d = project("include mk\nall:\n");
    fs::create_dir_all(d.path().join("mk")).unwrap();
    assert!(withheld(d.path(), ""));
}

#[test]
fn logical_lines_join_continuations() {
    assert_eq!(
        logical_lines("a \\\nb\nc\n"),
        vec!["a  b".to_string(), "c".to_string()]
    );
}
