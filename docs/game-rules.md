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

- Creating a tile of **2048** sets won. Input stops. The player can **keep playing** or start a new game.
- Keep playing clears the pause. `won` stays true, so a later 2048 does not open the win message again.
- Loss is a full board with no orthogonal pair of equal values. A full board that still has one such pair is not a loss.
- New game clears the board, score, won, loss, and keep-playing, then places two tiles. The best score stays.

## What is saved

Saved between sessions, in one JSON file:

- grid, score, won, over, keep-playing
- best score, updated whenever score exceeds it

On **loss**, delete the in-progress game and keep the best score. On a win that is still waiting for Keep going, keep the in-progress game so a relaunch shows the win message again. New game deletes the in-progress game.

Keep going sets the flag and hides the overlay. It does not write the file. The flag is written on the next move. Quitting after Keep going, before another move, reloads the win overlay.

A resumed game draws through the same score path as a move. The view’s remembered score starts at 0, so a saved score of 100 shows `+100` once on that first draw.

Closing the window is not a loss. The in-progress game remains.

If the winning merge also leaves no legal move, the overlay is **Game over!**, not **You win!**. The loss check runs after the spawn.

## Input

These keys move, and only when no modifier is held (Ctrl, Alt, Shift, Super):

| Direction | Keys |
| --- | --- |
| Up | Up, W, K |
| Right | Right, D, L |
| Down | Down, S, J |
| Left | Left, A, H |

`R` with no modifier starts a new game, including while the win or loss overlay is up. A move key does nothing while that overlay is up, until Keep going.

A pointer stroke on the board is a swipe. One pointer only. If the longer axis travels more than 10 pixels, that axis picks the direction. A shorter stroke does nothing. Strokes that start outside the board do nothing.

Each accepted key or swipe changes the grid immediately. The view restarts its slide from the new previous positions. The game does not lock input for the length of the animation.

## Screen copy

| Place | Text |
| --- | --- |
| Title | 2048 |
| Score well | Score |
| Best well | Best |
| Under the title | Join the numbers and get to the **2048 tile!** |
| Button | New Game |
| Win overlay | You win! |
| Win buttons | Keep going, Try again |
| Loss overlay | Game over! |
| Loss button | Try again |
| Under the board | **How to play:** Use your **arrow keys** to move the tiles. When two tiles with the same number touch, they **merge into one!** |
| Credit | Created by Gabriele Cirulli. Based on 1024 by Veewo Studio and conceptually similar to Threes by Asher Vollmer. |
| Note, under a horizontal rule | The original 2048 by Gabriele Cirulli is at http://git.io/2048. This window is a desktop rewrite of that game. |

A merge that raises the score shows `+N` on the score well, where N is the points just added. It rises and fades over 600ms. The best well does not show it.

## What v1 does not include

The original game has no undo, no other board size, no sound, no accounts, and no themes. Those stay out.

The Apple startup images are iOS home-screen chrome, so the window does not show them. The favicon is the window icon. The note under the how-to-play line is on the page. It links to the original and does not call this window the official site.
