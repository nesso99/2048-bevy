//! Bevy-free 2048 rules: move, spawn, win, and loss (v0.1).

const SIZE: usize = 4;

/// Move directions matching implementation.md: 0 up, 1 right, 2 down, 3 left.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Direction {
    Up = 0,
    Right = 1,
    Down = 2,
    Left = 3,
}

/// Scripted randomness for spawns (tile choice and 2 vs 4).
pub trait SpawnRandom {
    /// Uniform value in `[0, 1)` for the 2-vs-4 roll.
    fn roll_unit(&mut self) -> f64;
    /// Index in `0..empty_count` picking which empty cell receives the tile.
    fn pick_empty_index(&mut self, empty_count: usize) -> usize;
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Pos {
    pub x: u8,
    pub y: u8,
}

/// One drawn tile. Order in [`Game::sprites`] is back to front: column, then row.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Sprite {
    Slide { value: u32, from: Pos, to: Pos },
    Appear { value: u32, at: Pos },
    Pop { value: u32, at: Pos },
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Game {
    cells: [u32; SIZE * SIZE],
    sprites: Vec<Sprite>,
    pub score: u32,
    pub over: bool,
    pub won: bool,
    pub keep_playing: bool,
}

impl Game {
    pub fn new_empty() -> Self {
        Self {
            cells: [0; SIZE * SIZE],
            sprites: Vec::new(),
            score: 0,
            over: false,
            won: false,
            keep_playing: false,
        }
    }

    pub fn new_game(rng: &mut impl SpawnRandom) -> Self {
        let mut game = Self::new_empty();
        game.spawn_tile(rng);
        game.spawn_tile(rng);
        game.sprites = appears(&game.cells);
        game
    }

    pub fn cells(&self) -> [u32; SIZE * SIZE] {
        self.cells
    }

    /// Saved tiles are position and value only, so a resume appears instead of sliding.
    pub fn from_save(
        cells: [u32; SIZE * SIZE],
        score: u32,
        over: bool,
        won: bool,
        keep_playing: bool,
    ) -> Self {
        Self {
            cells,
            sprites: appears(&cells),
            score,
            over,
            won,
            keep_playing,
        }
    }

    pub fn sprites(&self) -> &[Sprite] {
        &self.sprites
    }

    pub fn keep_going(&mut self) {
        self.keep_playing = true;
    }

    fn idx(x: usize, y: usize) -> usize {
        y * SIZE + x
    }

    pub fn get(&self, x: usize, y: usize) -> u32 {
        self.cells[Self::idx(x, y)]
    }

    pub fn set(&mut self, x: usize, y: usize, value: u32) {
        self.cells[Self::idx(x, y)] = value;
    }

    fn terminated(&self) -> bool {
        self.over || (self.won && !self.keep_playing)
    }

    pub fn move_dir(&mut self, dir: Direction, rng: &mut impl SpawnRandom) -> bool {
        if self.terminated() {
            return false;
        }

        let had_2048 = self.cells.contains(&2048);
        let (changed, score_delta, mut grid) = relocate(&mut self.cells, dir);
        if !changed {
            return false;
        }

        self.score += score_delta;
        if !had_2048 && self.cells.contains(&2048) {
            self.won = true;
        }

        self.spawn_tile(rng);
        insert_spawn(&mut grid, &self.cells);
        self.sprites = paint(&grid);
        if !has_legal_move(&self.cells) {
            self.over = true;
        }
        true
    }

