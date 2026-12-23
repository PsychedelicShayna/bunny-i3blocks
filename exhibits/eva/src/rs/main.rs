//! # `eva` — eva-ears pipeline state indicator
//!
//! A persistent i3blocks block (like `volume.rs`) that shows, at a glance, what
//! the eva-ears voice pipeline is doing right now: down, muted, idle, busy (with
//! a live label of the leg it is contacting), or errored. It reads two files
//! each tick — a TOML liveness/mute file and a JSON pipeline-state file — and
//! renders a single gruvbox-coloured glyph (+ a compact label while busy) that
//! **pulses** hollow→full→hollow while work is in flight, in the spirit of the
//! NERV greeter's A.T.-field orb pulse (`rei2.lua`).
//!
//! ## The one hard rule: never block forever
//! This is an infinite i3bar persist loop. To stay testable, the iteration order
//! is **refresh → emit → (run_once break) → select_readable(tick)**. That means:
//!   * under `RUSTBLOCKS_ONCE` it renders exactly one frame and exits, never
//!     touching stdin — the preferred verify path;
//!   * even normally it emits a frame *before* it ever waits on stdin, so a
//!     `< /dev/null` invocation prints a real line instead of silently breaking
//!     on immediate EOF.
//!
//! ## File paths are overridable (so tests never touch live state)
//! `EVA_STATE_TOML` / `EVA_PIPELINE_JSON` override the two read paths, mirroring
//! the existing `RUSTBLOCKS_ONCE` / `RUSTBLOCKS_NO_NET` knobs. Fixtures live in
//! /tmp; the real `i3eva-state.toml` (which carries the daemon's truth) is never
//! mutated by a verification run.

use bnuuy_rustblocks::anim;
use bnuuy_rustblocks::click::{self, LCLICK, MCLICK, RCLICK};
use bnuuy_rustblocks::colors::{self, AQUA, FG_DIM, ORANGE, RED, YELLOW, Color};
use bnuuy_rustblocks::i3bar::{self, Block};
use bnuuy_rustblocks::pango::{self, Span};
use bnuuy_rustblocks::{platform, run_once};
use std::fs;
use std::process::{Command, Stdio};
use std::time::Duration;

const STATE_TOML: &str = "/home/shayna/.local/share/eva-ears/i3eva-state.toml";
const PIPELINE_JSON: &str = "/home/shayna/.local/share/eva-ears/eva-pipeline-state.json";
const RP_CONTEXT_JSON: &str = "/home/shayna/.local/share/eva-ears/eva-rp-context.json";
const ROUTE_LOG: &str = "/home/shayna/.local/share/eva-ears/route.log";
const I3EVA: &str = "/home/shayna/.local/share/eva-ears/i3eva.py";

/// Real middot used in the compact busy label (e.g. "xai·cmpl·composer").
const MIDDOT: char = '·';

fn state_toml_path() -> String {
    std::env::var("EVA_STATE_TOML").unwrap_or_else(|_| STATE_TOML.to_string())
}

fn pipeline_json_path() -> String {
    std::env::var("EVA_PIPELINE_JSON").unwrap_or_else(|_| PIPELINE_JSON.to_string())
}

fn rp_context_path() -> String {
    std::env::var("EVA_RP_CONTEXT").unwrap_or_else(|_| RP_CONTEXT_JSON.to_string())
}

// ───────────────────────────── liveness file (TOML) ─────────────────────────

/// The bits of `i3eva-state.toml` we care about. Hand-parsed: the file is a flat
/// `key = value` TOML with no tables, so a real TOML crate would be overkill and
/// the workspace deliberately keeps its dependency set tiny.
#[derive(Clone, Debug, Default)]
struct LiveState {
    muted: bool,
    daemon_pid: i64,
    route_pid: i64,
}

/// Pull a flat `key = value` line out of TOML-ish text. Tolerates surrounding
/// whitespace and single/double quotes around string values.
fn toml_value<'a>(text: &'a str, key: &str) -> Option<&'a str> {
    for line in text.lines() {
        let line = line.trim();
        if let Some(rest) = line.strip_prefix(key) {
            let rest = rest.trim_start();
            if let Some(rest) = rest.strip_prefix('=') {
                return Some(rest.trim());
            }
        }
    }
    None
}

fn toml_bool(text: &str, key: &str) -> Option<bool> {
    match toml_value(text, key)? {
        "true" => Some(true),
        "false" => Some(false),
        _ => None,
    }
}

fn toml_int(text: &str, key: &str) -> Option<i64> {
    toml_value(text, key)?.parse().ok()
}

