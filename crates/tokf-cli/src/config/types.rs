// Types live in tokf-common; re-export for backward compatibility.
pub use tokf_common::config::types::*;

#[cfg(test)]
#[allow(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::literal_string_with_formatting_args
)]
mod tests {
    use super::*;

    fn load_filter(name: &str) -> FilterConfig {
        let path = format!("{}/filters/{name}", env!("CARGO_MANIFEST_DIR"));
        let content = std::fs::read_to_string(&path).unwrap();
        toml::from_str(&content).unwrap()
    }

    // --- CommandPattern deserialization ---

    #[test]
    fn test_command_pattern_single() {
        let cfg: FilterConfig = toml::from_str(r#"command = "git push""#).unwrap();
        assert_eq!(cfg.command, CommandPattern::Single("git push".to_string()));
        assert_eq!(cfg.command.first(), "git push");
        assert_eq!(cfg.command.patterns(), &["git push".to_string()]);
    }

    #[test]
    fn test_command_pattern_multiple() {
        let cfg: FilterConfig = toml::from_str(r#"command = ["pnpm test", "npm test"]"#).unwrap();
        assert_eq!(
            cfg.command,
            CommandPattern::Multiple(vec!["pnpm test".to_string(), "npm test".to_string()])
        );
        assert_eq!(cfg.command.first(), "pnpm test");
        assert_eq!(
            cfg.command.patterns(),
            &["pnpm test".to_string(), "npm test".to_string()]
        );
    }

    #[test]
    fn test_command_pattern_wildcard() {
        let cfg: FilterConfig = toml::from_str(r#"command = "npm run *""#).unwrap();
        assert_eq!(cfg.command.first(), "npm run *");
    }

    // --- Stdlib filter deserialization ---

    #[test]
    fn test_deserialize_git_push() {
        let cfg = load_filter("git/push.toml");

        assert_eq!(cfg.command.first(), "git push");
        assert_eq!(cfg.match_output.len(), 2);
        assert_eq!(
            cfg.match_output[0].contains.as_deref().unwrap(),
            "Everything up-to-date"
        );
        assert_eq!(
            cfg.match_output[1].contains.as_deref().unwrap(),
            "non-fast-forward"
        );

        let success = cfg.on_success.unwrap();
        assert_eq!(success.skip.len(), 8);
        assert!(success.skip[0].starts_with("^Enumerating"));

        let extract = success.extract.unwrap();
        assert!(extract.pattern.contains("->"));
        assert_eq!(extract.output, "ok \u{2713} {2}");

        let failure = cfg.on_failure.unwrap();
        assert_eq!(failure.skip.len(), 4);
        assert_eq!(failure.tail, Some(10));
    }

    #[test]
    fn test_deserialize_git_status() {
        let cfg = load_filter("git/status.toml");

        assert_eq!(cfg.command.first(), "git status");
        let run = cfg.run.unwrap();
        // -uall: list every untracked file individually (avoid dir collapse)
        // --find-renames: render renames as "R old -> new" instead of D + ??
        assert_eq!(run, "git status --porcelain=v1 -b -uall --find-renames");

        // match_output: not-a-git-repo case
        assert_eq!(cfg.match_output.len(), 1);
        assert_eq!(
            cfg.match_output[0].contains.as_deref().unwrap(),
            "not a git repository"
        );
        assert_eq!(cfg.match_output[0].output, "Not a git repository");

        // replace rules: branch line transformations.
        // 1) detached HEAD, 2) ahead/behind bracket, 3) synced (upstream
        // present, no bracket), 4) local-only (no upstream).
        assert_eq!(cfg.replace.len(), 4);

        // Detached HEAD rule
        assert_eq!(cfg.replace[0].pattern, "^## HEAD \\(no branch\\).*$");
        assert_eq!(cfg.replace[0].output, "HEAD (detached)");

        // Branch with ahead/behind info
        assert!(cfg.replace[1].pattern.contains("\\["));
        assert_eq!(cfg.replace[1].output, "{1} [{2}]");

        // Branch with upstream but in sync
        assert!(cfg.replace[2].pattern.contains("\\.\\.\\."));
        assert_eq!(cfg.replace[2].output, "{1} [synced]");

        // Local-only branch (no upstream tracking)
        assert_eq!(cfg.replace[3].pattern, "^## (\\S+)$");
        assert_eq!(cfg.replace[3].output, "{1} (no upstream)");

        // history hint is off — files are shown directly
        assert!(!cfg.show_history_hint);

        // no parse or output sections
        assert!(cfg.parse.is_none());
        assert!(cfg.output.is_none());
    }

    #[test]
    fn test_deserialize_parse_config_from_toml() {
        // ParseConfig and OutputConfig have no stdlib filter using them anymore;
        // verify their TOML deserialization paths still work correctly.
        let cfg: FilterConfig = toml::from_str(
            r#"
command = "legacy cmd"

[parse]
branch = { line = 1, pattern = '^## (\S+)', output = "{1}" }

[parse.group]
key = { pattern = '^(.{2}) ', output = "{1}" }

[output]
format = "{branch}\n{group_counts}"
group_counts_format = "  {label}: {count}"
empty = "nothing to show"
"#,
        )
        .unwrap();

        let parse = cfg.parse.unwrap();
        let branch = parse.branch.unwrap();
        assert_eq!(branch.line, 1);
        assert_eq!(branch.output, "{1}");

        let group = parse.group.unwrap();
        assert_eq!(group.key.output, "{1}");

        let output = cfg.output.unwrap();
        assert!(output.format.unwrap().contains("{branch}"));
        assert_eq!(
            output.group_counts_format.as_deref(),
            Some("  {label}: {count}")
        );
        assert_eq!(output.empty.as_deref(), Some("nothing to show"));
    }

    #[test]
    fn test_deserialize_cargo_test() {
        let cfg = load_filter("cargo/test.toml");

        assert_eq!(cfg.command.first(), "cargo test");
        assert!(!cfg.skip.is_empty(), "expected `cfg.skip` to be non-empty");
        assert!(cfg.skip.iter().any(|s| s.contains("Compiling")));

        assert_eq!(cfg.section.len(), 3);
        assert_eq!(cfg.section[0].name.as_deref(), Some("failures"));
        assert_eq!(cfg.section[0].collect_as.as_deref(), Some("failure_blocks"));
        assert_eq!(cfg.section[1].name.as_deref(), Some("failure_names"));
        assert_eq!(cfg.section[2].name.as_deref(), Some("summary"));

        let success = cfg.on_success.unwrap();
        assert!(success.aggregate.is_none(), "singular aggregate removed");
        assert_eq!(success.aggregates.len(), 3);
        assert_eq!(success.aggregates[0].from, "summary_lines");
        assert_eq!(success.aggregates[0].sum.as_deref(), Some("passed"));
        assert_eq!(success.aggregates[0].count_as.as_deref(), Some("suites"));
        assert!(success.output.unwrap().contains("{passed}"));

        assert!(!cfg.chunk.is_empty(), "chunk config present");
        assert_eq!(cfg.chunk[0].collect_as, "suites_detail");

        let failure = cfg.on_failure.unwrap();
        assert!(failure.output.unwrap().contains("FAILURES"));

        let fallback = cfg.fallback.unwrap();
        assert_eq!(fallback.tail, Some(5));
    }

    #[test]
    fn test_deserialize_git_add() {
        let cfg = load_filter("git/add.toml");

        assert_eq!(cfg.command.first(), "git add");
        assert_eq!(cfg.match_output.len(), 1);
        assert_eq!(cfg.match_output[0].contains.as_deref().unwrap(), "fatal:");

        let success = cfg.on_success.unwrap();
        assert_eq!(success.output.as_deref(), Some("ok \u{2713}"));

        let failure = cfg.on_failure.unwrap();
        assert_eq!(failure.tail, Some(5));
    }

    #[test]
    fn test_deserialize_git_commit() {
        let cfg = load_filter("git/commit.toml");

        assert_eq!(cfg.command.first(), "git commit");

        let success = cfg.on_success.unwrap();
        let extract = success.extract.unwrap();
        assert!(extract.pattern.contains("\\w+"));
        assert_eq!(extract.output, "ok \u{2713} {2}");

        let failure = cfg.on_failure.unwrap();
        assert_eq!(failure.tail, Some(80));
    }

    #[test]
    fn test_deserialize_git_log() {
        let cfg = load_filter("git/log.toml");

        assert_eq!(cfg.command.first(), "git log");

        // No `run` override: the real `git log` must execute so its full output
        // is captured and recoverable via `tokf raw` (issue #430). The 20-commit
        // cap is applied to the rendered output instead.
        assert_eq!(cfg.run, None, "git/log must not substitute the command");
        assert_eq!(cfg.max_lines, Some(20));
        assert_eq!(cfg.chunk.len(), 1, "one chunk per commit");

        // on_empty hint: empty results must be unambiguous and actionable.
        let on_empty = cfg.on_empty.as_deref().expect("on_empty hint required");
        assert!(on_empty.contains("no matching commits"));
        assert!(on_empty.contains("git ls-files"));
        assert!(on_empty.contains("--all"));
        assert!(on_empty.contains("--follow"));

        // Passthrough escape hatches: these flags must skip the override.
        for flag in [
            "-p",
            "--patch",
            "--oneline",
            "--format",
            "--pretty",
            "--graph",
            "--stat",
            "--shortstat",
            "--dirstat",
            "-L",
        ] {
            assert!(
                cfg.passthrough_args.iter().any(|p| p == flag),
                "git/log.toml is missing passthrough_args entry: {flag}",
            );
        }
        // --name-only and --name-status are now routed via [[variant]] args_pattern.
        assert!(!cfg.should_passthrough(&["--name-only".to_string()]));
        assert!(!cfg.should_passthrough(&["--name-status".to_string()]));
        assert_eq!(cfg.variant.len(), 1);
        assert_eq!(cfg.variant[0].name, "name-list");

        // Sanity-check prefix matching for line-history (-L1,10:file).
        assert!(cfg.should_passthrough(&["-L1,10:src/main.rs".to_string()]));
        assert!(!cfg.should_passthrough(&["--all".to_string()]));

        // The template renders one line per commit from the chunk collection.
        let success = cfg.on_success.unwrap();
        let output = success.output.expect("on_success output template");
        assert!(output.contains("{commits"), "renders the commit collection");
        assert!(output.contains("{sha}") && output.contains("{subject}"));
    }

    #[test]
    fn test_deserialize_git_diff() {
        let cfg = load_filter("git/diff.toml");

        assert_eq!(cfg.command.first(), "git diff");

        // No `run` override: the real patch must be captured so it stays
        // recoverable via `tokf raw` (issue #430). The per-file summary is
        // computed from chunks over that patch instead.
        assert_eq!(cfg.run, None, "git/diff must not substitute the command");
        assert_eq!(cfg.chunk.len(), 1, "one chunk per file");

        // Escape hatches: these flags must trigger passthrough so the model
        // gets the output shape it asked for rather than our summary.
        for flag in [
            "-p",
            "--patch",
            "--stat",
            "-U",
            "--unified",
            "--numstat",
            "--shortstat",
            "--raw",
        ] {
            assert!(
                cfg.passthrough_args.iter().any(|p| p == flag),
                "git/diff.toml is missing passthrough_args entry: {flag}",
            );
        }
        // --name-only and --name-status are now routed to a child filter via
        // [[variant]] args_pattern instead of passthrough_args.
        assert!(!cfg.should_passthrough(&["--name-only".to_string()]));
        assert!(!cfg.should_passthrough(&["--name-status".to_string()]));
        assert_eq!(cfg.variant.len(), 1);
        assert_eq!(cfg.variant[0].name, "name-list");

        // Sanity-check the prefix-matching behaviour for context-line flags
        // (e.g. -U3, -U10) and patch variants (--patch-with-stat).
        assert!(cfg.should_passthrough(&["-U3".to_string()]));
        assert!(cfg.should_passthrough(&["--patch-with-stat".to_string()]));
        assert!(!cfg.should_passthrough(&["origin/main...HEAD".to_string()]));

        // Anchored regex, not `contains`: the full patch flows through this
        // filter now, so a substring match on "fatal:" would collapse any diff
        // that merely mentions it (issue #430).
        assert_eq!(cfg.match_output.len(), 1);
        assert_eq!(cfg.match_output[0].contains, None);
        assert_eq!(
            cfg.match_output[0].pattern.as_deref().unwrap(),
            "(?m)^fatal: "
        );

        // The template renders per-file counts plus a totals line.
        let success = cfg.on_success.unwrap();
        let output = success.output.expect("on_success output template");
        assert!(output.contains("{files"), "renders the per-file collection");
        assert!(output.contains("files changed"), "renders a totals line");

        let failure = cfg.on_failure.unwrap();
        assert_eq!(failure.tail, Some(5));
    }

    // --- Minimal / defaults ---

    #[test]
    fn test_minimal_config_only_command() {
        let cfg: FilterConfig = toml::from_str(r#"command = "echo""#).unwrap();

        assert_eq!(cfg.command.first(), "echo");
        assert_eq!(cfg.run, None);
        assert!(cfg.skip.is_empty(), "expected empty, got {:?}", cfg.skip);
        assert!(cfg.keep.is_empty(), "expected empty, got {:?}", cfg.keep);
        assert!(cfg.step.is_empty(), "expected empty, got {:?}", cfg.step);
        assert_eq!(cfg.extract, None);
        assert!(
            cfg.match_output.is_empty(),
            "expected empty, got {:?}",
            cfg.match_output
        );
        assert!(
            cfg.section.is_empty(),
            "expected empty, got {:?}",
            cfg.section
        );
        assert_eq!(cfg.on_success, None);
        assert_eq!(cfg.on_failure, None);
        assert_eq!(cfg.parse, None);
        assert_eq!(cfg.output, None);
        assert_eq!(cfg.fallback, None);
        assert!(
            cfg.replace.is_empty(),
            "expected empty, got {:?}",
            cfg.replace
        );
        assert!(!cfg.dedup);
        assert_eq!(cfg.dedup_window, None);
        assert!(!cfg.strip_ansi);
        assert!(!cfg.trim_lines);
        assert!(!cfg.strip_empty_lines);
        assert!(!cfg.collapse_empty_lines);
        assert_eq!(cfg.lua_script, None);
        assert!(
            cfg.variant.is_empty(),
            "expected empty, got {:?}",
            cfg.variant
        );
    }

    // --- Variant deserialization ---

    #[test]
    fn test_variant_with_file_detection() {
        let cfg: FilterConfig = toml::from_str(
            r#"
command = ["npm test", "pnpm test"]

[[variant]]
name = "vitest"
detect.files = ["vitest.config.ts", "vitest.config.js"]
filter = "npm/test-vitest"
"#,
        )
        .unwrap();

        assert_eq!(cfg.variant.len(), 1);
        assert_eq!(cfg.variant[0].name, "vitest");
        assert_eq!(
            cfg.variant[0].detect.files,
            vec!["vitest.config.ts", "vitest.config.js"]
        );
        assert_eq!(cfg.variant[0].detect.output_pattern, None);
        assert_eq!(cfg.variant[0].filter, "npm/test-vitest");
    }

    #[test]
    fn test_variant_with_output_pattern() {
        let cfg: FilterConfig = toml::from_str(
            r#"
command = "npm test"

[[variant]]
name = "mocha"
detect.output_pattern = "passing|failing|pending"
filter = "npm/test-mocha"
"#,
        )
        .unwrap();

        assert_eq!(cfg.variant.len(), 1);
        assert_eq!(cfg.variant[0].name, "mocha");
        assert!(
            cfg.variant[0].detect.files.is_empty(),
            "expected empty, got {:?}",
            cfg.variant[0].detect.files
        );
        assert_eq!(
            cfg.variant[0].detect.output_pattern.as_deref(),
            Some("passing|failing|pending")
        );
        assert_eq!(cfg.variant[0].filter, "npm/test-mocha");
    }

    #[test]
    fn test_multiple_variants() {
        let cfg: FilterConfig = toml::from_str(
            r#"
command = "npm test"

[[variant]]
name = "vitest"
detect.files = ["vitest.config.ts"]
filter = "npm/test-vitest"

[[variant]]
name = "jest"
detect.files = ["jest.config.js"]
filter = "npm/test-jest"

[[variant]]
name = "mocha"
detect.output_pattern = "passing|failing"
filter = "npm/test-mocha"
"#,
        )
        .unwrap();

        assert_eq!(cfg.variant.len(), 3);
        assert_eq!(cfg.variant[0].name, "vitest");
        assert_eq!(cfg.variant[1].name, "jest");
        assert_eq!(cfg.variant[2].name, "mocha");
    }

    // --- Negative tests ---

    #[test]
    fn test_missing_command_field_fails() {
        let result: Result<FilterConfig, _> = toml::from_str(r#"run = "echo hello""#);
        assert!(result.is_err());
    }

    #[test]
    fn test_wrong_type_for_skip_fails() {
        let result: Result<FilterConfig, _> = toml::from_str(
            r#"command = "echo"
skip = "not-an-array""#,
        );
        assert!(result.is_err());
    }

    #[test]
    fn test_wrong_type_for_tail_fails() {
        let result: Result<FilterConfig, _> = toml::from_str(
            r#"command = "echo"
[on_success]
tail = "five""#,
        );
        assert!(result.is_err());
    }

    #[test]
    fn test_malformed_toml_fails() {
        let result: Result<FilterConfig, _> = toml::from_str("command = [unterminated");
        assert!(result.is_err());
    }

    #[test]
    fn test_empty_toml_fails() {
        let result: Result<FilterConfig, _> = toml::from_str("");
        assert!(result.is_err());
    }
}
