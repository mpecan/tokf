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
//! Ambiguity resolves toward leaving the command alone: a wrong "no" changes
//! what the project's recipes mean, a wrong "yes" only costs filtering.

mod just;
mod make;

use std::path::Path;

use super::bash_ast::ParsedCommand;
use crate::runtime::Runtime;

/// Decides whether a `make`/`just` invocation must keep the project's shell.
///
/// Holds no state beyond the working directory: the check only runs for a
/// segment a wrapper rule already claimed, so commands that are not `make` or
/// `just` never reach it, and a `make -C a && make -C b` compound needs each
/// segment judged on its own arguments anyway.
pub struct ShellGuard<'a> {
    /// Directory the command runs in, or `None` when it is unknown.
    cwd: Option<&'a Path>,
    verbose: bool,
}

impl<'a> ShellGuard<'a> {
    pub fn new(rt: &'a Runtime, verbose: bool) -> Self {
        Self {
            cwd: rt.cwd(),
            verbose,
        }
    }

    /// True when `command` — a segment a wrapper rule matched, env prefix
    /// already stripped — runs a task runner whose project sets its own
    /// shell, so the wrapper must not be applied.
    ///
    /// With no known working directory there is no project to inspect, and
    /// the wrapper applies as before.
    pub fn keeps_own_shell(&self, command: &str) -> bool {
        let Some(cwd) = self.cwd else {
            return false;
        };
        // The wrapper regex matched, so this is a `make`/`just` command; if
        // its words cannot be read, neither can its arguments, so do not
        // guess at which makefile or justfile it would use.
        let Some(words) = ParsedCommand::parse(command).and_then(|p| p.command_words()) else {
            return true;
        };
        let Some((program, args)) = words.split_first() else {
            return true;
        };
        let reason = match crate::config::extract_basename(program) {
            "make" => make::own_shell(cwd, args),
            "just" => just::own_shell(cwd, program, args),
            _ => None,
        };
        let Some(reason) = reason else {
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
}

/// The value of an option given as `--long=value`, `--long value`,
/// `-svalue` or `-s value`, advancing `i` past a separate value.
///
/// Shared by the make and just argument scans, which only need the handful
/// of options that select a makefile, justfile or directory.
fn option_value(args: &[String], i: &mut usize, short: &str, long: &[&str]) -> Option<String> {
    let arg = &args[*i];
    for name in long {
        if arg == name {
            *i += 1;
            return args.get(*i).cloned();
        }
        if let Some(value) = arg
            .strip_prefix(name)
            .and_then(|rest| rest.strip_prefix('='))
        {
            return Some(value.to_string());
        }
    }
    if arg == short {
        *i += 1;
        return args.get(*i).cloned();
    }
    arg.strip_prefix(short)
        .filter(|rest| !rest.is_empty() && !arg.starts_with("--"))
        .map(str::to_string)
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
            ("-f x.mk", Some("x.mk")),
            ("-fx.mk", Some("x.mk")),
            ("--file x.mk", Some("x.mk")),
            ("--file=x.mk", Some("x.mk")),
            ("--makefile=x.mk", Some("x.mk")),
            ("--force", None),
            ("check", None),
        ] {
            let args = words(cmd);
            let mut i = 0;
            assert_eq!(
                option_value(&args, &mut i, "-f", long).as_deref(),
                want,
                "{cmd}"
            );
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
    fn option_value_missing_value_is_none() {
        let args = words("-f");
        let mut i = 0;
        assert_eq!(option_value(&args, &mut i, "-f", &["--file"]), None);
    }
}