    fn spawn_tile(&mut self, rng: &mut impl SpawnRandom) {
        let empties: Vec<usize> = self
            .cells
            .iter()
            .enumerate()
            .filter(|(_, &v)| v == 0)
            .map(|(i, _)| i)
            .collect();
        if empties.is_empty() {
            return;
        }
        let pick = rng.pick_empty_index(empties.len());
        let idx = empties[pick];
        let value = if rng.roll_unit() < 0.9 { 2 } else { 4 };
        self.cells[idx] = value;
    }
}

#[derive(Clone, Copy)]
struct Anim {
    value: u32,
    prev: Option<Pos>,
    /// Moving parent, then the parent already on the merge cell.
    parents: Option<[(u32, Pos); 2]>,
}

#[cfg(test)]
fn apply_move(cells: &mut [u32; SIZE * SIZE], dir: Direction) -> (bool, u32) {
    let (changed, score, _) = relocate(cells, dir);
    (changed, score)
}

/// Walk from the destination side so a tile moved this turn is not visited again.
fn relocate(cells: &mut [u32; SIZE * SIZE], dir: Direction) -> (bool, u32, [[Option<Anim>; 4]; 4]) {
    let mut grid: [[Option<Anim>; 4]; 4] = [[None; 4]; 4];
    for x in 0..SIZE {
        for y in 0..SIZE {
            let value = cells[Game::idx(x, y)];
            if value != 0 {
                grid[x][y] = Some(Anim {
                    value,
                    prev: Some(Pos {
                        x: x as u8,
                        y: y as u8,
                    }),
                    parents: None,
                });
            }
        }
    }

    let (vx, vy) = match dir {
        Direction::Up => (0, -1),
        Direction::Right => (1, 0),
        Direction::Down => (0, 1),
        Direction::Left => (-1, 0),
    };
    let mut xs = [0, 1, 2, 3];
    let mut ys = [0, 1, 2, 3];
    if vx > 0 {
        xs.reverse();
    }
    if vy > 0 {
        ys.reverse();
    }

    let mut changed = false;
    let mut score_delta = 0u32;
    for x in xs {
        for y in ys {
            let Some(tile) = grid[x][y].take() else {
                continue;
            };
            let (far, next) = farthest(&grid, x as i32, y as i32, vx, vy);
            if let Some(n) = next {
                let other = grid[n.x as usize][n.y as usize].unwrap();
                if other.value == tile.value && other.parents.is_none() {
                    let value = tile.value * 2;
                    grid[n.x as usize][n.y as usize] = Some(Anim {
                        value,
                        prev: None,
                        parents: Some([
                            (tile.value, tile.prev.expect("mover was on the board")),
                            (
                                other.value,
                                other.prev.expect("stationary was on the board"),
                            ),
                        ]),
                    });
                    score_delta += value;
                    changed = true;
                    continue;
                }
            }
            if far.x as usize != x || far.y as usize != y {
                changed = true;
            }
            grid[far.x as usize][far.y as usize] = Some(tile);
        }
    }

    if changed {
        write_cells(&grid, cells);
    }
    (changed, score_delta, grid)
}

fn farthest(grid: &[[Option<Anim>; 4]; 4], x: i32, y: i32, vx: i32, vy: i32) -> (Pos, Option<Pos>) {
    let mut cx = x;
    let mut cy = y;
    loop {
        let nx = cx + vx;
        let ny = cy + vy;
        if !(0..4).contains(&nx) || !(0..4).contains(&ny) {
            return (
                Pos {
                    x: cx as u8,
                    y: cy as u8,
                },
                None,
            );
        }
        if grid[nx as usize][ny as usize].is_some() {
            return (
                Pos {
                    x: cx as u8,
                    y: cy as u8,
                },
                Some(Pos {
                    x: nx as u8,
                    y: ny as u8,
                }),
            );
        }
        cx = nx;
        cy = ny;
    }
}

fn write_cells(grid: &[[Option<Anim>; 4]; 4], cells: &mut [u32; SIZE * SIZE]) {
    for x in 0..SIZE {
        for y in 0..SIZE {
            cells[Game::idx(x, y)] = grid[x][y].map(|t| t.value).unwrap_or(0);
        }
    }
}

fn insert_spawn(grid: &mut [[Option<Anim>; 4]; 4], cells: &[u32; SIZE * SIZE]) {
    for x in 0..SIZE {
        for y in 0..SIZE {
            let value = cells[Game::idx(x, y)];
            if value != 0 && grid[x][y].is_none() {
                grid[x][y] = Some(Anim {
                    value,
                    prev: None,
                    parents: None,
                });
            }
        }
    }
}

fn appears(cells: &[u32; SIZE * SIZE]) -> Vec<Sprite> {
    let mut out = Vec::new();
    for x in 0..SIZE {
        for y in 0..SIZE {
            let value = cells[Game::idx(x, y)];
            if value != 0 {
                out.push(Sprite::Appear {
                    value,
                    at: Pos {
                        x: x as u8,
                        y: y as u8,
                    },
                });
            }
        }
    }
    out
}

fn paint(grid: &[[Option<Anim>; 4]; 4]) -> Vec<Sprite> {
    let mut out = Vec::new();
    for (x, column) in grid.iter().enumerate() {
        for (y, tile) in column.iter().enumerate() {
            let Some(tile) = *tile else {
                continue;
            };
            let at = Pos {
                x: x as u8,
                y: y as u8,
            };
            if let Some(from) = tile.prev {
                out.push(Sprite::Slide {
                    value: tile.value,
                    from,
                    to: at,
                });
            } else if let Some(parents) = tile.parents {
                for (value, from) in parents {
                    out.push(Sprite::Slide {
                        value,
                        from,
                        to: at,
                    });
                }
                out.push(Sprite::Pop {
                    value: tile.value,
                    at,
                });
            } else {
                out.push(Sprite::Appear {
                    value: tile.value,
                    at,
                });
            }
        }
    }
    out
}

fn has_legal_move(cells: &[u32; SIZE * SIZE]) -> bool {
    if cells.contains(&0) {
        return true;
    }
    for y in 0..SIZE {
        for x in 0..SIZE {
            let v = cells[Game::idx(x, y)];
            if x + 1 < SIZE && cells[Game::idx(x + 1, y)] == v {
                return true;
            }
            if y + 1 < SIZE && cells[Game::idx(x, y + 1)] == v {
                return true;
            }
        }
    }
    false
}

#[cfg(test)]
mod tests {
    use super::*;

