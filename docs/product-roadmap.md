# Product roadmap

**This ship stops at v0.3.0.** v0.1.0 is tagged. v0.2.0 and v0.3.0 still ship. v0.4.0, v0.5.0, and v1.0.0 stay written below and are not started. The repository stays private.

**v1.0.0 is the written design for the whole game in Rust with Bevy.** The Rust is new. What the player sees and what the rules do match Gabriele Cirulli’s 2048 as closely as a desktop window can. v0.1 through v0.5 are build steps toward that window, not a smaller game.

Every corner of the original page and game is in scope. A corner with no desktop moment is still decided here:

- The window icon is the 152×152 apple-touch icon. The 32×32 favicon is not scaled up.
- The Apple startup images are not shown. Launch uses clear color `#faf8ef`, and the window stays hidden until the first drawn frame.
- The “official version” paragraph stays on the page, with the wording in [game-rules.md](game-rules.md). It links to the original. It does not say this window is that site.

Out of scope only because the original does not have them: undo, a board other than 4×4, sound, accounts, themes, and a web build.

## v1.0 checklist

Play and screen, all required at the tag:

- Rules in [game-rules.md](game-rules.md), including the worked rows, win, keep going, and loss.
- Keys: arrows, WASD, vim `hjkl`, and `R`, including auto-repeat. Letters follow the typed character. Modifiers block both move and restart.
- Touch swipe as in the rules doc. A mouse drag does nothing.
- Every move that changes the board commits immediately. The slide restarts from the previous logical cell.
- Screen copy in the rules doc, including `HOW TO PLAY:`, `NOTE:`, the links, and `+N`.
- Layout, type, color, and motion in [architecture.md](architecture.md), including the scrolling column, the narrow layout at 520px, and the 152px icon.
- Save file: best survives a quit, a loss leaves no game, a win waiting on Keep going comes back as that win, and a move that changes nothing does not write keep-playing.

## v0.1.0 — Rules

A `twenty48` crate on Bevy 0.20. `src/logic.rs` follows [implementation.md](implementation.md) through the move, spawn, win, and loss steps, except the save file. Scripted random source. Tests cover every worked row, the other three directions, a no-op move, win pause, keep going, loss, and a winning merge that also ends the game (`over` and `won` both true). `cargo test` and `cargo clippy -- -D warnings` pass without a display.

`rust-toolchain.toml` pins stable with rustfmt and clippy. No window required.

## v0.2.0 — Board

You can finish a game from the keyboard. Tiles jump to their cells.

- Arrows, WASD, `hjkl`, and `R`, with modifiers ignored. Letter keys use the typed character. Holding a key repeats the move or the restart.
- New Game, You win!, Game over!, Keep going, and Try again. When `over` and `won` are both true, the overlay is Game over. Mouse click and touch release match the rules doc.
- Score updates. Best is for this process only. `+N` can wait until v0.3.

## v0.3.0 — Motion

The timings in the architecture doc: 100ms slide, appear with the 100ms hidden delay, pop as two 100ms eased halves, score `+N`, and the delayed win and loss fade. A fresh deal’s tiles play appear. A new move commits immediately and restarts the slide from the previous logical cell. Parents paint under the merge result.

## v0.4.0 — Memory

Not in this ship.

The save file from the architecture doc. Boot and a changed move write it. New game replaces it. A loss leaves no game. Keep going is written only by the next move that changes the board. A resumed board plays appear, and a positive score shows `+N` once. A corrupt file is renamed to `save.json.bad`. The in-memory fallback is the deliberate change described in the rules doc.

## v0.5.0 — Screen

Not in this ship.

The wide and narrow layouts, including the scrolling column. Clear Sans Regular and Bold as TTF. The palette, rounded cells, tile text sizes, and glow, with no glow from 4096 up. The intro, `HOW TO PLAY:`, `NOTE:`, the credit links, and the touch swipe. The window icon is the 152px apple-touch icon. Launch clear color `#faf8ef`.

## v1.0.0 — Release

Not in this ship. The public-repo step below is part of this version, so it does not happen at v0.3.0.

The checklist above, played on Fedora/Wayland: new game, a merge, a no-op slide, a held arrow that repeats, a fast second key during the slide, vim and WASD, a modifier chord that does nothing, `+N`, win, keep going, a no-op after keep going that does not save, loss, quit, and a relaunch that restores best and a mid-game board. A window at 400px wide uses the narrow layout, and the column scrolls. The swipe is checked on a touchscreen.

README explains how to build and run on Fedora, including the Bevy system packages. Changelog entry. Tag `v1.0.0`. After the tag, make `nesso99/2048-bevy` public. It stays private until then. The license is already MIT. The window and the README thank Gabriele Cirulli as the source of the game.
