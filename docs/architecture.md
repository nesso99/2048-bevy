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

Render tiles as colored rounded rectangles plus a text value. No audio. Ship Clear Sans Regular and Bold as TTF, with the Apache-2.0 license. Bevy loads TTF or OTF. The original repo ships WOFF, EOT, and SVG only, and the old 01.org page no longer hosts the font. Once those files are in the crate, the Helvetica Neue and Arial chain is unused.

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

Glow is `0 0 30px 10px rgba(243, 215, 116, a)` plus an inset `0 0 0 1px` of white. `#f3d774` is the lightened gold. Tiles 2 and 4 get the shadow at alpha 0. Tiles 8 through 64 get no shadow. From 128 to 2048, `a` is 0.2381, 0.31746, 0.39683, 0.47619, 0.55556, and the white inset alpha is 0.14286, 0.19048, 0.23810, 0.28571, 0.33333. 4096 and above get no glow. The color loop stops at 2048, and the super style sets no shadow. Do not extend the formula past 2048.

Motion matches the original timings:

| Event | Motion |
| --- | --- |
| Slide | 100ms, ease-in-out, from the tile’s previous logical cell |
| New tile | Hidden for 100ms (`fill-mode: backwards`, scale 0), then scale 0 to 1 and fade in over 200ms ease |
| Merge result | Hidden for 100ms, then scale 0 to 1.2 over 100ms ease, then 1.2 to 1 over 100ms ease. Pop does not fade. The two source tiles slide in. The moving parent is drawn first, the stationary parent second, and the result last, so the result paints on top and the mover slides under the stationary tile |
| Score `+N` | 25px bold, 30px from the right of the well, top 25px to −50px while fading, 600ms ease-in |
| Win or loss overlay | Hidden for 1200ms, then fades in over 800ms ease |

A launch, fresh or resumed, draws every tile as new, so each one plays the appear. Loaded tiles have no previous cell and no parents. “They do not slide” still leaves the appear in.

A new move commits immediately. The view clears the sprites and slides again from the previous logical cells. Nothing is queued and nothing is dropped. Paint order for an ordinary move is column, then row.

The clear color is `#faf8ef` before the first frame. If the window would show an empty frame first, keep it hidden until that frame is drawn.

Layout, when the content width is above 520px. Measured positions, from the top of the page:

| Element | Top | Height |
| --- | --- | --- |
| Title, 80px bold | 80 | 112 |
| Score and Best | 88 | 55 |
| Intro row | 192 | 42 |
| Board | 274 | 500 |
| How to play, two lines | 824 | 61 |
| First rule | 905 | |
| Note and second rule and credit, with the note | through about 1220 | |

The column scrolls. A 900px window does not fit the wide page, and the original page scrolls, so the window scrolls rather than clipping the credit. Open near 640×800. The window title is `2048`.

- Board corner radius 6px. Empty cells and tiles have corner radius 3px. Cells are 106.25px. Drawn tiles are 107px at `floor(121.25 × i)`: 0, 121, 242, 363.
- Tile text is bold. 2 through 64 use 55px. 128, 256, and 512 use 45px. 1024 and 2048 use 35px. 4096 and above use 30px and the super color, with no glow.

When the content width is 520px or below, the page is about 813px tall and still scrolls. Board 280px, gap 10px, drawn tiles 58px at `floor(67.5 × i)`: 0, 67, 135, 202. Body text 15px. Body margin is 20px on the top and bottom only. The sides are 0, plus 20px of padding. Title 27px with 15px top margin. Heading margin-bottom 10px. Score wells use padding 15px 10px, min-width 40px, margin-top 0. Intro line-height 1.65 and width 55%. New Game width 42%, padding 0, margin-top 2px, text centered. Default tile text 35px. The larger groups are 25px, 15px, and 10px.

The window icon is `meta/apple-touch-icon.png` from the original, 152×152, white “2048” on gold.

Win and loss veils cover the whole board, including its padding, and they have square corners, so they stick out past the board’s 6px radius. Keep going is on the win overlay only.

| Overlay, wide | Value |
| --- | --- |
| Message | 60px bold, line-height 60px, margin-top 222px |
| Buttons | 59px under the message, New Game style, 9px between them |
| Game over veil | `rgba(238, 228, 218, 0.5)`, text `#776e65` |
| Win veil | `rgba(237, 194, 46, 0.5)`, text `#f9f6f2` |

Narrow overlay text is 30px, 90px under the top of the board, and the buttons sit 30px under that.

## Save file

One JSON file under the user data directory (`twenty48-bevy/save.json`). It holds two fields, the same roles as the original `bestScore` and `gameState` keys. Boot writes it. A move that changes the board writes it. Keep going does not. New game writes the new board at once. Only a loss leaves no saved game.

If the file cannot be read or written, keep best and the board in memory for this session. That is wider than the original, which only substitutes memory when its startup probe fails and otherwise stops the draw or the boot. Say so in the code comment next to the fallback.

A file that does not parse is renamed to `save.json.bad`, then the fresh game is written. Leaving it in place would lose it on that first write. A readable best inside a file we otherwise reject is kept.

## Tests

`cargo test` covers the rows in [game-rules.md](game-rules.md), both axes, the no-op move, double-merge blocking, win pause, keep playing, loss detection, `over && won` together, and a serialize round trip. Clippy is `-D warnings`. No GPU test is required for the rules.

Desktop feel is checked by playing the window on Fedora. The swipe check needs a touchscreen, because a mouse drag is not a swipe. That wait sits on v1.0, not on every rules change.
