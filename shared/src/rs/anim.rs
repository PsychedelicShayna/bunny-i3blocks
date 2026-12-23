//! # `anim` — cute braille creatures for the goom memory frontend
//!
//! This module turns a single **urgency** scalar (`0.0` calm … `1.0` screaming)
//! into a tiny animated braille creature plus a kaomoji "mood", suitable for one
//! i3blocks line. It exists so the memory block can *feel* like memory pressure
//! instead of just printing a number.
//!
//! ## Why braille, and the one hard constraint
//! A status bar gives us **one text row**. Braille (U+2800..U+28FF) is the cheat:
//! each glyph packs a **2-wide × 4-tall** grid of dots, so within that single row
//! we get 4 rows of *vertical* resolution — and height is the scarce, precious
//! axis here. We pay for it on the horizontal axis (2 dots per character cell).
//!
//! ## Seam-free packing
//! Naively drawing per-cell creates visible seams where sprites cross a cell
//! boundary. Instead we keep ONE global dot buffer (`Canvas`: `w` dots wide × 4
//! tall) and only pack it into glyphs at the very end — slicing the buffer into
//! 2-dot-wide columns. A sprite at x=3 lights buffer dots 3..; whether that lands
//! mid-cell is irrelevant, because packing happens globally. Same trick as the
//! braille chart.
//!
//! ## The braille bit layout (the fiddly part)
//! Within one cell, the 8 dots map to specific bits of the low byte added to
//! U+2800. The layout is *column-major-ish* and not what you'd guess:
//! ```text
//!   (col0,row0)=0x01   (col1,row0)=0x08
//!   (col0,row1)=0x02   (col1,row1)=0x10
//!   (col0,row2)=0x04   (col1,row2)=0x20
//!   (col0,row3)=0x40   (col1,row3)=0x80
//! ```
//! `BITS[row][col]` below encodes exactly that table so the rest of the code can
//! think in plain (x, y) and forget the magic.
//!
//! ## Animations are pluggable on purpose
//! An `Animation` is just: given `(urgency, tick)`, hand back a `Frame`. Add your
//! own by writing one struct with one method. The three here (`Moon`, `Bunny`,
//! `Kitten`) are starters — the seam you slot new creatures into (pac-chase, etc.).

use crate::colors::{self, Color, GradientStep};

/// Vertical dot-resolution of one braille row. Fixed by Unicode, not by choice.
pub const ROWS: usize = 4;

/// A rendered moment: the caller decides whether this becomes an i3blocks `Block`
/// (background + full_text) or ANSI truecolor in a terminal preview.
#[derive(Clone, Debug)]
pub struct Frame {
    /// The braille creature itself.
    pub sprite: String,
    /// Kaomoji mood riding alongside the sprite (she loves the faces).
    pub face: String,
    /// Trailing word/sound ("nyaa~", "SHAYNAAAA", a drifting flower).
    pub label: String,
    /// Foreground colour for sprite + face.
    pub fg: Color,
    /// Background — calm stays on the bar's BG; alarm tints + pulses to clash.
    pub bg: Color,
}

/// The escalation ladder, derived from urgency. `Resolved` is *not* here because
/// it's an event (the daemon says "we're okay now"), not a pressure level — it's a
/// separate method on `Animation`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Mood {
    Idle,
    Notice,
    Concern,
    Alarm,
    Critical,
    Peak,
}

/// Map a 0..1 urgency onto the mood ladder. Thresholds are deliberately uneven:
/// the calm band is wide (most of life is fine) and the top bands are narrow and
/// loud (the last 10% is where the screaming earns its keep).
pub fn mood_for(urgency: f64) -> Mood {
    match urgency {
        u if u < 0.12 => Mood::Idle,
        u if u < 0.30 => Mood::Notice,
        u if u < 0.50 => Mood::Concern,
        u if u < 0.72 => Mood::Alarm,
        u if u < 0.90 => Mood::Critical,
        _ => Mood::Peak,
    }
}

// ───────────────────────────── the dot canvas ──────────────────────────────

/// A `w`-dots-wide × 4-tall monochrome dot buffer that packs into seam-free
/// braille. Draw with `set`, then `render` once.
pub struct Canvas {
    w: usize,
    dots: Vec<bool>,
}

impl Canvas {
    pub fn new(w: usize) -> Self {
        Self {
            w,
            dots: vec![false; w * ROWS],
        }
    }

