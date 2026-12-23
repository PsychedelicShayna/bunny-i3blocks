use bnuuy_rustblocks::colors::{self, YELLOW};
use bnuuy_rustblocks::human_size;
use bnuuy_rustblocks::i3bar::{self, Block};
use bnuuy_rustblocks::pango::{self, Span};
use bnuuy_rustblocks::platform::{self, DiskUsage};
use bnuuy_rustblocks::{run_once, sleep_tick};
use std::fs;

#[derive(Clone, Copy, Debug, Default)]
struct DiskRw {
    read_kib: u64,
    write_kib: u64,
}

fn sample_disk_sectors(device: &str) -> Option<(u64, u64)> {
    let data = fs::read_to_string(format!("/sys/block/{device}/stat")).ok()?;
    let fields = data
        .split_whitespace()
        .filter_map(|field| field.parse::<u64>().ok())
        .collect::<Vec<_>>();
    Some((*fields.get(2)?, *fields.get(6)?))
}

fn sample_disk_rw(device: &str) -> DiskRw {
    let Some((r1, w1)) = sample_disk_sectors(device) else {
        sleep_tick();
        return DiskRw::default();
    };
    sleep_tick();
    let Some((r2, w2)) = sample_disk_sectors(device) else {
        return DiskRw::default();
    };
    DiskRw {
        read_kib: r2.saturating_sub(r1) * 512 / 1024,
        write_kib: w2.saturating_sub(w1) * 512 / 1024,
    }
}

fn disk_usage(path: &str) -> DiskUsage {
    platform::statvfs_usage(path).unwrap_or_default()
}

fn fmt_human(bytes: u64) -> String {
    let hs = human_size(bytes);
    format!("{:>4.*}{}", hs.precision, hs.value, hs.suffix)
}

fn main() -> std::io::Result<()> {
    let span = Span::default().foreground(colors::hex(YELLOW));

    loop {
        let sample = sample_disk_rw("nvme0n1");
        let rate_r = fmt_human(sample.read_kib * 1024);
        let rate_w = fmt_human(sample.write_kib * 1024);

        let du1 = disk_usage("/");
        let du2 = disk_usage("/mnt/alias/m2/");

        let text = format!(
            "{rate_r}↑ {rate_w}↓|   {:.0}% {}G   {:.0}% {}G",
            du1.avail_perc,
            du1.avail / 1024 / 1024 / 1024,
            du2.avail_perc,
            du2.avail / 1024 / 1024 / 1024
        );

        let mut block = Block::pango(pango::format(text, 0, Some(&span)));
        block.separator = Some(false);
        i3bar::emit(&block)?;

        if run_once() {
            break;
        }
    }

    Ok(())
}
