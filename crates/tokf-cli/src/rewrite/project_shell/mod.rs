//! The project-shell guard for the `make` and `just` wrapper rewrites.
//!
//! The built-in wrappers route every recipe line through tokf by naming tokf
//! as the task runner's shell: `make SHELL=tokf …` and
//! `just --shell tokf --shell-arg -cu …`. Both of those **replace** whatever
//! shell the project configured rather than wrapping it, and tokf hands any
//! line it does not filter to plain `sh -c`. So a project that asked for
//! `bash -euo pipefail`, or for `mise exec -- bash` to pin its toolchain,
//! silently loses all of it — and with `pipefail` gone, a failing
//! `cmd | tail` recipe line reports success (#476).
//!
//! The guard leaves the command alone when the project chooses its own
//! shell. When it does not, the runner would have used its default `sh`
//! anyway, so the wrapper changes nothing about what a recipe line means and
//! keeps filtering it.
//!
//! **The guard fails closed.** A wrong "default shell" changes what the
//! project's recipes mean; a wrong "own shell" only costs filtering. So
//! anything it cannot resolve for certain — a `$VAR` path, an include built
//! from variables, an earlier `cd`, an unreadable file — withholds the
//! wrapper. Only a project file that was read in full and sets no shell lets
//! it through.
//!
//! **It never executes anything.** Rewriting runs in a pre-execution hook,
//! before the user has approved the command, so the guard only reads files.

mod just;
mod make;

use std::path::Path;

use super::SegmentRules;
use super::bash_ast::ParsedCommand;
use super::rules::apply_rules;
use crate::runtime::Runtime;

/// Largest project file the guard will read. Real makefiles and justfiles are
/// far smaller; the cap keeps a pathological include (a huge generated file)
/// from stalling the hook. A larger file withholds the wrapper.
const MAX_FILE_BYTES: u64 = 4 * 1024 * 1024;

/// Bound on nested includes/imports, so a cycle the `seen` set misses cannot
/// recurse forever. Exceeding it withholds the wrapper.
const MAX_DEPTH: usize = 8;

/// Why the wrapper must be withheld; `None` means the project uses the
/// runner's default shell and the wrapper is safe.
type Verdict = Option<String>;

/// Apply the built-in `make`/`just` wrapper to `cmd`, unless the project
/// sets its own shell — which the wrapper would replace, not wrap (#476).
///
/// A withheld wrapper falls through to ordinary filter matching, so a filter
/// written for the runner's whole output still applies.
pub(super) fn apply_wrapper(rules: &SegmentRules<'_>, cmd: &str) -> Option<String> {
    let wrapped = apply_rules(rules.wrapper, cmd)?;
    (!rules.shell_guard.keeps_own_shell(cmd)).then_some(wrapped)
}

/// Decides whether a `make`/`just` invocation must keep the project's shell.
///
/// Only consulted for a segment a wrapper rule already claimed, so commands
/// that are not `make` or `just` never reach it.
pub struct ShellGuard<'a> {
    /// Directory the command runs in, or `None` when it is unknown.
    cwd: Option<&'a Path>,
    /// True when some segment of the command line changes directory, so the
    /// directory a later `make`/`just` runs in is not `cwd`.
    dir_changed: bool,
    /// True when the command line mentions `MAKEFILES`: make reads the files
    /// it names before the makefile, and an env prefix or `export` is not
    /// something the guard resolves.
    makefiles_set: bool,
    verbose: bool,
}

impl<'a> ShellGuard<'a> {
    pub fn new(rt: &'a Runtime, segments: &[(String, String)], verbose: bool) -> Self {
        Self {
            cwd: rt.cwd(),
            dir_changed: segments.iter().any(|(seg, _)| changes_directory(seg)),
            makefiles_set: segments.iter().any(|(seg, _)| seg.contains("MAKEFILES")),
            verbose,
        }
    }

    /// True when `command` — a segment a wrapper rule matched, env prefix
    /// already stripped — must run without the wrapper.
    pub fn keeps_own_shell(&self, command: &str) -> bool {
        let Some(reason) = self.verdict(command) else {
            return false;
        };
        if self.verbose {
            eprintln!(
                "[tokf] wrapper rewrite skipped: {reason}; leaving the command unrewritten \
                 so recipes keep the project's shell"
            );
        }
        true
    }

