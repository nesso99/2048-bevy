//! One JSON file: `{user data}/twenty48-bevy/save.json`.
//!
//! `bestScore` and `gameState` match the original keys. `gameState` is null when
//! the in-progress game has been deleted (loss, or a win that is also over).

use crate::logic::Game;
use std::path::{Path, PathBuf};

#[derive(Debug)]
pub(crate) enum Loaded {
    Game { game: Game, best: u32 },
    Fresh { best: u32 },
    Memory { best: u32 },
}

pub(crate) fn save_path() -> PathBuf {
    user_data_dir().join("twenty48-bevy").join("save.json")
}

fn user_data_dir() -> PathBuf {
    if let Some(xdg) = std::env::var_os("XDG_DATA_HOME") {
        if !xdg.is_empty() {
            return PathBuf::from(xdg);
        }
    }
    if let Some(home) = std::env::var_os("HOME") {
        return PathBuf::from(home).join(".local").join("share");
    }
    PathBuf::from(".")
}

pub(crate) fn load(path: &Path) -> Loaded {
    let bytes = match std::fs::read(path) {
        Ok(bytes) => bytes,
        Err(err) if err.kind() == std::io::ErrorKind::NotFound => {
            return Loaded::Fresh { best: 0 };
        }
        Err(_) => return memory_only(0),
    };
    let Ok(text) = std::str::from_utf8(&bytes) else {
        return reject(path, scrape_best(&String::from_utf8_lossy(&bytes)));
    };
    match serde_json::from_str::<serde_json::Value>(text) {
        Ok(value) => classify(path, &value),
        Err(_) => reject(path, scrape_best(text)),
    }
}

pub(crate) fn write(path: &Path, best: u32, game: Option<&Game>) -> std::io::Result<()> {
    if let Some(parent) = path.parent() {
        if !parent.as_os_str().is_empty() {
            std::fs::create_dir_all(parent)?;
        }
    }
    let game_state = game.map(|game| {
        serde_json::json!({
            "grid": game.cells(),
            "score": game.score,
            "won": game.won,
            "over": game.over,
            "keepPlaying": game.keep_playing,
        })
    });
    let body = serde_json::json!({
        "bestScore": best,
        "gameState": game_state,
    });
    let tmp = path.with_extension("json.tmp");
    std::fs::write(&tmp, body.to_string())?;
    // Rename over the file so a new game never leaves it empty.
    std::fs::rename(&tmp, path)?;
    Ok(())
}

fn memory_only(best: u32) -> Loaded {
    // I/O failure keeps best and the board in memory for this session (wider than the original, which stops).
    Loaded::Memory { best }
}

fn reject(path: &Path, best: u32) -> Loaded {
    if std::fs::rename(path, path.with_extension("json.bad")).is_err() {
        return memory_only(best);
    }
    Loaded::Fresh { best }
}

fn classify(path: &Path, value: &serde_json::Value) -> Loaded {
    let best = value.get("bestScore").and_then(json_u32).unwrap_or(0);
    match value.get("gameState") {
        None | Some(serde_json::Value::Null) => Loaded::Fresh { best },
        Some(state) => match game_from_state(state) {
            Some(game) => Loaded::Game { game, best },
            None => reject(path, best),
        },
    }
}

fn game_from_state(state: &serde_json::Value) -> Option<Game> {
    let grid = state.get("grid")?.as_array()?;
    if grid.len() != 16 {
        return None;
    }
    let mut cells = [0u32; 16];
    for (cell, slot) in grid.iter().zip(cells.iter_mut()) {
        *slot = json_u32(cell)?;
    }
    Some(Game::from_save(
        cells,
        json_u32(state.get("score")?)?,
        state.get("over")?.as_bool()?,
        state.get("won")?.as_bool()?,
        state.get("keepPlaying")?.as_bool()?,
    ))
}

fn json_u32(value: &serde_json::Value) -> Option<u32> {
    u32::try_from(value.as_u64()?).ok()
}

fn scrape_best(text: &str) -> u32 {
    let key = "\"bestScore\"";
    let Some(at) = text.find(key) else {
        return 0;
    };
    let rest = text[at + key.len()..].trim_start();
    let Some(rest) = rest.strip_prefix(':') else {
        return 0;
    };
    let digits: String = rest
        .trim_start()
        .chars()
        .take_while(|c| c.is_ascii_digit())
        .collect();
    digits.parse().unwrap_or(0)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::logic::{Direction, SpawnRandom, Sprite};

    struct Still;

    impl SpawnRandom for Still {
        fn roll_unit(&mut self) -> f64 {
            0.0
        }

        fn pick_empty_index(&mut self, _: usize) -> usize {
            0
        }
    }

    struct Tmp(PathBuf);

    impl Tmp {
        fn new(name: &str) -> Self {
            use std::sync::atomic::{AtomicU64, Ordering};
            static N: AtomicU64 = AtomicU64::new(0);
            let n = N.fetch_add(1, Ordering::Relaxed);
            let dir =
                std::env::temp_dir().join(format!("twenty48-{name}-{n}-{}", std::process::id()));
            let _ = std::fs::remove_dir_all(&dir);
            std::fs::create_dir_all(&dir).unwrap();
            Self(dir)
        }

        fn path(&self) -> PathBuf {
            self.0.join("save.json")
        }
    }

    impl Drop for Tmp {
        fn drop(&mut self) {
            let _ = std::fs::remove_dir_all(&self.0);
        }
    }

    #[test]
    fn save_path_is_under_the_user_data_dir() {
        let path = save_path();
        assert_eq!(path.file_name().unwrap(), "save.json");
        assert_eq!(path.parent().unwrap().file_name().unwrap(), "twenty48-bevy");
    }

    #[test]
    fn round_trip_keeps_the_grid_and_drops_motion() {
        let mut cells = [0u32; 16];
        cells[1] = 2;
        let mut game = Game::from_save(cells, 4, false, false, false);
        assert!(game
            .sprites()
            .iter()
            .all(|s| matches!(s, Sprite::Appear { .. })));
        assert!(game.move_dir(Direction::Left, &mut Still));
        assert!(game
            .sprites()
            .iter()
            .any(|s| matches!(s, Sprite::Slide { .. })));

        let tmp = Tmp::new("round");
        let path = tmp.path();
        write(&path, 9, Some(&game)).unwrap();
        match load(&path) {
            Loaded::Game {
                game: restored,
                best,
            } => {
                assert_eq!(best, 9);
                assert_eq!(restored.cells(), game.cells());
                assert_eq!(restored.score, game.score);
                assert!(!restored.sprites().is_empty());
                assert!(restored
                    .sprites()
                    .iter()
                    .all(|s| matches!(s, Sprite::Appear { .. })));
            }
            other => panic!("expected a restored game, got {other:?}"),
        }
    }
}
