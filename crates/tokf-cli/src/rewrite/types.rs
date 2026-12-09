pub use tokf_hook_types::{
    CaptureExit, LocalWrapperConfig, LocalWrapperRule, PermissionEngineType, PermissionsConfig,
    PipeConfig, RewriteConfig, RewriteRule, SkipConfig, TransparentConfig, WorktreeConfig,
};

/// Options that control how the rewrite system generates `tokf run` commands.
#[derive(Debug, Clone, Default)]
pub struct RewriteOptions {
    /// When true, inject `--no-mask-exit-code` into generated `tokf run` commands.
    /// Used by shell/shim mode where the real exit code must propagate.
    pub no_mask_exit_code: bool,

    /// When true, leave `git` commands unrewritten inside a linked git
    /// worktree so they stay legible to a harness that re-reads them.
    ///
    /// Only callers whose output is statically re-parsed need this: the hook
    /// path, and `tokf rewrite`, which exists to show what the hook would
    /// emit. Shell mode (`tokf -c`, invoked by `make`/`just`) and the PATH
    /// shims hand their result straight to `sh`, so nothing re-reads it and
    /// there is no reason for them to give up the filter.
    pub guard_worktree_git: bool,
}

#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::expect_used)]
mod tests {
    use super::*;

    #[test]
    fn deserialize_full_config() {
        let toml_str = r#"
[skip]
patterns = ["^my-tool ", "^internal-"]

[[rewrite]]
match = "^docker compose"
replace = "tokf run {0}"

[[rewrite]]
match = "^kubectl (get|describe)"
replace = "tokf run {0}"
"#;
        let config: RewriteConfig = toml::from_str(toml_str).unwrap();

        let skip = config.skip.unwrap();
        assert_eq!(skip.patterns.len(), 2);
        assert_eq!(skip.patterns[0], "^my-tool ");
        assert_eq!(skip.patterns[1], "^internal-");

        assert_eq!(config.rewrite.len(), 2);
        assert_eq!(config.rewrite[0].match_pattern, "^docker compose");
        assert_eq!(config.rewrite[0].replace, "tokf run {0}");
        assert_eq!(config.rewrite[1].match_pattern, "^kubectl (get|describe)");
    }

    #[test]
    fn deserialize_worktree_section_defaults() {
        let config: RewriteConfig = toml::from_str("[worktree]\n").unwrap();
        let wt = config.worktree.unwrap();
        assert!(wt.skip_git, "skip_git should default to true");
    }

    #[test]
    fn deserialize_worktree_opt_out() {
        let config: RewriteConfig = toml::from_str("[worktree]\nskip_git = false\n").unwrap();
        assert!(!config.worktree.unwrap().skip_git);
    }

    #[test]
    fn worktree_section_absent_means_guard_on() {
        // No section at all is the common case, and it must behave the same as
        // an empty `[worktree]` section: the guard is on.
        let config: RewriteConfig = toml::from_str("").unwrap();
        assert!(config.worktree.is_none());
        assert!(WorktreeConfig::default().skip_git);
    }

    #[test]
    fn deserialize_skip_only() {
        let toml_str = r#"
[skip]
patterns = ["^nope"]
"#;
        let config: RewriteConfig = toml::from_str(toml_str).unwrap();
        assert!(config.skip.is_some());
        assert!(config.rewrite.is_empty());
    }

    #[test]
    fn deserialize_rules_only() {
        let toml_str = r#"
[[rewrite]]
match = "^make"
replace = "tokf run {0}"
"#;
        let config: RewriteConfig = toml::from_str(toml_str).unwrap();
        assert!(config.skip.is_none());
        assert_eq!(config.rewrite.len(), 1);
    }

    #[test]
    fn deserialize_empty_config() {
        let config: RewriteConfig = toml::from_str("").unwrap();
        assert!(config.skip.is_none());
        assert!(config.rewrite.is_empty());
    }

    #[test]
    fn deserialize_empty_skip_patterns() {
        let toml_str = r"
[skip]
patterns = []
";
        let config: RewriteConfig = toml::from_str(toml_str).unwrap();
        let skip = config.skip.unwrap();
        assert!(
            skip.patterns.is_empty(),
            "expected empty, got {:?}",
            skip.patterns
        );
    }

