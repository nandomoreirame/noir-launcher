# Plan: Public release readiness

> **Issue:** #13

**Goal:** Make the repository ready to go public: license, README, security note, CI, dependency updates, a clean history audit and a trial log.
**Origin:** /dev plan (2026-12-11)
**Kind:** feature
**Base:** 1f46592edafe351881537a2c8de2529fa389dea5
**Status:** reviewed
**Total Tasks:** 7

## Read first
- `README.md`: still the POC readme, with a success-criteria checklist.
- `Cargo.toml`: has `name`, `version`, `edition` and `description` only.
- `scripts/toggle.sh`: the toggle script the shortcut runs; `scripts/daemon-smoke.sh` and `scripts/bench-cold-open.sh` need a Wayland session.
- `docs/PRD.md`: sections Security, Integrations and open question Q1.
- `docs/MVP-SCOPE.md`: Definition of Done and Launch Foundations.
- `AGENTS.md`: public repository hygiene rules.

## Context
- The repository `nandomoreirame/noir-launcher` exists on GitHub and is private. This plan does not change its visibility. The maintainer flips it after reading the audit from Task 6.
- Every public repository of the maintainer uses the MIT license, for example `terminalnoir` and `dotfiles`, with the copyright line `Copyright (c) 2026 Fernando Moreira`. This answers Q1.
- The program has no network code and no telemetry. Its remote surfaces are local: a D-Bus session activation under the id `dev.nandomoreira.noir-launcher` (any process of the same user session can toggle the window), the `wl-copy` clipboard tool, `setsid` and the terminal that runs scripts, and the execution of `.desktop` `Exec` lines and annotated scripts as the user.
- Build dependencies on the maintainer's machine (CachyOS, Arch family): `gtk4`, `gtk4-layer-shell`, a Rust toolchain. Runtime: a Wayland compositor with layer-shell, `wl-clipboard`.
- A public README opens with the problem, documents every network or remote surface in a Security section, and states the single-setup support limit. Write and review it with `/write readme` and `/write check`.
- The Lucide glyphs planned in `design-refinement` are ISC licensed. That plan adds their notice.
- There is no `.github` directory yet.

## Decisions
| Decision | Why | Rejected |
|---|---|---|
| MIT license | Matches every other public repository of the maintainer | Apache-2.0, GPL-3.0 |
| CI runs in an `archlinux` container | The target setup is Arch; the packages `gtk4` and `gtk4-layer-shell` exist there | Ubuntu runners (layer-shell package may be missing) |
| CI runs `cargo fmt --check`, `cargo clippy -- -D warnings` and `cargo test` only | The smoke and bench scripts need a compositor | Running a headless compositor in CI |
| Dependabot for `cargo` and `github-actions`, weekly | Iron law: audit every dependency | Renovate |
| Do not flip the repository to public in this plan | Publishing is the maintainer's decision | `gh repo edit --visibility public` |

## Out of scope
- An app icon for the desktop entry (no identity was supplied; never invent a logo).
- Packaging (AUR, Flatpak).
- A release workflow or version tags.
- Support for other compositors.

## Constraints
- Commit each task with /git commit. Do not push.
- English only. No absolute home paths and no personal data in tracked files.
- Run `cargo fmt --check` and `cargo clippy -- -D warnings` if any Rust file changes.
- A README `Security` section is mandatory.

## Verify all
`cargo fmt --check && cargo clippy -- -D warnings && cargo test && test -f LICENSE && test -f SECURITY.md && test -f .github/workflows/ci.yml && test -f .github/dependabot.yml` → `test result: ok` and exit code 0

Note: use `[ -f LICENSE ]` in a shell here, because the RTK hook rewrites a bare `test` call.

## Tasks

### Task 1: MIT license and crate metadata

**Acceptance:**
- Given the repository root Then `LICENSE` holds the MIT text with `Copyright (c) 2026 Fernando Moreira`
- Given `Cargo.toml` Then it declares `license = "MIT"`, `repository = "https://github.com/nandomoreirame/noir-launcher"`, `readme = "README.md"`, `keywords` and `categories`
- Given Q1 in `docs/PRD.md` Then it is marked resolved as MIT

**Touches:** `LICENSE (new)`, `Cargo.toml`, `docs/PRD.md`
**Done when:** `cargo metadata --no-deps --format-version 1 | grep -c '"license":"MIT"'` prints `1`
**Refactor:** none

### Task 2: README that opens with the problem

**Acceptance:**
- Given `README.md` Then the first section states the problem (who, cost, why Vicinae and the lighter launchers do not fit), before any feature list
- Given the README Then it has: what it does, requirements, build and install, the shortcut line for Umbriel and for niri using `scripts/toggle.sh`, the `# @launcher.*` header table, support limits (one setup) and links to `docs/`
- Given the README Then the word `POC` and the success-criteria checklist are gone
- Given `/write check` Then it reports no errors

**Touches:** `README.md`
**Done when:** `grep -c '^## ' README.md` prints `7` or more and `grep -c 'POC' README.md` prints `0`
**Refactor:** none