    fn verdict(&self, command: &str) -> Verdict {
        let Some(cwd) = self.cwd else {
            return Some("the working directory is unknown".to_string());
        };
        // Splitting is per segment, but `cd sub && make` runs make in `sub`.
        // Rather than model `cd` (relative paths, `-`, `$VAR`, `pushd`
        // stacks), withhold: the command still runs, just unfiltered.
        if self.dir_changed {
            return Some("the command changes directory before running it".to_string());
        }
        let Some(words) = ParsedCommand::parse(command).and_then(|p| p.command_words()) else {
            return Some("the command could not be parsed".to_string());
        };
        let Some((program, args)) = words.split_first() else {
            return Some("the command could not be parsed".to_string());
        };
        match crate::config::extract_basename(program) {
            "make" if self.makefiles_set => {
                Some("`MAKEFILES` names extra makefiles that tokf does not follow".to_string())
            }
            "make" => make::own_shell(cwd, args),
            "just" => just::own_shell(cwd, args),
            _ => None,
        }
    }
}

/// True when a segment runs a builtin that changes the working directory,
/// directly or behind `command`/`builtin` (`command cd sub`).
///
/// A segment that is not a simple command (`{ cd sub; }`, `if …; then cd
/// sub; fi`) or cannot be parsed counts when `cd`, `pushd` or `popd`
/// appears anywhere in it: modelling compound commands is not worth it.
fn changes_directory(segment: &str) -> bool {
    let is_cd = |name: &str| matches!(name, "cd" | "pushd" | "popd");
    let Some(words) = ParsedCommand::parse(segment.trim()).and_then(|p| p.command_words()) else {
        return segment
            .split(|c: char| {
                c.is_whitespace() || matches!(c, ';' | '&' | '|' | '(' | ')' | '{' | '}')
            })
            .any(is_cd);
    };
    words
        .iter()
        .map(|w| crate::config::extract_basename(w))
        .find(|w| !matches!(*w, "command" | "builtin") && !w.starts_with('-'))
        .is_some_and(is_cd)
}

/// The outcome of looking for an option's value at `args[*i]`.
#[derive(Debug, PartialEq, Eq)]
enum Opt {
    /// `args[*i]` is not this option.
    No,
    /// The option, with its value. `*i` is left on the value's argument.
    Value(String),
    /// The option with no value after it: the runner will reject the
    /// command itself, so the guard need not decide anything.
    Missing,
}

/// Match an option given as `--long=value`, `--long value`, `-svalue` or
/// `-s value`, advancing `i` past a separate value.
fn option_value(args: &[String], i: &mut usize, short: &str, long: &[&str]) -> Opt {
    let Some(arg) = args.get(*i) else {
        return Opt::No;
    };
    let separate = |i: &mut usize| {
        *i += 1;
        args.get(*i).map_or(Opt::Missing, |v| Opt::Value(v.clone()))
    };
    for name in long {
        if arg == name {
            return separate(i);
        }
        if let Some(value) = arg
            .strip_prefix(name)
            .and_then(|rest| rest.strip_prefix('='))
        {
            return Opt::Value(value.to_string());
        }
    }
    if arg == short {
        return separate(i);
    }
    match arg.strip_prefix(short) {
        Some(rest) if !rest.is_empty() && !arg.starts_with("--") => Opt::Value(rest.to_string()),
        _ => Opt::No,
    }
}

/// Why `value`, a path from the command line, cannot be resolved without
/// the shell: parameter or command expansion, a glob or brace expansion
/// (`-C build-*`), a `~` home directory, or
/// quoting left inside the word (`--file="build.mk"`, `shell\ x.mk`) —
/// `command_words` strips only quotes around a whole word.
fn unresolved(value: &str) -> Verdict {
    let shell_syntax = ['$', '`', '\'', '"', '\\', '*', '?', '[', '{'];
    (value.contains(shell_syntax) || value.starts_with('~')).then(|| {
        format!("`{value}` is quoted or expanded by the shell, so the file it names is not known")
    })
}

