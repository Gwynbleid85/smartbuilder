# Interactive Onboarding Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** Collect first-run Docker settings and save them as JSON at the Git worktree root.

**Architecture:** `BuilderConfig::load` passes its resolved config path to `run_onboarding_flow`. The flow collects answers before calling a separate persistence helper.

**Tech Stack:** Rust, `inquire` text and multiselect prompts, Serde JSON, `anyhow`.

**Spec:** `docs/superpowers/specs/2026-11-30-interactive-onboarding-design.md`

## Global Constraints

- Prompt only for missing `builder_config.json`; leave Docker commands unchanged.
- Require a nonblank image name and one or both of `linux/amd64` and `linux/arm64`.
- Old JSON without `platforms` loads as an empty list; new JSON is pretty-printed and created exclusively.

## Review Focus

Malformed existing JSON must not trigger onboarding; launch below the repo root must still write at the root; cancellation must not write; blank input and empty checkbox submission must be retried; concurrent creation must not overwrite the winner.

### Task 1: Add config persistence and onboarding

**Files:** Modify `src/config.rs`, `Cargo.toml`, and `Cargo.lock`; keep `src/main.rs` unchanged.

- [x] Add `src/config.rs` unit tests: `loads_legacy_config` asserts `platforms.is_empty()` on `{"image_name":"rust:1.85"}`; `saves_config_as_json` checks a round trip and that both platforms are stored in an array; `does_not_overwrite_config` checks that saving twice returns an error and leaves the first JSON unchanged.
- [x] Run `cargo test config::tests` and confirm the tests fail for the missing `platforms` field and persistence helper.
- [x] Add `platforms: Vec<String>` with `#[serde(default)]` and `save_new_config(path: &Path, config: &BuilderConfig) -> Result<()>`. Serialize with `serde_json::to_string_pretty`; add path context to file errors.
- [x] Add `inquire` and change `run_onboarding_flow(path: &Path) -> Result<BuilderConfig>` to collect a trimmed, nonblank image name with `Text` and at least one platform with `MultiSelect`, then save and return the config. Pass the resolved path from the missing-config branch in `BuilderConfig::load`.
- [x] Run `cargo fmt --check` and `cargo test`; both must pass. Smoke-test in a disposable Git repo from a subdirectory using a PTY and an isolated Docker stub: verify invalid blank answers retry, selecting both writes root JSON, existing valid config skips prompts, malformed JSON fails without prompting or changing it, and cancelling the first run leaves no config.
- [x] Review persistence and verify recovery from an interrupted write. A PTY test imposed a 16-byte file-size limit and reproduced a partial config. Replaced direct exclusive creation with `tempfile::NamedTempFile` and `persist_noclobber`. The same test confirmed that the write error leaves no config or temporary file and that the next run succeeds. The existing no-overwrite test still passes.
- [x] Leave changes uncommitted in the current checkout, as approved. A baseline commit appeared during the session; no agent commits were made.
