//! Keyboard mapping for v0.2 (Bevy-free, unit-tested).

use crate::logic::{Direction, Game};

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Modifiers {
    pub ctrl: bool,
    pub alt: bool,
    pub shift: bool,
    pub super_key: bool,
}

impl Modifiers {
    pub fn any(self) -> bool {
        self.ctrl || self.alt || self.shift || self.super_key
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum InputKey {
    Character(char),
    ArrowUp,
    ArrowDown,
    ArrowLeft,
    ArrowRight,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum GameInput {
    Move(Direction),
    Restart,
}

/// Key-down events are handled whether or not they are OS auto-repeat.
pub const fn key_down_is_actionable(_repeat: bool) -> bool {
    true
}

pub fn map_key(modifiers: Modifiers, key: InputKey) -> Option<GameInput> {
    if modifiers.any() {
        return None;
    }
    match key {
        InputKey::ArrowUp => Some(GameInput::Move(Direction::Up)),
        InputKey::ArrowRight => Some(GameInput::Move(Direction::Right)),
        InputKey::ArrowDown => Some(GameInput::Move(Direction::Down)),
        InputKey::ArrowLeft => Some(GameInput::Move(Direction::Left)),
        InputKey::Character(c) => match c {
            'w' | 'W' | 'k' | 'K' | 'z' | 'Z' => Some(GameInput::Move(Direction::Up)),
            'd' | 'D' | 'l' | 'L' => Some(GameInput::Move(Direction::Right)),
            's' | 'S' | 'j' | 'J' => Some(GameInput::Move(Direction::Down)),
            'a' | 'A' | 'h' | 'H' => Some(GameInput::Move(Direction::Left)),
            'r' | 'R' => Some(GameInput::Restart),
            _ => None,
        },
    }
}

pub fn overlay_visible(game: &Game) -> bool {
    game.over || (game.won && !game.keep_playing)
}

pub fn overlay_message(game: &Game) -> Option<&'static str> {
    if !overlay_visible(game) {
        return None;
    }
    if game.over {
        Some("Game over!")
    } else {
        Some("You win!")
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::logic::Game;

    fn none() -> Modifiers {
        Modifiers::default()
    }

    fn with_shift() -> Modifiers {
        Modifiers {
            shift: true,
            ..Modifiers::default()
        }
    }

    #[test]
    fn arrow_keys_map_to_directions() {
        assert_eq!(
            map_key(none(), InputKey::ArrowUp),
            Some(GameInput::Move(Direction::Up))
        );
        assert_eq!(
            map_key(none(), InputKey::ArrowRight),
            Some(GameInput::Move(Direction::Right))
        );
        assert_eq!(
            map_key(none(), InputKey::ArrowDown),
            Some(GameInput::Move(Direction::Down))
        );
        assert_eq!(
            map_key(none(), InputKey::ArrowLeft),
            Some(GameInput::Move(Direction::Left))
        );
    }

    #[test]
    fn wasd_and_vim_map_to_directions() {
        for c in ['w', 'W', 'k', 'K'] {
            assert_eq!(
                map_key(none(), InputKey::Character(c)),
                Some(GameInput::Move(Direction::Up))
            );
        }
        assert_eq!(
            map_key(none(), InputKey::Character('z')),
            Some(GameInput::Move(Direction::Up))
        );
        for c in ['d', 'D', 'l', 'L'] {
            assert_eq!(
                map_key(none(), InputKey::Character(c)),
                Some(GameInput::Move(Direction::Right))
            );
        }
        for c in ['s', 'S', 'j', 'J'] {
            assert_eq!(
                map_key(none(), InputKey::Character(c)),
                Some(GameInput::Move(Direction::Down))
            );
        }
        for c in ['a', 'A', 'h', 'H'] {
            assert_eq!(
                map_key(none(), InputKey::Character(c)),
                Some(GameInput::Move(Direction::Left))
            );
        }
    }

    #[test]
    fn r_restarts() {
        assert_eq!(
            map_key(none(), InputKey::Character('r')),
            Some(GameInput::Restart)
        );
        assert_eq!(
            map_key(none(), InputKey::Character('R')),
            Some(GameInput::Restart)
        );
    }

    #[test]
    fn modifiers_block_moves_and_restart() {
        let shift = with_shift();
        assert_eq!(map_key(shift, InputKey::ArrowLeft), None);
        assert_eq!(map_key(shift, InputKey::Character('r')), None);
        assert_eq!(
            map_key(
                Modifiers {
                    ctrl: true,
                    ..Modifiers::default()
                },
                InputKey::Character('w')
            ),
            None
        );
        assert_eq!(
            map_key(
                Modifiers {
                    alt: true,
                    ..Modifiers::default()
                },
                InputKey::ArrowUp
            ),
            None
        );
        assert_eq!(
            map_key(
                Modifiers {
                    super_key: true,
                    ..Modifiers::default()
                },
                InputKey::Character('R')
            ),
            None
        );
    }

    #[test]
    fn repeated_key_down_is_actionable() {
        assert!(key_down_is_actionable(true));
        assert!(key_down_is_actionable(false));
    }

    #[test]
    fn overlay_win_message() {
        let mut g = Game::new_empty();
        g.won = true;
        assert_eq!(overlay_message(&g), Some("You win!"));
    }

    #[test]
    fn overlay_loss_message() {
        let mut g = Game::new_empty();
        g.over = true;
        assert_eq!(overlay_message(&g), Some("Game over!"));
    }

    #[test]
    fn overlay_over_and_won_prefers_game_over() {
        let mut g = Game::new_empty();
        g.won = true;
        g.over = true;
        assert_eq!(overlay_message(&g), Some("Game over!"));
    }

    #[test]
    fn overlay_hidden_when_keep_playing() {
        let mut g = Game::new_empty();
        g.won = true;
        g.keep_playing = true;
        assert_eq!(overlay_message(&g), None);
    }
}