/// Read a project file for scanning, failing closed.
///
/// `Ok(None)` when it does not exist (the caller decides what absence
/// means); `Err(reason)` when it exists but cannot be read in full — not a
/// regular file, too large, or unreadable. Bytes are decoded lossily: the
/// directives the guard looks for are ASCII, and a stray Latin-1 comment
/// must not hide them.
fn read_project_file(path: &Path) -> Result<Option<String>, String> {
    let Ok(meta) = std::fs::metadata(path) else {
        return Ok(None);
    };
    if !meta.is_file() {
        return Err(format!("{} is not a regular file", path.display()));
    }
    if meta.len() > MAX_FILE_BYTES {
        return Err(format!("{} is too large to inspect", path.display()));
    }
    std::fs::read(path)
        .map(|bytes| Some(String::from_utf8_lossy(&bytes).into_owned()))
        .map_err(|e| format!("{} could not be read ({e})", path.display()))
}

#[cfg(test)]
#[allow(clippy::unwrap_used)]
mod tests {
    use super::*;

    fn words(s: &str) -> Vec<String> {
        s.split_whitespace().map(str::to_string).collect()
    }

    #[test]
    fn option_value_forms() {
        let long = &["--file", "--makefile"];
        for (cmd, want) in [
            ("-f x.mk", Opt::Value("x.mk".into())),
            ("-fx.mk", Opt::Value("x.mk".into())),
            ("--file x.mk", Opt::Value("x.mk".into())),
            ("--file=x.mk", Opt::Value("x.mk".into())),
            ("--makefile=x.mk", Opt::Value("x.mk".into())),
            ("-f", Opt::Missing),
            ("--file", Opt::Missing),
            ("--force", Opt::No),
            ("check", Opt::No),
        ] {
            let args = words(cmd);
            let mut i = 0;
            assert_eq!(option_value(&args, &mut i, "-f", long), want, "{cmd}");
        }
    }

    #[test]
    fn option_value_advances_past_a_separate_value() {
        let args = words("-f x.mk check");
        let mut i = 0;
        option_value(&args, &mut i, "-f", &["--file"]);
        assert_eq!(i, 1);
    }

    #[test]
    fn option_value_past_the_end_is_not_an_option() {
        // Asking again after a missing value must not index out of bounds.
        let args = words("-C");
        let mut i = 1;
        assert_eq!(option_value(&args, &mut i, "-f", &["--file"]), Opt::No);
    }

    #[test]
    fn unresolved_paths() {
        assert!(unresolved("$PROJECT").is_some());
        assert!(unresolved("${DIR}/x").is_some());
        assert!(unresolved("`pwd`").is_some());
        assert!(unresolved("~/x").is_some());
        assert!(unresolved("\"build.mk\"").is_some());
        assert!(unresolved("'b.mk'").is_some());
        assert!(unresolved("a\\ b.mk").is_some());
        assert!(unresolved("build-*").is_some());
        assert!(unresolved("b?").is_some());
        assert!(unresolved("{a,b}").is_some());
        assert!(unresolved("sub/dir").is_none());
    }

    #[test]
    fn directory_changing_segments() {
        assert!(changes_directory("cd sub"));
        assert!(changes_directory(" pushd ../x"));
        assert!(changes_directory("popd"));
        assert!(changes_directory("command cd sub"));
        assert!(changes_directory("builtin cd sub"));
        assert!(changes_directory("command -p cd sub"));
        assert!(!changes_directory("command make check"));
        assert!(!changes_directory("make check"));
        assert!(!changes_directory("cdk deploy"));
        assert!(changes_directory("{ cd sub; }"));
        assert!(changes_directory("if [ -d sub ]; then cd sub; fi"));
        assert!(!changes_directory("{ make a; make b; }"));
    }

    #[test]
    fn reading_a_directory_fails_closed() {
        let d = tempfile::TempDir::new().unwrap();
        assert!(read_project_file(d.path()).is_err());
        assert_eq!(read_project_file(&d.path().join("absent")), Ok(None));
    }

    #[test]
    fn non_utf8_is_read_lossily() {
        let d = tempfile::TempDir::new().unwrap();
        let p = d.path().join("Makefile");
        std::fs::write(&p, b"# caf\xe9\nSHELL := bash\n").unwrap();
        assert!(
            read_project_file(&p)
                .unwrap()
                .unwrap()
                .contains("SHELL := bash")
        );
    }
}
