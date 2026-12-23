use bnuuy_rustblocks::colors::{self, GREEN, GradientStep, ORANGE, RED};
use bnuuy_rustblocks::i3bar::{self, Block};
use bnuuy_rustblocks::{run_once, sleep_tick};
use std::fs;

#[derive(Clone, Copy, Debug, Default)]
struct MemorySample {
    memtotal: f64,
    memavail: f64,
}

fn sample_memory() -> MemorySample {
    let mut sample = MemorySample::default();
    if let Ok(data) = fs::read_to_string("/proc/meminfo") {
        for line in data.lines().take(8) {
            let mut fields = line.split_whitespace();
            match fields.next() {
                Some("MemTotal:") => {
                    sample.memtotal = fields.next().and_then(|v| v.parse().ok()).unwrap_or(0.0);
                }
                Some("MemAvailable:") => {
                    sample.memavail = fields.next().and_then(|v| v.parse().ok()).unwrap_or(0.0);
                }
                _ => {}
            }
        }
    }
    sample
}

fn main() -> std::io::Result<()> {
    let gradient = [
        GradientStep {
            thresh: 32.0,
            color: GREEN,
        },
        GradientStep {
            thresh: 64.0,
            color: ORANGE,
        },
        GradientStep {
            thresh: 100.0,
            color: RED,
        },
    ];

    loop {
        let sample = sample_memory();
        let used = sample.memtotal - sample.memavail;
        let perc = if sample.memtotal == 0.0 {
            0.0
        } else {
            used / sample.memtotal * 100.0
        };
        let used_gib = used / 1024.0 / 1024.0;

        let mut block = Block::new(format!("{:.0}% {:.03}G  ", perc, used_gib));
        block.color = Some(colors::map_to_hex(used_gib, &gradient));
        i3bar::emit(&block)?;

        if run_once() {
            break;
        }
        sleep_tick();
    }

    Ok(())
}
