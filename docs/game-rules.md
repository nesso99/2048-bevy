# Game rules

The port matches Gabriele Cirulli’s 2048. Coordinates match that game: `x` is the column, `y` is the row, and `y` grows downward. The Bevy view flips `y` when it draws. The rules module does not.

A move that changes nothing does not spawn a tile and does not change the score.

## Board

- Size is 4×4. One tile per cell.
- A new game places **two** tiles on distinct empty cells.
- A spawned tile is **2** ninety percent of the time and **4** ten percent of the time.
- The empty cell and the 2-vs-4 choice come from an injected random source so tests can script them.

## One move

Directions are up, right, down, and left. The grid is walked from the far side of the direction, so a left move walks columns from `x = 0` and a right move walks from `x = 3`. Same for rows.

Each occupied cell sends its tile as far as it can travel in that direction:

- It slides into the farthest empty cell before the next blocker.
- If the next cell holds a tile of **equal value** that has **not** already merged on this move, the two become one tile of double value on that cell. The score increases by the **new** value (merging two 2s adds 4).
- A tile produced by a merge is inert for the rest of that move. It cannot merge again until the next move.

That last rule is why a whole row of 2s does not collapse into one 8.

After a move that changed at least one tile, spawn one new tile. Then, if no empty cell remains and no two orthogonal neighbors share a value, the game is over.

## Worked rows

Left, and the rest of the row empty:

| Before | After | Score delta |
| --- | --- | --- |
| 2, 2, empty, empty | 4, empty, empty, empty | +4 |
| 2, 2, 2, 2 | 4, 4, empty, empty | +8 |
| 2, 2, 2, empty | 4, 2, empty, empty | +4 |
| 4, 2, 2, empty | 4, 4, empty, empty | +4 |
| 2, 2, 4, empty | 4, 4, empty, empty | +4 |
| 2, empty, empty, 2 | 4, empty, empty, empty | +4 |
| 2, 4, 8, 16 | unchanged, no spawn | 0 |

Rows and columns do not mix. A vertical neighbor never merges on a horizontal move.

## Win and loss

- Creating a tile of **2048** sets `won`. While `won` is true and keep-playing is false, move input stops. The player can press Keep going or start a new game.
- Keep going sets keep-playing and hides the overlay. A later 2048 shows nothing because keep-playing is true, not because `won` alone suppresses it.
- Loss is a full board with no orthogonal pair of equal values. A full board that still has one such pair is not a loss.
- If the winning merge also leaves no legal move, both `over` and `won` are true. The loss check runs after the spawn. The overlay is **Game over!** because the view prefers `over`. The save deletes the game, so a relaunch is a new game. `won` stays true only in that process’s memory. The rules test asserts `over && won`. It does not use a single win-or-loss value.
- New game clears the board, score, `won`, `over`, and keep-playing, then places two tiles and writes that new game at once. The best score stays.

## What is saved

Saved between sessions, in one JSON file:

- grid, score, won, over, keep-playing
- best score, updated whenever score exceeds it

Boot writes the file after the first deal or after a restore. A move that changes the board writes it again. A move that changes nothing does not.

On **loss**, delete the in-progress game and keep the best score. On a win that is still waiting for Keep going, keep the in-progress game so a relaunch shows the win message again. New game replaces the save with the new board. It does not leave the file empty.

Keep going sets the flag and hides the overlay. It does not write the file. The flag is written on the next move that changes the board. A blocked move does not write, so quitting after Keep going and a no-op key still reloads the win.

A resumed game draws through the same score path as a move. The view’s remembered score starts at 0, so a saved score of 100 shows `+100` once on that first draw. After New Game the remembered score is the old score, the difference is negative, and no `+N` appears. That needs no special case.

Closing the window is not a loss. The in-progress game remains.

Two behaviors are deliberate changes, because the original does not survive them. If `localStorage` fails its startup probe, the original uses an in-memory stand-in. If a later write throws, or if the saved JSON does not parse, the original stops. We keep playing in memory when the file cannot be read or written, and a corrupt file does not stop the process. Rename a file we failed to parse to `save.json.bad`, then write the fresh game. The first draw would otherwise overwrite the corrupt file.

