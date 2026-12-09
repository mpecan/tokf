//! Does the Makefile a `make` command would read set its own shell?
//!
//! `make SHELL=tokf` on the command line overrides every `SHELL` assignment
//! in the makefile, and tokf runs unmatched lines with `sh -c`, so
//! `.SHELLFLAGS` is lost along with it. Either assignment means the project
//! chose how its recipe lines run.
//!
//! This reads the makefile text rather than asking make (`make -p` would
//! evaluate `$(shell …)` and could remake makefiles — running project code
//! on the hook path). Includes are followed when their path is literal; one
//! built from variables cannot be resolved without evaluating the makefile,
//! and is not followed.

use std::collections::HashSet;
use std::path::{Path, PathBuf};
use std::sync::LazyLock;

use regex::Regex;

use super::option_value;

/// The names GNU make tries, in order, when no `-f` is given.
const DEFAULT_MAKEFILES: [&str; 3] = ["GNUmakefile", "makefile", "Makefile"];

/// Bound on nested includes, so an include cycle cannot recurse forever
/// even if path normalisation lets a revisit through.
const MAX_INCLUDE_DEPTH: usize = 8;

/// An assignment to `SHELL` or `.SHELLFLAGS`: global, `override`/`export`ed,
/// or target-specific (`lint: SHELL := bash`). The leading class keeps
/// `MYSHELL =` and `$(SHELL)` references from matching.
static SHELL_ASSIGNMENT: LazyLock<Regex> = LazyLock::new(|| {
    #[allow(clippy::unwrap_used)] // a literal pattern, covered by the tests below
    Regex::new(r"(?:^|[\s:;])(?:SHELL|\.SHELLFLAGS)\s*(?::{1,3}=|[?+!]?=)").unwrap()
});

/// An `include`, `-include` or `sinclude` directive, capturing its targets.
static INCLUDE: LazyLock<Regex> = LazyLock::new(|| {
    #[allow(clippy::unwrap_used)] // a literal pattern, covered by the tests below
    Regex::new(r"^\s*(?:-include|sinclude|include)\s+(.+)$").unwrap()
});

/// Why the wrapper must not apply, or `None` when the makefile leaves make's
/// default shell alone.
pub(super) fn own_shell(cwd: &Path, args: &[String]) -> Option<String> {
    let (dir, files) = makefiles(cwd, args);
    let mut seen = HashSet::new();
    files
        .iter()
        .find_map(|file| scan(&dir, file, 0, &mut seen))
        .map(|file| format!("{} sets SHELL or .SHELLFLAGS", file.display()))
}

/// The directory make runs in and the makefiles it reads, from `-C` and `-f`.
///
/// `-C` is cumulative and applied before makefiles are read, so `-f` paths
/// resolve against the final directory, as GNU make does.
fn makefiles(cwd: &Path, args: &[String]) -> (PathBuf, Vec<PathBuf>) {
    let mut dir = cwd.to_path_buf();
    let mut named = Vec::new();
    let mut i = 0;
    while i < args.len() {
        if let Some(d) = option_value(args, &mut i, "-C", &["--directory"]) {
            dir = dir.join(d);
        } else if let Some(f) = option_value(args, &mut i, "-f", &["--file", "--makefile"]) {
            named.push(f);
        }
        i += 1;
    }
    let files = if named.is_empty() {
        DEFAULT_MAKEFILES
            .iter()
            .map(|name| dir.join(name))
            .find(|p| p.is_file())
            .into_iter()
            .collect()
    } else {
        named.iter().map(|f| dir.join(f)).collect()
    };
    (dir, files)
}

/// The first file, `file` or one it includes, that assigns the shell.
///
/// A file that cannot be read is skipped: make would fail on a missing
/// makefile itself, and `-include` exists precisely to tolerate absence.
fn scan(dir: &Path, file: &Path, depth: usize, seen: &mut HashSet<PathBuf>) -> Option<PathBuf> {
    if depth > MAX_INCLUDE_DEPTH || !seen.insert(file.to_path_buf()) {
        return None;
    }
    let text = std::fs::read_to_string(file).ok()?;
    let mut includes = Vec::new();
    for line in directive_lines(&text) {
        if SHELL_ASSIGNMENT.is_match(line) {
            return Some(file.to_path_buf());
        }
        if let Some(caps) = INCLUDE.captures(line) {
            includes.extend(literal_paths(&caps[1]).map(|p| dir.join(p)));
        }
    }
    includes
        .iter()
        .find_map(|inc| scan(dir, inc, depth + 1, seen))
}

