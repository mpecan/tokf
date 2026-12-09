---
title: Rewrite Configuration
description: Control how tokf rewrites commands with rewrites.toml, pipe stripping, and environment variable handling.
order: 8
---

## Rewrite configuration (`rewrites.toml`)

tokf looks for a `rewrites.toml` file in two locations (first found wins):

1. **Project-local**: `.tokf/rewrites.toml` — scoped to the current repository
2. **User-level**: `~/.config/tokf/rewrites.toml` — applies to all projects

This file controls custom rewrite rules, skip patterns, and pipe handling. All `[pipe]`, `[skip]`, and `[[rewrite]]` sections documented below go in this file.

## Task runner integration (make, just)

Task runners like `make` and `just` execute recipe lines via a shell (`$SHELL -c 'recipe_line'`). By default, only the outer `make`/`just` command is visible to tokf — child commands (`cargo test`, `uv run mypy`, etc.) pass through unfiltered.

tokf solves this with **built-in wrapper rules** that inject tokf as the task runner's shell. Each recipe line is then individually matched against installed filters:

```sh
# What you type:
make check

# What tokf rewrites it to:
make SHELL=tokf check

# What make then does for each recipe line:
tokf -c 'cargo test'          → filter matches → filtered output
tokf -c 'cargo clippy'        → filter matches → filtered output
tokf -c 'echo done'           → no filter → delegates to sh
```

For `just`, the `--shell` flag is used instead:

```sh
just test  →  just --shell tokf --shell-arg -cu test
```

### Projects that set their own shell

`SHELL=tokf` and `--shell tokf` **replace** the shell a project configured; they do not wrap it. tokf runs any recipe line it has no filter for with plain `sh -c`. So the wrappers are only applied when the project leaves the runner's default `sh` in place. If the project picks its own shell, the command is left exactly as typed:

```just
# justfile
set shell := ["bash", "-euo", "pipefail", "-c"]
```

```sh
$ tokf rewrite "just check"
just check                      # not rewritten: the recipes keep bash and pipefail
```

Without this check, a recipe line like `cmd | tail` would lose `pipefail`, and a failing `cmd` would report success. A shell wrapper such as `["mise", "exec", "--", "bash", "-c"]` would be dropped too, and recipes would run on whatever toolchain is first on `PATH`.

What counts as "sets its own shell":

- **just**: a `set shell` in the justfile, or in any file it pulls in with `import` or `mod`. (On Windows, `set windows-shell` and `set windows-powershell` count too.) tokf finds the justfile the way just does: `-f`/`--justfile`, else the nearest `justfile` at or above the current directory, or above `sub/` for `just sub/recipe`. Options after the recipe name belong to the recipe, so in `just deploy -f prod.yaml` the `-f` is not read as `--justfile`.
- **make**: an assignment to `SHELL` or `.SHELLFLAGS` (global, `override`, `export`, target-specific, a `define … endef` block, or inside an indented conditional) in the makefile make would read, or in a file it includes. tokf honours `-C`, `-f` and `-I`, joins backslash-continued lines, and follows `include` directives whose paths are literal.

tokf only **reads** these files; it never runs `make`, `just` or anything else to inspect a project. Rewriting happens in a hook before the command is approved, so running project code there would be unsafe.

**When in doubt, the command is left alone.** Changing the shell when tokf shouldn't breaks recipes; leaving it alone only means recipe lines aren't filtered. So the wrapper is also withheld when tokf can't tell for sure:

