//! Does the justfile a `just` command would read set its own shell?
//!
//! `just --shell tokf` replaces the justfile's `set shell := […]` outright.
//! The justfile is read as text, and so is every file it pulls in with
//! `import` or `mod`: a module's `set shell` governs its own recipes, and the
//! command line does not reliably say which recipe runs, so any of them
//! counts.
//!
//! Nothing is executed. An earlier version asked `just --dump` for the
//! effective settings, but that runs whichever `just` the command names —
//! `./just` included — from the hook, before the command is approved.

use std::collections::HashSet;
use std::path::{Path, PathBuf};
use std::sync::LazyLock;

use regex::Regex;

use super::{MAX_DEPTH, Opt, Verdict, option_value, read_project_file, unresolved};

/// just options that take a separate value, so that value is not mistaken
/// for the recipe. An option missing here makes its value look like the
/// recipe, which only ends the option scan early.
const VALUE_OPTIONS: &[&str] = &[
    "--alias-style",
    "--ceiling",
    "--chooser",
    "--color",
    "--command-color",
    "--completions",
    "--dotenv-filename",
    "--dotenv-path",
    "--dump-format",
    "--group",
    "--list-heading",
    "--list-prefix",
    "--request",
    "--shell",
    "--shell-arg",
    "--show",
    "--tempdir",
    "--timestamp-format",
    "--usage",
    "--working-directory",
    "-E",
    "-d",
    "-s",
];

/// A top-level shell setting. Settings start at column 0; indented lines are
/// recipe bodies.
static SET_SHELL: LazyLock<Regex> = LazyLock::new(|| {
    #[allow(clippy::unwrap_used)] // a literal pattern, covered by the tests
    Regex::new(r"(?m)^set\s+shell\b").unwrap()
});

/// The Windows-only shell settings, which matter only where just honours them.
static SET_WINDOWS_SHELL: LazyLock<Regex> = LazyLock::new(|| {
    #[allow(clippy::unwrap_used)] // a literal pattern, covered by the tests
    Regex::new(r"(?m)^set\s+windows-(?:shell|powershell)\b").unwrap()
});

/// `set fallback`: a recipe missing here is looked up in parent justfiles,
/// which this does not follow.
static SET_FALLBACK: LazyLock<Regex> = LazyLock::new(|| {
    #[allow(clippy::unwrap_used)] // a literal pattern, covered by the tests
    Regex::new(r"(?m)^set\s+fallback\s*(?::=\s*true\s*)?(?:#.*)?$").unwrap()
});

