use bnuuy_rustblocks::braille;
use bnuuy_rustblocks::colors::{self, AQUA, BLUE, FG_DIM, GREEN, ORANGE, YELLOW};
use bnuuy_rustblocks::i3bar::{self, Block};
use bnuuy_rustblocks::pango::{self, ITAL, SMALL, Span};
use bnuuy_rustblocks::platform;
use bnuuy_rustblocks::{run_once, sleep_tick, weather};

const CLOCKS: [&str; 24] = [
    "󱑖", "󱑋", "󱑌", "󱑍", "󱑎", "󱑏", "󱑐", "󱑑", "󱑒", "󱑓", "󱑔", "󱑕", "󱑊", "󱐿", "󱑀", "󱑁", "󱑂", "󱑃", "󱑄",
    "󱑅", "󱑆", "󱑇", "󱑈", "󱑉",
];

const SEASONS: [&str; 12] = ["", "", "󰲓", "󰲓", "󰲓", "", "", "", "󰉊", "󰉊", "󰉊", ""];

const WEEKDAYS: [&str; 7] = ["Sun", "Mon", "Tue", "Wed", "Thu", "Fri", "Sat"];
const MONTHS: [&str; 12] = [
    "Jan", "Feb", "Mar", "Apr", "May", "Jun", "Jul", "Aug", "Sep", "Oct", "Nov", "Dec",
];

fn season_color(month: usize) -> colors::Color {
    match month {
        0 | 1 | 11 => YELLOW,
        2..=4 => ORANGE,
        5..=7 => BLUE,
        8..=10 => GREEN,
        _ => FG_DIM,
    }
}

fn main() -> std::io::Result<()> {
    let mut ticks = 0_u64;
    let mut temperature = -1.0;

    loop {
        sleep_tick();

        if ticks.is_multiple_of(120) {
            temperature = weather::current_temperature_2m(24).unwrap_or(-1.0);
        }

        let tm = platform::local_tm();
        let month = (tm.tm_mon as usize).min(11);
        let weekday = (tm.tm_wday as usize).min(6);
        let hour = tm.tm_hour.clamp(0, 23) as usize;
        let minute = tm.tm_min.clamp(0, 59) as usize;
        let second = tm.tm_sec.clamp(0, 59) as usize;

        let mut text = String::new();
        text.push_str(&pango::format(
            format!("  {temperature:.02}°C "),
            ITAL | SMALL,
            Some(&Span::default().foreground(colors::hex(YELLOW))),
        ));
        text.push_str(&pango::format(
            format!(" {} {:02} {}", MONTHS[month], tm.tm_mday, WEEKDAYS[weekday]),
            ITAL,
            Some(&Span::default().foreground(colors::hex(FG_DIM))),
        ));
        text.push_str(&pango::format(
            format!(" {}  ", SEASONS[month]),
            0,
            Some(&Span::default().foreground(colors::hex(season_color(month)))),
        ));
        text.push_str(&pango::format(
            format!("{hour:02}:{minute:02}:{second:02} "),
            ITAL,
            Some(&Span::default().foreground(colors::hex(FG_DIM))),
        ));
        text.push_str(&pango::format(
            format!(
                "{}{}{} ",
                braille::table(hour as u8),
                braille::table(minute as u8),
                braille::table(second as u8)
            ),
            ITAL,
            Some(&Span::default().foreground(colors::hex(FG_DIM))),
        ));
        text.push_str(&pango::format(
            format!("{}  ", CLOCKS[hour]),
            0,
            Some(&Span::default().foreground(colors::hex(AQUA))),
        ));

        let block = Block::pango(text);
        i3bar::emit(&block)?;

        if run_once() {
            break;
        }
        ticks = ticks.wrapping_add(1);
    }

    Ok(())
}
