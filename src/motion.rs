//! Timings from docs/architecture.md. Bevy-free so tests need no display.

use crate::logic::Sprite;

pub const SLIDE_MS: f32 = 100.0;
pub const APPEAR_DELAY_MS: f32 = 100.0;
pub const APPEAR_MS: f32 = 200.0;
pub const POP_DELAY_MS: f32 = 100.0;
pub const POP_HALF_MS: f32 = 100.0;
pub const SCORE_MS: f32 = 600.0;
pub const OVERLAY_DELAY_MS: f32 = 1200.0;
pub const OVERLAY_FADE_MS: f32 = 800.0;

/// Board pad 15 plus the 106px cell and 15px gap already used by the grid.
pub fn cell_px(cell: f32) -> f32 {
    15.0 + cell * 121.0
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Frame {
    pub left: f32,
    pub top: f32,
    pub scale: f32,
    pub alpha: f32,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ScoreFly {
    pub top: f32,
    pub alpha: f32,
}

pub fn score_delta(seen: u32, score: u32) -> Option<u32> {
    if score > seen {
        Some(score - seen)
    } else {
        None
    }
}

pub fn present(sprite: Sprite, t_ms: f32) -> Frame {
    match sprite {
        Sprite::Slide { from, to, .. } => {
            let u = ease_in_out((t_ms / SLIDE_MS).clamp(0.0, 1.0));
            let x = from.x as f32 + (to.x as f32 - from.x as f32) * u;
            let y = from.y as f32 + (to.y as f32 - from.y as f32) * u;
            Frame {
                left: cell_px(x),
                top: cell_px(y),
                scale: 1.0,
                alpha: 1.0,
            }
        }
        Sprite::Appear { at, .. } => {
            let (scale, alpha) = appear(t_ms);
            Frame {
                left: cell_px(at.x as f32),
                top: cell_px(at.y as f32),
                scale,
                alpha,
            }
        }
        Sprite::Pop { at, .. } => Frame {
            left: cell_px(at.x as f32),
            top: cell_px(at.y as f32),
            scale: pop_scale(t_ms),
            alpha: 1.0,
        },
    }
}

pub fn present_score(t_ms: f32) -> ScoreFly {
    let e = ease_in((t_ms / SCORE_MS).clamp(0.0, 1.0));
    ScoreFly {
        top: 25.0 - 75.0 * e,
        alpha: 1.0 - e,
    }
}

pub fn present_overlay(t_ms: f32) -> f32 {
    if t_ms <= OVERLAY_DELAY_MS {
        return 0.0;
    }
    ease(((t_ms - OVERLAY_DELAY_MS) / OVERLAY_FADE_MS).clamp(0.0, 1.0))
}

fn appear(t_ms: f32) -> (f32, f32) {
    if t_ms <= APPEAR_DELAY_MS {
        return (0.0, 0.0);
    }
    let e = ease(((t_ms - APPEAR_DELAY_MS) / APPEAR_MS).clamp(0.0, 1.0));
    (e, e)
}

fn pop_scale(t_ms: f32) -> f32 {
    if t_ms <= POP_DELAY_MS {
        return 0.0;
    }
    let t = t_ms - POP_DELAY_MS;
    if t <= POP_HALF_MS {
        return 1.2 * ease((t / POP_HALF_MS).clamp(0.0, 1.0));
    }
    let e = ease(((t - POP_HALF_MS) / POP_HALF_MS).clamp(0.0, 1.0));
    1.2 + (1.0 - 1.2) * e
}

pub fn ease_in_out(t: f32) -> f32 {
    unit_bezier(t, 0.42, 0.0, 0.58, 1.0)
}

pub fn ease(t: f32) -> f32 {
    unit_bezier(t, 0.25, 0.1, 0.25, 1.0)
}

pub fn ease_in(t: f32) -> f32 {
    unit_bezier(t, 0.42, 0.0, 1.0, 1.0)
}

fn cubic(t: f32, a: f32, b: f32) -> f32 {
    let c = 3.0 * a;
    let d = 3.0 * (b - a) - c;
    let e = 1.0 - c - d;
    ((e * t + d) * t + c) * t
}

fn cubic_deriv(t: f32, a: f32, b: f32) -> f32 {
    let c = 3.0 * a;
    let d = 3.0 * (b - a) - c;
    let e = 1.0 - c - d;
    (3.0 * e * t + 2.0 * d) * t + c
}

fn unit_bezier(x: f32, x1: f32, y1: f32, x2: f32, y2: f32) -> f32 {
    if x <= 0.0 {
        return 0.0;
    }
    if x >= 1.0 {
        return 1.0;
    }
    let mut s = x;
    for _ in 0..8 {
        let dx = cubic_deriv(s, x1, x2);
        if dx.abs() < 1e-6 {
            break;
        }
        let next = (s - (cubic(s, x1, x2) - x) / dx).clamp(0.0, 1.0);
        if (next - s).abs() < 1e-6 {
            s = next;
            break;
        }
        s = next;
    }
    if (cubic(s, x1, x2) - x).abs() > 1e-3 {
        let mut lo = 0.0;
        let mut hi = 1.0;
        for _ in 0..20 {
            let mid = (lo + hi) * 0.5;
            if cubic(mid, x1, x2) < x {
                lo = mid;
            } else {
                hi = mid;
            }
        }
        s = (lo + hi) * 0.5;
    }
    cubic(s, y1, y2)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::logic::Pos;

    fn near(a: f32, b: f32) {
        assert!((a - b).abs() < 1e-3, "{a} != {b}");
    }

    #[test]
    fn easing_endpoints_and_shape() {
        near(ease_in_out(0.0), 0.0);
        near(ease_in_out(1.0), 1.0);
        near(ease_in_out(0.5), 0.5);
        assert!(ease_in_out(0.25) < 0.25);
        assert!(ease(0.5) > 0.5);
        assert!(ease_in(0.5) < 0.5);
    }

    #[test]
    fn slide_is_100ms_ease_in_out_from_previous_cell() {
        let sprite = Sprite::Slide {
            value: 2,
            from: Pos { x: 3, y: 0 },
            to: Pos { x: 0, y: 0 },
        };
        let start = present(sprite, 0.0);
        let mid = present(sprite, 50.0);
        let early = present(sprite, 25.0);
        let end = present(sprite, 100.0);
        near(start.left, cell_px(3.0));
        near(end.left, cell_px(0.0));
        near(mid.left, cell_px(1.5));
        let linear = cell_px(3.0 + (0.0 - 3.0) * 0.25);
        assert!(early.left > linear);
        near(start.scale, 1.0);
        near(start.alpha, 1.0);
    }

    #[test]
    fn appear_hides_100ms_then_scales_and_fades_200ms() {
        let sprite = Sprite::Appear {
            value: 2,
            at: Pos { x: 1, y: 2 },
        };
        let hidden = present(sprite, 50.0);
        let still = present(sprite, 100.0);
        let mid = present(sprite, 200.0);
        let done = present(sprite, 300.0);
        near(hidden.scale, 0.0);
        near(hidden.alpha, 0.0);
        near(still.scale, 0.0);
        near(mid.scale, ease(0.5));
        near(mid.alpha, ease(0.5));
        assert!((mid.scale - 0.5).abs() > 0.05);
        near(done.scale, 1.0);
        near(done.alpha, 1.0);
        near(done.left, cell_px(1.0));
        near(done.top, cell_px(2.0));
    }

    #[test]
    fn pop_is_two_eased_halves_and_does_not_fade() {
        let sprite = Sprite::Pop {
            value: 4,
            at: Pos { x: 0, y: 1 },
        };
        for t in [0.0, 50.0, 100.0, 150.0, 200.0, 250.0, 300.0] {
            near(present(sprite, t).alpha, 1.0);
        }
        near(present(sprite, 100.0).scale, 0.0);
        near(present(sprite, 150.0).scale, 1.2 * ease(0.5));
        near(present(sprite, 200.0).scale, 1.2);
        near(present(sprite, 250.0).scale, 1.2 + (1.0 - 1.2) * ease(0.5));
        near(present(sprite, 300.0).scale, 1.0);
    }

    #[test]
    fn score_fly_and_overlay_fade() {
        assert_eq!(score_delta(0, 0), None);
        assert_eq!(score_delta(0, 4), Some(4));
        assert_eq!(score_delta(10, 4), None);
        assert_eq!(score_delta(8, 8), None);
        let start = present_score(0.0);
        let mid = present_score(300.0);
        let end = present_score(600.0);
        near(start.top, 25.0);
        near(start.alpha, 1.0);
        near(end.top, -50.0);
        near(end.alpha, 0.0);
        assert!(mid.top > -12.5 && mid.top < 25.0);
        near(present_overlay(0.0), 0.0);
        near(present_overlay(1200.0), 0.0);
        near(present_overlay(1600.0), ease(0.5));
        assert!((present_overlay(1600.0) - 0.5).abs() > 0.05);
        near(present_overlay(2000.0), 1.0);
    }
}
