# Architecture

Two layers. The rules do not import Bevy. The window is a view over one `Game` value.

```text
keyboard / swipe
        │
        ▼
   MoveIntent
        │
        ▼
   game::apply_move(game, dir, rng) -> Outcome
        │
        ▼
   tile entities lerp for ~100ms, then match the grid
```

## Rules module

Package name `twenty48` (a crate name cannot start with a digit). Binary name `twenty48`. Repository name stays `2048-bevy`.

Suggested layout, close to `nesso99/flappy-bird-bevy`:

| Path | Role |
| --- | --- |
| `src/logic.rs` | Grid, direction, move, spawn, win, loss, serialize. No Bevy. |
| `src/lib.rs` | Exposes `logic` so tests and the binary share it. |
| `src/plugin.rs` | Bevy plugin: resources, systems, schedule. |
| `src/theme.rs` | Palette and durations. |
| `src/systems/` | Input, apply, animate, score, overlays. |
| `src/main.rs` | Window and plugin. |

`apply_move` is a pure function. Tests call it with a scripted random source. They do not open a window.

Each tile in the logic layer has a stable id, a value, the cell it left (for the slide), and, on a merge result, the two ids it came from. The grid stores the result, not the two sources. The animator uses the ids to slide the old sprites into the new cell, then shows the result.

Spawn chance and cell choice go through a small trait with a method for “pick an index” and a method for “roll a 2 or a 4”. Tests pass a fixed sequence. The game uses `rand`.

## Bevy shell

Bevy **0.20**, same line as `flappy-bird-bevy` on this machine. `Cargo.toml` uses the dev profile from that repo so `cargo run` stays playable: dependencies optimized, game code not.

Render tiles as colored rounded rectangles plus a text value. No audio. Ship [Clear Sans](https://01.org/clear-sans) under its license, and fall back to Helvetica Neue, then Arial, then a generic sans.

Palette from the original board:

| Use | Color |
| --- | --- |
| Page background | `#faf8ef` |
| Board and score wells | `#bbada0` |
| Empty cell | `rgba(238, 228, 218, 0.35)` on the board |
| Text on 2 and 4 | `#776e65` |
| Text on 8 and above | `#f9f6f2` |
| 2 / 4 / 8 / 16 | `#eee4da` / `#ede0c8` / `#f2b179` / `#f59563` |
| 32 / 64 | `#f67c5f` / `#f65e3b` |
| 128 / 256 / 512 | `#edcf72` / `#edcc61` / `#edc850` |
| 1024 / 2048 | `#edc53f` / `#edc22e` |
| 4096 and above | `#3c3a32` |
| Buttons | `#8f7a66` |
| Score `+N` | `rgba(119, 110, 101, 0.9)` |

Those tile colors are the published stylesheet, which is what players see. The Sass source mixes `#edc22e` into `#eee4da`, then mixes an orange or red at 55% for 8, 16, 32, and 64. 4096 and above use `mix(#333, #edc22e, 95%)`, which compiles to `#3c3a32`.

Glow is a gold shadow plus a thin white inner line. Strength is 0 on 2 and 4. Tiles 8 through 64 have no glow. From 128 up the strength is 3/7, 4/7, 5/7, 6/7, and 1 on 2048. The shadow is `0 0 30px 10px` of the lightened gold at strength/1.8, and the inner line is white at strength/3.

Motion matches the original timings:

| Event | Motion |
| --- | --- |
| Slide | 100ms, ease-in-out, from the tile’s previous cell |
| New tile | Scale 0 to 1 and fade in, 200ms ease, starting 100ms after the spawn |
| Merge result | Scale 0 to 1.2 at halfway, then back to 1, 200ms ease, starting 100ms after the merge. The two source tiles slide in as well |
| Score `+N` | Rises and fades, 600ms ease-in |
| Win or loss overlay | Fades in over 800ms, starting 1200ms after the winning or losing move, so the tile is visible first |

A new move commits immediately and the view starts a new slide. Nothing is queued and nothing is dropped.

Layout, at a content width above 520px:

- Page background fills the window. The column is the original page: title on the left, Score and Best on the right, the intro line and New Game under that, then a 500px board, then the how-to-play line and the credit line.
- Board corner radius 6px. Empty cells and tiles have corner radius 3px. Cells are 106.25px with the original gap inside the 500px board.
- Tile text is bold. 2 through 64 use 55px. 128, 256, and 512 use 45px. 1024 and 2048 use 35px. 4096 and above use 30px and the super color.
- The 2048 tile keeps the soft gold glow.

When the window’s content width is 520px or below, use the original narrow layout: a 280px board, cells about 57.5px, title 27px, and the smaller tile text from that breakpoint. The same sentences stay on screen.

The window opens at 640×900 so the wide layout fits, including the credit line. The window icon is the original favicon artwork, redrawn for the desktop window.

Win and loss use the original overlays: a light veil for game over, a gold veil for the win. Keep going is on the win overlay only.

## Save file

One JSON file under the user data directory (`twenty48-bevy/save.json`). It holds two fields, the same roles as the original `bestScore` and `gameState` keys. Write on each committed move, on keep going, and on new game. New game and a loss remove the in-progress game and leave best.

If the file cannot be read or written, keep best and the board in memory for the session, the way the original falls back when `localStorage` throws. A corrupt game does not crash: start a new game and keep best when that field is still readable. Do not delete a file you failed to parse.

## Tests

`cargo test` covers the rows in [game-rules.md](game-rules.md), both axes, the no-op move, double-merge blocking, win pause, keep playing, loss detection, and a serialize round trip. Clippy is `-D warnings`. No GPU test is required for the rules.

Desktop feel (animation, swipe, overlay) is checked by playing the window on Fedora. That wait sits on v1.0, not on every rules change.
