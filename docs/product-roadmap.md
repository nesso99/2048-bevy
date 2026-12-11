# Product roadmap

**v1.0.0 is a rewrite of the whole game in Rust with Bevy.** The Rust is new. What the player sees and what the rules do match Gabriele Cirulli’s 2048 as closely as a desktop window can. v0.1 through v0.5 are build steps toward that window, not a smaller game.

Every corner of the original page and game is in scope. A corner with no desktop moment is still decided here:

- The favicon becomes the window icon.
- The Apple startup images are iOS home-screen chrome. The window does not show them.
- The “official version” paragraph stays on the page, with the wording in [game-rules.md](game-rules.md). It links to the original. It does not say this window is that site.

Out of scope only because the original does not have them: undo, a board other than 4×4, sound, accounts, themes, and a web build.

## v1.0 checklist

Play and screen, all required at the tag:

- Rules in [game-rules.md](game-rules.md), including the worked rows, win, keep going, and loss.
- Keys: arrows, WASD, vim `hjkl`, and `R`. Modifiers block both move and restart.
- Swipe on the board only, 10px, one pointer, dominant axis.
- Every move commits immediately. The slide restarts. Input is not locked during the animation.
- Screen copy in the rules doc, including `+N` on the score, the note that links to the original, and the credit line.
- Layout, type, color, and motion timings in [architecture.md](architecture.md), including the narrow layout at 520px and the window icon.
- Save file: best survives a quit, a loss clears the board, a win waiting on Keep going comes back as that win, and a storage failure stays in memory for the session.

## v0.1.0 — Rules

A `twenty48` crate on Bevy 0.20. `src/logic.rs` follows [implementation.md](implementation.md) through the move, spawn, win, and loss steps, except the save file. Scripted random source. Tests cover every worked row, the other three directions, a no-op move, win pause, keep going, loss, and a winning merge that also ends the game (the result is a loss). `cargo test` and `cargo clippy -- -D warnings` pass without a display.

`rust-toolchain.toml` pins stable with rustfmt and clippy. No window required.

## v0.2.0 — Board

You can finish a game from the keyboard. Tiles jump to their cells.

- Arrows, WASD, `hjkl`, and `R`, with modifiers ignored.
- New Game, You win!, Game over!, Keep going, and Try again, with the original show and hide rules.
- Score updates. Best is for this process only. `+N` can wait until v0.3.

## v0.3.0 — Motion

The timings in the architecture doc: 100ms slide, new-tile appear, merge pop, score `+N`, and the delayed win and loss fade. A new move commits immediately and restarts the slide.

## v0.4.0 — Memory

The save file from the architecture doc, including the in-memory fallback when the file cannot be used. Keep going is not written until the next move. A resumed positive score shows `+N` once, because the view’s previous score starts at 0.

## v0.5.0 — Screen

The wide and narrow layouts, Clear Sans, the palette, rounded cells, tile text sizes, the 2048 glow, the intro, the how-to-play line, the credit line, and the window icon.

## v1.0.0 — Release

The checklist above, played on Fedora/Wayland: new game, a merge, a no-op slide, a fast second key during the slide, vim and WASD, a modifier chord that does nothing, a swipe, `+N`, win, keep going, loss, quit, and a relaunch that restores best and a mid-game board. A window at 400px wide uses the narrow layout.

README explains how to build and run on Fedora, including the Bevy system packages. Changelog entry. Tag `v1.0.0`.