    struct ScriptedRng {
        rolls: Vec<f64>,
        picks: Vec<usize>,
        roll_i: usize,
        pick_i: usize,
    }

    impl ScriptedRng {
        fn new(rolls: Vec<f64>, picks: Vec<usize>) -> Self {
            Self {
                rolls,
                picks,
                roll_i: 0,
                pick_i: 0,
            }
        }
    }

    impl SpawnRandom for ScriptedRng {
        fn roll_unit(&mut self) -> f64 {
            let v = self.rolls[self.roll_i.min(self.rolls.len().saturating_sub(1))];
            if self.roll_i < self.rolls.len() {
                self.roll_i += 1;
            }
            v
        }

        fn pick_empty_index(&mut self, empty_count: usize) -> usize {
            let raw = self.picks[self.pick_i.min(self.picks.len().saturating_sub(1))];
            if self.pick_i < self.picks.len() {
                self.pick_i += 1;
            }
            raw % empty_count.max(1)
        }
    }

    fn board_from_rows(rows: [[u32; 4]; 4]) -> Game {
        let mut g = Game::new_empty();
        for y in 0..4 {
            for x in 0..4 {
                g.set(x, y, rows[y][x]);
            }
        }
        g
    }

    fn row(g: &Game, y: usize) -> [u32; 4] {
        [g.get(0, y), g.get(1, y), g.get(2, y), g.get(3, y)]
    }

    fn col(g: &Game, x: usize) -> [u32; 4] {
        [g.get(x, 0), g.get(x, 1), g.get(x, 2), g.get(x, 3)]
    }

    fn count_tiles(g: &Game) -> usize {
        g.cells.iter().filter(|&&v| v != 0).count()
    }

    fn cells_from_top_row(top: [u32; 4]) -> [u32; 16] {
        let mut cells = [0u32; 16];
        for x in 0..4 {
            cells[Game::idx(x, 0)] = top[x];
        }
        cells
    }

    macro_rules! left_row_case {
        ($before:expr, $after:expr, $score:expr) => {{
            let mut cells = cells_from_top_row($before);
            let (changed, score_delta) = apply_move(&mut cells, Direction::Left);
            assert!(changed, "expected move to change board");
            let mut row_after = [0u32; 4];
            for x in 0..4 {
                row_after[x] = cells[Game::idx(x, 0)];
            }
            assert_eq!(row_after, $after);
            assert_eq!(score_delta, $score);
        }};
    }

