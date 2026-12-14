//! Keyboard mapping and touch swipe (Bevy-free, unit-tested).

use std::collections::BTreeSet;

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

/// Longer axis at or under this many pixels is not a swipe.
pub const SWIPE_DEAD: f32 = 10.0;

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Pointer {
    Mouse,
    Touch { id: u64 },
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum StrokePhase {
    Start,
    End,
    Cancel,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct StrokeSample {
    pub pointer: Pointer,
    pub x: f32,
    pub y: f32,
    pub on_board: bool,
    pub phase: StrokePhase,
}

/// Touch stroke. A mouse sample is ignored. The origin stays the first finger's.
#[derive(Clone, Debug, Default)]
pub struct Stroke {
    fingers: BTreeSet<u64>,
    origin: Option<(f32, f32)>,
    on_board: bool,
}

impl Stroke {
    pub fn drag(&mut self, sample: StrokeSample) -> Option<Direction> {
        let Pointer::Touch { id } = sample.pointer else {
            return None;
        };
        match sample.phase {
            StrokePhase::Start => {
                let first = self.fingers.is_empty();
                self.fingers.insert(id);
                if first {
                    self.origin = Some((sample.x, sample.y));
                    self.on_board = sample.on_board;
                }
                None
            }
            StrokePhase::End => {
                if !self.fingers.remove(&id) || !self.fingers.is_empty() {
                    return None;
                }
                let origin = self.origin.take();
                let on_board = self.on_board;
                self.on_board = false;
                if !on_board {
                    return None;
                }
                let (ox, oy) = origin?;
                swipe_direction(sample.x - ox, sample.y - oy)
            }
            StrokePhase::Cancel => {
                if self.fingers.remove(&id) && self.fingers.is_empty() {
                    self.origin = None;
                    self.on_board = false;
                }
                None
            }
        }
    }
}

/// Equal axes over the dead zone are vertical. +x right, −x left, +y down, −y up.
pub fn swipe_direction(dx: f32, dy: f32) -> Option<Direction> {
    let ax = dx.abs();
    let ay = dy.abs();
    if ax.max(ay) <= SWIPE_DEAD {
        return None;
    }
    if ax == ay || ay > ax {
        Some(if dy >= 0.0 {
            Direction::Down
        } else {
            Direction::Up
        })
    } else if dx > 0.0 {
        Some(Direction::Right)
    } else {
        Some(Direction::Left)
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

    fn touch(id: u64, x: f32, y: f32, on_board: bool, phase: StrokePhase) -> StrokeSample {
        StrokeSample {
            pointer: Pointer::Touch { id },
            x,
            y,
            on_board,
            phase,
        }
    }

    #[test]
    fn mouse_drag_is_not_a_swipe() {
        let mut stroke = Stroke::default();
        let sample = StrokeSample {
            pointer: Pointer::Mouse,
            x: 40.0,
            y: 0.0,
            on_board: true,
            phase: StrokePhase::End,
        };
        assert_eq!(stroke.drag(sample), None);
    }

    #[test]
    fn touch_on_the_board_swipes_and_a_short_or_off_board_stroke_does_not() {
        let mut stroke = Stroke::default();
        assert_eq!(
            stroke.drag(touch(1, 0.0, 0.0, true, StrokePhase::Start)),
            None
        );
        assert_eq!(
            stroke.drag(touch(1, 40.0, 0.0, true, StrokePhase::End)),
            Some(Direction::Right)
        );

        assert_eq!(
            stroke.drag(touch(1, 0.0, 0.0, false, StrokePhase::Start)),
            None
        );
        assert_eq!(
            stroke.drag(touch(1, 40.0, 0.0, false, StrokePhase::End)),
            None
        );

        assert_eq!(
            stroke.drag(touch(1, 0.0, 0.0, true, StrokePhase::Start)),
            None
        );
        assert_eq!(
            stroke.drag(touch(1, 10.0, 10.0, false, StrokePhase::End)),
            None
        );
        assert_eq!(swipe_direction(10.1, 0.0), Some(Direction::Right));
        assert_eq!(swipe_direction(20.0, 20.0), Some(Direction::Down));
        assert_eq!(swipe_direction(-15.0, -15.0), Some(Direction::Up));
        assert_eq!(swipe_direction(20.0, -20.0), Some(Direction::Up));
        assert_eq!(swipe_direction(-20.0, 20.0), Some(Direction::Down));
        assert_eq!(swipe_direction(-30.0, 0.0), Some(Direction::Left));
        assert_eq!(swipe_direction(0.0, 30.0), Some(Direction::Down));
        assert_eq!(swipe_direction(0.0, -30.0), Some(Direction::Up));
    }

    #[test]
    fn second_finger_does_not_cancel_and_the_last_lift_measures_from_the_first_start() {
        let mut stroke = Stroke::default();
        stroke.drag(touch(1, 0.0, 0.0, true, StrokePhase::Start));
        stroke.drag(touch(2, 5.0, 0.0, false, StrokePhase::Start));
        assert_eq!(
            stroke.drag(touch(1, 30.0, 0.0, false, StrokePhase::End)),
            None
        );
        assert_eq!(
            stroke.drag(touch(2, 0.0, 40.0, false, StrokePhase::End)),
            Some(Direction::Down)
        );
    }

    #[test]
    fn canceled_last_finger_does_not_move() {
        let mut stroke = Stroke::default();
        stroke.drag(touch(1, 0.0, 0.0, true, StrokePhase::Start));
        assert_eq!(
            stroke.drag(touch(1, 40.0, 0.0, true, StrokePhase::Cancel)),
            None
        );
        assert_eq!(
            stroke.drag(touch(1, 40.0, 0.0, true, StrokePhase::End)),
            None
        );
    }
}