    #[test]
    fn deserialize_pipe_section_defaults() {
        let toml_str = r"
[pipe]
";
        let config: RewriteConfig = toml::from_str(toml_str).unwrap();
        let pipe = config.pipe.unwrap();
        assert!(pipe.strip, "strip should default to true");
        assert!(!pipe.prefer_less, "prefer_less should default to false");
    }

    #[test]
    fn deserialize_pipe_strip_false() {
        let toml_str = r"
[pipe]
strip = false
";
        let config: RewriteConfig = toml::from_str(toml_str).unwrap();
        let pipe = config.pipe.unwrap();
        assert!(!pipe.strip);
    }

    #[test]
    fn deserialize_pipe_prefer_less_true() {
        let toml_str = r"
[pipe]
prefer_less = true
";
        let config: RewriteConfig = toml::from_str(toml_str).unwrap();
        let pipe = config.pipe.unwrap();
        assert!(pipe.strip, "strip should still default to true");
        assert!(pipe.prefer_less);
    }

    #[test]
    fn deserialize_pipe_both_fields() {
        let toml_str = r"
[pipe]
strip = false
prefer_less = true
";
        let config: RewriteConfig = toml::from_str(toml_str).unwrap();
        let pipe = config.pipe.unwrap();
        assert!(!pipe.strip);
        assert!(pipe.prefer_less);
    }

    #[test]
    fn deserialize_no_pipe_section() {
        let config: RewriteConfig = toml::from_str("").unwrap();
        assert!(config.pipe.is_none());
    }

    #[test]
    fn deserialize_pipe_with_other_sections() {
        let toml_str = r#"
[skip]
patterns = ["^my-tool"]

[pipe]
strip = false

[[rewrite]]
match = "^docker compose"
replace = "tokf run {0}"
"#;
        let config: RewriteConfig = toml::from_str(toml_str).unwrap();
        assert!(config.skip.is_some());
        assert!(!config.pipe.unwrap().strip);
        assert_eq!(config.rewrite.len(), 1);
    }

    #[test]
    fn deserialize_no_permissions_section() {
        let config: RewriteConfig = toml::from_str("").unwrap();
        assert!(config.permissions.is_none());
    }

    #[test]
    fn deserialize_no_local_wrapper_section() {
        let config: RewriteConfig = toml::from_str("").unwrap();
        assert!(config.local_wrapper.is_none());
    }

    #[test]
    fn deserialize_local_wrapper_defaults_when_present() {
        let toml_str = r"
[local_wrapper]
";
        let config: RewriteConfig = toml::from_str(toml_str).unwrap();
        let lw = config.local_wrapper.unwrap();
        assert!(lw.builtins, "builtins should default to true");
        assert!(
            lw.disabled.is_empty(),
            "expected empty, got {:?}",
            lw.disabled
        );
        assert!(lw.rules.is_empty());
    }

    #[test]
    fn deserialize_local_wrapper_disabled_and_rules() {
        let toml_str = r#"
[local_wrapper]
disabled = ["nix"]

[[local_wrapper.rules]]
command = "distrobox"
subcommands = ["enter"]
markers = ["--"]
"#;
        let config: RewriteConfig = toml::from_str(toml_str).unwrap();
        let lw = config.local_wrapper.unwrap();
        assert!(lw.builtins, "builtins should still default to true");
        assert_eq!(lw.disabled, vec!["nix".to_string()]);
        assert_eq!(lw.rules.len(), 1);
        assert_eq!(lw.rules[0].command, "distrobox");
        assert_eq!(lw.rules[0].subcommands, vec!["enter".to_string()]);
        assert_eq!(lw.rules[0].markers, vec!["--".to_string()]);
    }

    #[test]
    fn deserialize_local_wrapper_builtins_off() {
        let toml_str = r"
[local_wrapper]
builtins = false
";
        let config: RewriteConfig = toml::from_str(toml_str).unwrap();
        let lw = config.local_wrapper.unwrap();
        assert!(!lw.builtins);
    }

