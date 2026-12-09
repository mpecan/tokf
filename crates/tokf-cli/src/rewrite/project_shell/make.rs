//! Does the Makefile a `make` command would read set its own shell?
//!
//! `make SHELL=tokf` on the command line overrides every `SHELL` assignment
//! in the makefile, and tokf runs unmatched lines with `sh -c`, so
//! `.SHELLFLAGS` is lost along with it. Either assignment means the project
//! chose how its recipe lines run.
//!
//! This reads the makefile text rather than asking make: `make -p` would
//! evaluate `$(shell …)` and could remake makefiles, running project code
//! from the hook. Anything only make could resolve — an include built from
//! variables, a combined `-sC dir` — withholds the wrapper.

use std::collections::HashSet;
use std::path::{Path, PathBuf};
use std::sync::LazyLock;

use regex::Regex;

use super::{MAX_DEPTH, Opt, Verdict, option_value, read_project_file, unresolved};

/// The names GNU make tries, in order, when no `-f` is given.
const DEFAULT_MAKEFILES: [&str; 3] = ["GNUmakefile", "makefile", "Makefile"];

/// Directories GNU make searches for a relative include after `-I` ones.
const SYSTEM_INCLUDE_DIRS: [&str; 3] = ["/usr/local/include", "/usr/gnu/include", "/usr/include"];

/// Long options that name a directory or makefile. GNU make accepts any
/// unambiguous prefix of these (`--dir=sub`), which is not followed.
const PATH_LONG_OPTIONS: [&str; 4] = ["--directory", "--file", "--makefile", "--include-dir"];

/// An assignment to `SHELL` or `.SHELLFLAGS`: global, `override`/`export`ed,
/// or target-specific (`lint: SHELL := bash`). The leading class keeps
/// `MYSHELL =` and `$(SHELL)` references from matching.
///
/// Tab-led lines are scanned too: make reads them as makefile syntax outside
/// a rule (an `ifeq` body indented with a tab). A tab-led recipe line such
/// as `$(MAKE) SHELL=$(SHELL)` also matches — a false positive that only
/// costs filtering, the safe direction.
static SHELL_ASSIGNMENT: LazyLock<Regex> = LazyLock::new(|| {
    #[allow(clippy::unwrap_used)] // a literal pattern, covered by the tests below
    Regex::new(r"(?:^|[\s:;])(?:SHELL|\.SHELLFLAGS)\s*(?::{1,3}=|[?+!]?=)").unwrap()
});

/// A multi-line `define SHELL` … `endef`, with any modifiers and operator.
static SHELL_DEFINE: LazyLock<Regex> = LazyLock::new(|| {
    #[allow(clippy::unwrap_used)] // a literal pattern, covered by the tests below
    Regex::new(r"^\s*(?:(?:override|export|private)\s+)*define\s+(?:SHELL|\.SHELLFLAGS)(?:\s|$)")
        .unwrap()
});

/// An `include`, `-include` or `sinclude` directive, capturing the
/// directive and its targets.
static INCLUDE: LazyLock<Regex> = LazyLock::new(|| {
    #[allow(clippy::unwrap_used)] // a literal pattern, covered by the tests below
    Regex::new(r"^\s*(-include|sinclude|include)\s+(.+)$").unwrap()
});

/// Where make runs and what it reads, as far as the command line says.
#[derive(Default)]
struct Invocation {
    dir: PathBuf,
    files: Vec<PathBuf>,
    include_dirs: Vec<PathBuf>,
}

/// Why the wrapper must not apply, or `None` when the makefile leaves make's
/// default shell alone.
pub(super) fn own_shell(cwd: &Path, args: &[String]) -> Verdict {
    let inv = match invocation(cwd, args) {
        Ok(inv) => inv,
        Err(reason) => return Some(reason),
    };
    let mut seen = HashSet::new();
    inv.files
        .iter()
        .find_map(|file| scan(&inv, file, 0, &mut seen))
}

