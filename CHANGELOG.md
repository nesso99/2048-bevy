# Changelog

Versions are written on the release branch when that version ships. Format follows [Keep a Changelog](https://keepachangelog.com/).

## [Unreleased]

## [0.4.0] - 2026-12-14

### Added

- Best score and the in-progress game are saved in `twenty48-bevy/save.json`. Quitting restores the board. A finished game keeps only the best score. A win that is still waiting for Keep going comes back as You win!.

## [0.3.0] - 2026-12-14

### Changed

- Tiles slide from their previous cell. A new tile fades in. A merge pops. The score shows +N. You win and Game over fade in. When a win also ends the game, the overlay is Game over.

## [0.2.0] - 2026-12-13

### Added

- A window you can play from the keyboard. Arrows, WASD, and hjkl move. R, New Game, and Try again restart and keep the best score. Modifiers block the move and the restart. Holding a key repeats.
- The score updates. Best lasts for this process only. Tiles jump to their cells. You win and Game over are in the window. When a win also ends the game, the overlay is Game over.

## [0.1.0] - 2026-12-11

### Added

- `twenty48` rules for move, spawn, win, and loss, covered by tests. No window.