    pub fn clear(&mut self) {
        for d in &mut self.dots {
            *d = false;
        }
    }

    /// Light a dot. Out-of-bounds writes are silently ignored so sprites can run
    /// off the edges without bounds math at every call site.
    pub fn set(&mut self, x: i32, y: i32) {
        if x < 0 || y < 0 {
            return;
        }
        let (x, y) = (x as usize, y as usize);
        if x < self.w && y < ROWS {
            self.dots[y * self.w + x] = true;
        }
    }

    fn at(&self, x: usize, y: usize) -> bool {
        self.dots[y * self.w + x]
    }

    /// Pack the whole buffer into braille glyphs, slicing into 2-dot columns.
    pub fn render(&self) -> String {
        // BITS[row][col] -> bit to OR into the cell pattern. See module docs.
        const BITS: [[u32; 2]; ROWS] = [
            [0x01, 0x08],
            [0x02, 0x10],
            [0x04, 0x20],
            [0x40, 0x80],
        ];
        let cells = self.w.div_ceil(2);
        let mut out = String::with_capacity(cells * 3);
        for c in 0..cells {
            let mut pat: u32 = 0;
            for col in 0..2 {
                let x = c * 2 + col;
                if x >= self.w {
                    continue;
                }
                for (y, row) in BITS.iter().enumerate() {
                    if self.at(x, y) {
                        pat |= row[col];
                    }
                }
            }
            out.push(char::from_u32(0x2800 + pat).unwrap_or('⠀'));
        }
        out
    }
}

// ───────────────────────────── colour helpers ──────────────────────────────

/// Linear blend between two colours, `t` in 0..1.
pub fn lerp_color(a: Color, b: Color, t: f64) -> Color {
    let t = t.clamp(0.0, 1.0);
    let mix = |x: u8, y: u8| (x as f64 + (y as f64 - x as f64) * t).round() as u8;
    Color {
        r: mix(a.r, b.r),
        g: mix(a.g, b.g),
        b: mix(a.b, b.b),
    }
}

