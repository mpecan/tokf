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

const BASH: &str = "set shell := [\"bash\", \"-euo\", \"pipefail\", \"-c\"]\n";

fn project(justfile: &str) -> TempDir {
    let d = TempDir::new().unwrap();
    fs::write(d.path().join("justfile"), justfile).unwrap();
    d
}

#[test]
fn no_justfile_is_default() {
    let d = TempDir::new().unwrap();
    assert!(!withheld(d.path(), "test"));
}

#[test]
fn justfile_without_shell_is_default() {
    let d = project("test:\n    cargo test\n");
    assert!(!withheld(d.path(), "test"));
}

#[test]
fn set_shell_is_detected() {
    let d = project(&format!("{BASH}\ntest:\n    false | true\n"));
    assert!(withheld(d.path(), "test"));
}

#[test]
fn justfile_is_found_in_a_parent_and_in_any_case() {
    let d = TempDir::new().unwrap();
    let nested = d.path().join("a").join("b");
    fs::create_dir_all(&nested).unwrap();
    fs::write(d.path().join("Justfile"), BASH).unwrap();
    assert!(withheld(&nested, ""));
}

#[test]
fn dot_justfile_is_found() {
    let d = TempDir::new().unwrap();
    fs::write(d.path().join(".justfile"), BASH).unwrap();
    assert!(withheld(d.path(), ""));
}

#[test]
fn explicit_justfile_option_is_used() {
    let d = project("test:\n    true\n");
    fs::write(d.path().join("ci.just"), BASH).unwrap();
    assert!(withheld(d.path(), "-f ci.just test"));
    assert!(withheld(d.path(), "--justfile=ci.just"));
    assert!(!withheld(d.path(), "test"));
}

#[test]
fn recipe_arguments_are_not_options() {
    // Everything after the recipe belongs to the recipe: `-f prod.yaml` here
    // must not be read as `--justfile prod.yaml`.
    let d = project(&format!("{BASH}\ndeploy *a:\n    echo {{{{a}}}}\n"));
    fs::write(d.path().join("prod.yaml"), "x: 1\n").unwrap();
    for cmd in ["deploy -f prod.yaml", "deploy -fast", "deploy --justfile=x"] {
        assert!(withheld(d.path(), cmd), "{cmd}");
    }
}

#[test]
fn options_with_values_do_not_end_the_scan() {
    let d = project("test:\n    true\n");
    fs::write(d.path().join("ci.just"), BASH).unwrap();
    assert!(withheld(
        d.path(),
        "--set x 1 --color always -f ci.just test"
    ));
    assert!(withheld(d.path(), "X=1 -f ci.just test"));
    // Long flags without a value must not end the scan either.
    assert!(withheld(d.path(), "--quiet -f ci.just test"));
    assert!(withheld(
        d.path(),
        "--yes --verbose --justfile ci.just test"
    ));
}

#[test]
fn recipe_path_searches_from_its_directory() {
    let d = project("x:\n    true\n");
    fs::create_dir_all(d.path().join("sub")).unwrap();
    fs::write(d.path().join("sub/justfile"), BASH).unwrap();
    assert!(withheld(d.path(), "sub/test"));
    // After `--` the next argument is still the recipe.
    assert!(withheld(d.path(), "-- sub/test"));
    assert!(withheld(d.path(), "--quiet -- sub/test"));
    assert!(!withheld(d.path(), "x"));
    assert!(!withheld(d.path(), "-- x"));
}

#[test]
fn parent_recipe_path_searches_above_the_parent() {
    // From `a/b`, `just ../pipe` searches `a` and then the root, never
    // `a/b` again: a lexical walk of `a/b/..` would revisit `a/b`.
    let d = project(&format!("{BASH}\npipe:\n    true\n"));
    fs::create_dir_all(d.path().join("a/b")).unwrap();
    fs::write(d.path().join("a/b/justfile"), "pipe:\n    true\n").unwrap();
    let b = d.path().join("a/b");
    assert!(withheld(&b, "../pipe"));
    assert!(!withheld(&b, "pipe"));
    // A directory that does not exist cannot be resolved: withhold.
    assert!(withheld(&b, "nope/pipe"));
}