/// Read `-C`, `-f` and `-I` from the command line.
///
/// `-C` is cumulative and applied before makefiles are read, so `-f` and
/// `-I` paths resolve against the final directory, as GNU make does.
fn invocation(cwd: &Path, args: &[String]) -> Result<Invocation, String> {
    let mut inv = Invocation {
        dir: cwd.to_path_buf(),
        ..Invocation::default()
    };
    let (mut files, mut includes) = (Vec::new(), Vec::new());
    let mut i = 0;
    while i < args.len() && args[i] != "--" {
        let found = [
            ("-C", &["--directory"][..]),
            ("-f", &["--file", "--makefile"][..]),
            ("-I", &["--include-dir"][..]),
        ]
        .iter()
        .find_map(
            |(short, long)| match option_value(args, &mut i, short, long) {
                Opt::No => None,
                opt => Some((*short, opt)),
            },
        );
        match found {
            Some((_, Opt::Missing)) => return Err("an option is missing its value".to_string()),
            Some((short, Opt::Value(v))) => {
                if let Some(reason) = unresolved(&v) {
                    return Err(reason);
                }
                match short {
                    "-f" if v == "-" => {
                        return Err("the makefile is read from stdin".to_string());
                    }
                    "-C" => inv.dir = inv.dir.join(v),
                    "-f" => files.push(v),
                    _ => includes.push(v),
                }
            }
            _ => check_argument(&args[i])?,
        }
        i += 1;
    }
    inv.files = if files.is_empty() {
        default_makefile(&inv.dir).into_iter().collect()
    } else {
        files.iter().map(|f| inv.dir.join(f)).collect()
    };
    inv.include_dirs = includes.iter().map(|d| inv.dir.join(d)).collect();
    Ok(inv)
}

/// Reject an argument whose meaning tokf cannot pin down: an unparsed
/// option spelling (see [`check_unfollowed`]) or a target the shell expands
/// (`make $MAKE_ARGS all`), which may become `-f other.mk`. Assignments
/// (`ARGS=$X`) and other options (`-j$(nproc)`) cannot select a makefile.
fn check_argument(arg: &str) -> Result<(), String> {
    if arg.starts_with('-') {
        return check_unfollowed(arg);
    }
    let assignment = arg.split_once('=').is_some_and(|(name, _)| {
        !name.is_empty()
            && name
                .chars()
                .all(|c| c.is_ascii_alphanumeric() || matches!(c, '_' | '.' | '-'))
    });
    match unresolved(arg) {
        Some(reason) if !assignment => Err(reason),
        _ => Ok(()),
    }
}

/// Reject option spellings that may name a directory or makefile but are not
/// parsed: `-C`/`-f`/`-I` inside a cluster (`-sC sub`) and abbreviated long
/// options (`--dir=sub`). A cluster that merely contains those letters in a
/// value (`-ofile.c`) is also rejected — a false positive costing filtering.
fn check_unfollowed(arg: &str) -> Result<(), String> {
    let unfollowed = arg.strip_prefix("--").map_or_else(
        || arg.strip_prefix('-').is_some_and(cluster_selects_path),
        abbreviates_path_option,
    );
    if unfollowed {
        Err(format!(
            "`{arg}` may select a directory or makefile tokf does not follow"
        ))
    } else {
        Ok(())
    }
}

/// True for a short-option cluster with `-C`, `-f` or `-I` after its first
/// letter (`sC`, `kf`). A lone letter, or one leading the cluster, is the
/// option itself and is parsed by [`option_value`].
fn cluster_selects_path(cluster: &str) -> bool {
    cluster
        .chars()
        .skip(1)
        .any(|c| matches!(c, 'C' | 'f' | 'I'))
}

/// True for a long option (without its `--`) that abbreviates, but does not
/// spell out, one that names a directory or makefile: `dir=sub`, `fi`.
fn abbreviates_path_option(long: &str) -> bool {
    let name = format!("--{}", long.split('=').next().unwrap_or_default());
    name.len() > 2
        && PATH_LONG_OPTIONS
            .iter()
            .any(|full| *full != name && full.starts_with(&name))
}