/// Smoothstep — eases the 0..1 ramp so colour shifts feel organic, not linear.
fn smoothstep(t: f64) -> f64 {
    let t = t.clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

/// Foreground colour for a given urgency: aqua → green → yellow → orange → red,
/// reusing the existing gruvbox gradient machinery from `colors`.
fn fg_for(urgency: f64) -> Color {
    let steps = [
        GradientStep { color: colors::AQUA, thresh: 0.0 },
        GradientStep { color: colors::GREEN, thresh: 0.18 },
        GradientStep { color: colors::YELLOW, thresh: 0.45 },
        GradientStep { color: colors::ORANGE, thresh: 0.70 },
        GradientStep { color: colors::RED, thresh: 1.0 },
    ];
    colors::map_to_color(urgency, &steps)
}

/// Background colour: invisible (bar BG) when calm, then — past ~0.45 — it tints
/// toward a clashing deep magenta and **pulses**, faster and deeper as urgency
/// climbs. This is the "HEY SHAYNA HI LOOK AT ME" the memory widget needs.
fn bg_for(urgency: f64, tick: u64) -> Color {
    let base = colors::BG;
    if urgency < 0.45 {
        return base;
    }
    let into = smoothstep((urgency - 0.45) / 0.55); // 0..1 across alarm..peak
    let alarm = Color { r: 96, g: 0, b: 44 }; // clashes hard with gruvbox BG on purpose
    let speed = 1.0 + urgency * 6.0; // pulse accelerates toward peak
    let phase = ((tick as f64) * speed * 0.5).sin() * 0.5 + 0.5; // 0..1
    let strength = into * (0.45 + 0.55 * phase);
    lerp_color(base, alarm, strength)
}

// ─────────────────────────────── the trait ─────────────────────────────────

/// Anything that can be a goom mood-creature. Implement two methods, get an
/// animation. `tick` is a monotonic frame counter from the caller (the render
/// loop), so animations stay pure/deterministic and easy to preview.
pub trait Animation {
    fn name(&self) -> &str;
    /// The escalating state, driven by live urgency.
    fn render(&self, urgency: f64, tick: u64) -> Frame;
    /// The exhale: danger passed. The daemon sends this; urgency is irrelevant.
    fn resolved(&self, tick: u64) -> Frame;
}

// ─────────────────────────────── 🌙 the moon ────────────────────────────────

/// Starter #1: a crescent moon that bleeds from pale starlight to deep red as
/// pressure rises (her "the moon went *reeeeed*"), wobbling and twinkling. The
/// simplest creature — a good first thing to watch. On-brand for a moon-coded girl.
pub struct Moon;

impl Moon {
    const PALE: Color = Color { r: 235, g: 219, b: 178 }; // gruvbox FG, soft starlight
}

impl Animation for Moon {
    fn name(&self) -> &str {
        "moon"
    }

    fn render(&self, urgency: f64, tick: u64) -> Frame {
        let mut cv = Canvas::new(11);
        // Wobble only once it's worried, so calm = perfectly still and serene.
        let wob = if urgency > 0.55 {
            ((tick as f64 * 0.8).sin() * 1.5).round() as i32
        } else {
            0
        };
        let ox = 2 + wob;
        // Crescent: a "C" opening to the right.
        cv.set(ox + 1, 0);
        cv.set(ox + 2, 0);
        cv.set(ox, 1);
        cv.set(ox, 2);
        cv.set(ox + 1, 3);
        cv.set(ox + 2, 3);
        // A little twinkling star to the side.
        if (tick / 2) % 2 == 0 {
            cv.set(ox + 6, 0);
        } else {
            cv.set(ox + 7, 2);
        }

        let moon_col = lerp_color(Self::PALE, colors::RED, smoothstep(urgency));
        let mood = mood_for(urgency);
        let (face, label) = match mood {
            Mood::Idle => ("☾", " zzz~ 🌙".to_string()),
            Mood::Notice => ("☾", " ..?".to_string()),
            Mood::Concern => ("☾", " hmm..".to_string()),
            Mood::Alarm => ("☾", " uh oh".to_string()),
            Mood::Critical => ("☾", " !!".to_string()),
            Mood::Peak => ("☾", " REEEED".to_string()),
        };
        Frame {
            sprite: cv.render(),
            face: face.to_string(),
            label,
            fg: moon_col,
            bg: bg_for(urgency, tick),
        }
    }

    fn resolved(&self, _tick: u64) -> Frame {
        let mut cv = Canvas::new(11);
        cv.set(3, 0);
        cv.set(4, 0);
        cv.set(2, 1);
        cv.set(2, 2);
        cv.set(3, 3);
        cv.set(4, 3);
        Frame {
            sprite: cv.render(),
            face: "☾".to_string(),
            label: " ok.. ♡".to_string(),
            fg: Self::PALE,
            bg: colors::BG,
        }
    }
}

// ─────────────────────────────── 🐈 the kitten ──────────────────────────────

/// Starter #2 (the headline): a braille kitten that sleeps when calm, perks up
/// when it notices, **paces** the track faster and faster as pressure climbs,
/// then frantically jitters and flails to get your attention at the peak — and
/// flops back down content with a flower when the danger passes. The kaomoji ears
/// (`=…=`) carry most of the cute; the sprite carries the *motion*.
pub struct Kitten;

impl Kitten {
    const TRACK: usize = 18; // dots wide
    const SPRITE_W: i32 = 7;

    /// Stamp the little cat silhouette at horizontal offset `ox`.
    /// `tail_up` = startled tail; `flick` = lazy tail wag phase.
    fn draw(cv: &mut Canvas, ox: i32, tail_up: bool, flick: bool) {
        // ears (two little peaks)
        cv.set(ox, 0);
        cv.set(ox + 5, 0);
        // head / back
        for dx in 1..5 {
            cv.set(ox + dx, 1);
        }
        // body
        for dx in 1..5 {
            cv.set(ox + dx, 2);
        }
        // legs
        for dx in 1..5 {
            cv.set(ox + dx, 3);
        }
        // tail
        if tail_up {
            cv.set(ox + 6, 0);
            cv.set(ox + 6, 1);
        } else {
            cv.set(ox + 6, if flick { 1 } else { 2 });
        }
    }
}

impl Animation for Kitten {
    fn name(&self) -> &str {
        "kitten"
    }

    fn render(&self, urgency: f64, tick: u64) -> Frame {
        let mood = mood_for(urgency);
        let mut cv = Canvas::new(Self::TRACK);

        // Pace speed scales with urgency: a slow stroll when calm, scurrying near
        // the top. The motion is a ping-pong across the free span of the track.
        let span = (Self::TRACK as i32 - Self::SPRITE_W).max(1);
        let t = (tick as f64 * (0.35 + urgency * 2.4)) as i64;
        let cyc = (2 * span as i64).max(1);
        let p = t.rem_euclid(cyc);
        let mut x = if p < span as i64 { p as i32 } else { (cyc - p) as i32 };

        // Frantic jitter + startled tail once it's really worried.
        let panicking = matches!(mood, Mood::Critical | Mood::Peak);
        if panicking && tick % 2 == 1 {
            x += 1;
        }
        let tail_up = matches!(mood, Mood::Alarm | Mood::Critical | Mood::Peak);
        let flick = (tick / 3) % 2 == 0;
        Self::draw(&mut cv, x, tail_up, flick);

        // Idle kitten occasionally lets a flower drift by.
        let flower_idle = matches!(mood, Mood::Idle) && (tick / 6) % 3 == 0;

        let face = match mood {
            Mood::Idle => "(=^･ω･^=)",
            Mood::Notice => "(=๑･ω･๑=)?",
            Mood::Concern => "(=•ᴥ•=);",
            Mood::Alarm => "(=ﾟｪﾟ=)!",
            Mood::Critical => "(=;ﾟｪﾟ=);;",
            Mood::Peak => "ヽ(=ﾟｪﾟ=)ﾉ",
        };
        let label = match mood {
            Mood::Idle => {
                if flower_idle {
                    " nyaa~ 🌸".to_string()
                } else {
                    " nyaa~".to_string()
                }
            }
            Mood::Notice => " hm?".to_string(),
            Mood::Concern => " mrrp..".to_string(),
            Mood::Alarm => " mew!".to_string(),
            Mood::Critical => " MEW!!".to_string(),
            Mood::Peak => " SHAYNAAAA".to_string(),
        };

        Frame {
            sprite: cv.render(),
            face: face.to_string(),
            label,
            fg: fg_for(urgency),
            bg: bg_for(urgency, tick),
        }
    }

    fn resolved(&self, tick: u64) -> Frame {
        // Flopped down in the middle, content, tail lazily wagging, flower.
        let mut cv = Canvas::new(Self::TRACK);
        Self::draw(&mut cv, 6, false, (tick / 3) % 2 == 0);
        Frame {
            sprite: cv.render(),
            face: "(=˘ω˘=)".to_string(),
            label: " safe~ 🌸".to_string(),
            fg: colors::AQUA,
            bg: colors::BG,
        }
    }
}

// ─────────────────────────────── 🐰 the bunny ───────────────────────────────

/// Starter #2.5 (the *real* headline, for a Moon Bnuuy): a braille bunny with two
/// tall ears that **hops** across the track — and a hop is a genuine use of the
/// vertical axis, the one we're rich in. Calm = sits sniffing with the occasional
/// idle hop; as pressure climbs it hops faster and more often; and because real
/// bunnies *thump their feet* when they sense danger, that's exactly what its
/// label does at the top. Sweep-eared leaping pose mid-hop, ears-up sitting pose
/// when grounded.
pub struct Bunny;

impl Bunny {
    const TRACK: usize = 18;
    const SPRITE_W: i32 = 6;

    /// Sitting, ears up — the grounded pose.
    fn draw_sit(cv: &mut Canvas, ox: i32) {
        // two tall ears
        cv.set(ox + 1, 0);
        cv.set(ox + 1, 1);
        cv.set(ox + 3, 0);
        cv.set(ox + 3, 1);
        // head / body
        for dx in 1..4 {
            cv.set(ox + dx, 2);
        }
        // feet
        for dx in 1..4 {
            cv.set(ox + dx, 3);
        }
        // tail puff
        cv.set(ox + 4, 3);
    }

    /// Airborne, ears swept back, body stretched and lifted off the ground.
    fn draw_hop(cv: &mut Canvas, ox: i32) {
        // swept-back ears + a hint of tail behind
        cv.set(ox, 0);
        cv.set(ox + 1, 0);
        cv.set(ox, 1);
        // stretched body riding one row higher (nothing on row 3 = in the air)
        for dx in 1..5 {
            cv.set(ox + dx, 1);
        }
        for dx in 2..5 {
            cv.set(ox + dx, 2);
        }
    }
}

impl Animation for Bunny {
    fn name(&self) -> &str {
        "bunny"
    }

    fn render(&self, urgency: f64, tick: u64) -> Frame {
        let mood = mood_for(urgency);
        let mut cv = Canvas::new(Self::TRACK);

        // Pace across the track; faster with urgency.
        let span = (Self::TRACK as i32 - Self::SPRITE_W).max(1);
        let t = (tick as f64 * (0.30 + urgency * 2.6)) as i64;
        let cyc = (2 * span as i64).max(1);
        let p = t.rem_euclid(cyc);
        let x = if p < span as i64 { p as i32 } else { (cyc - p) as i32 };

        // Hop cadence: rare little hops when calm, near-constant hopping at peak.
        let airborne = match mood {
            Mood::Idle => tick % 9 == 0,
            Mood::Notice => tick % 6 == 0,
            Mood::Concern => tick % 4 == 0,
            Mood::Alarm => tick % 3 == 0,
            Mood::Critical => tick % 2 == 0,
            Mood::Peak => tick % 2 == 0,
        };
        if airborne {
            Self::draw_hop(&mut cv, x);
        } else {
            Self::draw_sit(&mut cv, x);
        }

        let face = match mood {
            Mood::Idle => "( ˘ㅅ˘ )",
            Mood::Notice => "( •ㅅ• )?",
            Mood::Concern => "( ･ㅅ･；)",
            Mood::Alarm => "( •̀ㅅ•́ )!",
            Mood::Critical => "(꒪ㅅ꒪ )!!",
            Mood::Peak => "ヽ( ﾟㅅﾟ )ﾉ",
        };
        // Bunnies thump their hind feet to sound the alarm — so it does.
        let flower_idle = matches!(mood, Mood::Idle) && (tick / 6) % 3 == 0;
        let label = match mood {
            Mood::Idle => {
                if flower_idle {
                    " *sniff* 🌸".to_string()
                } else {
                    " *sniff*".to_string()
                }
            }
            Mood::Notice => " ?".to_string(),
            Mood::Concern => " *thump*".to_string(),
            Mood::Alarm => " *thump!*".to_string(),
            Mood::Critical => " THUMPTHUMP".to_string(),
            Mood::Peak => " SHAYNAAAA".to_string(),
        };

        Frame {
            sprite: cv.render(),
            face: face.to_string(),
            label,
            fg: fg_for(urgency),
            bg: bg_for(urgency, tick),
        }
    }

    fn resolved(&self, _tick: u64) -> Frame {
        // Sits back down in the middle, ears up, content, with a flower.
        let mut cv = Canvas::new(Self::TRACK);
        Self::draw_sit(&mut cv, 7);
        Frame {
            sprite: cv.render(),
            face: "( ˘ㅅ˘ )".to_string(),
            label: " safe~ 🌸".to_string(),
            fg: colors::AQUA,
            bg: colors::BG,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn empty_canvas_is_all_blank_braille() {
        let cv = Canvas::new(4);
        // 4 dots wide -> 2 cells, both U+2800 (blank braille).
        assert_eq!(cv.render(), "\u{2800}\u{2800}");
    }

    #[test]
    fn single_dot_top_left_is_0x01() {
        let mut cv = Canvas::new(2);
        cv.set(0, 0);
        assert_eq!(cv.render(), "\u{2801}");
    }

    #[test]
    fn bottom_right_of_cell_is_0x80() {
        let mut cv = Canvas::new(2);
        cv.set(1, 3);
        assert_eq!(cv.render(), "\u{2880}");
    }

    #[test]
    fn mood_ladder_is_monotonic() {
        assert_eq!(mood_for(0.0), Mood::Idle);
        assert_eq!(mood_for(0.2), Mood::Notice);
        assert_eq!(mood_for(0.4), Mood::Concern);
        assert_eq!(mood_for(0.6), Mood::Alarm);
        assert_eq!(mood_for(0.8), Mood::Critical);
        assert_eq!(mood_for(1.0), Mood::Peak);
    }

    #[test]
    fn animations_never_panic_across_the_whole_range() {
        let creatures: [&dyn Animation; 3] = [&Moon, &Bunny, &Kitten];
        for c in creatures {
            for step in 0..=100 {
                let u = step as f64 / 100.0;
                for tick in 0..8 {
                    let f = c.render(u, tick);
                    assert!(!f.sprite.is_empty());
                }
            }
            let _ = c.resolved(0);
        }
    }
}
