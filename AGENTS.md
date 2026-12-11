# 2048 Bevy — agent notes

Read [docs/conventions/git-workflow.md](docs/conventions/git-workflow.md) before any branch, commit, tag, or pull request.

**Git (summary):** `release-train` — `feat/*` and `fix/*` squash into the active `release/x.y.z`; `release/*` merges to `main` with a **merge commit**; `hotfix/*` squashes to `main`, then back-merge into the release. Never open feature PRs against `main`. Version in root `Cargo.toml` `[package].version` once the crate exists. Tags `vx.y.z` on `main` after a release or hotfix.

**Commits:** conventional header ≤ 72 characters; stage files by name; no AI references in commits or PR titles.

**Scope:** match [docs/game-rules.md](docs/game-rules.md). The rules live in a Bevy-free module and are what `cargo test` covers. Do not add modes, board sizes, or undo unless a roadmap version says so.

**Tests:** `cargo test` and `cargo clippy -- -D warnings` before a PR is ready. Rule tests must not need a display.

**Look:** Bevy 0.20, same generation as `nesso99/flappy-bird-bevy`. Colored rectangles and text, no image or audio assets, unless a later version adds them.