/// `import 'path'` / `import? "path"`, with a plain quoted path.
static IMPORT: LazyLock<Regex> = LazyLock::new(|| {
    #[allow(clippy::unwrap_used)] // a literal pattern, covered by the tests
    Regex::new(r#"^import\??\s+(?:'([^']*)'|"([^"\\]*)")\s*(?:#.*)?$"#).unwrap()
});

/// `mod name` / `mod? name 'path'`.
static MOD: LazyLock<Regex> = LazyLock::new(|| {
    #[allow(clippy::unwrap_used)] // a literal pattern, covered by the tests
    Regex::new(
        r#"^mod\??\s+([A-Za-z_][A-Za-z0-9_-]*)(?:\s+(?:'([^']*)'|"([^"\\]*)"))?\s*(?:#.*)?$"#,
    )
    .unwrap()
});

/// Why the wrapper must not apply, or `None` when the recipes would run
/// under just's default `sh -cu` anyway.
pub(super) fn own_shell(cwd: &Path, args: &[String]) -> Verdict {
    let justfile = match locate(cwd, args) {
        Err(reason) => return Some(reason),
        // No justfile: just fails on its own, so the wrapper changes nothing.
        Ok(None) => return None,
        Ok(Some(path)) => path,
    };
    scan(&justfile, 0, &mut HashSet::new())
}

/// The justfile `just` would read: the one named by `-f`/`--justfile`, else
/// the nearest one at or above the search directory — `cwd`, or `sub/` for a
/// `sub/recipe` argument.
///
/// Only options before the first positional argument are read: everything
/// after the recipe is the recipe's own arguments (`just deploy -f x`).
fn locate(cwd: &Path, args: &[String]) -> Result<Option<PathBuf>, String> {
    let mut search = cwd.to_path_buf();
    let mut i = 0;
    while let Some(arg) = args.get(i) {
        match option_value(args, &mut i, "-f", &["--justfile"]) {
            Opt::Missing => return Err("`--justfile` is missing its value".to_string()),
            Opt::Value(v) => return explicit(cwd, &v),
            Opt::No => {}
        }
        if arg == "-g" || arg == "--global-justfile" {
            return Err("the global justfile is not inspected".to_string());
        }
        if arg == "--" || arg == "-c" || arg == "--command" {
            break;
        }
        if arg == "--set" {
            i += 2;
        } else if VALUE_OPTIONS.contains(&arg.as_str()) {
            i += 1;
        } else if let Some(cluster) = arg.strip_prefix('-').filter(|c| !c.starts_with('-')) {
            // `-qf other` would select a justfile without matching `-f`.
            if cluster.len() > 1 && cluster.contains(['f', 'g']) {
                return Err(format!(
                    "`{arg}` may select a justfile tokf does not follow"
                ));
            }
        } else if !arg.contains('=') {
            // The first positional argument: the recipe. `sub/recipe` makes
            // just search from `sub/`.
            if let Some((dir, _)) = arg.rsplit_once('/') {
                if let Some(reason) = unresolved(dir) {
                    return Err(reason);
                }
                search = cwd.join(dir);
            }
            break;
        }
        i += 1;
    }
    Ok(search.ancestors().find_map(justfile_in))
}

/// An explicit `--justfile`, which must be a file tokf can read.
fn explicit(cwd: &Path, value: &str) -> Result<Option<PathBuf>, String> {
    if let Some(reason) = unresolved(value) {
        return Err(reason);
    }
    let path = cwd.join(value);
    if path.is_file() {
        Ok(Some(path))
    } else {
        Err(format!("the justfile {} was not found", path.display()))
    }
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

/// Why `file`, or a file it imports or declares as a module, means the
/// wrapper must be withheld.
///
/// A missing import or module file is skipped: an optional one (`import?`)
/// is meant to be absent, and a required one makes just fail by itself.
fn scan(file: &Path, depth: usize, seen: &mut HashSet<PathBuf>) -> Verdict {
    if depth > MAX_DEPTH {
        return Some(format!(
            "{} nests imports too deeply to follow",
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
    if SET_SHELL.is_match(&text) || (cfg!(windows) && SET_WINDOWS_SHELL.is_match(&text)) {
        return Some(format!("{} sets `set shell`", file.display()));
    }
    if SET_FALLBACK.is_match(&text) {
        return Some(format!(
            "{} sets `fallback`, so a recipe may come from a parent justfile",
            file.display()
        ));
    }
    let base = file.parent().unwrap_or_else(|| Path::new(""));
    let mut subfiles = Vec::new();
    for line in text.lines() {
        match subfile(base, line) {
            Ok(found) => subfiles.extend(found),
            Err(what) => {
                return Some(format!(
                    "{} has {what} tokf cannot follow: `{}`",
                    file.display(),
                    line.trim()
                ));
            }
        }
    }
    subfiles.iter().find_map(|sub| scan(sub, depth + 1, seen))
}

/// The file a top-level `import` or `mod` line pulls in, if it exists.
///
/// `Err` names the kind of statement when it cannot be followed: a form the
/// patterns do not cover, or a `~` path only just can expand.
fn subfile(base: &Path, line: &str) -> Result<Option<PathBuf>, &'static str> {
    let is = |kw: &str| {
        line.strip_prefix(kw)
            .is_some_and(|rest| rest.starts_with(['?', ' ', '\t']))
    };
    if is("import") {
        let caps = IMPORT.captures(line).ok_or("an import")?;
        let path = caps
            .get(1)
            .or_else(|| caps.get(2))
            .map_or("", |m| m.as_str());
        if path.starts_with('~') {
            return Err("an import");
        }
        return Ok(Some(base.join(path)).filter(|p| p.exists()));
    }
    if is("mod") {
        let caps = MOD.captures(line).ok_or("a module")?;
        if let Some(path) = caps.get(2).or_else(|| caps.get(3)).map(|m| m.as_str()) {
            if path.starts_with('~') {
                return Err("a module");
            }
            let target = base.join(path);
            return Ok(if target.is_dir() {
                module_file_in(&target)
            } else {
                Some(target).filter(|p| p.exists())
            });
        }
        let name = &caps[1];
        let file = base.join(format!("{name}.just"));
        return Ok(if file.is_file() {
            Some(file)
        } else {
            module_file_in(&base.join(name))
        });
    }
    Ok(None)
}

/// The module source in a module directory: `mod.just`, else a justfile.
fn module_file_in(dir: &Path) -> Option<PathBuf> {
    let mod_just = dir.join("mod.just");
    if mod_just.is_file() {
        Some(mod_just)
    } else {
        justfile_in(dir)
    }
}

#[cfg(test)]
#[path = "just_tests.rs"]
mod tests;
