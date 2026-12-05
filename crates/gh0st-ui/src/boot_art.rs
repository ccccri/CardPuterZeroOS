//! The boot screen's pictures: "M5Stack | Gh0st OS" in white on black,
//! which the firmware shows and `gh0st boot` draws again, and the way out,
//! which the shell plays over its first frame. There the mark moves to the
//! middle, fills in the accent, and its four diamonds fly apart as a window
//! onto that frame grows (docs/panel-driver.md, Boot).

use crate::canvas::Canvas;
use crate::color::mix;
use crate::theme::{BOOT_WHITE, PANEL_OFF};
use crate::{Color, Rect};

/// How long the way out takes.
pub const OUT_MS: u64 = 600;
/// The clock `reveal`'s steps are written on, played in `OUT_MS`.
const STEPS_MS: u64 = 860;

/// The words and the rule between them: a grey picture of the panel's size,
/// white on black, set in Inter (SIL OFL, as the other faces).
const WORDS: &[u8] = include_bytes!("../../../assets/boot/words.png");
const WORDS_W: i32 = 320;
const WORDS_H: i32 = 170;

/// Where the mark sits in the still picture, and its size there. Sizes are
/// of the 24 unit square the mark is drawn in (assets/icons).
const MARK_X: f32 = 180.778;
const MARK_Y: f32 = 85.0;
const MARK_SIZE: f32 = 25.0;
/// The mark's size in the middle of the screen. There, its four diamonds are
/// where the way out opens from.
const MARK_BIG: f32 = 96.0;
/// The four diamonds' centres from the mark's middle, in its units.
const PLACES: [(f32, f32); 4] = [(0.0, -6.0), (6.0, 0.0), (0.0, 6.0), (-6.0, 0.0)];
/// A diamond's half width, and half the width of the mark's line, in units.
const HALF: f32 = 3.0;
const HALF_LINE: f32 = 1.0;
/// The window's half width once open: past every corner of the panel.
const OPEN_REACH: f32 = 260.0;

/// The words, one byte a pixel. Empty if the picture will not read, which
/// leaves the mark alone on the screen.
pub struct Art {
    words: Vec<u8>,
}

impl Art {
    pub fn load() -> Art {
        Art {
            words: decode(WORDS).unwrap_or_default(),
        }
    }
}

fn decode(png: &[u8]) -> Option<Vec<u8>> {
    let mut reader = png::Decoder::new(png).read_info().ok()?;
    let mut buf = vec![0; reader.output_buffer_size()];
    let info = reader.next_frame(&mut buf).ok()?;
    let right = info.color_type == png::ColorType::Grayscale
        && info.bit_depth == png::BitDepth::Eight
        && (info.width, info.height) == (WORDS_W as u32, WORDS_H as u32);
    buf.truncate(info.buffer_size());
    right.then_some(buf)
}

/// The words at `level` of 255, over what is there.
fn words(c: &mut Canvas, art: &Art, level: u32) {
    if art.words.is_empty() || level == 0 {
        return;
    }
    // Centred on a screen of another size.
    let (ox, oy) = offset(c);
    for y in 0..WORDS_H {
        for x in 0..WORDS_W {
            let v = art.words[(y * WORDS_W + x) as usize] as u32;
            if v > 0 {
                let a = (v * level / 255) as u8;
                c.set(x + ox, y + oy, mix(PANEL_OFF, BOOT_WHITE, a));
            }
        }
    }
}

/// One diamond of half width `r`: its outline `half` either side of the edge,
/// its inside filled `inside` of 1, blended at `alpha` of 255.
#[allow(clippy::too_many_arguments)]
fn diamond(
    c: &mut Canvas,
    (cx, cy): (f32, f32),
    r: f32,
    half: f32,
    inside: f32,
    color: Color,
    alpha: u32,
) {
    let reach = r + half + 2.0;
    let area = Rect::new(
        (cx - reach).floor() as i32,
        (cy - reach).floor() as i32,
        (2.0 * reach) as i32 + 2,
        (2.0 * reach) as i32 + 2,
    )
    .intersect(&c.bounds());
    for y in area.y..area.bottom() {
        for x in area.x..area.right() {
            // By symmetry, one quarter: the edge from (r, 0) to (0, r).
            let px = (x as f32 + 0.5 - cx).abs();
            let py = (y as f32 + 0.5 - cy).abs();
            let within = (0.5 + (r - px - py) * std::f32::consts::FRAC_1_SQRT_2).clamp(0.0, 1.0);
            let mut cover = within * inside;
            if half > 0.0 {
                // The nearest point of that edge: its ends round the corners.
                let t = ((px - py + r) / (2.0 * r)).clamp(0.0, 1.0);
                let away = (px - r * t).hypot(py - r * (1.0 - t));
                cover = cover.max((half + 0.5 - away).clamp(0.0, 1.0));
            }
            let a = (cover * alpha as f32) as u8;
            if a > 0 {
                c.blend_px(x, y, color, a);
            }
        }
    }
}