fn read_live_state() -> LiveState {
    let text = fs::read_to_string(state_toml_path()).unwrap_or_default();
    LiveState {
        muted: toml_bool(&text, "muted").unwrap_or(false),
        daemon_pid: toml_int(&text, "daemon_pid").unwrap_or(0),
        route_pid: toml_int(&text, "route_pid").unwrap_or(0),
    }
}

/// A pid is "alive" if `/proc/<pid>` exists. Simplest, race-free-enough liveness
/// for a status bar (no signal permissions to reason about).
fn pid_alive(pid: i64) -> bool {
    pid > 0 && std::path::Path::new(&format!("/proc/{pid}")).exists()
}

// ───────────────────────────── pipeline file (JSON) ─────────────────────────

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Stage {
    Idle,
    Busy,
    Error,
}

/// Parsed view of `eva-pipeline-state.json`. Missing file ⇒ idle (per spec).
#[derive(Clone, Debug)]
struct Pipeline {
    stage: Stage,
    contacting: String, // "api" | "acp" | "none"
    endpoint: String,   // "xai" | "proxy" | "none"
    api_type: String,   // "completions" | "responses" | "none"
    model: String,
    route: String,
}

impl Default for Pipeline {
    fn default() -> Self {
        Self {
            stage: Stage::Idle,
            contacting: "none".to_string(),
            endpoint: "none".to_string(),
            api_type: "none".to_string(),
            model: String::new(),
            route: String::new(),
        }
    }
}

/// Pull a string field out of a serde_json value, defaulting to "".
fn jstr(v: &serde_json::Value, key: &str) -> String {
    v.get(key)
        .and_then(|x| x.as_str())
        .unwrap_or_default()
        .to_string()
}

fn read_pipeline() -> Pipeline {
    let text = match fs::read_to_string(pipeline_json_path()) {
        Ok(t) => t,
        Err(_) => return Pipeline::default(), // missing ⇒ idle
    };
    let v: serde_json::Value = match serde_json::from_str(&text) {
        Ok(v) => v,
        Err(_) => return Pipeline::default(),
    };
    let stage = match v.get("stage").and_then(|x| x.as_str()).unwrap_or("idle") {
        "busy" => Stage::Busy,
        "error" => Stage::Error,
        _ => Stage::Idle,
    };
    Pipeline {
        stage,
        contacting: {
            let c = jstr(&v, "contacting");
            if c.is_empty() { "none".to_string() } else { c }
        },
        endpoint: {
            let e = jstr(&v, "endpoint");
            if e.is_empty() { "none".to_string() } else { e }
        },
        api_type: {
            let a = jstr(&v, "api_type");
            if a.is_empty() { "none".to_string() } else { a }
        },
        model: jstr(&v, "model"),
        route: jstr(&v, "route"),
    }
}

// ─────────────────────── RP-dictation token context (JSON) ──────────────────

/// The cleaner token counts from `eva-rp-context.json`. We only need the two
/// `cleaner_*` fields to render the readout; the rest of the schema (ts_ms,
/// route, meta_*, stack_depth) is parsed-past harmlessly. Reading this file is
/// fully independent of the pipeline-state / liveness reads above.
#[derive(Clone, Copy, Debug, Default)]
struct RpContext {
    cleaner_in: i64,
    cleaner_out: i64,
}

/// Pull an integer field out of a serde_json value, defaulting to 0.
fn jint(v: &serde_json::Value, key: &str) -> i64 {
    v.get(key).and_then(|x| x.as_i64()).unwrap_or(0)
}

/// Read the RP token-context file. Missing file, parse error, or all-zero
/// counts ⇒ `None` (nothing to show). Mirrors `read_pipeline`'s tolerance: a
/// bad/absent file never disturbs the existing state rendering.
fn read_rp_context() -> Option<RpContext> {
    let text = fs::read_to_string(rp_context_path()).ok()?;
    let v: serde_json::Value = serde_json::from_str(&text).ok()?;
    let rp = RpContext {
        cleaner_in: jint(&v, "cleaner_in"),
        cleaner_out: jint(&v, "cleaner_out"),
    };
    // "treat missing/zero as nothing to show": only render when there's real
    // cleaner traffic in either direction.
    if rp.cleaner_in > 0 || rp.cleaner_out > 0 {
        Some(rp)
    } else {
        None
    }
}

/// Abbreviate a token count to thousands with one decimal, e.g.
/// 1234 → "1.2k", 321 → "0.3k", 0 → "0.0k". Unconditional (the readout only
/// shows when at least one count is > 0, so the compact "k" form is always apt).
fn abbrev_k(n: i64) -> String {
    format!("{:.1}k", n as f64 / 1000.0)
}

