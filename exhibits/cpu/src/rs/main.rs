use bnuuy_rustblocks::braille::{ChartState, CpuSample};
use bnuuy_rustblocks::colors::{self, GREEN, GradientStep, ORANGE, RED};
use bnuuy_rustblocks::i3bar::{self, Block};
use bnuuy_rustblocks::pango::{self, Span};
use bnuuy_rustblocks::{run_once, sleep_tick};
use std::fs;

const CHART_SIZE: usize = 32;

#[derive(Clone, Copy, Debug, Default)]
struct ProcStat {
    user: i64,
    nice: i64,
    system: i64,
    idle: i64,
    iowait: i64,
    interrupt: i64,
    soft_interrupt: i64,
    stolen: i64,
    guest: i64,
    guest_nice: i64,
}

impl ProcStat {
    fn total(self) -> i64 {
        self.user
            + self.nice
            + self.system
            + self.idle
            + self.iowait
            + self.interrupt
            + self.soft_interrupt
            + self.stolen
            + self.guest
            + self.guest_nice
    }
}

fn sample_cpu() -> Option<ProcStat> {
    let data = fs::read_to_string("/proc/stat").ok()?;
    let mut fields = data.lines().next()?.split_whitespace();
    if fields.next()? != "cpu" {
        return None;
    }
    Some(ProcStat {
        user: fields.next()?.parse().ok()?,
        nice: fields.next()?.parse().ok()?,
        system: fields.next()?.parse().ok()?,
        idle: fields.next()?.parse().ok()?,
        iowait: fields.next()?.parse().ok()?,
        interrupt: fields.next()?.parse().ok()?,
        soft_interrupt: fields.next()?.parse().ok()?,
        stolen: fields.next()?.parse().ok()?,
        guest: fields.next().and_then(|v| v.parse().ok()).unwrap_or(0),
        guest_nice: fields.next().and_then(|v| v.parse().ok()).unwrap_or(0),
    })
}

fn cpu_usage() -> f64 {
    let before = match sample_cpu() {
        Some(sample) => sample,
        None => {
            sleep_tick();
            return 0.0;
        }
    };
    let before_total = before.total();
    let before_active = before_total - before.idle;

    sleep_tick();

    let now = match sample_cpu() {
        Some(sample) => sample,
        None => return 0.0,
    };
    let now_total = now.total();
    let now_active = now_total - now.idle;
    let diff_total = (now_total - before_total).abs();
    let diff_active = (now_active - before_active).abs();
    if diff_total == 0 {
        return 0.0;
    }

    (1000.0 * diff_active as f64 / diff_total as f64 + 5.0) / 10.0
}

fn cpu_frequency_ghz() -> f64 {
    fs::read_to_string("/sys/devices/system/cpu/cpu0/cpufreq/scaling_cur_freq")
        .ok()
        .and_then(|s| s.trim().parse::<f64>().ok())
        .map(|khz| khz / 1_000_000.0)
        .unwrap_or(0.0)
}

fn main() -> std::io::Result<()> {
    let gradient = [
        GradientStep {
            thresh: 10.0,
            color: GREEN,
        },
        GradientStep {
            thresh: 50.0,
            color: ORANGE,
        },
        GradientStep {
            thresh: 100.0,
            color: RED,
        },
    ];

    let history_size = CHART_SIZE * 2;
    let mut history = vec![CpuSample::default(); history_size];
    let mut resample = vec![CpuSample::default(); CHART_SIZE];
    let mut chart_state = ChartState::default();

    loop {
        let usage = cpu_usage();
        let frequency = cpu_frequency_ghz();
        let color = colors::map_to_color(usage, &gradient);
        history.rotate_left(1);
        if let Some(last) = history.last_mut() {
            last.scalar = usage;
        }

        chart_state.write_cpu_samples(&mut resample, &history, -1.0, -1.0);

        let mut full_text = String::new();
        for sample in &resample {
            let color = colors::hex(colors::map_to_color(sample.scalar, &gradient));
            let span = Span::default().foreground(color);
            full_text.push_str(&pango::format(sample.chr.to_string(), 0, Some(&span)));
        }

        let span = Span::default().foreground(colors::hex(color));
        full_text.push_str(&pango::format(
            format!(" {:05.2}% {:02.2}GHz  ", usage, frequency),
            0,
            Some(&span),
        ));

        let mut block = Block::pango(full_text);
        block.separator = Some(false);
        i3bar::emit(&block)?;

        if run_once() {
            break;
        }
    }

    Ok(())
}