Note: run `/write readme` to draft and `/write check` to verify. Keep the README in English.

### Task 3: Security section and SECURITY.md

**Acceptance:**
- Given the README Then it has a `## Security` section that lists every remote or local surface: no network and no telemetry, the D-Bus session activation, `wl-copy`, `setsid` and the terminal, `.desktop` `Exec` lines, and scripts restricted to the configured directories with a canonical path check
- Given `SECURITY.md` Then it says how to report a vulnerability (GitHub private vulnerability reporting) and which versions are supported
- Given the claims in the Security section Then each one matches the code (read `src/exec.rs`, `src/scripts.rs`, `src/ui.rs` before writing)

**Touches:** `README.md`, `SECURITY.md (new)`
**Done when:** `grep -n '^## Security' README.md` prints one line and `[ -f SECURITY.md ]` succeeds
**Refactor:** none

### Task 4: CI workflow

**Acceptance:**
- Given a push or pull request Then the workflow runs in an `archlinux` container, installs `base-devel`, `rust`, `gtk4` and `gtk4-layer-shell`, and runs `cargo fmt --check`, `cargo clippy -- -D warnings` and `cargo test`
- Given the workflow file Then it pins action versions and sets `permissions: contents: read`
- Given the same three commands run locally Then they pass

**Touches:** `.github/workflows/ci.yml (new)`
**Done when:** `python3 -c "import yaml,sys; yaml.safe_load(open('.github/workflows/ci.yml')); print('yaml ok')"` prints `yaml ok`
**Refactor:** none

Note: the workflow cannot run before the first push. State in the final report that its first remote run is unverified.

### Task 5: Dependabot

**Acceptance:**
- Given `.github/dependabot.yml` Then it updates the `cargo` and `github-actions` ecosystems weekly
- Given Q2 (the `gtk4` and `gtk4-layer-shell` versions) Then the note in the PRD says Dependabot will propose the upgrades and that each one needs a cold-open measurement

**Touches:** `.github/dependabot.yml (new)`, `docs/PRD.md`
**Done when:** `python3 -c "import yaml; d=yaml.safe_load(open('.github/dependabot.yml')); print(len(d['updates']))"` prints `2`
**Refactor:** none

### Task 6: Pre-publish audit

**Acceptance:**
- Given the tracked files and the whole git history Then no secret, token, absolute home path (`/home/<user>/`), client name or non-English prose is present
- Given `cargo audit` Then it reports no vulnerability, or each finding is listed with a decision
- Given the audit Then a report lists every command run and its result, and the final line states `ready to publish` or lists the blockers

**Touches:** none (report only; fix any finding in a separate commit with the matching type)
**Done when:** `git grep -n '/home/' $(git rev-list --all) -- . | head -n 1` prints nothing, and the same check for `.env`, `token` and `secret` prints nothing
**Refactor:** none

Note: install `cargo-audit` with `cargo install cargo-audit` if it is missing. Check non-English text with a search for accented letters: `git grep -nP '[^\x00-\x7F]' -- . ':!Cargo.lock' ':!docs/design/paper/*.png'`; the Unicode symbols in code are acceptable, Portuguese words are not.

### Task 7: Trial log

**Acceptance:**
- Given `docs/TRIAL.md` Then it holds a table with the columns `Date`, `Vicinae opened for apps, math or scripts (yes or no)` and `Note`, and the rule that 14 consecutive `no` rows complete M3
- Given the Definition of Done in `docs/MVP-SCOPE.md` Then the 14-day item links to `docs/TRIAL.md`

**Touches:** `docs/TRIAL.md (new)`, `docs/MVP-SCOPE.md`
**Done when:** `grep -c 'TRIAL.md' docs/MVP-SCOPE.md` prints `1` or more
**Refactor:** none

## Implementation status

Tasks 1 through 5 and 7 are complete. The local workflow checks and all 30 tests pass. The first GitHub Actions run is pending. The trial log is ready for real daily entries.

Task 6 remains open. RustSec and the secret scans reported no findings. The current roadmap documents are in English. Earlier commits retain Portuguese roadmap prose and a direct author or committer email. The repository remains private. Enable GitHub private vulnerability reporting after publication so the reporting link can accept submissions.

## Review

**Date:** 2026-12-11
**Range:** 1f46592edafe351881537a2c8de2529fa389dea5..c762c7b
**Reviewer:** Antigravity independent review
**Gates:** FAIL (Task 6 open), `cargo fmt --check`, `cargo clippy -- -D warnings`, `cargo test` (49 passed), `LICENSE`, `SECURITY.md`, `.github/workflows/ci.yml`, `.github/dependabot.yml`, `docs/TRIAL.md` checks passed, `check_test_tamper.py` (OK)

| # | Severity | Finding | Status |
|---|---|---|---|
| 1 | High | Task 6 (pre-publish audit) is open: `/tmp/noir-release-audit.HmTsT8/report.md` reports `Publication blocked` due to Portuguese prose and direct author/committer email in reachable git history; first remote CI run is also unverified until push | wontfix: accepted by maintainer |