    #[test]
    fn worked_row_2_2_empty_empty() {
        left_row_case!([2, 2, 0, 0], [4, 0, 0, 0], 4);
    }

    #[test]
    fn worked_row_2_2_2_2() {
        left_row_case!([2, 2, 2, 2], [4, 4, 0, 0], 8);
    }

    #[test]
    fn worked_row_2_2_2_empty() {
        left_row_case!([2, 2, 2, 0], [4, 2, 0, 0], 4);
    }

    #[test]
    fn worked_row_4_2_2_empty() {
        left_row_case!([4, 2, 2, 0], [4, 4, 0, 0], 4);
    }

    #[test]
    fn worked_row_2_2_4_empty() {
        left_row_case!([2, 2, 4, 0], [4, 4, 0, 0], 4);
    }

    #[test]
    fn worked_row_2_empty_empty_2() {
        left_row_case!([2, 0, 0, 2], [4, 0, 0, 0], 4);
    }

    #[test]
    fn worked_row_no_change_no_spawn() {
        let mut cells = cells_from_top_row([2, 4, 8, 16]);
        let (changed, score_delta) = apply_move(&mut cells, Direction::Left);
        assert!(!changed);
        assert_eq!(score_delta, 0);
        let mut g = board_from_rows([[2, 4, 8, 16], [0, 0, 0, 0], [0, 0, 0, 0], [0, 0, 0, 0]]);
        let before_count = count_tiles(&g);
        let mut rng = ScriptedRng::new(vec![0.0], vec![0]);
        assert!(!g.move_dir(Direction::Left, &mut rng));
        assert_eq!(count_tiles(&g), before_count);
    }

    #[test]
    fn move_up_column() {
        let mut g = board_from_rows([[0, 0, 0, 0], [0, 0, 0, 0], [2, 0, 0, 0], [2, 0, 0, 0]]);
        let (_, score_delta) = apply_move(&mut g.cells, Direction::Up);
        assert_eq!(col(&g, 0), [4, 0, 0, 0]);
        assert_eq!(score_delta, 4);
    }

    #[test]
    fn move_right_row() {
        let mut g = board_from_rows([[0, 0, 2, 2], [0, 0, 0, 0], [0, 0, 0, 0], [0, 0, 0, 0]]);
        apply_move(&mut g.cells, Direction::Right);
        assert_eq!(row(&g, 0), [0, 0, 0, 4]);
    }

    #[test]
    fn move_down_column() {
        let mut g = board_from_rows([[2, 0, 0, 0], [2, 0, 0, 0], [0, 0, 0, 0], [0, 0, 0, 0]]);
        apply_move(&mut g.cells, Direction::Down);
        assert_eq!(col(&g, 0), [0, 0, 0, 4]);
    }

    #[test]
    fn changing_move_spawns_one_tile() {
        let mut g = board_from_rows([[2, 2, 0, 0], [0, 0, 0, 0], [0, 0, 0, 0], [0, 0, 0, 0]]);
        let before = count_tiles(&g);
        let mut rng = ScriptedRng::new(vec![0.0], vec![0]);
        assert!(g.move_dir(Direction::Left, &mut rng));
        assert_eq!(count_tiles(&g), before);
    }

    #[test]
    fn win_at_2048_not_over() {
        let mut g = board_from_rows([[1024, 1024, 0, 0], [0, 0, 0, 0], [0, 0, 0, 0], [0, 0, 0, 0]]);
        let mut rng = ScriptedRng::new(vec![0.0], vec![0]);
        g.move_dir(Direction::Left, &mut rng);
        assert!(g.won);
        assert!(!g.over);
    }

