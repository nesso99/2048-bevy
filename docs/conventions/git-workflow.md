---
description: Branch model, merges, releases, hotfixes, versions and commit rules for 2048-bevy
---

# Git workflow

Local rules for humans and coding agents. **Release train** (`release-train`): features integrate on an open `release/x.y.z`, ship to `main` with a merge commit, then tag.

## This project's settings

- **Flow:** `release-train`
- **Main branch:** `main`
- **Release tags:** `vx.y.z` (annotated tag on the merge commit on `main`)
- **Version source:** root `Cargo.toml` → `[package].version` (must match the release being cut; the file arrives in v0.1)
- **Pull requests:** GitHub `nesso99/2048-bevy`; feature/fix PRs target the **active release**, not `main`
- **Merge gate:** local only (no GitHub Actions). Before merging a PR, run `cargo test` and `cargo clippy -- -D warnings` on the PR branch and record the commands in the PR description. Before v0.1 adds the crate, a docs-only PR has no cargo gate.
- **Direct pushes to `main`:** only `chore` or `docs` commits touching `docs/**`, `README.md`, `CHANGELOG.md`, `AGENTS.md`, `LICENSE`, or `.gitignore`

## Branch model

| Branch | Name | Cut from | Merges into | Merge |
| --- | --- | --- | --- | --- |
| Main | `main` | — | — | — |
| Release | `release/x.y.z` | `main` | `main` | **merge commit** |
| Feature | `feat/<name>` | active release | active release | **squash** |
| Fix | `fix/<name>` | active release | active release | **squash** |
| Hotfix | `hotfix/<name>` | `main` | `main` | **squash** |

Rules:

- **Never squash** a `release/*` branch into `main`. Use a **merge commit** so `main` keeps the release boundary.
- **Squash** each `feat/*` / `fix/*` into the release branch.
- **Active release** = the `release/x.y.z` branch on `origin` that has **no** matching `vx.y.z` tag yet.
- **Only `release/*` and `hotfix/*` open PRs into `main`.** Features and fixes never target `main` directly.

## Rules

1. Open the **draft PR** as soon as the branch has its first commit; base = active release.
2. **Back-merge after every hotfix:** merge `main` into the active `release/*` immediately after a hotfix lands on `main`.
3. **One open release at a time.** Cut the next release only after the current one has merged to `main` and been tagged.
4. **On an open release PR only:** critical bug fixes for that release may be committed directly on `release/x.y.z`. No new feature work there.
5. **Do not** force-push `main` or any `release/*` branch.

## Release lifecycle

1. **Cut** `release/x.y.z` from `main`. Bump `[package].version` to `x.y.z` and commit `chore(release): prepare x.y.z`.
2. **Develop:** branch `feat/<name>` or `fix/<name>` from the release; open a PR **into the release**; squash-merge when review and tests pass.
3. **Ship:** update `CHANGELOG.md` on the release branch, open PR `release/x.y.z` → `main`, merge with a **merge commit**, tag `vx.y.z` on `main`, push the tag.
4. **Clean up:** delete `release/x.y.z` on the remote after the tag exists.

The version sequence is [the roadmap](../product-roadmap.md): 0.1.0, 0.2.0, 0.3.0, 0.4.0, 0.5.0, 1.0.0. This ship stops at 0.3.0. Later versions stay written and are not cut.

## Hotfix lifecycle

1. Branch `hotfix/<short-name>` from `origin/main`.
2. Bump `[package].version` to the patch being shipped.
3. Open a PR into `main`. Squash-merge after tests and review.
4. Tag `vx.y.z` on `main`.
5. **Back-merge** `main` into the active `release/*` branch if one exists.

## Commits

- **Format:** `type(scope): description` — imperative, **≤ 72** characters, no trailing period.
- **Types:** `feat`, `fix`, `perf`, `refactor`, `test`, `docs`, `style`, `build`, `ci`, `chore`, `revert`.
- **No AI references** in commit messages or PR titles.
- **Stage explicit paths.** Never `git add -A`, `git add .`, or `git commit -a`.
- **CHANGELOG:** edit only on the release branch or a hotfix branch, not on `feat/*`.

## Pull requests

- **Title:** ≤ 72 characters, conventional when it fits.
- **Body:** what changed, test commands run, and a screenshot when the window changes.
- **Squash-merge** for `feat/*`, `fix/*`, and `hotfix/*`. **Merge commit** for `release/*` → `main`.
