//! Does the justfile a `just` command would read set its own shell?
//!
//! `just --shell tokf` replaces the justfile's `set shell := […]` outright.
//! The justfile itself is read first: a top-level `set shell` settles it
//! without starting a process, and a justfile with no `import` or `mod`
//! cannot get a shell setting from anywhere else.
//!
//! Only when the justfile pulls in other files is just asked, through
//! `just --dump --dump-format json`, which reports the effective settings of
//! the root and every module. A dump parses the justfile without evaluating
//! it — backticks and recipes are not run — so this executes no project code.

use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::sync::LazyLock;

use regex::Regex;
use serde_json::Value;

use super::option_value;

/// A top-level shell setting. Settings must start at column 0; indented
/// lines are recipe bodies.
static SET_SHELL: LazyLock<Regex> = LazyLock::new(|| {
    #[allow(clippy::unwrap_used)] // a literal pattern, covered by the tests below
    Regex::new(r"(?m)^set\s+shell\b").unwrap()
});

/// The Windows-only shell settings, which matter only where just honours them.
static SET_WINDOWS_SHELL: LazyLock<Regex> = LazyLock::new(|| {
    #[allow(clippy::unwrap_used)] // a literal pattern, covered by the tests below
    Regex::new(r"(?m)^set\s+windows-(?:shell|powershell)\b").unwrap()
});

/// An `import` or `mod` statement: another file whose settings may apply.
static SUBFILE: LazyLock<Regex> = LazyLock::new(|| {
    #[allow(clippy::unwrap_used)] // a literal pattern, covered by the tests below
    Regex::new(r"(?m)^(?:import|mod)\??\s").unwrap()
});

/// Why the wrapper must not apply, or `None` when the recipes would run
/// under just's default `sh -cu` anyway.
///
/// `program` is the command word as typed, so a dump asks the same `just`
/// the command would run.
pub(super) fn own_shell(cwd: &Path, program: &str, args: &[String]) -> Option<String> {
    let justfile = justfile(cwd, args)?;
    let Ok(text) = std::fs::read_to_string(&justfile) else {
        return Some(format!("{} could not be read", justfile.display()));
    };
    if text_sets_shell(&text) {
        return Some(format!("{} sets `set shell`", justfile.display()));
    }
    if !SUBFILE.is_match(&text) {
        return None;
    }
    match dump(cwd, program, &justfile) {
        Some(json) if !dump_sets_shell(&json) => None,
        Some(_) => Some(format!(
            "{} sets a shell in an imported file or module",
            justfile.display()
        )),
        None => Some(format!(
            "{} imports other files and `just --dump` could not report their settings",
            justfile.display()
        )),
    }
}

/// The justfile `just` would use: the one named by `-f`/`--justfile`, else
/// the nearest `justfile` (any case) or `.justfile` in `cwd` or above it.
///
/// `None` means there is no justfile at all. just fails on its own then, so
/// the wrapper changes nothing and keeps today's behaviour.
fn justfile(cwd: &Path, args: &[String]) -> Option<PathBuf> {
    let mut i = 0;
    while i < args.len() {
        if let Some(f) = option_value(args, &mut i, "-f", &["--justfile"]) {
            return Some(cwd.join(f)).filter(|p| p.is_file());
        }
        i += 1;
    }
    cwd.ancestors().find_map(justfile_in)
}

/// The justfile in `dir`, matching just's own case-insensitive lookup.
fn justfile_in(dir: &Path) -> Option<PathBuf> {
    std::fs::read_dir(dir)
        .ok()?
        .filter_map(Result::ok)
        .find(|entry| {
            let name = entry.file_name().to_string_lossy().to_lowercase();
            (name == "justfile" || name == ".justfile") && entry.path().is_file()
        })
        .map(|entry| entry.path())
}

fn text_sets_shell(text: &str) -> bool {
    SET_SHELL.is_match(text) || (cfg!(windows) && SET_WINDOWS_SHELL.is_match(text))
}

/// Run `just --dump --dump-format json` against `justfile`.
///
/// A program typed with a path resolves against the command's directory, as
/// the shell would; a bare `just` is looked up on `PATH`.
fn dump(cwd: &Path, program: &str, justfile: &Path) -> Option<Value> {
    let program = if program.contains(['/', '\\']) {
        cwd.join(program)
    } else {
        PathBuf::from(program)
    };
    let output = Command::new(program)
        .arg("--justfile")
        .arg(justfile)
        .args(["--dump", "--dump-format", "json"])
        .current_dir(cwd)
        .stdin(Stdio::null())
        .stderr(Stdio::null())
        .output()
        .ok()?;
    if !output.status.success() {
        return None;
    }
    serde_json::from_slice(&output.stdout).ok()
}