    #[test]
    fn win_pause_refuses_move_while_not_keep_playing() {
        let mut g = board_from_rows([[1024, 1024, 0, 0], [0, 0, 0, 0], [0, 0, 0, 0], [0, 0, 0, 0]]);
        let mut rng = ScriptedRng::new(vec![0.0], vec![0]);
        assert!(g.move_dir(Direction::Left, &mut rng));
        assert!(g.won);
        assert!(!g.keep_playing);

        let cells_before = g.cells;
        let score_before = g.score;
        let mut rng2 = ScriptedRng::new(vec![0.0], vec![0]);
        assert!(!g.move_dir(Direction::Right, &mut rng2));
        assert_eq!(g.cells, cells_before);
        assert_eq!(g.score, score_before);
    }

    #[test]
    fn keep_going_later_2048_does_not_reopen_win() {
        let mut g = board_from_rows([[1024, 1024, 0, 0], [0, 0, 0, 0], [0, 0, 0, 0], [0, 0, 0, 0]]);
        let mut rng = ScriptedRng::new(vec![0.0], vec![0]);
        g.move_dir(Direction::Left, &mut rng);
        assert!(g.won);
        g.keep_going();
        assert!(g.won);
        assert!(g.keep_playing);

        g = board_from_rows([[1024, 1024, 0, 0], [0, 0, 0, 0], [0, 0, 0, 0], [0, 0, 0, 0]]);
        g.won = true;
        g.keep_playing = true;

        let mut rng2 = ScriptedRng::new(vec![0.0], vec![0]);
        assert!(g.move_dir(Direction::Left, &mut rng2));
        assert_eq!(g.get(0, 0), 2048);
        assert_eq!(g.score, 2048);
        assert!(g.won);
        assert!(g.keep_playing);
        assert!(!g.over);

        let mut rng3 = ScriptedRng::new(vec![0.0], vec![0]);
        assert!(g.move_dir(Direction::Down, &mut rng3));
    }

    #[test]
    fn loss_when_no_moves() {
        let mut g = Game::new_empty();
        let setup = [0, 2, 16, 32, 8, 2, 8, 4, 16, 8, 2, 16, 32, 2, 32, 8];
        g.cells = setup;
        let mut rng = ScriptedRng::new(vec![0.0], vec![0]);
        assert!(g.move_dir(Direction::Left, &mut rng));
        assert!(g.over);
        assert!(!g.won);
    }

    #[test]
    fn win_merge_and_loss_both_flags() {
        // Two 1024s merge to 2048 on a nearly full board; spawn fills and blocks all merges.
        let mut g = board_from_rows([
            [512, 256, 512, 256],
            [1024, 1024, 4, 8],
            [16, 32, 64, 128],
            [2, 4, 8, 16],
        ]);
        let mut rng = ScriptedRng::new(vec![0.0], vec![0]);
        g.move_dir(Direction::Left, &mut rng);
        assert!(g.won);
        assert!(g.over);
    }

    #[test]
    fn new_game_places_two_tiles() {
        let mut rng = ScriptedRng::new(vec![0.0, 0.0], vec![0, 1]);
        let g = Game::new_game(&mut rng);
        assert_eq!(count_tiles(&g), 2);
    }

    #[test]
    fn vertical_neighbors_do_not_merge_on_horizontal_move() {
        let mut g = board_from_rows([[2, 0, 0, 0], [2, 0, 0, 0], [0, 0, 0, 0], [0, 0, 0, 0]]);
        let mut rng = ScriptedRng::new(vec![0.0], vec![0]);
        g.move_dir(Direction::Left, &mut rng);
        assert_eq!(g.get(0, 0), 2);
        assert_eq!(g.get(0, 1), 2);
    }

    #[test]
    fn fresh_deal_appears_and_does_not_slide() {
        let mut rng = ScriptedRng::new(vec![0.0, 0.0], vec![0, 1]);
        let g = Game::new_game(&mut rng);
        assert_eq!(
            g.sprites(),
            &[
                Sprite::Appear {
                    value: 2,
                    at: Pos { x: 0, y: 0 },
                },
                Sprite::Appear {
                    value: 2,
                    at: Pos { x: 2, y: 0 },
                },
            ]
        );
    }