/// The mark, or on its way to four filled diamonds. `fill` of 1 has no
/// line left; `open` of 1 has flown apart and gone.
fn mark(c: &mut Canvas, at: (f32, f32), size: f32, color: Color, fill: f32, open: f32) {
    let k = size / 24.0;
    let alpha = ((1.0 - open) * 255.0) as u32;
    let spread = 1.0 + open * 7.0;
    for (dx, dy) in PLACES {
        let centre = (at.0 + dx * k * spread, at.1 + dy * k * spread);
        let r = HALF * k * (1.0 + open);
        diamond(
            c,
            centre,
            r,
            HALF_LINE * k * (1.0 - fill),
            fill,
            color,
            alpha,
        );
    }
}

/// The picture's corner on `c`.
fn offset(c: &Canvas) -> (i32, i32) {
    ((c.width() - WORDS_W) / 2, (c.height() - WORDS_H) / 2)
}

/// Where the mark rests on `c`.
fn rest_at(c: &Canvas) -> (f32, f32) {
    let (ox, oy) = offset(c);
    (MARK_X + ox as f32, MARK_Y + oy as f32)
}

/// The still picture: what the firmware shows.
pub fn still(c: &mut Canvas, art: &Art) {
    c.fill(c.bounds(), PANEL_OFF);
    words(c, art, 255);
    let at = rest_at(c);
    mark(c, at, MARK_SIZE, BOOT_WHITE, 0.0, 0.0);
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

/// The way out, `t` milliseconds into it: the words leave, the mark moves
/// to the middle, takes the accent and fills, then its diamonds fly apart as
/// a window onto `next` grows. At `OUT_MS`, `c` is `next`. Both are the same
/// size.
pub fn reveal(c: &mut Canvas, art: &Art, next: &Canvas, accent: Color, t: u64) {
    if t >= OUT_MS {
        for y in 0..c.height() {
            c.copy_span_from(next, y, 0, c.width());
        }
        return;
    }
    let t = t * STEPS_MS / OUT_MS;
    let part = |from: u64, long: u64| t.saturating_sub(from) as f32 / long as f32;
    let gone = ease_out(part(0, 165));
    let moved = ease_in_out(part(60, 270));
    let fill = ease_out(part(250, 125));
    let open = ease_in_out(part(455, STEPS_MS - 455));
    c.fill(c.bounds(), PANEL_OFF);
    let left = ((1.0 - gone) * 255.0) as u8;
    words(c, art, left as u32);
    let (mx, my) = (c.width() as f32 / 2.0, c.height() as f32 / 2.0);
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
    let from = rest_at(c);
    let at = (
        from.0 + (mx - from.0) * moved,
        from.1 + (my - from.1) * moved,
    );
    let size = MARK_SIZE + (MARK_BIG - MARK_SIZE) * moved;
    let color = mix(BOOT_WHITE, accent, (moved * 255.0) as u8);
    mark(c, at, size, color, fill, open);
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::theme::MINT;

    /// The diamonds' middles once the mark is in the middle and filled.
    const MIDDLES: [(i32, i32); 4] = [(160, 61), (184, 85), (160, 109), (136, 85)];

    fn lit(c: &Canvas, r: Rect) -> bool {
        (r.y..r.bottom()).any(|y| (r.x..r.right()).any(|x| c.get(x, y) != PANEL_OFF))
    }

    #[test]
    fn the_words_read_and_the_mark_is_hollow() {
        let art = Art::load();
        assert_eq!(art.words.len(), 320 * 170);
        let mut c = Canvas::new(320, 170);
        still(&mut c, &art);
        assert_eq!(c.get(0, 0), PANEL_OFF);
        assert!(lit(&c, Rect::new(30, 70, 110, 30)), "M5Stack");
        assert!(lit(&c, Rect::new(195, 70, 95, 30)), "Gh0st OS");
        assert!(!lit(&c, Rect::new(0, 120, 320, 50)), "below");
        // The mark's top diamond: a lit edge round an unlit middle.
        let (x, y) = (180, 78);
        assert_eq!(c.get(x, y), PANEL_OFF, "hollow");
        assert!(lit(&c, Rect::new(x - 4, y - 4, 9, 9)));
    }

    #[test]
    fn the_way_out_starts_on_the_picture_and_ends_on_the_next_screen() {
        let art = Art::load();
        let mut next = Canvas::new(320, 170);
        next.fill(next.bounds(), 0x1234);
        let mut c = Canvas::new(320, 170);
        reveal(&mut c, &art, &next, MINT.accent, 0);
        let mut before = Canvas::new(320, 170);
        still(&mut before, &art);
        assert!(c.pixels() == before.pixels());
        // Before the window opens: four filled diamonds in the accent.
        reveal(&mut c, &art, &next, MINT.accent, 307);
        for (x, y) in MIDDLES {
            assert_eq!(c.get(x, y), MINT.accent, "{x},{y}");
        }
        assert_eq!(c.get(60, 85), PANEL_OFF, "the words left");
        reveal(&mut c, &art, &next, MINT.accent, 489);
        assert_eq!(c.get(160, 85), 0x1234);
        assert_eq!(c.get(0, 0), PANEL_OFF);
        reveal(&mut c, &art, &next, MINT.accent, OUT_MS);
        assert!(c.pixels() == next.pixels());
    }
}