/// The makefile make reads by default, matched by exact name so the reason
/// reports the file as it is spelled on disk.
fn default_makefile(dir: &Path) -> Option<PathBuf> {
    let names: HashSet<String> = std::fs::read_dir(dir)
        .ok()?
        .filter_map(Result::ok)
        .map(|e| e.file_name().to_string_lossy().into_owned())
        .collect();
    DEFAULT_MAKEFILES
        .iter()
        .find(|name| names.contains(**name))
        .map(|name| dir.join(name))
}

/// Why `file`, or one it includes, means the wrapper must be withheld.
///
/// A file that does not exist is skipped: make fails on a missing makefile
/// by itself, and `-include` exists precisely to tolerate absence.
fn scan(inv: &Invocation, file: &Path, depth: usize, seen: &mut HashSet<PathBuf>) -> Verdict {
    if depth > MAX_DEPTH {
        return Some(format!(
            "{} nests includes too deeply to follow",
            file.display()
        ));
    }
    if !seen.insert(file.to_path_buf()) {
        return None;
    }
    let text = match read_project_file(file) {
        Err(reason) => return Some(reason),
        Ok(None) => return None,
        Ok(Some(text)) => text,
    };
    let mut includes = Vec::new();
    for line in logical_lines(&text) {
        let code = line.split('#').next().unwrap_or_default();
        if SHELL_ASSIGNMENT.is_match(code) || SHELL_DEFINE.is_match(code) {
            return Some(format!("{} sets SHELL or .SHELLFLAGS", file.display()));
        }
        let Some(caps) = INCLUDE.captures(code) else {
            continue;
        };
        let optional = &caps[1] != "include";
        for target in caps[2].split_whitespace() {
            // `~` is expanded by make itself, like a variable or a glob, and
            // a backslash escapes a space inside one name (`shell\ x.mk`),
            // which splitting on whitespace would get wrong.
            if target.contains(['$', '*', '?', '[', '\\']) || target.starts_with('~') {
                return Some(format!(
                    "{} includes `{target}`, which only make can resolve",
                    file.display()
                ));
            }
            // A missing required include must be generated by a rule (or
            // make fails), so its contents are unknown rather than empty. A
            // missing `-include` is skipped: it is usually a dependency file
            // that is not there yet (`-include .depend`), and withholding on
            // it would stop filtering for most C projects.
            let Some(found) = resolve_include(inv, target) else {
                if optional {
                    continue;
                }
                return Some(format!(
                    "{} includes `{target}`, which does not exist yet; make may generate it",
                    file.display()
                ));
            };
            includes.push(found);
        }
    }
    includes
        .iter()
        .find_map(|inc| scan(inv, inc, depth + 1, seen))
}

/// Where make would find a literal include: the make directory, then `-I`
/// directories, then the system include directories.
fn resolve_include(inv: &Invocation, target: &str) -> Option<PathBuf> {
    std::iter::once(inv.dir.clone())
        .chain(inv.include_dirs.iter().cloned())
        .chain(SYSTEM_INCLUDE_DIRS.iter().map(PathBuf::from))
        .map(|dir| dir.join(target))
        .find(|p| p.exists())
}

/// The makefile's logical lines: make joins a line ending in a backslash
/// with the next before reading any directive.
fn logical_lines(text: &str) -> Vec<String> {
    let mut lines = Vec::new();
    let mut current = String::new();
    for line in text.lines() {
        if let Some(head) = line.strip_suffix('\\') {
            current.push_str(head);
            current.push(' ');
        } else {
            current.push_str(line);
            lines.push(std::mem::take(&mut current));
        }
    }
    if !current.is_empty() {
        lines.push(current);
    }
    lines
}

#[cfg(test)]
#[path = "make_tests.rs"]
mod tests;
