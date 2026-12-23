use bnuuy_rustblocks::colors::{self, GREEN, ORANGE, RED};
use bnuuy_rustblocks::i3bar::{self, Block};
use bnuuy_rustblocks::run_once;
use std::io;
use std::process::Command;
use std::thread;
use std::time::Duration;

const HELPER: &str = "check-xorg-clients";
const REFRESH: Duration = Duration::from_secs(5);

#[derive(Clone, Copy, Debug)]
struct ClientUsage {
    count: u32,
    maximum: u32,
    percent: u32,
}

fn parse_usage(output: &[u8]) -> Option<ClientUsage> {
    let output = std::str::from_utf8(output).ok()?.trim();
    let mut fields = output.split('/');
    let count: u32 = fields.next()?.parse().ok()?;
    let maximum: u32 = fields.next()?.parse().ok()?;
    let percent = fields.next()?.strip_suffix('%')?.parse().ok()?;
    if fields.next().is_some()
        || maximum == 0
        || count > maximum
        || percent != count.saturating_mul(100) / maximum
    {
        return None;
    }

    Some(ClientUsage {
        count,
        maximum,
        percent,
    })
}

fn sample_usage() -> Option<ClientUsage> {
    let output = Command::new(std::env::var("XORG_CLIENTS_HELPER").as_deref().unwrap_or(HELPER)).output().ok()?;
    if !output.status.success() {
        return None;
    }
    parse_usage(&output.stdout)
}

fn usage_block(usage: ClientUsage) -> Block {
    let headroom = usage.maximum - usage.count;
    let (color, urgent) = if usage.percent >= 90 || headroom <= 24 {
        (RED, true)
    } else if usage.percent >= 75 || headroom <= 64 {
        (ORANGE, false)
    } else {
        (GREEN, false)
    };

    let mut block = Block::new(format!(" {} 󰆍 ", usage.count));
    block.color = Some(colors::hex(color));
    block.urgent = Some(urgent);
    block.separator = Some(false);
    block
}

fn error_block() -> Block {
    let mut block = Block::new(" ? 󰆍 ");
    block.color = Some(colors::hex(RED));
    block.urgent = Some(true);
    block.separator = Some(false);
    block
}

fn main() -> io::Result<()> {
    loop {
        let block = sample_usage().map(usage_block).unwrap_or_else(error_block);
        i3bar::emit(&block)?;

        if run_once() {
            break;
        }
        thread::sleep(REFRESH);
    }

    Ok(())
}