/// The makefile's non-recipe lines with comments removed.
///
/// Recipe lines start with a tab and are shell, not make — `\tSHELL=x ./run`
/// there assigns nothing in make.
fn directive_lines(text: &str) -> impl Iterator<Item = &str> {
    text.lines()
        .filter(|line| !line.starts_with('\t'))
        .map(|line| line.split('#').next().unwrap_or_default())
}

/// The include targets that name a file outright: anything with a variable
/// reference or a glob would need make to evaluate it.
fn literal_paths(targets: &str) -> impl Iterator<Item = &str> {
    targets
        .split_whitespace()
        .filter(|t| !t.contains(['$', '*', '?', '[']))
}

#[cfg(test)]
#[allow(clippy::unwrap_used)]
mod tests {
    use std::fs;

    use tempfile::TempDir;

    use super::*;

    fn args(s: &str) -> Vec<String> {
        s.split_whitespace().map(str::to_string).collect()
    }

    fn check(dir: &Path, cmd_args: &str) -> bool {
        own_shell(dir, &args(cmd_args)).is_some()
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
        ] {
            assert!(SHELL_ASSIGNMENT.is_match(line), "{line}");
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
        let d = TempDir::new().unwrap();
        fs::write(d.path().join("Makefile"), "check:\n\tcargo test\n").unwrap();
        assert!(!check(d.path(), "check"));
    }

    #[test]
    fn no_makefile_is_default() {
        let d = TempDir::new().unwrap();
        assert!(!check(d.path(), "check"));
    }

    #[test]
    fn shell_assignment_is_detected() {
        let d = TempDir::new().unwrap();
        fs::write(d.path().join("Makefile"), "SHELL := bash\ncheck:\n\ttrue\n").unwrap();
        assert!(check(d.path(), "check"));
    }

    #[test]
    fn shellflags_alone_is_detected() {
        let d = TempDir::new().unwrap();
        fs::write(d.path().join("makefile"), ".SHELLFLAGS := -ec\n").unwrap();
        assert!(check(d.path(), ""));
    }

    #[test]
    fn commented_and_recipe_assignments_are_ignored() {
        let d = TempDir::new().unwrap();
        fs::write(
            d.path().join("Makefile"),
            "# SHELL := bash\nrun:\n\tSHELL=zsh ./x\n",
        )
        .unwrap();
        assert!(!check(d.path(), "run"));
    }

    #[test]
    fn gnumakefile_takes_precedence() {
        let d = TempDir::new().unwrap();
        fs::write(d.path().join("GNUmakefile"), "all:\n\ttrue\n").unwrap();
        fs::write(d.path().join("Makefile"), "SHELL := bash\n").unwrap();
        assert!(!check(d.path(), ""));
    }

    #[test]
    fn directory_and_file_options_are_followed() {
        let d = TempDir::new().unwrap();
        let sub = d.path().join("sub");
        fs::create_dir_all(&sub).unwrap();
        fs::write(sub.join("Makefile"), "SHELL := bash\n").unwrap();
        fs::write(sub.join("build.mk"), "all:\n\ttrue\n").unwrap();
        assert!(check(d.path(), "-C sub check"));
        assert!(check(d.path(), "--directory=sub"));
        assert!(!check(d.path(), "-C sub -f build.mk"));
        assert!(check(d.path(), "-f sub/Makefile"));
    }

    #[test]
    fn literal_includes_are_followed() {
        let d = TempDir::new().unwrap();
        fs::create_dir_all(d.path().join("mk")).unwrap();
        fs::write(d.path().join("Makefile"), "include mk/common.mk\nall:\n").unwrap();
        fs::write(d.path().join("mk/common.mk"), "-include mk/shell.mk\n").unwrap();
        fs::write(d.path().join("mk/shell.mk"), "SHELL := bash\n").unwrap();
        assert!(check(d.path(), ""));
    }

    #[test]
    fn include_cycles_terminate() {
        let d = TempDir::new().unwrap();
        fs::write(d.path().join("Makefile"), "include a.mk\n").unwrap();
        fs::write(d.path().join("a.mk"), "include Makefile\n").unwrap();
        assert!(!check(d.path(), ""));
    }

    #[test]
    fn variable_and_glob_includes_are_not_followed() {
        assert_eq!(
            literal_paths("a.mk $(DIR)/b.mk *.mk c?.mk d.mk").collect::<Vec<_>>(),
            vec!["a.mk", "d.mk"]
        );
    }
}
