//! [fork] New file. The boot animation's pictures: four diamonds in the
//! accent, one lit and the others fading behind it, and the way out, where
//! they fly apart and a diamond shaped window opens onto the first screen.

use crate::canvas::Canvas;
use crate::color::mix;
use crate::theme::PANEL_OFF;
use crate::{Color, Rect};

/// How long one diamond stays the lit one. The picture changes only then.
pub const STEP_MS: u64 = 450;
/// The least the animation shows: one turn.
pub const MIN_MS: u64 = 4 * STEP_MS;
/// How long the way out takes.
pub const OUT_MS: u64 = 720;

/// How lit a diamond is, of 255, by how many steps ago it was the lit one.
const SHADES: [u32; 4] = [255, 168, 107, 56];
/// Centres from the screen's middle: top, right, bottom, left.
const HOMES: [(f32, f32); 4] = [(0.0, -24.0), (24.0, 0.0), (0.0, 24.0), (-24.0, 0.0)];
/// Half a diamond's width.
const SIZE: f32 = 12.0;
/// The window's half width once open: past every corner of the panel.
const OPEN_REACH: f32 = 260.0;

/// The shade of diamond `i` while step `step` shows.
fn shade(i: usize, step: u32) -> u32 {
    SHADES[((step % 4) as usize + 4 - i) % 4]
}

/// Blends a diamond over `c`, edges smoothed, at `alpha` of 255.
fn diamond(c: &mut Canvas, cx: f32, cy: f32, size: f32, color: Color, alpha: u32) {
    let area = Rect::new(
        (cx - size - 1.0).floor() as i32,
        (cy - size - 1.0).floor() as i32,
        (2.0 * size) as i32 + 4,
        (2.0 * size) as i32 + 4,
    )
    .intersect(&c.bounds());
    for y in area.y..area.bottom() {
        for x in area.x..area.right() {
            let d = (x as f32 + 0.5 - cx).abs() + (y as f32 + 0.5 - cy).abs() - size;
            // Distance to the slanted edge, a pixel wide.
            let cover = (0.5 - d * std::f32::consts::FRAC_1_SQRT_2).clamp(0.0, 1.0);
            let a = (cover * alpha as f32) as u8;
            if a > 0 {
                c.blend_px(x, y, color, a);
            }
        }
    }
}

fn middle(c: &Canvas) -> (f32, f32) {
    (c.width() as f32 / 2.0, c.height() as f32 / 2.0)
}

/// One step of the loop, over black.
pub fn frame(c: &mut Canvas, accent: Color, step: u32) {
    c.fill(c.bounds(), PANEL_OFF);
    let (mx, my) = middle(c);
    for (i, (dx, dy)) in HOMES.iter().enumerate() {
        let color = mix(PANEL_OFF, accent, shade(i, step) as u8);
        diamond(c, mx + dx, my + dy, SIZE, color, 255);
    }
}

fn ease_out(v: f32) -> f32 {
    1.0 - (1.0 - v.clamp(0.0, 1.0)).powi(3)
}

fn ease_in_out(v: f32) -> f32 {
    let v = v.clamp(0.0, 1.0);
    if v < 0.5 {
        4.0 * v * v * v
    } else {
        1.0 - (-2.0 * v + 2.0).powi(3) / 2.0
    }
}

/// The way out, `t` milliseconds into it, from the loop's step `step`: the
/// four light up together, then fly apart and fade while a diamond shaped
/// window onto `next` grows from the middle. At `OUT_MS`, `c` is `next`.
/// `c` and `next` are the same size.
pub fn reveal(c: &mut Canvas, next: &Canvas, accent: Color, step: u32, t: u64) {
    if t >= OUT_MS {
        for y in 0..c.height() {
            c.copy_span_from(next, y, 0, c.width());
        }
        return;
    }
    let lit = ease_out(t as f32 / 180.0);
    let open = ease_in_out(t.saturating_sub(180) as f32 / (OUT_MS - 180) as f32);
    c.fill(c.bounds(), PANEL_OFF);
    let (mx, my) = middle(c);
    let reach = open * OPEN_REACH;
    for y in 0..c.height() {
        let half = (reach - (y as f32 + 0.5 - my).abs()) as i32;
        if half <= 0 {
            continue;
        }
        let x = (mx as i32 - half).max(0);
        let right = (mx as i32 + half).min(c.width());
        c.copy_span_from(next, y, x, right - x);
    }
    let alpha = ((1.0 - open) * 255.0) as u32;
    let spread = 1.0 + open * 7.0;
    for (i, (dx, dy)) in HOMES.iter().enumerate() {
        let from = shade(i, step) as f32;
        let level = from + (255.0 - from) * lit;
        let color = mix(PANEL_OFF, accent, level as u8);
        let size = SIZE * (1.0 + open);
        diamond(c, mx + dx * spread, my + dy * spread, size, color, alpha);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::theme::MINT;

    fn screen() -> Canvas {
        Canvas::new(320, 170)
    }

    /// The middle of each diamond, as `HOMES` places them.
    const MIDDLES: [(i32, i32); 4] = [(160, 61), (184, 85), (160, 109), (136, 85)];

    #[test]
    fn one_diamond_is_lit_and_it_goes_round() {
        for step in 0..8 {
            let mut c = screen();
            frame(&mut c, MINT.accent, step);
            for (i, &(x, y)) in MIDDLES.iter().enumerate() {
                let lit = c.get(x, y) == MINT.accent;
                assert_eq!(lit, i == (step % 4) as usize, "step {step}, diamond {i}");
                assert_ne!(c.get(x, y), PANEL_OFF);
            }
            assert_eq!(c.get(0, 0), PANEL_OFF);
        }
    }

    #[test]
    fn the_way_out_ends_on_the_next_screen() {
        let mut next = screen();
        next.fill(next.bounds(), 0x1234);
        let mut c = screen();
        // At its start it is the loop's picture: nothing of `next` yet.
        reveal(&mut c, &next, MINT.accent, 2, 0);
        let mut loop_frame = screen();
        frame(&mut loop_frame, MINT.accent, 2);
        assert!(c.pixels() == loop_frame.pixels());
        // Half way, the window is open in the middle, not in the corners.
        reveal(&mut c, &next, MINT.accent, 2, OUT_MS / 2 + 90);
        assert_eq!(c.get(160, 85), 0x1234);
        assert_eq!(c.get(0, 0), PANEL_OFF);
        reveal(&mut c, &next, MINT.accent, 2, OUT_MS);
        assert!(c.pixels() == next.pixels());
    }

    #[test]
    fn a_small_screen_is_not_drawn_outside() {
        let next = Canvas::new(40, 20);
        let mut c = Canvas::new(40, 20);
        for t in (0..=OUT_MS).step_by(60) {
            reveal(&mut c, &next, MINT.accent, 1, t);
        }
        frame(&mut c, MINT.accent, 3);
    }
}
