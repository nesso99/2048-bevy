# Implementation

This is the original game, in the order the source runs. v1.0 is a Rust and Bevy rewrite that follows these steps and matches every corner the window can show. Browser polyfills and the Sass build are not steps. The Apple startup images have no desktop moment. The note under the board is in [game-rules.md](game-rules.md).

Logic coordinates stay 0-based, `y` downward. The view adds 1 only when it talks about the original CSS cell names.

## Boot

1. Build the screen, then start a game of size 4.
2. `setup`:
   - If a saved game exists, rebuild the grid from it and restore score, over, won, and keep-playing. Saved tiles are only position and value. They have no previous cell and no merge parents, so the first draw does not slide them.
   - Otherwise the grid is empty, score is 0, over and won and keep-playing are false, and the game adds two tiles.
3. Run the save-and-draw pass below.

## One move

Directions are 0 up, 1 right, 2 down, 3 left. Vectors are `(0,-1)`, `(1,0)`, `(0,1)`, `(-1,0)`.

1. If the game is terminated, return. Terminated means over, or won while keep-playing is false.
2. Walk from the far side. Reverse the x list when the vector’s x is positive. Reverse the y list when the vector’s y is positive.
3. On every tile, clear its merge parents and remember its current cell as the previous cell.
4. For each occupied cell in that walk order:
   - From the cell, step by the vector until the next cell is outside the board or occupied. The last free cell is `farthest`. The cell that stopped the walk is `next`.
   - If `next` holds a tile of equal value whose merge parents are empty, replace the two with one tile of double value on `next`. Record both sources as the new tile’s parents. Point the moving tile at `next` as well, so the view can slide it. Add the new value to the score. If the new value is exactly 2048, set won.
   - Otherwise move the tile onto `farthest`.
   - If the tile’s cell changed, the move counts as a change.
5. If nothing changed, stop. Do not spawn and do not draw.
6. If something changed, spawn one tile.
7. If no empty cell remains and no orthogonal neighbors share a value, set over.
8. Run the save-and-draw pass.

A tile created by a merge has parents, so a later cell in the same walk will not merge with it. That is the whole “once per move” rule.

## Spawn

If any cell is empty, pick one of those cells with equal chance. The value is 2 when a roll in `[0, 1)` is below 0.9, and 4 otherwise. The new tile has no previous cell and no parents.

## Restart and keep going

Restart deletes the saved game, hides the overlay, and runs `setup` again. Best is left alone.

Keep going sets keep-playing and hides the overlay. It does not spawn, does not change the score, and does not write the file. The next move’s save-and-draw pass is what records keep-playing. Quitting in between reloads the win.

## Save and draw

1. If the score is greater than best, store the new best.
2. If over, delete the saved game. Otherwise write grid, score, over, won, and keep-playing. A win with keep-playing still false is written, which is why a relaunch shows **You win!** again.
3. Draw:
   - Clear every tile sprite.
   - For each occupied cell, in column-then-row order:
     - If the tile has a previous cell, place it there, then on the next frame move it to the current cell. The 100ms transform does the slide.
     - Else if it has merge parents, mark it as the merge result and also draw each parent. Parents have a previous cell, so they slide into the result. The result plays the pop.
     - Else mark it as new. It plays the appear.
   - A value above 2048 uses the super style.
   - Set the score text. `+N` is the difference from the score this view last drew. The view starts at 0, so the first draw of a resumed game shows the whole score as `+N` when that score is positive. Clear the previous `+N` before drawing the new one.
   - Set the best text. Best never shows `+N`.
   - If the game is terminated and over, show **Game over!** If it is terminated and not over, show **You win!** Over wins when both are true on the same move, because the loss check runs after the spawn.

## Input

Listen for the key map and for `R` in [game-rules.md](game-rules.md). Ignore the event when Ctrl, Alt, Shift, or Super is down. `R`, New Game, and Try again all call restart. Keep going calls keep going. Both click and pointer-up activate a button.

A swipe is a press and release on the board. More than one pointer cancels it. A release that still has a pointer down is ignored. If the longer axis moved more than 10 pixels, that axis is the direction: positive x is right, negative x is left, positive y is down, negative y is up.

## Screen

Numbers are the Sass variables, then the published result.

Wide, when the window is wider than 520px (`500 + 20`):

- Page `#faf8ef`, text `#776e65`, type Clear Sans, then Helvetica Neue, Arial, sans. Body text 18px. Body margin 80px on the top and bottom.
- Column width 500px, centered. Title 80px bold, on the left. Score and Best on the right.
- Score and Best: background `#bbada0`, white bold 25px, padding 15px 25px, height 25px, line-height 47px, radius 3px, margin-top 8px. The label sits at the top of the well, 13px, uppercase, color `#eee4da`.
- Intro line on the left, line-height 42px. New Game on the right: `#8f7a66`, text `#f9f6f2`, height 40px, line-height 42px, padding 0 20px, radius 3px.
- Board 40px under that row. Padding 15px, radius 6px, size 500×500, background `#bbada0`. Gap 15px. Cell `(500 - 15 × 5) / 4 = 106.25` px, radius 3px, fill `rgba(238, 228, 218, 0.35)`.
- Tile drawn size is `ceil(106.25) = 107`. Position of column or row `i` (0-based) is `floor(121.25 × i)`.
- How to play sits 50px under the board. A horizontal rule uses `#776e65` lightened 40%. The note and the credit line follow, with a second rule between them, as on the original page.

Narrow, at 520px and below: column 280px, gap 10px, cell `(280 - 10 × 5) / 4 = 57.5`, drawn tile 58, board margin-top 17px, body text 15px, body margin 20px and side padding 20px, title 27px, default tile text 35px, overlay title 30px with 90px top margin and 30px above the buttons. Intro takes 55% of the row and New Game takes 42%.

Tile text on the wide board: 55px through 64, 45px for 128–512, 35px for 1024 and 2048, 30px above that. The narrow board scales those the way the stylesheet does: 25px, 15px, and 10px for the three larger groups, and 35px as the default.

Colors, glow, and the four animations are in [architecture.md](architecture.md).

## Where each step lands

| Steps | Version |
| --- | --- |
| Move, spawn, win, loss, including over beating win | v0.1, tests only |
| Keys, buttons, overlays, jumping tiles | v0.2 |
| Draw pass and the four animations, including `+N` | v0.3 |
| Save, the keep-going write delay, storage failure | v0.4 |
| Metrics, type, both layouts, swipe, icon | v0.5 |
| The whole table, played on Fedora | v1.0 |
