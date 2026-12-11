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

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Game {
    cells: [u32; SIZE * SIZE],
    pub score: u32,
    pub over: bool,
    pub won: bool,
    pub keep_playing: bool,
}

impl Game {
    pub fn new_empty() -> Self {
        Self {
            cells: [0; SIZE * SIZE],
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
        game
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
        let mut scratch = self.cells;
        let (changed, score_delta) = apply_move(&mut scratch, dir);
        if !changed {
            return false;
        }

        self.cells = scratch;
        self.score += score_delta;
        if !had_2048 && self.cells.contains(&2048) {
            self.won = true;
        }

        self.spawn_tile(rng);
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

fn apply_move(cells: &mut [u32; SIZE * SIZE], dir: Direction) -> (bool, u32) {
    let mut changed = false;
    let mut score_delta = 0u32;

    match dir {
        Direction::Left => {
            for y in 0..SIZE {
                let mut line = [0u32; SIZE];
                for x in 0..SIZE {
                    line[x] = cells[Game::idx(x, y)];
                }
                let (line_changed, line_score) = slide_line_left(&mut line);
                changed |= line_changed;
                score_delta += line_score;
                for x in 0..SIZE {
                    cells[Game::idx(x, y)] = line[x];
                }
            }
        }
        Direction::Right => {
            for y in 0..SIZE {
                let mut line = [0u32; SIZE];
                for x in 0..SIZE {
                    line[x] = cells[Game::idx(x, y)];
                }
                line.reverse();
                let (line_changed, line_score) = slide_line_left(&mut line);
                line.reverse();
                changed |= line_changed;
                score_delta += line_score;
                for x in 0..SIZE {
                    cells[Game::idx(x, y)] = line[x];
                }
            }
        }
        Direction::Up => {
            for x in 0..SIZE {
                let mut line = [0u32; SIZE];
                for y in 0..SIZE {
                    line[y] = cells[Game::idx(x, y)];
                }
                let (line_changed, line_score) = slide_line_left(&mut line);
                changed |= line_changed;
                score_delta += line_score;
                for y in 0..SIZE {
                    cells[Game::idx(x, y)] = line[y];
                }
            }
        }
        Direction::Down => {
            for x in 0..SIZE {
                let mut line = [0u32; SIZE];
                for y in 0..SIZE {
                    line[y] = cells[Game::idx(x, y)];
                }
                line.reverse();
                let (line_changed, line_score) = slide_line_left(&mut line);
                line.reverse();
                changed |= line_changed;
                score_delta += line_score;
                for y in 0..SIZE {
                    cells[Game::idx(x, y)] = line[y];
                }
            }
        }
    }

    (changed, score_delta)
}

fn slide_line_left(line: &mut [u32; SIZE]) -> (bool, u32) {
    let mut merged = [false; SIZE];
    let mut changed = false;
    let mut score_delta = 0u32;
    let mut write = 0usize;

    for read in 0..SIZE {
        let v = line[read];
        if v == 0 {
            continue;
        }
        if write > 0 && line[write - 1] == v && !merged[write - 1] {
            let new_val = v * 2;
            line[write - 1] = new_val;
            merged[write - 1] = true;
            score_delta += new_val;
            if read != write - 1 {
                line[read] = 0;
            }
            changed = true;
        } else {
            if write != read {
                line[write] = v;
                line[read] = 0;
                changed = true;
            }
            merged[write] = false;
            write += 1;
        }
    }

    for slot in line.iter_mut().take(SIZE).skip(write) {
        if *slot != 0 {
            *slot = 0;
            changed = true;
        }
    }

    (changed, score_delta)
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
}