## Input

These keys move, and only when no modifier is held (Ctrl, Alt, Shift, Super). Letter keys follow the character the layout types (`logical_key`), the way `event.which` does. On AZERTY the W role is the key labelled Z. Physical key position is not the mapping.

| Direction | Keys |
| --- | --- |
| Up | Up, W, K |
| Right | Right, D, L |
| Down | Down, S, J |
| Left | Left, A, H |

`R` with no modifier starts a new game, including while the win or loss overlay is up. A move key does nothing while that overlay is up, until Keep going. The overlay stays hidden for 1200ms, and moves are already blocked during that wait.

The listener is key-down, including the OS auto-repeat. Holding an arrow keeps moving. Holding `R` keeps restarting. A press-once API drops those repeats, so the game reads the repeat flag and lets those events through.

A swipe is a touch on the board, not a mouse drag. A mouse drag does nothing. The press must start on the board. The release may be anywhere, because the end event is delivered to the element where the touch started. A stroke shorter than or equal to 10px on its longer axis does nothing. When the axes are equal and both are over 10px, the direction is vertical. Positive x is right, negative x is left, positive y is down, negative y is up.

A second finger does not cancel the stroke. The start point stays the first finger’s. An end event while a finger is still down is ignored. When the last finger lifts, the stroke is measured from the first finger’s start to that last finger’s end, and it can still move.

New Game, Try again, and Keep going take a mouse click that presses and releases on the button, or a touch release on the button. A mouse release that started elsewhere does not activate the button. Links and buttons use a pointer cursor.

Each accepted key or swipe changes the grid immediately. The view clears the tiles and slides them again from their previous logical cells, not from where a sprite happened to be mid-slide. Appear and pop delays restart too.

## Screen copy

The window title is `2048`.

| Place, top to bottom | Text |
| --- | --- |
| Title | 2048 |
| Score well | SCORE |
| Best well | BEST |
| Under the title | Join the numbers and get to the **2048 tile!** |
| Button | New Game |
| Win overlay | You win! |
| Win buttons | Keep going, Try again |
| Loss overlay | Game over! |
| Loss button | Try again |
| Under the board | **HOW TO PLAY:** Use your **arrow keys** to move the tiles. When two tiles with the same number touch, they **merge into one!** |
| Note, under a horizontal rule | **NOTE:** With thanks to Gabriele Cirulli. The original 2048 is at https://gabrielecirulli.github.io/2048/. This window is a desktop rewrite of that game. |
| Credit, under a second rule | Thanks to Gabriele Cirulli, whose 2048 this rewrite follows. Based on 1024 by Veewo Studio and conceptually similar to Threes by Asher Vollmer. |

`HOW TO PLAY:` and `NOTE:` are bold and uppercase. The address, “Gabriele Cirulli.”, “1024 by Veewo Studio”, and “Threes by Asher Vollmer.” are bold underlined links. A click opens the address in the system browser. The address is the original page. `http://git.io/2048` still redirects there, and git.io is retired, so the window links to the page itself.

A merge that raises the score shows `+N` on the score well, where N is the points just added. It is 25px bold, `rgba(119, 110, 101, 0.9)`, inset 30px from the right of the well. It moves from 25px below its start to 50px above it and fades, over 600ms ease-in. The best well does not show it.

## What v1 does not include

The original game has no undo, no other board size, no sound, no accounts, and no themes. Those stay out.

The Apple startup images are pictures of the empty narrow page that iOS shows while a home-screen app loads. The window does not show those files. The desktop stand-in is a clear color of `#faf8ef` before the first frame, and the window stays hidden until that frame is drawn, so launch does not flash black. The window icon is the 152×152 apple-touch icon, white “2048” on gold, not a scaled-up 32×32 favicon.

The original note says this site is the official 2048 and that other apps are fakes. That sentence is false in this window, and it would call this app a fake. The note above keeps the corner and does not say that.
