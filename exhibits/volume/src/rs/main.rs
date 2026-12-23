use bnuuy_rustblocks::click::{self, RCLICK, WHEELDOWN, WHEELUP};
use bnuuy_rustblocks::colors::{self, AQUA, FG_DIM, RED};
use bnuuy_rustblocks::i3bar::{self, Block};
use bnuuy_rustblocks::pango::{self, Span};
use bnuuy_rustblocks::platform;
use bnuuy_rustblocks::{run_once, volume as volume_ui};
use std::io::{self, BufRead};
use std::process::Command;
use std::time::Duration;

fn get_volume() -> (i32, bool) {
    let output = Command::new("wpctl")
        .args(["get-volume", "@DEFAULT_AUDIO_SINK@"])
        .output();
    let Ok(output) = output else {
        return (-1, false);
    };
    let stdout = String::from_utf8_lossy(&output.stdout);
    let muted = stdout.contains("[MUTED]");
    let volume = stdout
        .split_whitespace()
        .nth(1)
        .and_then(|value| value.parse::<f64>().ok())
        .map(|value| (value * 100.0).round() as i32)
        .unwrap_or(0);
    (volume, muted)
}

fn set_volume(vol: i32, offset: i32) {
    let suffix = match offset.cmp(&0) {
        std::cmp::Ordering::Less => "%-",
        std::cmp::Ordering::Equal => "%",
        std::cmp::Ordering::Greater => "%+",
    };
    let _ = Command::new("wpctl")
        .args([
            "set-volume",
            "@DEFAULT_AUDIO_SINK@",
            &format!("{vol}{suffix}"),
        ])
        .status();
}

fn toggle_mute() {
    let _ = Command::new("wpctl")
        .args(["set-mute", "@DEFAULT_AUDIO_SINK@", "toggle"])
        .status();
}

fn volume_icon(volume: i32, muted: bool) -> char {
    if volume == -1 {
        '?'
    } else if muted {
        ''
    } else if volume < 50 {
        ''
    } else {
        ''
    }
}

fn volume_color(volume: i32, muted: bool) -> colors::Color {
    if muted {
        FG_DIM
    } else if volume > 100 {
        RED
    } else {
        AQUA
    }
}

fn emit_text(text: String, volume: i32, muted: bool) -> io::Result<()> {
    let span = Span::default().foreground(colors::hex(volume_color(volume, muted)));
    let mut block = Block::pango(pango::format(text, 0, Some(&span)));
    block.separator = Some(false);
    i3bar::emit(&block)
}

fn trim_nl(line: &mut String) {
    while line.ends_with('\n') || line.ends_with('\r') {
        line.pop();
    }
}

fn main() -> io::Result<()> {
    let stdin = io::stdin();
    let mut stdin = stdin.lock();
    let mut expanded = false;
    let mut line = String::new();

    loop {
        let timeout = if expanded {
            Duration::from_secs(2)
        } else {
            Duration::from_micros(150_000)
        };

        let readable = platform::select_readable(libc::STDIN_FILENO, timeout)?;
        if !readable {
            expanded = false;
            let (volume, muted) = get_volume();
            emit_text(volume_icon(volume, muted).to_string(), volume, muted)?;
            if run_once() {
                break;
            }
            std::thread::sleep(Duration::from_micros(1_000));
            continue;
        }

        line.clear();
        let read = stdin.read_line(&mut line)?;
        if read == 0 {
            break;
        }
        trim_nl(&mut line);
        let click = click::parse_click(&line);

        if click.button == WHEELDOWN {
            set_volume(5, -1);
        } else if click.button == WHEELUP {
            set_volume(5, 1);
        } else if click.button == RCLICK {
            toggle_mute();
            if !expanded {
                continue;
            }
        }

        expanded = true;
        let (volume, muted) = get_volume();
        let slider = volume_ui::paint_slider(16, volume);
        emit_text(format!("{slider} {volume:3}%"), volume, muted)?;
        if run_once() {
            break;
        }
        std::thread::sleep(Duration::from_micros(1));
    }

    Ok(())
}
