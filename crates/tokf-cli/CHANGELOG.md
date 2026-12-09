# Changelog

## [0.2.55](https://github.com/mpecan/tokf/compare/tokf-v0.2.54...tokf-v0.2.55) (2026-12-09)


### Bug Fixes

* **rewrite:** keep a project's own shell under the make/just wrappers ([#477](https://github.com/mpecan/tokf/issues/477)) ([e034bf0](https://github.com/mpecan/tokf/commit/e034bf07018e0cc611107c5250475fac13311708))


### Dependencies

* The following workspace dependencies were updated
  * dependencies
    * tokf-common bumped from 0.2.54 to 0.2.55
    * tokf-filter bumped from 0.2.54 to 0.2.55
    * tokf-hook-types bumped from 0.2.54 to 0.2.55

## [0.2.54](https://github.com/mpecan/tokf/compare/tokf-v0.2.53...tokf-v0.2.54) (2026-09-06)


### Features

* **rewrite:** leave git unrewritten inside linked worktrees ([#469](https://github.com/mpecan/tokf/issues/469)) ([32cb237](https://github.com/mpecan/tokf/commit/32cb2377ec0bf9cfa9893b7931ee4059683fb0e1))


### Dependencies

* The following workspace dependencies were updated
  * dependencies
    * tokf-common bumped from 0.2.53 to 0.2.54
    * tokf-filter bumped from 0.2.53 to 0.2.54
    * tokf-hook-types bumped from 0.2.53 to 0.2.54

## [0.2.53](https://github.com/mpecan/tokf/compare/tokf-v0.2.52...tokf-v0.2.53) (2026-08-28)


### Features

* **rewrite:** capture pipelines to surface swallowed exit codes ([#462](https://github.com/mpecan/tokf/issues/462)) ([7369dcf](https://github.com/mpecan/tokf/commit/7369dcf57875b6ccbedcefd15110967ca868adc6))


### Bug Fixes

* **runner:** resolve programs the way Windows does ([#454](https://github.com/mpecan/tokf/issues/454)) ([e79c794](https://github.com/mpecan/tokf/commit/e79c794f04b3348bb39e6c9e6d14ad925e21c4ad))


### Documentation

* **rewrite:** fill the gaps left by pipeline capture ([#464](https://github.com/mpecan/tokf/issues/464)) ([3b69747](https://github.com/mpecan/tokf/commit/3b69747733d488e15873d95ba7306ad6c8037c91))


### Dependencies

* The following workspace dependencies were updated
  * dependencies
    * tokf-common bumped from 0.2.52 to 0.2.53
    * tokf-filter bumped from 0.2.52 to 0.2.53
    * tokf-hook-types bumped from 0.2.52 to 0.2.53

## [0.2.52](https://github.com/mpecan/tokf/compare/tokf-v0.2.51...tokf-v0.2.52) (2026-07-23)


### Features

* **filter:** reject nondeterministic filters at publish time ([#427](https://github.com/mpecan/tokf/issues/427)) ([#440](https://github.com/mpecan/tokf/issues/440)) ([2b17819](https://github.com/mpecan/tokf/commit/2b178198114213719e56498e10b53ac38527d1bf))


### Bug Fixes

* **filter:** make `run` overrides honest about what was executed ([#436](https://github.com/mpecan/tokf/issues/436)) ([97d5ed8](https://github.com/mpecan/tokf/commit/97d5ed8b41af458c12df9fb0e1702929cf7cec79))
* **hook:** propagate --no-mask-exit-code into hook-generated rewrites ([#414](https://github.com/mpecan/tokf/issues/414)) ([#439](https://github.com/mpecan/tokf/issues/439)) ([3b3cd2e](https://github.com/mpecan/tokf/commit/3b3cd2ebcd6e0cd34e7eefb4f52ee66eb64bd002))
* **hook:** stop --no-cache from enabling verbose rewrite diagnostics ([#431](https://github.com/mpecan/tokf/issues/431)) ([#441](https://github.com/mpecan/tokf/issues/441)) ([a739d21](https://github.com/mpecan/tokf/commit/a739d21ff4b53f30e02cfcd8b58e57979d809088))


### Dependencies

* The following workspace dependencies were updated
  * dependencies
    * tokf-common bumped from 0.2.51 to 0.2.52
    * tokf-filter bumped from 0.2.51 to 0.2.52
    * tokf-hook-types bumped from 0.2.51 to 0.2.52

## [0.2.51](https://github.com/mpecan/tokf/compare/tokf-v0.2.50...tokf-v0.2.51) (2026-07-22)


### Features

* **filter:** add rarity-weighted richness metric to tokf verify ([#421](https://github.com/mpecan/tokf/issues/421)) ([4fdc71b](https://github.com/mpecan/tokf/commit/4fdc71ba760632dea5a27168ad71b11b0df40607))
* **output:** annotate filtered output with its history entry ID ([#424](https://github.com/mpecan/tokf/issues/424)) ([96d9ad3](https://github.com/mpecan/tokf/commit/96d9ad3ee6b01558295eaa6e86ed97a19d60e207))
* **runner:** assert filter output is byte-stable across repeated runs ([#423](https://github.com/mpecan/tokf/issues/423)) ([9e01c6c](https://github.com/mpecan/tokf/commit/9e01c6c175627167793847057d7f7efd4ded00bf))
* **tracking:** verify and recalibrate the bytes/4 token estimator ([#425](https://github.com/mpecan/tokf/issues/425)) ([5a7f43a](https://github.com/mpecan/tokf/commit/5a7f43a6b534eee5eb3b809168cb6ebc3d1b63d0))


### Bug Fixes

* **cli:** repair stdlib-publish build broken by the Runtime refactor ([#434](https://github.com/mpecan/tokf/issues/434)) ([731b8d6](https://github.com/mpecan/tokf/commit/731b8d6ea816671c0bd7ceec27f059af0818d364))
* **config:** stop unit tests writing to the real keychain and shims dir ([#426](https://github.com/mpecan/tokf/issues/426)) ([0ce4c9b](https://github.com/mpecan/tokf/commit/0ce4c9bc9c02106986ee556f0189a14d9bdf1e1c))
* **server,cli:** server recomputes content_hash on download to absorb FilterConfig schema drift ([#351](https://github.com/mpecan/tokf/issues/351)) ([83ee764](https://github.com/mpecan/tokf/commit/83ee76474b7feea785f0793bfe3ac0fe6f899945))
* **server:** stop v1-hash backfill being cancelled mid-batch ([#433](https://github.com/mpecan/tokf/issues/433)) ([feb0047](https://github.com/mpecan/tokf/commit/feb0047989d1866814943d792e2001daa5fe6255))


### Code Refactoring

* **config:** replace ambient global runtime config with an explicit Runtime ([#432](https://github.com/mpecan/tokf/issues/432)) ([02fa24a](https://github.com/mpecan/tokf/commit/02fa24a88514b2799e670438c5240098ff1422e2))


### Dependencies

* The following workspace dependencies were updated
  * dependencies
    * tokf-common bumped from 0.2.50 to 0.2.51
    * tokf-filter bumped from 0.2.50 to 0.2.51
    * tokf-hook-types bumped from 0.2.50 to 0.2.51

## [0.2.50](https://github.com/mpecan/tokf/compare/tokf-v0.2.49...tokf-v0.2.50) (2026-07-04)


### Features

* unwrap local environment wrappers (nix develop -c) ([#406](https://github.com/mpecan/tokf/issues/406)) ([f9bf210](https://github.com/mpecan/tokf/commit/f9bf2109b6de030826335b17325c7bc55e1f6d5d))


### Dependencies

* The following workspace dependencies were updated
  * dependencies
    * tokf-common bumped from 0.2.49 to 0.2.50
    * tokf-filter bumped from 0.2.49 to 0.2.50
    * tokf-hook-types bumped from 0.2.49 to 0.2.50

## [0.2.49](https://github.com/mpecan/tokf/compare/tokf-v0.2.48...tokf-v0.2.49) (2026-06-20)


### Bug Fixes

* **rewrite:** correct multibyte UTF-8 compound rewrites ([#383](https://github.com/mpecan/tokf/issues/383)) ([#395](https://github.com/mpecan/tokf/issues/395)) ([3a822d0](https://github.com/mpecan/tokf/commit/3a822d0c3d1334085901bffd644c3ff84e50ff92))


### Dependencies

* The following workspace dependencies were updated
  * dependencies
    * tokf-common bumped from 0.2.48 to 0.2.49
    * tokf-filter bumped from 0.2.48 to 0.2.49
    * tokf-hook-types bumped from 0.2.48 to 0.2.49

## [0.2.48](https://github.com/mpecan/tokf/compare/tokf-v0.2.47...tokf-v0.2.48) (2026-06-18)


### Bug Fixes

* **rewrite:** preserve newline after operator in nested-list segments ([#393](https://github.com/mpecan/tokf/issues/393)) ([e9c35c8](https://github.com/mpecan/tokf/commit/e9c35c88212d5320343d55ae634efa8f86031066))


### Dependencies

* The following workspace dependencies were updated
  * dependencies
    * tokf-common bumped from 0.2.47 to 0.2.48
    * tokf-filter bumped from 0.2.47 to 0.2.48
    * tokf-hook-types bumped from 0.2.47 to 0.2.48

## [0.2.47](https://github.com/mpecan/tokf/compare/tokf-v0.2.46...tokf-v0.2.47) (2026-06-14)


### Bug Fixes

* **filter:** passthrough gh pr/issue filters when user supplies --json/-q/--jq ([#382](https://github.com/mpecan/tokf/issues/382)) ([618955e](https://github.com/mpecan/tokf/commit/618955ef6ce52b8ba04e6f8538e618e3650c830c)), closes [#381](https://github.com/mpecan/tokf/issues/381)


### Dependencies

* The following workspace dependencies were updated
  * dependencies
    * tokf-common bumped from 0.2.46 to 0.2.47
    * tokf-filter bumped from 0.2.46 to 0.2.47
    * tokf-hook-types bumped from 0.2.46 to 0.2.47

## [0.2.46](https://github.com/mpecan/tokf/compare/tokf-v0.2.45...tokf-v0.2.46) (2026-06-07)


### Features

* **hook:** add Codex PreToolUse integration ([#368](https://github.com/mpecan/tokf/issues/368)) ([8c4e733](https://github.com/mpecan/tokf/commit/8c4e73390e42f55a463cf2094f41a76d58b1c817))


### Dependencies

* The following workspace dependencies were updated
  * dependencies
    * tokf-common bumped from 0.2.45 to 0.2.46
    * tokf-filter bumped from 0.2.45 to 0.2.46
    * tokf-hook-types bumped from 0.2.45 to 0.2.46

## [0.2.45](https://github.com/mpecan/tokf/compare/tokf-v0.2.44...tokf-v0.2.45) (2026-05-12)


### Bug Fixes

* **cli:** avoid cache manifest temp-file races ([#375](https://github.com/mpecan/tokf/issues/375)) ([2fe62b2](https://github.com/mpecan/tokf/commit/2fe62b2b835523eaea0a036a824c0f27dfe04ea0))
* **cli:** include missing program in not found errors ([#364](https://github.com/mpecan/tokf/issues/364)) ([f63580a](https://github.com/mpecan/tokf/commit/f63580aa5903066e1ca8a189574d09a5721e5ca1))
* **cli:** preserve global flags in run overrides ([#366](https://github.com/mpecan/tokf/issues/366)) ([7c93126](https://github.com/mpecan/tokf/commit/7c93126b127e8f29de94234a9f06be6286c770cc))
* **hook:** opencode plugin shape + Electron Node-runtime compat ([#378](https://github.com/mpecan/tokf/issues/378)) ([f8f8d3d](https://github.com/mpecan/tokf/commit/f8f8d3d7b26329d986c542a4d74a93596bc3a023))


### Dependencies

* The following workspace dependencies were updated
  * dependencies
    * tokf-common bumped from 0.2.44 to 0.2.45
    * tokf-filter bumped from 0.2.44 to 0.2.45
    * tokf-hook-types bumped from 0.2.44 to 0.2.45

## [0.2.44](https://github.com/mpecan/tokf/compare/tokf-v0.2.43...tokf-v0.2.44) (2026-05-05)


### Bug Fixes

* **cli:** use PowerShell for run filters on Windows ([#361](https://github.com/mpecan/tokf/issues/361)) ([99621c9](https://github.com/mpecan/tokf/commit/99621c9f4cbe3837d03b2f741fd425fd5f4a3994))


### Dependencies

* The following workspace dependencies were updated
  * dependencies
    * tokf-common bumped from 0.2.43 to 0.2.44
    * tokf-filter bumped from 0.2.43 to 0.2.44
    * tokf-hook-types bumped from 0.2.43 to 0.2.44

## [0.2.43](https://github.com/mpecan/tokf/compare/tokf-v0.2.42...tokf-v0.2.43) (2026-04-29)


### Bug Fixes

* **rewrite:** preserve newline separators in compound commands ([#356](https://github.com/mpecan/tokf/issues/356)) ([dc5de0f](https://github.com/mpecan/tokf/commit/dc5de0f7958cc20487d465d812499449d47e6364))
* **rewrite:** protect remote-shell argv from regex rewrites ([#348](https://github.com/mpecan/tokf/issues/348)) ([08b86ab](https://github.com/mpecan/tokf/commit/08b86ab9b3347093a21241dd7f706a8d1a17ce65))


### Dependencies

* The following workspace dependencies were updated
  * dependencies
    * tokf-common bumped from 0.2.42 to 0.2.43
    * tokf-filter bumped from 0.2.42 to 0.2.43
    * tokf-hook-types bumped from 0.2.42 to 0.2.43

## [0.2.42](https://github.com/mpecan/tokf/compare/tokf-v0.2.41...tokf-v0.2.42) (2026-04-27)


### Features

* **cli:** add tokf issue subcommand for diagnostic reports ([#349](https://github.com/mpecan/tokf/issues/349)) ([ee87fa7](https://github.com/mpecan/tokf/commit/ee87fa7c1d0b2773f194e65488eebafc4f3e543b))


### Bug Fixes

* **hook:** exit 0 for Ask so Claude Code reads JSON verdict ([#347](https://github.com/mpecan/tokf/issues/347)) ([9077b17](https://github.com/mpecan/tokf/commit/9077b170b1f7b7c2b0dac865894dd950b6b1a730))


### Dependencies

* The following workspace dependencies were updated
  * dependencies
    * tokf-common bumped from 0.2.41 to 0.2.42
    * tokf-filter bumped from 0.2.41 to 0.2.42
    * tokf-hook-types bumped from 0.2.41 to 0.2.42

## [0.2.41](https://github.com/mpecan/tokf/compare/tokf-v0.2.40...tokf-v0.2.41) (2026-04-14)


### Features

* **filter:** args-based variant detection ([#326](https://github.com/mpecan/tokf/issues/326)) ([#334](https://github.com/mpecan/tokf/issues/334)) ([19c4d0e](https://github.com/mpecan/tokf/commit/19c4d0e4e4243ad38d876aef1f2442ed52b57b9b))


### Dependencies

* The following workspace dependencies were updated
  * dependencies
    * tokf-common bumped from 0.2.40 to 0.2.41
    * tokf-filter bumped from 0.2.40 to 0.2.41
    * tokf-hook-types bumped from 0.2.40 to 0.2.41

## [0.2.40](https://github.com/mpecan/tokf/compare/tokf-v0.2.39...tokf-v0.2.40) (2026-04-13)


### Features

* **cli:** tokf doctor — detect filters causing agent confusion ([#329](https://github.com/mpecan/tokf/issues/329)) ([694c66c](https://github.com/mpecan/tokf/commit/694c66c6c0ee186209dec47ca3f21c0ccfbc3c7e))
* **filter:** generic [tree] transform for path-list outputs ([#325](https://github.com/mpecan/tokf/issues/325)) ([322e133](https://github.com/mpecan/tokf/commit/322e133323ad3e78583577a1ed9c694193845508))
* **filter:** reduce observed agent confusion in git diff/status/log ([#320](https://github.com/mpecan/tokf/issues/320)) ([6992712](https://github.com/mpecan/tokf/commit/69927126e8cbb6b90ce803a51a22692981e47b02))
* **hook:** forward permission decision reasons to AI tools ([#317](https://github.com/mpecan/tokf/issues/317)) ([cf6b5d7](https://github.com/mpecan/tokf/commit/cf6b5d7bc9eaa2bbf1f8b3dececd1741ffa0bb58))


### Bug Fixes

* **rewrite:** skip filtering when output is redirected to a file ([#323](https://github.com/mpecan/tokf/issues/323)) ([dd66681](https://github.com/mpecan/tokf/commit/dd66681e68bd96a907b9f2203bdbb679c0626109))


### Dependencies

* The following workspace dependencies were updated
  * dependencies
    * tokf-common bumped from 0.2.39 to 0.2.40
    * tokf-filter bumped from 0.2.39 to 0.2.40
    * tokf-hook-types bumped from 0.2.39 to 0.2.40

## [0.2.39](https://github.com/mpecan/tokf/compare/tokf-v0.2.38...tokf-v0.2.39) (2026-03-26)


### Features

* extract shared hook types into tokf-hook-types crate ([#314](https://github.com/mpecan/tokf/issues/314)) ([40148bf](https://github.com/mpecan/tokf/commit/40148bf6756eca98d78f765a43ce1fd8e896ca8f))


### Dependencies

* The following workspace dependencies were updated
  * dependencies
    * tokf-common bumped from 0.2.38 to 0.2.39
    * tokf-filter bumped from 0.2.38 to 0.2.39
    * tokf-hook-types bumped from 0.2.38 to 0.2.39

## [0.2.38](https://github.com/mpecan/tokf/compare/tokf-v0.2.37...tokf-v0.2.38) (2026-03-25)


### Features

* **hook,rewrite:** rable bash parsing + pluggable permission engine ([#311](https://github.com/mpecan/tokf/issues/311)) ([8f58b45](https://github.com/mpecan/tokf/commit/8f58b45c6b78fc592c1ab7c16e679f7e7a960c00))


### Bug Fixes

* **deps:** update rust crate which to v8 ([#309](https://github.com/mpecan/tokf/issues/309)) ([89b1a56](https://github.com/mpecan/tokf/commit/89b1a564190d888b90e23e52fa06660d87ccd7e6))


### Dependencies

* The following workspace dependencies were updated
  * dependencies
    * tokf-common bumped from 0.2.37 to 0.2.38
    * tokf-filter bumped from 0.2.37 to 0.2.38

## [0.2.37](https://github.com/mpecan/tokf/compare/tokf-v0.2.36...tokf-v0.2.37) (2026-03-19)


### Features

* **cli:** generic fallback commands — tokf err, tokf test, tokf summary ([#298](https://github.com/mpecan/tokf/issues/298)) ([5ec063e](https://github.com/mpecan/tokf/commit/5ec063e3ae60db5583ad4ba6d1452010e04daa12))
* **cli:** tokf setup — interactive wizard for AI tool detection ([#306](https://github.com/mpecan/tokf/issues/306)) ([f47569b](https://github.com/mpecan/tokf/commit/f47569b1ebaa81ec01834378cd7cdc556b4fffe5))
* **filter:** add cargo/nextest filter ([#305](https://github.com/mpecan/tokf/issues/305)) ([d2f7b96](https://github.com/mpecan/tokf/commit/d2f7b9641b12e8567fc74b0aeaf21b695e2b298e))


### Dependencies

* The following workspace dependencies were updated
  * dependencies
    * tokf-common bumped from 0.2.36 to 0.2.37
    * tokf-filter bumped from 0.2.36 to 0.2.37

## [0.2.36](https://github.com/mpecan/tokf/compare/tokf-v0.2.35...tokf-v0.2.36) (2026-03-14)


### Features

* **cli:** tokf discover — find missed token savings in AI sessions ([#294](https://github.com/mpecan/tokf/issues/294)) ([f004204](https://github.com/mpecan/tokf/commit/f0042045a973f29468009c032247132d6fd29fc3))


### Bug Fixes

* **cli:** default discover to showing only unfiltered commands ([#297](https://github.com/mpecan/tokf/issues/297)) ([835e48e](https://github.com/mpecan/tokf/commit/835e48e0bb68e22685602f83f3769bc09a0688c6))
* **rewrite:** use pattern_matches_prefix for consistent filter matching ([#295](https://github.com/mpecan/tokf/issues/295)) ([dc2fe58](https://github.com/mpecan/tokf/commit/dc2fe589f1849e2f42241fbcd85a2083c1a81236))


### Dependencies

* The following workspace dependencies were updated
  * dependencies
    * tokf-common bumped from 0.2.35 to 0.2.36
    * tokf-filter bumped from 0.2.35 to 0.2.36

## [0.2.35](https://github.com/mpecan/tokf/compare/tokf-v0.2.34...tokf-v0.2.35) (2026-03-13)


### Bug Fixes

* **hook:** support wildcards in any position in permission patterns ([#291](https://github.com/mpecan/tokf/issues/291)) ([99c9181](https://github.com/mpecan/tokf/commit/99c9181686ab5ed3a6a716373395fcd36ad9d66f))


### Dependencies

* The following workspace dependencies were updated
  * dependencies
    * tokf-common bumped from 0.2.34 to 0.2.35
    * tokf-filter bumped from 0.2.34 to 0.2.35

## [0.2.34](https://github.com/mpecan/tokf/compare/tokf-v0.2.33...tokf-v0.2.34) (2026-03-13)


### Bug Fixes

* **hook:** respect Claude Code deny/ask permission rules on rewrite ([#289](https://github.com/mpecan/tokf/issues/289)) ([b1255d3](https://github.com/mpecan/tokf/commit/b1255d3d8106d5c2665987d3dbe79275f2f8a2b6))


### Dependencies

* The following workspace dependencies were updated
  * dependencies
    * tokf-common bumped from 0.2.33 to 0.2.34
    * tokf-filter bumped from 0.2.33 to 0.2.34

## [0.2.33](https://github.com/mpecan/tokf/compare/tokf-v0.2.32...tokf-v0.2.33) (2026-03-13)


### Features

* **hook:** add Gemini CLI, Cursor, Cline, Windsurf, Copilot, and Aider integrations ([#286](https://github.com/mpecan/tokf/issues/286)) ([5ef91f3](https://github.com/mpecan/tokf/commit/5ef91f3389d1191a576816dcd0f5b05a85e5089f))


### Dependencies

* The following workspace dependencies were updated
  * dependencies
    * tokf-common bumped from 0.2.32 to 0.2.33
    * tokf-filter bumped from 0.2.32 to 0.2.33

## [0.2.32](https://github.com/mpecan/tokf/compare/tokf-v0.2.31...tokf-v0.2.32) (2026-03-13)


### Features

* **filter:** add description, truncate_lines_at, on_empty, and top-level tail ([#278](https://github.com/mpecan/tokf/issues/278)) ([4418619](https://github.com/mpecan/tokf/commit/4418619dde23770f9684fe5dff59f46b40945444))
* **filter:** add RTK filter format compatibility ([#281](https://github.com/mpecan/tokf/issues/281)) ([494e770](https://github.com/mpecan/tokf/commit/494e770f569c003fd76706ad65055e0f13841bf3))
* **output:** compression indicator, tokf raw alias, and TOKF.md context ([#282](https://github.com/mpecan/tokf/issues/282)) ([78fa850](https://github.com/mpecan/tokf/commit/78fa850c671e315434d92bd056e4a67727c6da41))


### Documentation

* **filter:** add description to all 48 built-in filters ([#280](https://github.com/mpecan/tokf/issues/280)) ([ce63527](https://github.com/mpecan/tokf/commit/ce63527a04e893575d446ad6e3ac9d161aea7874))


### Dependencies

* The following workspace dependencies were updated
  * dependencies
    * tokf-common bumped from 0.2.31 to 0.2.32
    * tokf-filter bumped from 0.2.31 to 0.2.32

## [0.2.31](https://github.com/mpecan/tokf/compare/tokf-v0.2.30...tokf-v0.2.31) (2026-03-11)


### Features

* **filter:** add passthrough_args to skip filters on flag conflicts ([#275](https://github.com/mpecan/tokf/issues/275)) ([36d43d0](https://github.com/mpecan/tokf/commit/36d43d0dbcf99e7506aa92701a2f78f35906882a))


### Dependencies

* The following workspace dependencies were updated
  * dependencies
    * tokf-common bumped from 0.2.30 to 0.2.31
    * tokf-filter bumped from 0.2.30 to 0.2.31

## [0.2.30](https://github.com/mpecan/tokf/compare/tokf-v0.2.29...tokf-v0.2.30) (2026-03-10)


### Features

* **filter:** version info in search, backfill fix, per-command deprecation ([#272](https://github.com/mpecan/tokf/issues/272)) ([59ce733](https://github.com/mpecan/tokf/commit/59ce733a0c381c7859f370c1d06ae24443b3f0ab))


### Bug Fixes

* **runner:** use unquoted args for rewrite matching in shell argv mode ([#273](https://github.com/mpecan/tokf/issues/273)) ([ed298a8](https://github.com/mpecan/tokf/commit/ed298a867cb9b3d0867c08d19fa5a875088539f4))


### Dependencies

* The following workspace dependencies were updated
  * dependencies
    * tokf-common bumped from 0.2.29 to 0.2.30
    * tokf-filter bumped from 0.2.29 to 0.2.30

## [0.2.29](https://github.com/mpecan/tokf/compare/tokf-v0.2.28...tokf-v0.2.29) (2026-03-08)


### Features

* **runner:** migrate shims to use shell mode ([#268](https://github.com/mpecan/tokf/issues/268)) ([0c1b718](https://github.com/mpecan/tokf/commit/0c1b718cf398e405015c239224582840b54c5092))


### Bug Fixes

* **cli:** isolate cli_cache tests to prevent shim races ([#269](https://github.com/mpecan/tokf/issues/269)) ([9b590f1](https://github.com/mpecan/tokf/commit/9b590f1867b519ff34d2b939c5bd9ba1a5aaf675))
* **filter:** gh pr checks false positive on failures ([#266](https://github.com/mpecan/tokf/issues/266)) ([c0ef9fd](https://github.com/mpecan/tokf/commit/c0ef9fd9a23835f68480f3a50003d54c8ef91d40))


### Dependencies

* The following workspace dependencies were updated
  * dependencies
    * tokf-common bumped from 0.2.28 to 0.2.29
    * tokf-filter bumped from 0.2.28 to 0.2.29

## [0.2.28](https://github.com/mpecan/tokf/compare/tokf-v0.2.27...tokf-v0.2.28) (2026-03-07)


### Features

* **catalog:** filter versioning & grouped catalog ([#265](https://github.com/mpecan/tokf/issues/265)) ([a326481](https://github.com/mpecan/tokf/commit/a3264817594e7377a8a45776755c3ee9a9941a67))
* **runner:** PATH-based shim injection for sub-process filtering ([#262](https://github.com/mpecan/tokf/issues/262)) ([2fa1e50](https://github.com/mpecan/tokf/commit/2fa1e5007fe6e2aee1e0d96dde8514754112f81a))


### Dependencies

* The following workspace dependencies were updated
  * dependencies
    * tokf-common bumped from 0.2.27 to 0.2.28
    * tokf-filter bumped from 0.2.27 to 0.2.28

## [0.2.27](https://github.com/mpecan/tokf/compare/tokf-v0.2.26...tokf-v0.2.27) (2026-03-06)


### Bug Fixes

* **filter:** remove wildcard from gh view/checks patterns that consumed {args} ([#260](https://github.com/mpecan/tokf/issues/260)) ([eb6048f](https://github.com/mpecan/tokf/commit/eb6048fc797a2a154b3c81db8c45676fbd5b06c6))


### Dependencies

* The following workspace dependencies were updated
  * dependencies
    * tokf-common bumped from 0.2.26 to 0.2.27
    * tokf-filter bumped from 0.2.26 to 0.2.27

## [0.2.26](https://github.com/mpecan/tokf/compare/tokf-v0.2.25...tokf-v0.2.26) (2026-03-06)


### Features

* **cli:** add `tokf telemetry status` subcommand ([#87](https://github.com/mpecan/tokf/issues/87)) ([#254](https://github.com/mpecan/tokf/issues/254)) ([f7138c1](https://github.com/mpecan/tokf/commit/f7138c19c4390976641107ff4de7ab8c68d74aa3))
* **cli:** add reduction stats to tokf verify ([#250](https://github.com/mpecan/tokf/issues/250)) ([ff6bd23](https://github.com/mpecan/tokf/commit/ff6bd230ef9a2059d6bcf0c670a4e6f52ca9a9ac))
* **filter:** condense cargo clippy error output with grouping ([#256](https://github.com/mpecan/tokf/issues/256)) ([5916a80](https://github.com/mpecan/tokf/commit/5916a8045dc3d4cdd0fe49eef9d1393524695425))
* **filter:** JSON extraction via JSONPath (RFC 9535) ([#255](https://github.com/mpecan/tokf/issues/255)) ([dd2759b](https://github.com/mpecan/tokf/commit/dd2759b615f6d54212c2be501c5f27c5593db95e))
* **telemetry:** OpenTelemetry OTLP metrics exporter ([#85](https://github.com/mpecan/tokf/issues/85)) ([#134](https://github.com/mpecan/tokf/issues/134)) ([9b7303d](https://github.com/mpecan/tokf/commit/9b7303dd96b15b4301797a9ee1596b0c294c6e90))
* **tracking:** track raw_bytes, enhance gain display, fix passthrough filters ([#257](https://github.com/mpecan/tokf/issues/257)) ([718552c](https://github.com/mpecan/tokf/commit/718552c31b715de05024b8b89c6274223da64830))


### Dependencies

* The following workspace dependencies were updated
  * dependencies
    * tokf-common bumped from 0.2.25 to 0.2.26
    * tokf-filter bumped from 0.2.25 to 0.2.26

## [0.2.25](https://github.com/mpecan/tokf/compare/tokf-v0.2.24...tokf-v0.2.25) (2026-03-04)


### Features

* **cli:** improve search ergonomics ([#248](https://github.com/mpecan/tokf/issues/248)) ([a6bc402](https://github.com/mpecan/tokf/commit/a6bc402ec19e2ff0918ed1314ce541a18db79608))


### Dependencies

* The following workspace dependencies were updated
  * dependencies
    * tokf-common bumped from 0.2.24 to 0.2.25
    * tokf-filter bumped from 0.2.24 to 0.2.25

## [0.2.24](https://github.com/mpecan/tokf/compare/tokf-v0.2.23...tokf-v0.2.24) (2026-03-04)


### Features

* **filter:** add eslint, prettier, and ruff filters ([#164](https://github.com/mpecan/tokf/issues/164)) ([2771860](https://github.com/mpecan/tokf/commit/27718600f8a4e0ca08e8e050b36209777d18ea34))
* **filter:** add go/test filter (issue [#42](https://github.com/mpecan/tokf/issues/42)) ([#246](https://github.com/mpecan/tokf/issues/246)) ([ffdcd30](https://github.com/mpecan/tokf/commit/ffdcd304b9ec8bca44464619f88c362d8a94cd72))
* **filter:** add playwright, vue-tsc, firebase deploy, and vite/build filters ([#165](https://github.com/mpecan/tokf/issues/165)) ([ac4f49e](https://github.com/mpecan/tokf/commit/ac4f49e93edd0f663d0a33ca08c9c683a131a76b))


### Dependencies

* The following workspace dependencies were updated
  * dependencies
    * tokf-common bumped from 0.2.23 to 0.2.24
    * tokf-filter bumped from 0.2.23 to 0.2.24

## [0.2.23](https://github.com/mpecan/tokf/compare/tokf-v0.2.22...tokf-v0.2.23) (2026-03-04)


### Miscellaneous

* **tokf:** Synchronize workspace versions


### Dependencies

* The following workspace dependencies were updated
  * dependencies
    * tokf-common bumped from 0.2.22 to 0.2.23
    * tokf-filter bumped from 0.2.22 to 0.2.23

## [0.2.22](https://github.com/mpecan/tokf/compare/tokf-v0.2.21...tokf-v0.2.22) (2026-03-04)


### Miscellaneous

* **tokf:** Synchronize workspace versions


### Dependencies

* The following workspace dependencies were updated
  * dependencies
    * tokf-common bumped from 0.2.21 to 0.2.22
    * tokf-filter bumped from 0.2.21 to 0.2.22

## [0.2.21](https://github.com/mpecan/tokf/compare/tokf-v0.2.20...tokf-v0.2.21) (2026-03-04)


### Features

* **cli:** add rich color for gain, with NO_COLOR support ([#240](https://github.com/mpecan/tokf/issues/240)) ([e9e3e58](https://github.com/mpecan/tokf/commit/e9e3e582c34532c812c376010299c97350dfb8c1))
* **safety:** add filter examples generation and safety checks ([#241](https://github.com/mpecan/tokf/issues/241)) ([2faaa60](https://github.com/mpecan/tokf/commit/2faaa60d867ab49f7312866fcb880031d543992d))


### Bug Fixes

* **cli:** add explicit type annotation for stdlib-publish collect ([#236](https://github.com/mpecan/tokf/issues/236)) ([145ca16](https://github.com/mpecan/tokf/commit/145ca165991ced01f1c1939127ecb5a16daf6a99))


### Performance Improvements

* **cli:** optimize test execution and eliminate unsafe env var access ([#195](https://github.com/mpecan/tokf/issues/195)) ([#237](https://github.com/mpecan/tokf/issues/237)) ([389f52e](https://github.com/mpecan/tokf/commit/389f52efc8e0cdead626fbe10b03a4d2f7617cc4))


### Dependencies

* The following workspace dependencies were updated
  * dependencies
    * tokf-common bumped from 0.2.20 to 0.2.21
    * tokf-filter bumped from 0.2.20 to 0.2.21

## [0.2.20](https://github.com/mpecan/tokf/compare/tokf-v0.2.19...tokf-v0.2.20) (2026-03-03)


### Features

* **cli:** add `tokf completions` subcommand ([#233](https://github.com/mpecan/tokf/issues/233)) ([3c9bef6](https://github.com/mpecan/tokf/commit/3c9bef65621773156e6fb0085afe7d746876322d))
* **cli:** add onboarding flow and usage stats opt-in ([#235](https://github.com/mpecan/tokf/issues/235)) ([3aeec4b](https://github.com/mpecan/tokf/commit/3aeec4b1a7316f96a2dca51d80549f57ebc34b26))


### Dependencies

* The following workspace dependencies were updated
  * dependencies
    * tokf-common bumped from 0.2.19 to 0.2.20
    * tokf-filter bumped from 0.2.19 to 0.2.20

## [0.2.19](https://github.com/mpecan/tokf/compare/tokf-v0.2.18...tokf-v0.2.19) (2026-03-02)


### Code Refactoring

* **cli,server:** consolidate publish and stdlib-publish paths ([#231](https://github.com/mpecan/tokf/issues/231)) ([1ecc3fb](https://github.com/mpecan/tokf/commit/1ecc3fb6c009fdebaf1c16592179fe7fc55fec36))


### Dependencies

* The following workspace dependencies were updated
  * dependencies
    * tokf-common bumped from 0.2.18 to 0.2.19
    * tokf-filter bumped from 0.2.18 to 0.2.19

## [0.2.18](https://github.com/mpecan/tokf/compare/tokf-v0.2.17...tokf-v0.2.18) (2026-03-02)


### Bug Fixes

* **server,cli:** use i64 for ToS version fields (CockroachDB INT8) ([#229](https://github.com/mpecan/tokf/issues/229)) ([df084d4](https://github.com/mpecan/tokf/commit/df084d4e8662a6e7431f387b13cdc08e9ecbdb45))


### Dependencies

* The following workspace dependencies were updated
  * dependencies
    * tokf-common bumped from 0.2.17 to 0.2.18
    * tokf-filter bumped from 0.2.17 to 0.2.18

## [0.2.17](https://github.com/mpecan/tokf/compare/tokf-v0.2.16...tokf-v0.2.17) (2026-03-02)


### Miscellaneous

* **tokf:** Synchronize workspace versions


### Dependencies

* The following workspace dependencies were updated
  * dependencies
    * tokf-common bumped from 0.2.16 to 0.2.17
    * tokf-filter bumped from 0.2.16 to 0.2.17

## [0.2.16](https://github.com/mpecan/tokf/compare/tokf-v0.2.15...tokf-v0.2.16) (2026-03-02)


### Features

* **history:** add `tokf history last` subcommand ([#223](https://github.com/mpecan/tokf/issues/223)) ([83f7c11](https://github.com/mpecan/tokf/commit/83f7c1163954619b140d82ac3d4b198bcee80c9c))
* **server,cli:** add Terms of Service and account deletion ([#224](https://github.com/mpecan/tokf/issues/224)) ([468e93c](https://github.com/mpecan/tokf/commit/468e93c33eefd2e91bf466b5ac4e4766f2133827))


### Dependencies

* The following workspace dependencies were updated
  * dependencies
    * tokf-common bumped from 0.2.15 to 0.2.16
    * tokf-filter bumped from 0.2.15 to 0.2.16

## [0.2.15](https://github.com/mpecan/tokf/compare/tokf-v0.2.14...tokf-v0.2.15) (2026-03-02)


### Bug Fixes

* **config:** normalize basename on both pattern and input words ([#221](https://github.com/mpecan/tokf/issues/221)) ([a236a8b](https://github.com/mpecan/tokf/commit/a236a8bd575eec760bfba3f4e15218b8c084eca7))


### Dependencies

* The following workspace dependencies were updated
  * dependencies
    * tokf-common bumped from 0.2.14 to 0.2.15
    * tokf-filter bumped from 0.2.14 to 0.2.15

## [0.2.14](https://github.com/mpecan/tokf/compare/tokf-v0.2.13...tokf-v0.2.14) (2026-03-02)


### Bug Fixes

* **output:** store savings_pct as 0-100, rename INSTALLS to RUNS ([#217](https://github.com/mpecan/tokf/issues/217)) ([ea2fc11](https://github.com/mpecan/tokf/commit/ea2fc11f200b6b009e0a3894e804b3035f996b2e))


### Dependencies

* The following workspace dependencies were updated
  * dependencies
    * tokf-common bumped from 0.2.13 to 0.2.14
    * tokf-filter bumped from 0.2.13 to 0.2.14

## [0.2.13](https://github.com/mpecan/tokf/compare/tokf-v0.2.12...tokf-v0.2.13) (2026-03-02)


### Features

* **cli,server:** filter search, download, and install — tokf search/install ([#118](https://github.com/mpecan/tokf/issues/118)) ([#183](https://github.com/mpecan/tokf/issues/183)) ([e0e17c9](https://github.com/mpecan/tokf/commit/e0e17c9b2c45ab6487ccc276a0a6ccc82a44628a))
* **cli:** centralized HTTP client with retry and error classification ([#200](https://github.com/mpecan/tokf/issues/200)) ([b1d676d](https://github.com/mpecan/tokf/commit/b1d676d7c7bd8563f4146aee039d42de1cc909ea))
* **cli:** remote stats sync and gain display ([#115](https://github.com/mpecan/tokf/issues/115)) ([#188](https://github.com/mpecan/tokf/issues/188)) ([3253f2f](https://github.com/mpecan/tokf/commit/3253f2f4d09909abdb4c34ac919405a8022801fc))
* **cli:** shell-override wrappers for task runners (make, just) ([#209](https://github.com/mpecan/tokf/issues/209)) ([3a1cd9a](https://github.com/mpecan/tokf/commit/3a1cd9af6cb348945b6438b882cb4a6c12249ef4))
* **filter,cli,server:** sandbox CLI Lua execution and inline scripts on publish ([#194](https://github.com/mpecan/tokf/issues/194)) ([4e104cb](https://github.com/mpecan/tokf/commit/4e104cb00563cdda390b9e9e44663c45e3bd9e7f))
* **filter:** chunk processing engine with tree-structured grouping ([#203](https://github.com/mpecan/tokf/issues/203)) ([87557f5](https://github.com/mpecan/tokf/commit/87557f504f86b5e449adf518d43da03f88a8e1bc))
* **server,cli:** allow updating test suites for published filters ([#119](https://github.com/mpecan/tokf/issues/119)) ([#192](https://github.com/mpecan/tokf/issues/192)) ([ef9428b](https://github.com/mpecan/tokf/commit/ef9428b06d3d13ca4d8a2a422b3188bf3bbe5914))
* **server,cli:** comprehensive API rate limiting ([#196](https://github.com/mpecan/tokf/issues/196)) ([52592a5](https://github.com/mpecan/tokf/commit/52592a509dbe7b2b457351fad093592d4d077e33))
* **server,cli:** publish stdlib filters to registry ([#204](https://github.com/mpecan/tokf/issues/204)) ([#205](https://github.com/mpecan/tokf/issues/205)) ([e9bbb61](https://github.com/mpecan/tokf/commit/e9bbb61e59ae795e65606b6b6d50c374adec7965))
* **tracking,cli,server:** usage stats sync and aggregation endpoints ([#114](https://github.com/mpecan/tokf/issues/114)) ([#186](https://github.com/mpecan/tokf/issues/186)) ([30d4ef2](https://github.com/mpecan/tokf/commit/30d4ef28dc4a4f56418b997c910486c4280dc28b))


### Bug Fixes

* **cli,server:** use test: prefix in multipart fields and add just recipes ([#193](https://github.com/mpecan/tokf/issues/193)) ([737d522](https://github.com/mpecan/tokf/commit/737d522e918bcab0df8bc0e172a17291b18edc66))
* **hook:** use bare tokf in generated hook scripts ([#208](https://github.com/mpecan/tokf/issues/208)) ([08a47d4](https://github.com/mpecan/tokf/commit/08a47d42087c23f0b23bcd1fe903b4fdbf3408e3))


### Code Refactoring

* **cli:** address Copilot review feedback ([#201](https://github.com/mpecan/tokf/issues/201)) ([e39ccf7](https://github.com/mpecan/tokf/commit/e39ccf7297a30dfafa28ced73ef836bc6b1a6fea))


### Dependencies

* The following workspace dependencies were updated
  * dependencies
    * tokf-common bumped from 0.2.12 to 0.2.13
    * tokf-filter bumped from 0.2.12 to 0.2.13

## [0.2.12](https://github.com/mpecan/tokf/compare/tokf-v0.2.11...tokf-v0.2.12) (2026-02-26)


### Features

* **cli,server:** filter publishing — tokf publish &lt;filter-name&gt; ([#117](https://github.com/mpecan/tokf/issues/117)) ([#181](https://github.com/mpecan/tokf/issues/181)) ([acf495f](https://github.com/mpecan/tokf/commit/acf495f08f35fb54c9ec8a488c6d4010c33a02d1))
* **filter:** rewrite git/status and add cargo/fmt stdlib filters ([#184](https://github.com/mpecan/tokf/issues/184)) ([06d41c3](https://github.com/mpecan/tokf/commit/06d41c3f78acbd3e442b57764e48aa9461a2f4fe))


### Dependencies

* The following workspace dependencies were updated
  * dependencies
    * tokf-common bumped from 0.2.11 to 0.2.12

## [0.2.11](https://github.com/mpecan/tokf/compare/tokf-v0.2.10...tokf-v0.2.11) (2026-02-26)


### Features

* **ci:** sticky PR comment for filter verification + reject empty fixtures ([#173](https://github.com/mpecan/tokf/issues/173)) ([c66af9e](https://github.com/mpecan/tokf/commit/c66af9edd60fa4196fc9b2b4753ea1271ebd0b1e))
* **cli,server:** machine UUID registration for remote sync ([#113](https://github.com/mpecan/tokf/issues/113)) ([#179](https://github.com/mpecan/tokf/issues/179)) ([8535a85](https://github.com/mpecan/tokf/commit/8535a85eef08124e853e478965260811ddd1dec5))
* **cli:** add tokf auth login/logout/status commands ([#178](https://github.com/mpecan/tokf/issues/178)) ([92bcf6b](https://github.com/mpecan/tokf/commit/92bcf6b3cf60dc6f26adb7881c6d02ddf776c260))
* **cli:** add TOKF_HOME env var and improve permission diagnostics ([#180](https://github.com/mpecan/tokf/issues/180)) ([10d4d37](https://github.com/mpecan/tokf/commit/10d4d377dd8512dbc78abe1b2ff6f055c5291551))


### Bug Fixes

* **ci:** stop running stdlib verify tests redundantly in cargo test ([#175](https://github.com/mpecan/tokf/issues/175)) ([52b4f9a](https://github.com/mpecan/tokf/commit/52b4f9aa847097cf186d06e94b9d7feced34047d))


### Dependencies

* The following workspace dependencies were updated
  * dependencies
    * tokf-common bumped from 0.2.10 to 0.2.11

## [0.2.10](https://github.com/mpecan/tokf/compare/tokf-v0.2.9...tokf-v0.2.10) (2026-02-25)


### Features

* **filter:** add --preserve-color flag for ANSI color passthrough ([#162](https://github.com/mpecan/tokf/issues/162)) ([4187493](https://github.com/mpecan/tokf/commit/4187493fbeabe423100ad7bd58fbce0b8726a8df))


### Code Refactoring

* split oversized files, reduce duplication, add cargo-dupes CI ([#161](https://github.com/mpecan/tokf/issues/161)) ([d269603](https://github.com/mpecan/tokf/commit/d2696039c71f9305e915cb18325650e7d465347e))


### Dependencies

* The following workspace dependencies were updated
  * dependencies
    * tokf-common bumped from 0.2.9 to 0.2.10

## [0.2.9](https://github.com/mpecan/tokf/compare/tokf-v0.2.8...tokf-v0.2.9) (2026-02-24)


### Features

* **cli:** add --raw flag to history show ([#155](https://github.com/mpecan/tokf/issues/155)) ([a98c34d](https://github.com/mpecan/tokf/commit/a98c34d89c7ef09c3305720544beebbef1258fe9))
* **cli:** add tokf info command and tokf verify --scope ([#158](https://github.com/mpecan/tokf/issues/158)) ([7263e30](https://github.com/mpecan/tokf/commit/7263e307441b70116a543d0fa27bdb0f276c1f88))
* **hook:** add OpenAI Codex CLI integration ([#157](https://github.com/mpecan/tokf/issues/157)) ([a837661](https://github.com/mpecan/tokf/commit/a8376616fdf8e6ce59c0377170120a6abc4dafb5))


### Dependencies

* The following workspace dependencies were updated
  * dependencies
    * tokf-common bumped from 0.2.8 to 0.2.9

## [0.2.8](https://github.com/mpecan/tokf/compare/tokf-v0.2.7...tokf-v0.2.8) (2026-02-24)


### Features

* **cli:** pipe stripping control, --prefer-less mode, and override tracking ([#154](https://github.com/mpecan/tokf/issues/154)) ([7f24f12](https://github.com/mpecan/tokf/commit/7f24f12deb3b6968a9a857b9a6f327c7796928aa))


### Dependencies

* The following workspace dependencies were updated
  * dependencies
    * tokf-common bumped from 0.2.7 to 0.2.8

## [0.2.7](https://github.com/mpecan/tokf/compare/tokf-v0.2.6...tokf-v0.2.7) (2026-02-24)


### Features

* **cli:** exit-code masking and improved push filter ([#150](https://github.com/mpecan/tokf/issues/150)) ([1b97ce5](https://github.com/mpecan/tokf/commit/1b97ce5f97b1b9ed281f39844131cce8abebc2ec))
* **server:** add DB connection pooling, schema migrations, and health probes ([#140](https://github.com/mpecan/tokf/issues/140)) ([dc4c85a](https://github.com/mpecan/tokf/commit/dc4c85ab1076ea49559d3a1a83c30630e7290547))


### Dependencies

* The following workspace dependencies were updated
  * dependencies
    * tokf-common bumped from 0.2.6 to 0.2.7

## [0.2.6](https://github.com/mpecan/tokf/compare/tokf-v0.2.5...tokf-v0.2.6) (2026-02-23)


### Features

* **rewrite:** strip leading env var prefix before command matching ([#141](https://github.com/mpecan/tokf/issues/141)) ([4aca301](https://github.com/mpecan/tokf/commit/4aca30114d353bce8db611755c2e04a40df14dfb))


### Dependencies

* The following workspace dependencies were updated
  * dependencies
    * tokf-common bumped from 0.2.5 to 0.2.6

## [0.2.5](https://github.com/mpecan/tokf/compare/tokf-v0.2.4...tokf-v0.2.5) (2026-02-23)


### Features

* **hook:** add opencode plugin installer ([#136](https://github.com/mpecan/tokf/issues/136)) ([dee751d](https://github.com/mpecan/tokf/commit/dee751d3e2c88afde690c42d97502bb91726b0d0))
* **server:** bootstrap axum server with /health, config, and CI ([#109](https://github.com/mpecan/tokf/issues/109)) ([#127](https://github.com/mpecan/tokf/issues/127)) ([90bcf72](https://github.com/mpecan/tokf/commit/90bcf724872a25038ac8eb37ba37409f4cf73181))


### Bug Fixes

* **skill:** move skill files into crate for cargo package compatibility ([#137](https://github.com/mpecan/tokf/issues/137)) ([da3b653](https://github.com/mpecan/tokf/commit/da3b6531e9d97134d263c305d9470e9102764b67))


### Dependencies

* The following workspace dependencies were updated
  * dependencies
    * tokf-common bumped from 0.2.4 to 0.2.5

## [0.2.4](https://github.com/mpecan/tokf/compare/tokf-v0.2.3...tokf-v0.2.4) (2026-02-23)


### Miscellaneous

* **tokf:** Synchronize workspace versions


### Dependencies

* The following workspace dependencies were updated
  * dependencies
    * tokf-common bumped from 0.2.3 to 0.2.4

## [0.2.3](https://github.com/mpecan/tokf/compare/tokf-v0.2.2...tokf-v0.2.3) (2026-02-23)


### Features

* **filter:** canonical content hash for filter identity ([#126](https://github.com/mpecan/tokf/issues/126)) ([5abfaf8](https://github.com/mpecan/tokf/commit/5abfaf819833eb625eba47c35e947bbfe9540474))
* **filter:** show history hint for filtered output ([#129](https://github.com/mpecan/tokf/issues/129)) ([9eca37c](https://github.com/mpecan/tokf/commit/9eca37ce1ec0ed1cb0dcbf2ac2b899b00db15883))


### Documentation

* document history hint, pipe stripping, and add docs requirement ([#130](https://github.com/mpecan/tokf/issues/130)) ([52c99be](https://github.com/mpecan/tokf/commit/52c99be6028f3e0d6f3b9d9e66ad90ac1a0c0a7a))


### Code Refactoring

* restructure repository as a Cargo workspace ([#124](https://github.com/mpecan/tokf/issues/124)) ([23396d5](https://github.com/mpecan/tokf/commit/23396d50271f0764619f89b302d84443bf1ab32d))


### Dependencies

* The following workspace dependencies were updated
  * dependencies
    * tokf-common bumped from 0.2.2 to 0.2.3

## [0.2.2](https://github.com/mpecan/tokf/compare/tokf-v0.2.1...tokf-v0.2.2) (2026-02-22)


### Features

* **filter:** support filter variants and delegation ([#104](https://github.com/mpecan/tokf/issues/104)) ([1525976](https://github.com/mpecan/tokf/commit/1525976f83eb499608253052498194b4c679688c))
* **rewrite:** fair accounting for stripped pipes ([#105](https://github.com/mpecan/tokf/issues/105)) ([993120c](https://github.com/mpecan/tokf/commit/993120c8809e164d01d76565b22e11814ec48df5))


### Documentation

* comprehensive pre-release documentation update ([#106](https://github.com/mpecan/tokf/issues/106)) ([3b0ef96](https://github.com/mpecan/tokf/commit/3b0ef96e570186c10a3993b3585da482ceacf605))
* **readme:** document eject subcommand ([#102](https://github.com/mpecan/tokf/issues/102)) ([27479cc](https://github.com/mpecan/tokf/commit/27479cc2f341faa3a12f36d4b6a10e0d9de32b4b))

## [0.2.1](https://github.com/mpecan/tokf/compare/tokf-v0.2.0...tokf-v0.2.1) (2026-02-21)


### Features

* **cli:** add eject subcommand for filter customization ([#100](https://github.com/mpecan/tokf/issues/100)) ([f855dd0](https://github.com/mpecan/tokf/commit/f855dd0f20fecadc59241087ca741f2170ef1de3))
* **filter:** improve weak stdlib filters ([#98](https://github.com/mpecan/tokf/issues/98)) ([c766fc5](https://github.com/mpecan/tokf/commit/c766fc50685b8641230d50e855462e62a8a3f607))


### Documentation

* **readme:** improve discoverability and add before/after examples ([#96](https://github.com/mpecan/tokf/issues/96)) ([4b3d809](https://github.com/mpecan/tokf/commit/4b3d80908d76008e993d7018ae811c620bd68423))

## [0.2.0](https://github.com/mpecan/tokf/compare/tokf-v0.1.8...tokf-v0.2.0) (2026-02-20)


### ⚠ BREAKING CHANGES

* **rewrite:** piped commands (e.g. `cargo test | grep FAILED`) are no longer rewritten by the hook or `tokf rewrite`. Previously they were wrapped with `tokf run`, causing downstream tools to receive filtered rather than raw output. The public `rewrite(command, verbose)` function signature now requires a `verbose: bool` argument.

### Bug Fixes

* **rewrite:** skip auto-rewrite for piped commands ([#93](https://github.com/mpecan/tokf/issues/93)) ([6b2e350](https://github.com/mpecan/tokf/commit/6b2e35012f27d7d295e4c48123e07400706e7019))

## [0.1.8](https://github.com/mpecan/tokf/compare/tokf-v0.1.7...tokf-v0.1.8) (2026-02-20)


### Features

* **cli:** add tokf verify — declarative filter test suites ([#57](https://github.com/mpecan/tokf/issues/57)) ([#61](https://github.com/mpecan/tokf/issues/61)) ([78fc4c9](https://github.com/mpecan/tokf/commit/78fc4c9057ba88288cab7c7c91cf7a7d720f2527))
* **verify:** add --require-all flag to fail on uncovered filters ([#77](https://github.com/mpecan/tokf/issues/77)) ([b7adfd8](https://github.com/mpecan/tokf/commit/b7adfd851de1a8cf4f92b953eb84390770737ceb))


### Bug Fixes

* **deps:** update rust crate toml to 0.9 ([#64](https://github.com/mpecan/tokf/issues/64)) ([091d0ea](https://github.com/mpecan/tokf/commit/091d0ea2c613eae88f762d2b9f2ba297023c06cc))
* **deps:** update rust crate toml to v1 ([#68](https://github.com/mpecan/tokf/issues/68)) ([e0d5745](https://github.com/mpecan/tokf/commit/e0d57451ed3f8d615a7312c2dcadcb45a2d461f1))


### Code Refactoring

* **filter:** replace Rust filter tests with declarative verify suites ([#69](https://github.com/mpecan/tokf/issues/69)) ([46e5591](https://github.com/mpecan/tokf/commit/46e5591c3b93b942ceccae95eecda30e30f60fe3))

## [0.1.7](https://github.com/mpecan/tokf/compare/tokf-v0.1.6...tokf-v0.1.7) (2026-02-20)


### Bug Fixes

* **cli:** add --version flag to tokf ([#58](https://github.com/mpecan/tokf/issues/58)) ([6527cbc](https://github.com/mpecan/tokf/commit/6527cbc896c828406a0c90a6aade06dd7ab077ef))

## [0.1.6](https://github.com/mpecan/tokf/compare/tokf-v0.1.5...tokf-v0.1.6) (2026-02-20)


### Features

* **config:** basename matching + transparent global flag interception ([#55](https://github.com/mpecan/tokf/issues/55)) ([86ee7b5](https://github.com/mpecan/tokf/commit/86ee7b55fb50ad8bd539464ba06495357cfc1e9e))
* **filter:** add docker build and compose filters ([#50](https://github.com/mpecan/tokf/issues/50)) ([44bffe8](https://github.com/mpecan/tokf/commit/44bffe811881548597a12f8f2598232ae5ada15f))
* **filter:** add Gradle build/test/dependencies filters ([#54](https://github.com/mpecan/tokf/issues/54)) ([029cacb](https://github.com/mpecan/tokf/commit/029cacb1a6672fd4fdd71967e50b3bb31aa02c2a))
* **filter:** output cleanup flags — strip_ansi, trim_lines, strip_empty_lines, collapse_empty_lines ([#46](https://github.com/mpecan/tokf/issues/46)) ([#47](https://github.com/mpecan/tokf/issues/47)) ([9bdf69b](https://github.com/mpecan/tokf/commit/9bdf69bd2896d6886bbebf46a09d721dd7239e1b))
* **history:** store raw and filtered outputs for debugging ([#52](https://github.com/mpecan/tokf/issues/52)) ([d193109](https://github.com/mpecan/tokf/commit/d193109a1515a98b50652fa499c67398a00fe393))

## [0.1.5](https://github.com/mpecan/tokf/compare/tokf-v0.1.4...tokf-v0.1.5) (2026-02-19)


### Bug Fixes

* **ci:** explicitly add rustup target before cross-compiling x86_64-apple-darwin ([#34](https://github.com/mpecan/tokf/issues/34)) ([ca91c5e](https://github.com/mpecan/tokf/commit/ca91c5eb9e877667c462875f695274ec98f8564e))

## [0.1.4](https://github.com/mpecan/tokf/compare/tokf-v0.1.3...tokf-v0.1.4) (2026-02-19)


### Bug Fixes

* **ci:** use macos-14 runner for x86_64-apple-darwin cross-compilation ([#32](https://github.com/mpecan/tokf/issues/32)) ([30be4d1](https://github.com/mpecan/tokf/commit/30be4d133a38d67f2c969ce41ff931ea0d01493b))

## [0.1.3](https://github.com/mpecan/tokf/compare/tokf-v0.1.2...tokf-v0.1.3) (2026-02-19)


### Features

* Homebrew installation support ([#30](https://github.com/mpecan/tokf/issues/30)) ([45acd28](https://github.com/mpecan/tokf/commit/45acd2837d79182ec56e238491328b740c0dc286))

## [0.1.2](https://github.com/mpecan/tokf/compare/tokf-v0.1.1...tokf-v0.1.2) (2026-02-19)


### Bug Fixes

* **hook:** shell-quote hook script path in settings.json ([#29](https://github.com/mpecan/tokf/issues/29)) ([7a2eb1b](https://github.com/mpecan/tokf/commit/7a2eb1bc4a7013429d3980b60304b0ab16142eac))


### Documentation

* credit rtk as inspiration in README ([#24](https://github.com/mpecan/tokf/issues/24)) ([99c7099](https://github.com/mpecan/tokf/commit/99c70997fe8944033528a09173664f4da5ded34cb))

## [0.1.1](https://github.com/mpecan/tokf/compare/tokf-v0.1.0...tokf-v0.1.1) (2026-02-19)


### Features

* **cli:** add tokf skill install subcommand ([485fcd2](https://github.com/mpecan/tokf/commit/485fcd200ae4bc446fca3e10f782adf27a1b0df6)), closes [#19](https://github.com/mpecan/tokf/issues/19)


### Documentation

* **filter:** add Claude Code skill for filter authoring ([2882d3a](https://github.com/mpecan/tokf/commit/2882d3a6a7d34ddd66b2fd50ce3b6c2ec6694f8b)), closes [#19](https://github.com/mpecan/tokf/issues/19)