    #[test]
    fn deserialize_local_wrapper_rule_without_subcommands() {
        let toml_str = r#"
[[local_wrapper.rules]]
command = "toolbox"
markers = ["run"]
"#;
        let config: RewriteConfig = toml::from_str(toml_str).unwrap();
        let lw = config.local_wrapper.unwrap();
        assert_eq!(lw.rules.len(), 1);
        assert!(
            lw.rules[0].subcommands.is_empty(),
            "expected empty, got {:?}",
            lw.rules[0].subcommands
        );
        assert_eq!(lw.rules[0].markers, vec!["run".to_string()]);
    }

    #[test]
    fn local_wrapper_config_default_enables_builtins() {
        let lw = LocalWrapperConfig::default();
        assert!(lw.builtins, "Default impl must enable builtins");
        assert!(
            lw.disabled.is_empty(),
            "expected empty, got {:?}",
            lw.disabled
        );
        assert!(lw.rules.is_empty());
    }

    #[test]
    fn deserialize_permissions_builtin() {
        let toml_str = r#"
[permissions]
engine = "builtin"
"#;
        let config: RewriteConfig = toml::from_str(toml_str).unwrap();
        let perms = config.permissions.unwrap();
        assert_eq!(perms.engine, PermissionEngineType::Builtin);
        assert!(perms.external.is_none());
    }

    #[test]
    fn deserialize_permissions_external() {
        let toml_str = r#"
[permissions]
engine = "external"

[permissions.external]
command = "dippy"
args = ["hook", "handle"]
timeout_ms = 3000
on_error = "builtin"
"#;
        let config: RewriteConfig = toml::from_str(toml_str).unwrap();
        let perms = config.permissions.unwrap();
        assert_eq!(perms.engine, PermissionEngineType::External);
        let ext = perms.external.unwrap();
        assert_eq!(ext.command, "dippy");
        assert_eq!(ext.args, vec!["hook", "handle"]);
        assert_eq!(ext.timeout_ms, 3000);
        assert_eq!(
            ext.on_error,
            crate::hook::permission_engine::ErrorFallback::Builtin
        );
    }

    #[test]
    fn deserialize_permissions_external_defaults() {
        let toml_str = r#"
[permissions]
engine = "external"

[permissions.external]
command = "my-engine"
"#;
        let config: RewriteConfig = toml::from_str(toml_str).unwrap();
        let ext = config.permissions.unwrap().external.unwrap();
        assert_eq!(ext.command, "my-engine");
        assert!(ext.args.is_empty(), "expected empty, got {:?}", ext.args);
        assert_eq!(ext.timeout_ms, 5000);
        assert_eq!(
            ext.on_error,
            crate::hook::permission_engine::ErrorFallback::Ask
        );
    }

    #[test]
    fn deserialize_debug_section() {
        let toml_str = r"
[debug]
log_parse_failures = true
";
        let config: RewriteConfig = toml::from_str(toml_str).unwrap();
        let debug = config.debug.unwrap();
        assert!(debug.log_parse_failures);
    }

    #[test]
    fn deserialize_debug_defaults() {
        let toml_str = r"
[debug]
";
        let config: RewriteConfig = toml::from_str(toml_str).unwrap();
        let debug = config.debug.unwrap();
        assert!(!debug.log_parse_failures);
    }

    #[test]
    fn deserialize_no_debug_section() {
        let config: RewriteConfig = toml::from_str("").unwrap();
        assert!(config.debug.is_none());
    }

    #[test]
    fn deserialize_transparent_section() {
        let toml_str = r#"
[transparent]
commands = ["kubectl", "doctl"]
"#;
        let config: RewriteConfig = toml::from_str(toml_str).unwrap();
        let t = config.transparent.unwrap();
        assert_eq!(t.commands, vec!["kubectl".to_string(), "doctl".to_string()]);
    }

    #[test]
    fn deserialize_transparent_empty_commands() {
        let toml_str = r"
[transparent]
";
        let config: RewriteConfig = toml::from_str(toml_str).unwrap();
        let t = config.transparent.unwrap();
        assert!(
            t.commands.is_empty(),
            "expected empty, got {:?}",
            t.commands
        );
    }

    #[test]
    fn deserialize_no_transparent_section() {
        let config: RewriteConfig = toml::from_str("").unwrap();
        assert!(config.transparent.is_none());
    }
}