- the command changes directory first (`cd sub && make check`, also behind `command` or `builtin`, or anywhere inside a `{ … }` group or `if`/loop body), since tokf can't know where `make` will run;
- a path or argument comes from the shell or keeps quoting inside it (`make -C "$DIR"`, `make -C build-*`, `make $MAKE_ARGS all`, `just -f ~/x.just`, `just "$RECIPE"`, `make --file="build.mk"`), since it may expand to an option that picks another file. Variable assignments (`make test ARGS=$X`) and other options (`make -j$(nproc)`) are fine;
- make reads its makefile from stdin (`make -f -`), or the command mentions `MAKEFILES`, whose extra makefiles tokf does not follow;
- an include is built from variables, a glob or `~`, or escapes a space in its name (`include $(ROOT)/mk/*.mk`, `include ~/shell.mk`, `include shell\ config.mk`), or a required `include` doesn't exist yet: make must then generate it from a rule, so its contents are unknown. A missing optional include (`-include .depend`, `sinclude`) is skipped;
- an option spelling tokf doesn't parse could pick another directory or file (`make -sC sub`, `make --dir=sub`, `just -qf other.just`), just is told to use the global justfile or another justfile name (`-g`, `--justfile-name`), or an option is missing its value;
- a justfile uses `set fallback`, or an `import`/`mod` that tokf can't follow (a `~` path, a multi-line string);
- a project file can't be read in full (not a regular file, over 4 MiB, unreadable), or the command can't be parsed.

Known limits: tokf doesn't see makefile text passed with `make --eval`/`-E`, a `MAKEFILES` variable exported in the environment rather than named in the command, or a `SHELL` assigned under a computed variable name (`$(name) := bash`). In those cases the wrapper may still replace the shell; if that matters for your project, turn the wrapper off with a `[skip]` pattern (see [Overriding or disabling wrappers](#overriding-or-disabling-wrappers)).

With no justfile or makefile at all, nothing is checked and the wrapper applies as usual. `tokf rewrite --verbose` prints the reason whenever a wrapper is skipped:

```sh
$ tokf rewrite --verbose "make -sC sub all"
[tokf] wrapper rewrite skipped: `-sC` may select a directory or makefile tokf does not follow; leaving the command unrewritten so recipes keep the project's shell
make -sC sub all
```