/// True when the dumped justfile, or any module beneath it, sets a shell.
///
/// Every module counts, because `just mod::recipe` runs under that module's
/// settings and the command line does not reliably say which recipe runs.
fn dump_sets_shell(json: &Value) -> bool {
    let settings = &json["settings"];
    let own = !settings["shell"].is_null()
        || (cfg!(windows)
            && (!settings["windows_shell"].is_null()
                || settings["windows_powershell"].as_bool() == Some(true)));
    own || json["modules"]
        .as_object()
        .is_some_and(|modules| modules.values().any(dump_sets_shell))
}

#[cfg(test)]
#[allow(clippy::unwrap_used)]
mod tests {
    use std::fs;

    use serde_json::json;
    use tempfile::TempDir;

    use super::*;

    fn args(s: &str) -> Vec<String> {
        s.split_whitespace().map(str::to_string).collect()
    }

    /// `just` cannot be on the `PATH` under this name, so any test that
    /// reaches the dump fails it — and must land on "leave alone".
    const NO_JUST: &str = "tokf-test-no-such-just";

    #[test]
    fn no_justfile_is_default() {
        let d = TempDir::new().unwrap();
        assert_eq!(own_shell(d.path(), NO_JUST, &args("test")), None);
    }

    #[test]
    fn justfile_without_shell_is_default() {
        let d = TempDir::new().unwrap();
        fs::write(d.path().join("justfile"), "test:\n    cargo test\n").unwrap();
        assert_eq!(own_shell(d.path(), NO_JUST, &args("test")), None);
    }

    #[test]
    fn set_shell_is_detected_without_just() {
        let d = TempDir::new().unwrap();
        fs::write(
            d.path().join("justfile"),
            "set shell := [\"bash\", \"-euo\", \"pipefail\", \"-c\"]\n\ntest:\n    false | true\n",
        )
        .unwrap();
        assert!(own_shell(d.path(), NO_JUST, &args("test")).is_some());
    }

    #[test]
    fn justfile_is_found_in_a_parent_and_in_any_case() {
        let d = TempDir::new().unwrap();
        let nested = d.path().join("a").join("b");
        fs::create_dir_all(&nested).unwrap();
        fs::write(
            d.path().join("Justfile"),
            "set shell := [\"bash\", \"-c\"]\n",
        )
        .unwrap();
        assert!(own_shell(&nested, NO_JUST, &[]).is_some());
    }

    #[test]
    fn dot_justfile_is_found() {
        let d = TempDir::new().unwrap();
        fs::write(
            d.path().join(".justfile"),
            "set shell := [\"bash\", \"-c\"]\n",
        )
        .unwrap();
        assert!(own_shell(d.path(), NO_JUST, &[]).is_some());
    }

    #[test]
    fn explicit_justfile_option_is_used() {
        let d = TempDir::new().unwrap();
        fs::write(d.path().join("justfile"), "test:\n    true\n").unwrap();
        fs::write(
            d.path().join("ci.just"),
            "set shell := [\"bash\", \"-c\"]\n",
        )
        .unwrap();
        assert!(own_shell(d.path(), NO_JUST, &args("-f ci.just test")).is_some());
        assert!(own_shell(d.path(), NO_JUST, &args("--justfile=ci.just")).is_some());
        assert_eq!(own_shell(d.path(), NO_JUST, &args("test")), None);
    }

    #[test]
    fn imports_without_a_usable_just_leave_the_command_alone() {
        let d = TempDir::new().unwrap();
        fs::write(d.path().join("justfile"), "import 'common.just'\n").unwrap();
        fs::write(
            d.path().join("common.just"),
            "set shell := [\"bash\", \"-c\"]\n",
        )
        .unwrap();
        assert!(own_shell(d.path(), NO_JUST, &[]).is_some());
    }

    #[test]
    fn indented_lines_are_recipe_bodies() {
        assert!(!text_sets_shell("r:\n    set shell foo\n"));
        assert!(!SUBFILE.is_match("r:\n    import os\n"));
        assert!(SUBFILE.is_match("mod? tools\n"));
        assert!(SUBFILE.is_match("import? 'x.just'\n"));
        assert!(!SUBFILE.is_match("modules := 'x'\n"));
    }

    #[test]
    fn dump_shapes() {
        assert!(!dump_sets_shell(
            &json!({"settings": {"shell": null}, "modules": {}})
        ));
        assert!(dump_sets_shell(
            &json!({"settings": {"shell": {"command": "bash", "arguments": ["-c"]}}})
        ));
        // A shell set only in a nested module still counts.
        assert!(dump_sets_shell(&json!({
            "settings": {"shell": null},
            "modules": {"a": {"settings": {"shell": null}, "modules": {
                "b": {"settings": {"shell": {"command": "zsh", "arguments": ["-c"]}}}
            }}}
        })));
    }

    #[test]
    fn windows_settings_count_only_on_windows() {
        let json = json!({"settings": {"shell": null, "windows_shell": {"command": "pwsh"}}});
        assert_eq!(dump_sets_shell(&json), cfg!(windows));
        assert_eq!(
            text_sets_shell("set windows-powershell := true\n"),
            cfg!(windows)
        );
    }
}
