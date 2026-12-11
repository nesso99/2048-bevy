# Product roadmap

Stop point is **v1.0.0**: a desktop 2048 that follows [game-rules.md](game-rules.md) and looks like the familiar board. Each version is one release branch and one GitHub issue. Do not start a version before the previous tag exists.

Out of scope for the whole roadmap: undo, board sizes other than 4×4, accounts, leaderboards, sound, and a web build.

## v0.1.0 — Rules

A `twenty48` crate on Bevy 0.20 with no requirement to open a window.

- `src/logic.rs` implements [game-rules.md](game-rules.md) except the save file.
- Scripted random source. Tests cover every worked row, the other three directions, no-op moves, win pause, keep playing, and loss.
- `cargo test` and `cargo clippy -- -D warnings` pass.
- `rust-toolchain.toml` pins stable with rustfmt and clippy, same idea as `flappy-bird-bevy`.

No sprites and no save yet. A binary may exist only so the crate builds; it can show an empty window or it can wait until v0.2.

## v0.2.0 — Board

You can play a full game with the keyboard. Tiles jump to their cells. No slide animation.

- Arrow keys and WASD move. `R` and a New Game button restart.
- Score updates. Best is on screen but only for this process.
- Win overlay with Keep playing and Try again. Loss overlay with Try again.
- Input is ignored while the win overlay is up, until Keep playing.

## v0.3.0 — Motion

Tiles slide, new tiles scale in, merges pop, about 100ms. At most one move is queued during a slide. The rules do not change.

## v0.4.0 — Memory

The save file from [architecture.md](architecture.md). Best score survives a restart of the process. Loss clears the in-progress game and keeps best. A win that is still waiting for Keep playing comes back as a win after relaunch. A broken save file starts a new game.

## v0.5.0 — Feel

Colors and type from the palette in [architecture.md](architecture.md). Empty cells read as a grid, not a blank quad. Pointer drag on the board is a swipe in the dominant direction, with a small threshold so a click does not move. Window layout still shows title, score, best, new game, and the board without scrolling on a 1280×800 desktop.

## v1.0.0 — Release

- Short how-to-play on the window: slide matching tiles, join them, reach 2048.
- README run instructions for Fedora, including the Bevy system packages.
- Changelog entry. Tag `v1.0.0`.
- Played on Fedora/Wayland: new game, a merge, a no-op slide, win, keep playing, loss, quit, relaunch restores best and a mid-game board.
