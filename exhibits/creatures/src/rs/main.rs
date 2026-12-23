//! Standalone terminal preview for the cute braille mood-creatures.
//!
//!   cargo run --bin anim-preview          # filmstrip: each creature across 0..1 urgency
//!   cargo run --bin anim-preview -- --live # animate in place, urgency ramping up and down
//!
//! This is NOT an i3blocks block — it just renders the same `anim::Frame`s the
//! memory block will eventually emit, but as ANSI truecolour so you can watch the
//! moon redden, the bunny thump, and the kitten flail right in the terminal.

use std::io::{self, Write};
use std::thread::sleep;
use std::time::Duration;

use bnuuy_rustblocks::anim::{Animation, Bunny, Frame, Kitten, Moon};
use bnuuy_rustblocks::colors::Color;

/// Wrap a frame in ANSI truecolour: fg for the sprite+face, bg for the whole cell.
fn paint(f: &Frame) -> String {
    let fg = |c: Color| format!("\x1b[38;2;{};{};{}m", c.r, c.g, c.b);
    let bg = |c: Color| format!("\x1b[48;2;{};{};{}m", c.r, c.g, c.b);
    format!(
        "{}{} {} {}{}  \x1b[0m",
        bg(f.bg),
        fg(f.fg),
        f.sprite,
        f.face,
        f.label
    )
}

fn creatures() -> Vec<Box<dyn Animation>> {
    vec![Box::new(Moon), Box::new(Bunny), Box::new(Kitten)]
}

/// Static filmstrip: one labelled row per urgency step, plus the resolved exhale.
fn filmstrip() -> io::Result<()> {
    let mut out = io::stdout().lock();
    let steps = [0.00, 0.10, 0.20, 0.35, 0.50, 0.65, 0.80, 0.92, 1.00];
    for c in creatures() {
        writeln!(out, "\n  ── {} ──", c.name())?;
        for (i, &u) in steps.iter().enumerate() {
            // Vary the tick per row so we catch the creature mid-stride / mid-hop.
            let tick = (i as u64) * 3 + 1;
            let f = c.render(u, tick);
            writeln!(out, "  u={:.2}  {}", u, paint(&f))?;
        }
        let r = c.resolved(0);
        writeln!(out, "  resolved {}", paint(&r))?;
    }
    writeln!(out)?;
    out.flush()
}

/// Live mode: urgency rides a slow triangle wave 0→1→0 forever while a frame
/// counter drives the motion. Redraws three stacked lines in place.
fn live() -> io::Result<()> {
    let mut out = io::stdout().lock();
    let cs = creatures();
    // Reserve the rows we'll overwrite (one header + one per creature).
    for _ in 0..=cs.len() {
        writeln!(out)?;
    }
    let period = 240u64; // ticks for a full calm→peak→calm cycle
    let mut tick = 0u64;
    loop {
        // Triangle wave in 0..1.
        let phase = (tick % period) as f64 / period as f64;
        let urgency = 1.0 - (2.0 * phase - 1.0).abs();

        // Jump cursor back up over the block we drew last frame.
        write!(out, "\x1b[{}A\r", cs.len() + 1)?;
        writeln!(out, "\x1b[2K  urgency {:.2}  (ctrl-c to stop)", urgency)?;
        for c in &cs {
            let f = c.render(urgency, tick);
            writeln!(out, "\x1b[2K  {:<7} {}", c.name(), paint(&f))?;
        }
        out.flush()?;
        tick += 1;
        sleep(Duration::from_millis(110));
    }
}

fn main() -> io::Result<()> {
    if std::env::args().any(|a| a == "--live") {
        live()
    } else {
        filmstrip()
    }
}