    #[test]
    fn merge_paints_mover_then_stationary_then_result() {
        let mut g = board_from_rows([[2, 2, 0, 0], [0, 0, 0, 0], [0, 0, 0, 0], [0, 0, 0, 0]]);
        let mut rng = ScriptedRng::new(vec![0.0], vec![0]);
        assert!(g.move_dir(Direction::Left, &mut rng));
        assert_eq!(
            &g.sprites()[..3],
            &[
                Sprite::Slide {
                    value: 2,
                    from: Pos { x: 1, y: 0 },
                    to: Pos { x: 0, y: 0 },
                },
                Sprite::Slide {
                    value: 2,
                    from: Pos { x: 0, y: 0 },
                    to: Pos { x: 0, y: 0 },
                },
                Sprite::Pop {
                    value: 4,
                    at: Pos { x: 0, y: 0 },
                },
            ]
        );
        assert!(matches!(
            g.sprites().last(),
            Some(Sprite::Appear {
                value: 2,
                at: Pos { x: 1, y: 0 }
            })
        ));
    }

    #[test]
    fn stationary_parent_slides_from_its_start_cell() {
        let mut g = board_from_rows([[0, 2, 0, 2], [0, 0, 0, 0], [0, 0, 0, 0], [0, 0, 0, 0]]);
        let mut rng = ScriptedRng::new(vec![0.95], vec![0]);
        assert!(g.move_dir(Direction::Left, &mut rng));
        assert_eq!(
            &g.sprites()[..3],
            &[
                Sprite::Slide {
                    value: 2,
                    from: Pos { x: 3, y: 0 },
                    to: Pos { x: 0, y: 0 },
                },
                Sprite::Slide {
                    value: 2,
                    from: Pos { x: 1, y: 0 },
                    to: Pos { x: 0, y: 0 },
                },
                Sprite::Pop {
                    value: 4,
                    at: Pos { x: 0, y: 0 },
                },
            ]
        );
    }

    #[test]
    fn spawn_is_painted_in_column_then_row_order() {
        let mut g = board_from_rows([[2, 4, 8, 16], [0, 0, 0, 0], [0, 0, 0, 0], [0, 0, 0, 0]]);
        let mut rng = ScriptedRng::new(vec![0.0], vec![0]);
        assert!(g.move_dir(Direction::Down, &mut rng));
        assert_eq!(
            g.sprites().first(),
            Some(&Sprite::Appear {
                value: 2,
                at: Pos { x: 0, y: 0 },
            })
        );
        assert_eq!(
            g.sprites().get(1),
            Some(&Sprite::Slide {
                value: 2,
                from: Pos { x: 0, y: 0 },
                to: Pos { x: 0, y: 3 },
            })
        );
    }

    #[test]
    fn second_move_slides_from_the_logical_cell() {
        let mut g = board_from_rows([[0, 0, 0, 2], [0, 0, 0, 0], [0, 0, 0, 0], [0, 0, 0, 0]]);
        let mut rng = ScriptedRng::new(vec![0.95, 0.0], vec![0, 0]);
        assert!(g.move_dir(Direction::Left, &mut rng));
        assert!(g.sprites().contains(&Sprite::Slide {
            value: 2,
            from: Pos { x: 3, y: 0 },
            to: Pos { x: 0, y: 0 },
        }));
        assert!(g.move_dir(Direction::Right, &mut rng));
        assert!(g.sprites().contains(&Sprite::Slide {
            value: 2,
            from: Pos { x: 0, y: 0 },
            to: Pos { x: 2, y: 0 },
        }));
    }

    #[test]
    fn noop_move_keeps_the_previous_sprites() {
        let mut g = board_from_rows([[0, 2, 0, 0], [0, 0, 0, 0], [0, 0, 0, 0], [0, 0, 0, 0]]);
        let mut rng = ScriptedRng::new(vec![0.95, 0.0], vec![0, 0]);
        assert!(g.move_dir(Direction::Left, &mut rng));
        let saved = g.sprites().to_vec();
        assert!(!saved.is_empty());
        assert!(!g.move_dir(Direction::Left, &mut rng));
        assert_eq!(g.sprites(), saved.as_slice());
    }
}