The other segments of a compound command still filter (`just check && cargo test` → `just check && tokf run cargo test`), and [pipeline capture](#pipeline-capture) still applies to `just check | tail -5`; only the shell override is withheld. To filter recipe lines anyway, add an explicit `[[rewrite]]` rule for the runner (see below). User rules are not subject to this check, but then the project's shell is replaced again.

### Exit code preservation

Shell mode (`tokf -c '...'`) always propagates the **real exit code** — no masking, no "Error: Exit code N" prefix. This means `make` sees the actual exit code from each recipe line and stops on failure as expected.

### Shell mode (`tokf -c`)

When invoked as `tokf -c 'command'` (or with combined flags like `-cu`, `-ec`), tokf enters **string mode**. The command string is passed through the rewrite system, which rewrites matching commands to `tokf run --no-mask-exit-code ...`. The rewritten command is then delegated to `sh -c` for execution. If no filter matches, the command is delegated to `sh` unchanged.

When invoked with multiple arguments after `-c` (e.g. `tokf -c git status`), tokf enters **argv mode**. Each argument is shell-escaped and joined into a command string, which is then processed the same way as string mode. This form is used by PATH shims.

Shell mode is not typically invoked directly; it is called by task runners (make, just) and PATH shims.

### Compound and complex recipe lines

Compound commands (`&&`, `||`, `;`) are split at chain operators and each segment is individually rewritten. This means both halves of `git add . && cargo test` can be filtered. Pipes, redirections, and other shell constructs within each segment are handled by the rewrite system's pipe stripping logic (see [Piped commands](#piped-commands)) or passed through to `sh` unchanged.

### Debugging task runner rewrites

Use `tokf rewrite --verbose "make check"` to confirm the wrapper rewrite is active and see which rule fired.

Shell mode also respects environment variables for diagnostics (since it has no access to CLI flags like `--verbose`):

```sh
TOKF_VERBOSE=1 make check     # print filter resolution details for each recipe line
TOKF_NO_FILTER=1 make check   # bypass filtering entirely, delegate all recipe lines to sh
```

### Overriding or disabling wrappers

The built-in wrappers for `make` and `just` can be overridden or disabled via `[[rewrite]]` or `[skip]` entries in `.tokf/rewrites.toml`:

```toml
# Override the make wrapper with a custom one:
# "make check" → "make SHELL=tokf .SHELLFLAGS=-ec check"
# Note: use (?:[^\\s]*/)? prefix to also match full paths like /usr/bin/make
[[rewrite]]
match = "^(?:[^\\s]*/)?make(\\s.*)?$"
replace = "make SHELL=tokf .SHELLFLAGS=-ec{1}"

# Or disable it entirely:
[skip]
patterns = ["^make"]
```

### Adding wrappers for other task runners

You can add wrappers for other task runners via `[[rewrite]]`. The exact mechanism depends on how the task runner invokes recipe lines — check its documentation for shell override options:

```toml
# Example: if your task runner respects $SHELL for recipe execution
[[rewrite]]
match = "^(?:[^\\s]*/)?mise run(\\s.*)?$"
replace = "SHELL=tokf mise run{1}"
```

## Git commands inside worktrees

When the working directory is inside a **linked** git worktree — one created by
`git worktree add` — tokf leaves `git` commands unrewritten:

```sh
# In the main checkout:
git status          →  tokf run git status

# In a linked worktree:
git status          →  git status          (unchanged)
cargo test          →  tokf run cargo test (still filtered)
```

This exists because of agent harnesses that isolate an agent to its own
worktree. They verify that git operations stay inside that worktree by reading
the command string, and once tokf rewrites `git status` to
`tokf run git status` the leading word is an opaque wrapper — the check can no
longer see the git invocation it was meant to inspect, so it refuses to run the
command at all. Leaving `git` alone keeps those commands legible. Every other
command in the worktree is still filtered normally.

Detection reads git's own on-disk layout, not a path convention: a linked
worktree's `.git` is a *file* containing `gitdir: <common-dir>/worktrees/<id>`,
where the main worktree's `.git` is a directory. So it holds for any worktree
wherever it lives, and submodules — whose `.git` file points at
`<common-dir>/modules/<name>` — are correctly left out.

The guard applies per segment, so a compound command keeps the filters it can:

```sh
git add . && cargo test   →  git add . && tokf run cargo test
```

It applies only where something re-reads the rewritten command: the hook, and
`tokf rewrite`, which exists to show what the hook would emit. Shell mode
(`tokf -c`, used by the `make` and `just` wrappers) and the PATH shims hand
their result straight to `sh`, so a `just` recipe running `git log` inside a
worktree keeps its filter.

To turn it off and filter git inside worktrees as well:

```toml
# .tokf/rewrites.toml
[worktree]
skip_git = false
```

Run `tokf rewrite --verbose "git status"` from inside a worktree to see whether
the guard is active.

## Routing to generic commands

For commands that don't have a dedicated filter, you can route them through [generic commands](generic-commands.md) (`tokf err`, `tokf test`, `tokf summary`) via rewrite rules:

```toml
# .tokf/rewrites.toml

# Build commands → error extraction
[[rewrite]]
match = "^mix compile"
replace = "tokf err {0}"

# Test runners → failure extraction
[[rewrite]]
match = "^mix test"
replace = "tokf test {0}"

# Long-running commands → heuristic summary
[[rewrite]]
match = "^terraform plan"
replace = "tokf summary {0}"
```

**Note:** User rewrite rules fire *before* filter matching. Only add these for commands that don't already have a filter — check with `tokf which "<command>"`. Commands with dedicated filters (e.g. `cargo build`, `git status`) produce better output through `tokf run`.

## Piped commands

When a command is piped to a simple output-shaping tool (`grep`, `tail`, or `head`), tokf **strips the pipe automatically** and uses its own structured filter output instead. The original pipe suffix is passed to `--baseline-pipe` so token savings are still calculated accurately.

```sh
# These ARE rewritten — pipe is stripped, tokf applies its filter:
cargo test | grep FAILED
cargo test | tail -20
git diff HEAD | head -5
```

Multi-pipe chains, pipes to other commands, or pipe targets with unsupported flags are left unchanged:

```sh
# These are NOT rewritten — tokf leaves them alone:
kubectl get pods | grep Running | wc -l   # multi-pipe chain
cargo test | wc -l                        # wc not supported
cargo test | tail -f                      # -f (follow) not supported
```

If you want tokf to wrap a piped command that wouldn't normally be rewritten, add an explicit rule to `.tokf/rewrites.toml`:

```toml
[[rewrite]]
match = "^cargo test \\| tee"
replace = "tokf run {0}"
```

Use `tokf rewrite --verbose "cargo test | grep FAILED"` to see how a command is being rewritten.

### Disabling pipe stripping

If you prefer tokf to never strip pipes (leaving piped commands unchanged), add a `[pipe]` section to `.tokf/rewrites.toml`:

```toml
[pipe]
strip = false   # default: true
```

When `strip = false`, commands like `cargo test | tail -5` pass through the shell unchanged. Non-piped commands are still rewritten normally.

### Prefer less context mode

Sometimes the piped output (e.g. `tail -5`) is actually smaller than the filtered output. The `prefer_less` option tells tokf to compare both at runtime and use whichever is smaller:

```toml
[pipe]
prefer_less = true   # default: false
```

When a pipe is stripped, tokf injects `--prefer-less` alongside `--baseline-pipe`. At runtime:
1. The filter runs normally
2. The original pipe command also runs on the raw output
3. tokf prints whichever result is smaller

When the pipe output wins, the event is recorded with `pipe_override = 1` in the tracking DB. The `tokf gain` command shows how many times this happened:

```
tokf gain summary
  total runs:     42
  input tokens:   12,500 est.
  output tokens:  3,200 est.
  tokens saved:   9,300 est. (74.4%)
  pipe preferred: 5 runs (pipe output was smaller than filter)
```

(With [pipeline capture](#pipeline-capture) on, an `exit mismatch:` line joins these — see [token tracking](#pipeline-capture-is-recorded-not-credited).)

Note: `strip = false` takes priority — if pipe stripping is disabled, `prefer_less` has no effect.

### Pipeline capture

**Opt-in.** A pipeline reports its *last* stage's exit code, so `just check 2>&1 | tail -8` reports `tail`'s success even when the tests failed:

```sh
$ just check 2>&1 | tail -8
test result: FAILED. 118 passed; 9 failed
$ echo $?
0            # ← reads as a pass
```

This is not bad luck. The operations you reach for to keep output small — `| tail`, `| head`, `| grep` — are the same operations that discard the failure signal, so every shortcut errs toward a false green.

Pipeline capture closes that gap for the pipelines tokf would otherwise leave alone entirely:

```toml
[pipe]
capture = true   # default: false
```

With it on, tokf runs the *first* stage itself, feeds its output through the rest of the pipeline, and prints the result verbatim — so you still get exactly what you asked for. What tokf adds is that it is the only thing that sees **both** exit codes:

```sh
$ just check 2>&1 | tail -8
Error: `just check` exited 1 but the pipeline reported 0 — this is NOT a pass.
test result: FAILED. 118 passed; 9 failed
[tokf] full output: tokf raw 4711 (~14200 bytes discarded)
$ echo $?
0            # ← unchanged; see below
```

The discarded output is recorded, so `tokf raw 4711` gets back everything the pipe threw away.

#### Difference is the signal

The rule is not "detect false greens" — it is that whenever the two exit codes **differ**, tokf says so. The direction decides the wording and where the line goes, never whether to speak:

| First stage | Pipeline | Meaning | Result |
|-------------|----------|---------|--------|
| *equal* | *equal* | agreement | silent |
| non-zero | `0` | **false green** | `Error:` line on stdout |
| `0` | non-zero | the pipeline matched nothing, or the consumer failed | note |
| non-zero | non-zero, different | both failed; the first stage's code is the verdict | note |

Empty output is also labelled whenever the command itself failed — an empty result reading as "no problems found" is the same mistake one layer down:

```sh
$ ./check.sh | grep FAILED
[tokf] no output — `./check.sh` exited 1; the pipeline matched nothing.
```

#### The exit code is not changed

By default the process exit code stays exactly what the shell would have produced. That is deliberate: rewriting it to the first stage's code would break every caller that consumes the pipeline's status on purpose, such as `cargo build | grep -q warning && echo found`. Reporting changes nothing downstream, so capture is safe to leave on.

If you want the stricter behaviour:

```toml
[pipe]
capture = true
capture_exit = "propagate"   # default: "report"
```

In `propagate` mode tokf exits with the first stage's code, and declines to capture pipelines whose status is clearly being consumed (`&&`/`||` chains, and `grep -q`, `test`, `[` as the final stage).

#### What capture does not touch

Capture applies only where tokf declines today — multi-pipe chains, unsupported pipe targets, and pipelines whose base command has no filter. The existing `--baseline-pipe` stripping keeps priority. Beyond that, these are left alone:

| Left alone | Why |
|------------|-----|
| `set -o pipefail; …`, `${PIPESTATUS[0]}` | You already handle the status |
| `tail -f app.log \| grep ERROR`, `docker logs -f`, `yes`, `watch` | Capture buffers, so a producer that never ends would show nothing at all |
| `cargo test \| less`, `\| fzf`, `\| vim` | Pagers and interactive tools cannot be fed a buffer |
| `cargo test 2>/dev/null \| grep x` | tokf forwards the command's stderr, which would resurrect what you silenced |
| `cargo test \| tail -5 > out.txt` | Output redirects are skipped before rewriting |

Add your own with `capture_deny`, and cap what gets recorded with `capture_max_bytes`:

```toml
[pipe]
capture = true
capture_deny = ["mytool"]
capture_max_bytes = 2097152   # default: 2 MiB; above this, no history row
```

Set `TOKF_PIPE_CAPTURE=0` to turn capture off without editing config, or `=1` to turn it on.

#### `2>&1` is handled structurally

`cargo test 2>&1 | grep error` and `cargo test | grep error` are different questions — cargo writes most of its output to stderr — so tokf feeds the pipeline the combined stream only when you asked for it. The distinction comes from a real bash AST, not a regex: a regex that splits on shell operators cuts `2>&1` in half at the `&`, which is how this exact command evades naive checks.

## External permission engine

By default, tokf does **no** permission checking — the AI tool (Claude Code, Gemini, Cursor) handles its own deny/ask rules natively. tokf only rewrites commands that match a filter and auto-allows them.

You can optionally delegate permission decisions to an external process — a "sub-hook" that performs deeper semantic analysis of commands. When configured, the engine is consulted on **every** command, not just ones tokf has a filter for. This lets the engine auto-approve safe commands without the user being prompted.

### Configuration

Add a `[permissions]` section to `.tokf/rewrites.toml`:

```toml
[permissions]
engine = "external"

[permissions.external]
command = "dippy"
args = ["hook", "handle", "--mode", "{format}"]
timeout_ms = 3000    # default: 5000
on_error = "builtin" # what to do if the engine fails
```

### Tool format (`{format}`)

The `{format}` placeholder in `args` is replaced with the AI tool identifier before spawning:

| Tool | Default value |
|---|---|
| Claude Code | `claude-code` |
| Gemini CLI | `gemini` |
| Cursor | `cursor` |

If the engine expects different names, add a `format_map`:

```toml
[permissions.external]
command = "my-engine"
args = ["check", "--tool", "{format}"]
format_map = { "claude-code" = "claude", "gemini" = "google" }
```

### Protocol

1. tokf spawns the engine process (`command` + `args`, with `{format}` resolved)
2. The original hook JSON (from the AI tool) is written to the engine's **stdin**
3. The engine returns a standard hook response JSON on **stdout** — the same format the AI tool expects
4. tokf extracts the permission decision from the response and applies it to its own rewritten command

The engine sees the **original** command (not the rewritten one). tokf controls the rewrite; the engine controls the permission decision. Engines that exit with a non-zero status but still produce valid JSON will have their JSON verdict honoured — this supports engines like Dippy that use exit codes for signalling alongside a valid response.

### Hook JSON reference (for engine developers)

The engine receives the AI tool's hook JSON verbatim on stdin. The format depends on the tool:

**Claude Code** (`--mode claude-code`):

```json
{"tool_name": "Bash", "tool_input": {"command": "git push --force"}}
```

Expected response — set `permissionDecision` to `"allow"`, `"deny"`, or `"ask"` (or omit for ask):

```json
{
  "hookSpecificOutput": {
    "hookEventName": "PreToolUse",
    "permissionDecision": "allow",
    "updatedInput": {"command": "git push --force"}
  }
}
```

**Gemini CLI** (`--mode gemini`):

```json
{"tool_name": "run_shell_command", "tool_input": {"command": "git push --force"}}
```

Expected response — set `decision` to `"allow"`, `"deny"`, or `"ask"`:

```json
{
  "decision": "allow",
  "hookSpecificOutput": {
    "tool_input": {"command": "git push --force"}
  }
}
```

**Cursor** (`--mode cursor`):

```json
{"command": "git push --force"}
```

Expected response — set `permission` to `"allow"`, `"deny"`, or `"ask"`:

```json
{
  "permission": "allow",
  "updated_input": {"command": "git push --force"}
}
```

### Error handling (`on_error`)

When the engine fails (crash, timeout, invalid output), the `on_error` field determines the fallback:

| Value | Behaviour |
|---|---|
| `"ask"` (default) | Fail closed — prompt user for permission |
| `"allow"` | Fail open — auto-allow the command |
| `"builtin"` | Fall back to built-in deny/ask rule matching |

### Example: Dippy integration

[Dippy](https://github.com/ldayton/Dippy) is a permission engine that performs deep semantic analysis of bash commands — auto-approving safe commands while blocking dangerous ones.

```toml
[permissions]
engine = "external"

[permissions.external]
command = "dippy"
args = ["hook", "handle", "--mode", "{format}"]
timeout_ms = 3000
on_error = "builtin"
```

## Environment variable prefixes

Leading `KEY=VALUE` assignments are automatically stripped before matching, so env-prefixed commands are rewritten correctly:

```sh
# These ARE rewritten — env vars are preserved, the command is wrapped:
DEBUG=1 git status              → DEBUG=1 tokf run git status
RUST_LOG=debug cargo test       → RUST_LOG=debug tokf run cargo test
A=1 B=2 cargo test | tail -5   → A=1 B=2 tokf run --baseline-pipe 'tail -5' cargo test
```

The env vars are passed through verbatim to the underlying command; tokf only rewrites the executable portion.

### Skip patterns and env var prefixes

User-defined skip patterns in `.tokf/rewrites.toml` match against the **full** shell segment, including any leading env vars. A pattern `^cargo` will **not** skip `RUST_LOG=debug cargo test` because the segment doesn't start with `cargo`:

```toml
[skip]
patterns = ["^cargo"]   # skips "cargo test" but NOT "RUST_LOG=debug cargo test"
```

To skip a command regardless of any env prefix, use a pattern that accounts for it:

```toml
[skip]
patterns = ["(?:^|\\s)cargo\\s"]   # matches "cargo" anywhere after start or whitespace
```

## Implicit skip rules

Three implicit skip rules are always active and can't be disabled. They cover cases where rewriting would silently corrupt the agent's data, so there's no plausible reading under which the rewrite would be correct.

### Heredocs

Commands that contain a top-level heredoc (`<<EOF`, `<<-EOF`) are passed through unchanged. Wrapping them with `tokf run` would break the lexical binding between the command and its heredoc body.

```sh
# Not rewritten — heredoc body would be cut off:
cat <<EOF > /tmp/cfg.yaml
key: value
EOF
```

### Heredocs inside command substitution

Commands that contain a heredoc anywhere inside a `$(...)` (or backtick) command substitution are also skipped — even when the substitution is buried deep inside an argument like `git commit -m "$(cat <<'EOF' … EOF)"`. The heredoc body lives in a logically-separate region of the source from the surrounding command, and downstream re-tokenization (clap argv parsing in `tokf run`, second-pass shell parsers, byte-offset pipe stripping) can slice through it. The canonical failure mode this prevents is `git commit -m "$(cat <<'EOF' … EOF)" 2>&1 | tail -10` mangling `-m`'s value into `git: error: switch 'm' requires a value`.

```sh
# Not rewritten — multi-line commit messages, gh PR bodies, etc.:
git add foo && git commit -m "$(cat <<'EOF'
feat: a thing

with multi-line body
EOF
)" && git push

gh pr create -b "$(cat <<EOF
## Summary
…
EOF
)"
```

Unlike the output-redirect skip below, this rule fires for the **whole compound**: if any segment contains a substitution-nested heredoc, sibling `git add` / `git push` segments are also passed through. This is intentionally conservative — re-emitting *any* part of a compound that contains this construct risks downstream byte-offset slicing into the heredoc body.

### Output redirection

Commands that redirect output to a file (`>`, `>>`, `&>`, `&>>`, `>|`, `1>`, `2>`, `<>`, etc.) are also passed through unchanged. The agent explicitly redirected to a file because they want the **raw** output for downstream processing — interposing tokf's filter would write filtered bytes into the file and silently corrupt what the agent reads back.

```sh
# These are NOT rewritten — tokf leaves them alone:
git diff > /tmp/diff.txt          # explicit output redirect — agent wants raw form
git log --all > history.txt       # for grep/awk processing on the file
cargo test > test.log 2>&1        # combined output to file
git status > /dev/null            # output discarded; nothing to filter
exec 3<> /tmp/sock                # read+write file open

# These ARE still rewritten — fd remap only, no file involved:
git diff 2>&1                     # merges stderr into stdout, both still feed the agent
git diff 1>&2                     # redirects stdout to stderr — still no file
git diff >&-                      # closes a file descriptor

# Compound commands are handled per-segment — only the segment with the
# redirect is skipped, the other segments are still rewritten:
git diff > foo.txt; git status    # → "git diff > foo.txt; tokf run git status"
git status && git diff > foo.txt  # → "tokf run git status && git diff > foo.txt"
```

`tee` in a pipeline (`git diff | tee log.txt`) is **not** currently treated as an output redirect because `tee` is a command argument, not a redirect operator. The current pipe-handling behaviour is preserved. This is a known follow-up.

## Transparent-arg commands

Some commands take a shell-code payload that runs in a *different* environment — `ssh HOST 'cmd'` runs `cmd` on the remote host, where tokf is not installed and shouldn't be referenced. For these commands tokf must be especially conservative: it can still wrap the local invocation with `tokf run` (which preserves the argv byte-for-byte), but **user `[[rewrite]]` regex rules are not applied** because a sufficiently broad pattern can splice text into the opaque payload and break the remote call.

The built-in list — always active, can't be disabled — is `ssh`, `mosh`, `slogin`. Basename matching applies, so `/usr/bin/ssh` is treated identically to `ssh`.

You can extend the list via `[transparent]` for tools like `kubectl exec`, `docker exec`, etc.:

```toml
[transparent]
commands = ["kubectl", "doctl"]
```

Names are matched against the basename of the command's first word. `commands` extends — not replaces — the built-in list, so `kubectl` is added on top of `ssh`/`mosh`/`slogin`.

What still happens for transparent commands:
- The standard `tokf run <cmd>` wrap from a matching filter (argv-preserving prefix only).
- Pipe stripping with `--baseline-pipe '<suffix>'` (flags inserted between `tokf run` and `<cmd>`; the inner argv is untouched).
- The built-in `^tokf ` skip and the heredoc / output-redirect skips above.

What is gated:
- User `[[rewrite]]` regex rules in `rewrites.toml`. They run on the full command string and could splice text into the inner argv, so they're skipped when the first command word's basename is in the transparent list.

If you genuinely need a regex rewrite for an ssh-class command, invoke it explicitly: `tokf run ssh …` is preserved by the `^tokf ` skip rule, so it won't be re-rewritten.

This was added to address [#338](https://github.com/mpecan/tokf/issues/338), where a long-output `ssh HOST 'cmd'` would land `tokf` on the remote bash and exit 127.

## Local environment wrappers

Some commands wrap an inner command that runs in a *local* environment — the canonical example is `nix develop -c cargo test`, which runs `cargo test` inside a Nix devshell on the same machine. By default tokf only sees the outer command (`nix`), so a `cargo test` filter never matches.

Local wrappers are the **mirror image** of transparent-arg commands. Transparent commands (`ssh`) run their payload remotely, so tokf stays hands-off. Local wrappers run their inner command locally, so tokf can safely:

1. **Inspect** the inner command to pick a filter (`nix develop -c cargo test` → matches the `cargo test` filter), and
2. **Wrap the whole command** with `tokf run` and filter its combined output.

tokf uses the *outer* wrap — `tokf run nix develop -c cargo test`, not `nix develop -c tokf run cargo test`. Because tokf is the parent process and captures the wrapper's output, nothing requires `tokf` to be on `PATH` *inside* the devshell (which would reintroduce the remote-shell failure mode from #338 locally).

```sh
# What you type:
nix develop -c cargo test

# What tokf rewrites it to (outer wrap):
tokf run nix develop -c cargo test        # → cargo test filter applied to the output

# With a pipe, the pipe is stripped and re-expressed as a baseline:
nix develop -c cargo test | tail -5
  →  tokf run --baseline-pipe 'tail -5' nix develop -c cargo test
```

### Built-in wrappers

The built-in list, active by default, is:

| Command | Prefix matched | Marker (inner command follows) |
|---|---|---|
| `nix` | `nix develop …` | `-c`, `--command` |

Any flags or attributes between `nix develop` and the marker are tolerated, so `nix develop .#agent --impure -c cargo test` unwraps correctly. Basename matching applies (`/nix/store/…/bin/nix` is treated as `nix`). A marker with nothing after it (a bare `nix develop -c`) is not a match.

### Configuring wrappers (`[local_wrapper]`)

Add your own wrappers, disable built-ins by name, or turn built-ins off entirely:

```toml
[local_wrapper]
# Turn off ALL built-in wrappers (user rules below still apply). Default: true.
builtins = true
# Disable specific built-ins by command basename.
disabled = ["nix"]

# Add your own wrappers. These extend the built-ins.
[[local_wrapper.rules]]
command = "distrobox"       # matched against the first word's basename
subcommands = ["enter"]     # must immediately follow `command`; omit if not needed
markers = ["--"]            # the inner command starts after the first marker
```

- `command` / `subcommands` decide **which prefixes** are treated as wrappers.
- `markers` decides **which part of the command is parsed** as the filterable inner command — everything after the first marker.
- `disabled` removes named built-ins; `builtins = false` removes all of them. User `rules` always apply.

### Limitation: nested task runners

A task runner nested inside a local wrapper — e.g. `nix develop -c make check` — is **not** filtered per recipe line. Task-runner integration works by injecting `SHELL=tokf` so `make` runs each recipe line through tokf, which would require `tokf` inside the devshell (the exact thing outer-wrapping avoids). Such commands pass through unchanged.

This was added to address [#403](https://github.com/mpecan/tokf/issues/403).

## Debug settings

The `[debug]` section enables diagnostic logging for the rewrite system. All settings are off by default.

```toml
[debug]
log_parse_failures = true
```

| Field | Default | Description |
|---|---|---|
| `log_parse_failures` | `false` | Log to stderr when the bash parser (rable) fails to parse a command, causing the rewrite system to fall back to simple string matching. Helps diagnose unexpected "unmatched quote" errors or commands that should have been skipped but weren't. |
