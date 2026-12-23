use bnuuy_rustblocks::colors::{self, BLUE};
use bnuuy_rustblocks::i3bar::{self, Block};
use bnuuy_rustblocks::net;
use bnuuy_rustblocks::pango::{self, Span};
use bnuuy_rustblocks::{USLEEP_FOR, no_net, run_once};

const PUBLIC_IP_API: &str = "https://myip.wtf/";
const MONITOR_IFACE: &str = "enp7s0";

fn get_public_ip() -> String {
    if no_net() {
        return "N/A".to_string();
    }

    minreq::get(PUBLIC_IP_API)
        .with_timeout(4)
        .with_header("User-Agent", "curl/7.68.0")
        .send()
        .ok()
        .and_then(|response| response.as_str().ok().map(|s| s.trim().to_string()))
        .filter(|ip| !ip.is_empty())
        .unwrap_or_else(|| "N/A".to_string())
}

fn main() -> std::io::Result<()> {
    let span = Span::default().foreground(colors::hex(BLUE));
    let mut ticks = 0_u64;
    let mut public_ip = String::new();

    loop {
        let stats = net::iface_stats(MONITOR_IFACE, USLEEP_FOR);
        if ticks.is_multiple_of(30) || public_ip.is_empty() {
        public_ip = get_public_ip();
        }


        let text = format!(
            " {:5.3}M↓ {:5.3}M↑ {} 󰈀 {}   ",
            stats.rx_rate as f64 / 1024.0 / 1024.0,
            stats.tx_rate as f64 / 1024.0 / 1024.0,
            stats.ipv4,
            public_ip
        );

        let mut block = Block::pango(pango::format(text, 0, Some(&span)));
        block.separator = Some(false);
        i3bar::emit(&block)?;

        if run_once() {
            break;
        }
        ticks = ticks.wrapping_add(1);
    }

    Ok(())
}