/// Build the compact gruvbox-coloured token readout to APPEND to the block's
/// full_text, e.g. ` ↑1.2k ↓0.3k` (cleaner in / out). A single span keeps the
/// `↑…k ↓…k` substring contiguous and reuses an existing palette colour.
fn rp_readout(rp: &RpContext) -> String {
    let text = format!(
        " ↑{} ↓{}",
        abbrev_k(rp.cleaner_in),
        abbrev_k(rp.cleaner_out),
    );
    let span = Span::default().foreground(colors::hex(FG_DIM));
    pango::format(text, 0, Some(&span))
}

// ───────────────────────────── rendering ────────────────────────────────────

/// The five visible states, resolved from the two files. Order of precedence
/// matters: down/muted dominate (no point pulsing if she can't hear it), then
/// error, then busy, then idle.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Visual {
    Down,
    Muted,
    Idle,
    Busy,
    Error,
}

fn resolve_visual(live: &LiveState, pipe: &Pipeline) -> Visual {
    if !pid_alive(live.daemon_pid) {
        return Visual::Down;
    }
    if live.muted {
        return Visual::Muted;
    }
    match pipe.stage {
        Stage::Error => Visual::Error,
        Stage::Busy => Visual::Busy,
        Stage::Idle => Visual::Idle,
    }
}

/// Pulse phase 0..1 from a monotonic tick, easing hollow→full→hollow. Mirrors
/// the orb-pulse feel of the greeter (a sine breathing cadence), kept here so
/// the busy state visibly "flickers per leg".
fn pulse_phase(tick: u64) -> f64 {
    // ~14 ticks per breath at a 100ms busy tick ≈ 1.4s in/out — calm but alive.
    let t = (tick as f64) * (std::f64::consts::TAU / 14.0);
    (t.sin() * 0.5) + 0.5
}

/// Pick the glyph for the pulse: hollow ◯ at the troughs, full ● at the peak,
/// with a half-filled ◉ in between so the breath reads as three steps like the
/// greeter's three-circle cadence.
fn pulse_glyph(phase: f64) -> char {
    if phase < 0.30 {
        '◯'
    } else if phase < 0.70 {
        '◉'
    } else {
        '●'
    }
}

/// Compact, abbreviated busy label, e.g. "xai·cmpl·composer", "xai·resp·4.3",
/// "acp·g". Short by construction so it fits the bar and flickers legibly.
fn busy_label(pipe: &Pipeline) -> String {
    let mut parts: Vec<String> = Vec::new();

    // Leg 1: endpoint (or the ACP transport if that's what we're contacting).
    if pipe.contacting == "acp" {
        parts.push("acp".to_string());
    } else if pipe.endpoint != "none" && !pipe.endpoint.is_empty() {
        parts.push(pipe.endpoint.clone());
    } else if pipe.contacting != "none" && !pipe.contacting.is_empty() {
        parts.push(pipe.contacting.clone());
    }

    // Leg 2: api-type, abbreviated.
    let api_abbr = match pipe.api_type.as_str() {
        "completions" => "cmpl",
        "responses" => "resp",
        "none" | "" => "",
        other => other,
    };
    if !api_abbr.is_empty() {
        parts.push(api_abbr.to_string());
    }

    // Leg 3: model, shortened to its most distinctive tail token.
    let model = short_model(&pipe.model);
    if !model.is_empty() {
        parts.push(model);
    }

    if parts.is_empty() {
        // Nothing identifiable yet — still show *something* live.
        if !pipe.route.is_empty() {
            return pipe.route.clone();
        }
        return "…".to_string();
    }

    parts.join(&MIDDOT.to_string())
}

/// Squeeze a model id down to a compact, recognizable token.
/// "grok-4-composer" → "composer", "grok-4.3" → "4.3", "g" → "g".
fn short_model(model: &str) -> String {
    if model.is_empty() {
        return String::new();
    }
    // Last hyphen-separated segment is usually the distinctive part.
    let tail = model.rsplit('-').next().unwrap_or(model);
    // Cap length so the label stays compact on the bar.
    if tail.chars().count() > 10 {
        tail.chars().take(10).collect()
    } else {
        tail.to_string()
    }
}