#[test]
fn unresolvable_selections_withhold() {
    let d = project("test:\n    true\n");
    for cmd in [
        "-f $JF test",
        "--justfile=~/x.just",
        "-f",
        "-f missing.just",
        "-g test",
        "--justfile-name build.just test",
        "--justfile-name=build.just",
        "-qf ci.just test",
        "$DIR/test",
        "$RECIPE",
    ] {
        assert!(withheld(d.path(), cmd), "{cmd}");
    }
}

#[test]
fn imported_shell_is_detected() {
    let d = project("import 'common.just'\n");
    fs::write(d.path().join("common.just"), BASH).unwrap();
    assert!(withheld(d.path(), ""));
}

#[test]
fn import_without_shell_is_default() {
    let d = project("import? \"common.just\"\nimport? 'absent.just'\n");
    fs::write(d.path().join("common.just"), "u:\n    true\n").unwrap();
    assert!(!withheld(d.path(), ""));
}

#[test]
fn nested_import_resolves_against_its_own_file() {
    let d = project("import 'a/one.just'\n");
    fs::create_dir_all(d.path().join("a")).unwrap();
    fs::write(d.path().join("a/one.just"), "import 'two.just'\n").unwrap();
    fs::write(d.path().join("a/two.just"), BASH).unwrap();
    assert!(withheld(d.path(), ""));
}

#[test]
fn module_shells_are_detected_in_every_layout() {
    for (decl, file) in [
        ("mod tools", "tools.just"),
        ("mod tools", "tools/mod.just"),
        ("mod tools", "tools/justfile"),
        ("mod? tools", "tools/.justfile"),
        ("mod tools 'ext/t.just'", "ext/t.just"),
        ("mod tools \"ext\"", "ext/mod.just"),
    ] {
        let d = project(&format!("{decl}\n"));
        let path = d.path().join(file);
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        fs::write(&path, BASH).unwrap();
        assert!(withheld(d.path(), ""), "{decl} -> {file}");
    }
}

#[test]
fn module_without_shell_is_default() {
    let d = project("mod tools\n");
    fs::write(d.path().join("tools.just"), "t:\n    true\n").unwrap();
    assert!(!withheld(d.path(), "tools t"));
}

#[test]
fn unfollowable_statements_withhold() {
    for line in [
        "import '~/shared.just'",
        "import '''multi.just'''",
        "mod tools '~/t.just'",
        "mod 'bad'",
    ] {
        let d = project(&format!("{line}\n"));
        assert!(withheld(d.path(), ""), "{line}");
    }
}

#[test]
fn import_cycles_terminate() {
    let d = project("import 'a.just'\n");
    fs::write(d.path().join("a.just"), "import 'justfile'\n").unwrap();
    assert!(!withheld(d.path(), ""));
}

#[test]
fn fallback_withholds() {
    let d = project("set fallback\nx:\n    true\n");
    assert!(withheld(d.path(), "x"));
    let d = project("set fallback := false\nx:\n    true\n");
    assert!(!withheld(d.path(), "x"));
}

#[test]
fn indented_lines_are_recipe_bodies() {
    let d = project("r:\n    set shell foo\n    import os\n    mod x\n");
    assert!(!withheld(d.path(), "r"));
}

#[test]
fn modules_named_like_keywords_are_not_statements() {
    let d = project("modules := 'x'\nimported := 'y'\nr:\n    true\n");
    assert!(!withheld(d.path(), "r"));
}

#[test]
fn windows_settings_count_only_on_windows() {
    let d = project("set windows-powershell := true\n");
    assert_eq!(withheld(d.path(), ""), cfg!(windows));
}
