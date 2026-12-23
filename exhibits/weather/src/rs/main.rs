use bnuuy_rustblocks::colors::{self, YELLOW};
use bnuuy_rustblocks::i3bar::{self, Block};
use bnuuy_rustblocks::pango::{self, ITAL, SMALL, Span};
use bnuuy_rustblocks::{run_once, weather};
use std::time::Duration;

fn main() -> std::io::Result<()> {
    let span = Span::default().foreground(colors::hex(YELLOW));

    loop {
        let temperature = weather::current_temperature_2m(4).unwrap_or(0.0);
        let mut block = Block::pango(pango::format(
            format!("  {temperature:.02}°C"),
            ITAL | SMALL,
            Some(&span),
        ));
        block.separator = Some(false);
        i3bar::emit(&block)?;

        if run_once() {
            break;
        }
        std::thread::sleep(Duration::from_secs(60 * 2));
    }

    Ok(())
}