/// Build the i3bar block for a given visual state + tick.
fn render(visual: Visual, pipe: &Pipeline, tick: u64) -> Block {
    let (glyph, color, label): (String, Color, String) = match visual {
        // Daemon down / no state: dim hollow circle.
        Visual::Down => ("◯".to_string(), FG_DIM, String::new()),
        // Muted: grey circle + muted hint.
        Visual::Muted => ("◌".to_string(), FG_DIM, " muted".to_string()),
        // Idle (up, unmuted): calm hollow circle in aqua.
        Visual::Idle => ("◯".to_string(), AQUA, String::new()),
        // Busy: animated pulse yellow→orange + live compact leg label.
        Visual::Busy => {
            let phase = pulse_phase(tick);
            let glyph = pulse_glyph(phase);
            // Colour breathes between yellow (calm work) and orange (peak),
            // staying inside the gruvbox palette via anim::lerp_color.
            let color = anim::lerp_color(YELLOW, ORANGE, phase);
            (
                glyph.to_string(),
                color,
                format!(" {}", busy_label(pipe)),
            )
        }
        // Error: red filled circle.
        Visual::Error => ("●".to_string(), RED, " err".to_string()),
    };

    let span = Span::default().foreground(colors::hex(color));
    let text = format!("{glyph}{label}");
    let mut block = Block::pango(pango::format(text, 0, Some(&span)));
    block.separator = Some(false);
    block.name = Some("Eva".to_string());
    block
}

// ───────────────────────────── click actions (detached) ─────────────────────

/// LEFT: open the route log in a follow-tail pager in a fresh terminal.
fn open_logs() {
    let _ = Command::new("alacritty")
        .args(["-e", "sh", "-c", &format!("less +F {ROUTE_LOG}")])
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .spawn();
}

/// MIDDLE: clear context — SIGUSR2 to the route pid (meaningful for grok-tts,
/// harmless elsewhere). No-op if there's no route pid.
fn clear_context(route_pid: i64) {
    if route_pid > 0 {
        unsafe {
            libc::kill(route_pid as libc::pid_t, libc::SIGUSR2);
        }
    }
}

/// RIGHT: toggle mute via i3eva.py (its no-arg path keeps the state file
/// truthful). Detached — we never wait on it.
fn toggle_mute() {
    let _ = Command::new(I3EVA)
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .spawn();
}

fn handle_click(line: &str) {
    let click = click::parse_click(line);
    match click.button {
        LCLICK => open_logs(),
        MCLICK => {
            let live = read_live_state();
            clear_context(live.route_pid);
        }
        RCLICK => toggle_mute(),
        _ => {}
    }
}

// ───────────────────────────── main loop ────────────────────────────────────

fn trim_nl(line: &mut String) {
    while line.ends_with('\n') || line.ends_with('\r') {
        line.pop();
    }
}

fn main() -> std::io::Result<()> {
    let mut tick: u64 = 0;

    loop {
        // 1. Refresh state from both files every tick.
        let live = read_live_state();
        let pipe = read_pipeline();
        let visual = resolve_visual(&live, &pipe);

        // 1b. ALSO read the RP-dictation token context. Purely additive: a
        //     missing/zero/bad file yields None and the block is unchanged.
        let rp = read_rp_context();

        // 2. Emit a frame BEFORE we ever block on stdin. This is what makes
        //    `< /dev/null` (immediate EOF) and RUSTBLOCKS_ONCE both print a
        //    real line instead of silently breaking.
        let mut block = render(visual, &pipe, tick);
        // Append the compact token readout (if any) without touching any of the
        // existing state rendering — when `rp` is None the full_text is
        // byte-identical to the unmodified block.
        if let Some(rp) = rp {
            block.full_text.push_str(&rp_readout(&rp));
        }
        i3bar::emit(&block)?;

        if run_once() {
            break;
        }

        // 3. Tick faster while busy so the pulse breathes; idle is lazy.
        let timeout = if visual == Visual::Busy {
            Duration::from_millis(100)
        } else {
            Duration::from_millis(1500)
        };

        // 4. Now wait for either a click or the tick timeout.
        let readable = platform::select_readable(libc::STDIN_FILENO, timeout)?;
        if readable {
            let mut line = String::new();
            // Read a click line. EOF ⇒ i3 closed the pipe; exit cleanly.
            use std::io::BufRead;
            let stdin = std::io::stdin();
            let read = stdin.lock().read_line(&mut line)?;
            if read == 0 {
                break;
            }
            trim_nl(&mut line);
            handle_click(&line);
            // Re-render immediately so the click feels responsive (e.g. mute
            // flips the glyph without waiting a full tick).
            tick = tick.wrapping_add(1);
            continue;
        }

        tick = tick.wrapping_add(1);
    }

    Ok(())
}
