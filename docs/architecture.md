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

Render tiles as colored rectangles plus a text value. No sprites, no audio.

Palette from the original board:

| Use | Color |
| --- | --- |
| Page background | `#faf8ef` |
| Board and score wells | `#bbada0` |
| Empty cell | `#cdc1b4` |
| Text on 2 and 4 | `#776e65` |
| Text on 8 and above | `#f9f6f2` |
| 2 / 4 / 8 / 16 | `#eee4da` / `#ede0c8` / `#f2b179` / `#f59563` |
| 32 / 64 | `#f67c5f` / `#f65e3b` |
| 128 / 256 / 512 | `#edcf72` / `#edcc61` / `#edc850` |
| 1024 / 2048 | `#edc53f` / `#edc22e` |
| 4096 and above | `#3c3a32` |
| Buttons | `#8f7a66` |

Motion, about 100ms, matching the web game: a moved tile slides from its previous cell; a new tile scales up from nothing; a merge result does a short pop after the sources arrive. Input during a slide is queued as at most one move, applied when the slide ends. Dropping extra key-repeats avoids a pile of moves from a held arrow.

Window starts near 640×800. Score and best sit above the board. New Game is always available (`R` and a button). Win and loss use a translucent overlay with Keep playing (win only) and Try again.

## Save file

One JSON file under the user data directory (`twenty48-bevy/save.json` via the platform dirs convention). Schema is the serialized `Game` plus `best`. Load failure starts a fresh game and leaves a corrupt file untouched aside from not reading it. Write on each committed move, on keep-playing, and on new game (new game removes the in-progress fields, or the whole file except `best`).

## Tests

`cargo test` covers the rows in [game-rules.md](game-rules.md), both axes, the no-op move, double-merge blocking, win pause, keep playing, loss detection, and a serialize round trip. Clippy is `-D warnings`. No GPU test is required for the rules.

Desktop feel (animation, swipe, overlay) is checked by playing the window on Fedora. That wait sits on v1.0, not on every rules change.
