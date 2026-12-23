use std::fmt::Write as _;
use std::io::Write;
use std::time::Duration;

/// Cute braille mood-creatures for the goom memory frontend (moon / bunny / kitten).
pub mod anim;

pub const USLEEP_FOR: Duration = Duration::from_secs(1);

pub fn run_once() -> bool {
    std::env::var_os("RUSTBLOCKS_ONCE").is_some()
}

pub fn no_net() -> bool {
    std::env::var_os("RUSTBLOCKS_NO_NET").is_some()
}

pub mod colors {
    #[derive(Clone, Copy, Debug, Eq, PartialEq)]
    pub struct Color {
        pub r: u8,
        pub g: u8,
        pub b: u8,
    }

    #[derive(Clone, Copy, Debug)]
    pub struct GradientStep {
        pub color: Color,
        pub thresh: f64,
    }

    pub const BG: Color = Color {
        r: 40,
        g: 40,
        b: 40,
    };
    pub const BG_DIM: Color = Color {
        r: 36,
        g: 36,
        b: 36,
    };
    pub const FG: Color = Color {
        r: 235,
        g: 219,
        b: 178,
    };
    pub const FG_DIM: Color = Color {
        r: 168,
        g: 153,
        b: 132,
    };
    pub const BLUE: Color = Color {
        r: 69,
        g: 133,
        b: 136,
    };
    pub const AQUA: Color = Color {
        r: 104,
        g: 157,
        b: 106,
    };
    pub const GREEN: Color = Color {
        r: 152,
        g: 151,
        b: 26,
    };
    pub const YELLOW: Color = Color {
        r: 215,
        g: 153,
        b: 33,
    };
    pub const ORANGE: Color = Color {
        r: 214,
        g: 93,
        b: 14,
    };
    pub const RED: Color = Color {
        r: 204,
        g: 36,
        b: 29,
    };
    pub const PURPLE: Color = Color {
        r: 177,
        g: 98,
        b: 134,
    };

    pub fn hex(color: Color) -> String {
        format!("#{:02x}{:02x}{:02x}", color.r, color.g, color.b)
    }

    pub fn map_to_color(value: f64, steps: &[GradientStep]) -> Color {
        if steps.is_empty() {
            return RED;
        }

        for (idx, step) in steps.iter().enumerate() {
            if idx == 0 {
                if value < step.thresh {
                    return step.color;
                }
                continue;
            }

            if value < step.thresh {
                let lower = steps[idx - 1];
                let factor = (value - lower.thresh) / (step.thresh - lower.thresh);
                let lerp = |a: u8, b: u8| -> u8 {
                    (a as f64 + factor * (b as f64 - a as f64)) as i32 as u8
                };
                return Color {
                    r: lerp(lower.color.r, step.color.r),
                    g: lerp(lower.color.g, step.color.g),
                    b: lerp(lower.color.b, step.color.b),
                };
            }
        }

        steps.last().map(|s| s.color).unwrap_or(RED)
    }

    pub fn map_to_hex(value: f64, steps: &[GradientStep]) -> String {
        hex(map_to_color(value, steps))
    }
}

pub mod pango {
    use super::escape_markup;

    pub const ITAL: u16 = 0x0001;
    pub const BOLD: u16 = 0x0002;
    pub const ULIN: u16 = 0x0004;
    pub const STRK: u16 = 0x0008;
    pub const MONO: u16 = 0x0010;
    pub const SUB: u16 = 0x0020;
    pub const SUP: u16 = 0x0040;
    pub const SMALL: u16 = 0x0080;
    pub const BIG: u16 = 0x0100;

    const TAGS: &[(u16, &str)] = &[
        (ITAL, "i"),
        (BOLD, "b"),
        (ULIN, "u"),
        (STRK, "s"),
        (MONO, "tt"),
        (SUB, "sub"),
        (SUP, "sup"),
        (SMALL, "small"),
        (BIG, "big"),
    ];

    #[derive(Clone, Debug, Default, PartialEq)]
    pub struct Span {
        pub foreground: Option<String>,
        pub background: Option<String>,
        pub font_desc: Option<String>,
        pub weight: Option<String>,
        pub size: Option<i32>,
        pub style: Option<String>,
        pub underline: Option<String>,
        pub strikethrough: Option<i32>,
        pub rise: Option<i32>,
        pub letter_spacing: Option<i32>,
        pub scale: Option<f32>,
    }

    impl Span {
        pub fn foreground(mut self, color: impl Into<String>) -> Self {
            self.foreground = Some(color.into());
            self
        }

        pub fn background(mut self, color: impl Into<String>) -> Self {
            self.background = Some(color.into());
            self
        }

        pub fn style(mut self, style: impl Into<String>) -> Self {
            self.style = Some(style.into());
            self
        }
    }

    fn attr(out: &mut String, key: &str, value: &Option<String>) {
        if let Some(value) = value {
            out.push_str(key);
            out.push_str("=\"");
            out.push_str(&escape_markup(value));
            out.push_str("\" ");
        }
    }

    fn attr_i32(out: &mut String, key: &str, value: Option<i32>) {
        if let Some(value) = value {
            out.push_str(key);
            out.push('=');
            out.push_str(&value.to_string());
            out.push(' ');
        }
    }

    pub fn format(text: impl AsRef<str>, tags: u16, span: Option<&Span>) -> String {
        let mut out = String::new();

        for (bit, tag) in TAGS {
            if tags & *bit != 0 {
                out.push('<');
                out.push_str(tag);
                out.push('>');
            }
        }

        if let Some(span) = span {
            out.push_str("<span ");
            attr(&mut out, "foreground", &span.foreground);
            attr(&mut out, "background", &span.background);
            attr(&mut out, "font_desc", &span.font_desc);
            attr(&mut out, "weight", &span.weight);
            attr_i32(&mut out, "size", span.size);
            attr(&mut out, "style", &span.style);
            attr(&mut out, "underline", &span.underline);
            attr_i32(&mut out, "strikethrough", span.strikethrough);
            attr_i32(&mut out, "rise", span.rise);
            attr_i32(&mut out, "letter_spacing", span.letter_spacing);
            if let Some(scale) = span.scale {
                out.push_str("scale=");
                out.push_str(&format!("{scale:.6}"));
                out.push(' ');
            }
            out.push('>');
        }

        out.push_str(&escape_markup(text.as_ref()));

        if span.is_some() {
            out.push_str("</span>");
        }

        for (bit, tag) in TAGS.iter().rev() {
            if tags & *bit != 0 {
                out.push_str("</");
                out.push_str(tag);
                out.push('>');
            }
        }

        out
    }
}

#[macro_export]
macro_rules! pango_span {
    ($color:expr) => {
        $crate::pango::Span::default().foreground($color)
    };
}

#[macro_export]
macro_rules! pango_text {
    ($span:expr, $tags:expr, $($arg:tt)*) => {
        $crate::pango::format(format!($($arg)*), $tags, Some(&$span))
    };
}

pub mod i3bar {
    use super::{Write, json_escape};
    use std::io;

    #[derive(Clone, Debug, Default)]
    pub struct Block {
        pub full_text: String,
        pub short_text: Option<String>,
        pub color: Option<String>,
        pub background: Option<String>,
        pub border: Option<String>,
        pub border_top: Option<i32>,
        pub border_right: Option<i32>,
        pub border_bottom: Option<i32>,
        pub border_left: Option<i32>,
        pub min_width: Option<MinWidth>,
        pub align: Option<String>,
        pub urgent: Option<bool>,
        pub name: Option<String>,
        pub instance: Option<String>,
        pub separator: Option<bool>,
        pub separator_block_width: Option<i32>,
        pub markup: Option<String>,
    }

    #[derive(Clone, Debug)]
    pub enum MinWidth {
        Pixels(i32),
        Text(String),
    }

    impl Block {
        pub fn new(full_text: impl Into<String>) -> Self {
            Self {
                full_text: full_text.into(),
                ..Self::default()
            }
        }

        pub fn pango(full_text: impl Into<String>) -> Self {
            let mut block = Self::new(full_text);
            block.markup = Some("pango".to_string());
            block
        }

        #[allow(unused_assignments)]
        pub fn to_json_line(&self) -> String {
            let mut out = String::from("{");
            let mut first = true;

            macro_rules! sep {
                () => {{
                    if !first {
                        out.push_str(", ");
                    }
                    first = false;
                }};
            }

            macro_rules! string_field {
                ($name:literal, $value:expr) => {{
                    if let Some(value) = $value.as_ref().filter(|v| !v.is_empty()) {
                        sep!();
                        out.push('"');
                        out.push_str($name);
                        out.push_str("\": \"");
                        out.push_str(&json_escape(value));
                        out.push('"');
                    }
                }};
            }

            macro_rules! int_field {
                ($name:literal, $value:expr) => {{
                    if let Some(value) = $value {
                        sep!();
                        out.push('"');
                        out.push_str($name);
                        out.push_str("\": ");
                        out.push_str(&value.to_string());
                    }
                }};
            }

            macro_rules! bool_field {
                ($name:literal, $value:expr) => {{
                    if let Some(value) = $value {
                        sep!();
                        out.push('"');
                        out.push_str($name);
                        out.push_str("\": ");
                        out.push_str(if value { "true" } else { "false" });
                    }
                }};
            }

            let text = if self.full_text.is_empty() {
                "NULL"
            } else {
                &self.full_text
            };
            sep!();
            out.push_str("\"full_text\": \"");
            out.push_str(&json_escape(text));
            out.push('"');

            string_field!("short_text", self.short_text);
            string_field!("color", self.color);
            string_field!("background", self.background);
            string_field!("border", self.border);
            int_field!("border_top", self.border_top);
            int_field!("border_right", self.border_right);
            int_field!("border_bottom", self.border_bottom);
            int_field!("border_left", self.border_left);
            if let Some(min_width) = &self.min_width {
                match min_width {
                    MinWidth::Pixels(value) => {
                        sep!();
                        out.push_str("\"min_width\": ");
                        out.push_str(&value.to_string());
                    }
                    MinWidth::Text(value) if !value.is_empty() => {
                        sep!();
                        out.push_str("\"min_width\": \"");
                        out.push_str(&json_escape(value));
                        out.push('"');
                    }
                    MinWidth::Text(_) => {}
                }
            }
            string_field!("align", self.align);
            bool_field!("urgent", self.urgent);
            string_field!("name", self.name);
            string_field!("instance", self.instance);
            bool_field!("separator", self.separator);
            int_field!("separator_block_width", self.separator_block_width);
            string_field!("markup", self.markup);

            out.push_str("}\n");
            out
        }
    }

    pub fn emit(block: &Block) -> io::Result<()> {
        let mut stdout = io::stdout().lock();
        stdout.write_all(block.to_json_line().as_bytes())?;
        stdout.flush()
    }
}

pub mod braille {
    #[derive(Clone, Copy, Debug)]
    pub struct CpuSample {
        pub scalar: f64,
        pub chr: char,
    }

    impl Default for CpuSample {
        fn default() -> Self {
            Self {
                scalar: 1.0,
                chr: '⣀',
            }
        }
    }

    pub const TABLE_STR: &str = "⠀⠁⠂⠃⠄⠅⠆⠇⡀⡁⡂⡃⡄⡅⡆⡇\
         ⠈⠉⠊⠋⠌⠍⠎⠏⡈⡉⡊⡋⡌⡍⡎⡏\
         ⠐⠑⠒⠓⠔⠕⠖⠗⡐⡑⡒⡓⡔⡕⡖⡗\
         ⠘⠙⠚⠛⠜⠝⠞⠟⡘⡙⡚⡛⡜⡝⡞⡟\
         ⠠⠡⠢⠣⠤⠥⠦⠧⡠⡡⡢⡣⡤⡥⡦⡧\
         ⠨⠩⠪⠫⠬⠭⠮⠯⡨⡩⡪⡫⡬⡭⡮⡯\
         ⠰⠱⠲⠳⠴⠵⠶⠷⡰⡱⡲⡳⡴⡵⡶⡷\
         ⠸⠹⠺⠻⠼⠽⠾⠿⡸⡹⡺⡻⡼⡽⡾⡿\
         ⢀⢁⢂⢃⢄⢅⢆⢇⣀⣁⣂⣃⣄⣅⣆⣇\
         ⢈⢉⢊⢋⢌⢍⢎⢏⣈⣉⣊⣋⣌⣍⣎⣏\
         ⢐⢑⢒⢓⢔⢕⢖⢗⣐⣑⣒⣓⣔⣕⣖⣗\
         ⢘⢙⢚⢛⢜⢝⢞⢟⣘⣙⣚⣛⣜⣝⣞⣟\
         ⢠⢡⢢⢣⢤⢥⢦⢧⣠⣡⣢⣣⣤⣥⣦⣧\
         ⢨⢩⢪⢫⢬⢭⢮⢯⣨⣩⣪⣫⣬⣭⣮⣯\
         ⢰⢱⢲⢳⢴⢵⢶⢷⣰⣱⣲⣳⣴⣵⣶⣷\
         ⢸⢹⢺⢻⢼⢽⢾⢿⣸⣹⣺⣻⣼⣽⣾⣿";

    pub fn table(index: u8) -> char {
        TABLE_STR.chars().nth(index as usize).unwrap_or('⠀')
    }

    const R4: u8 = 8 | 128 | 64 | 32 | 16;
    const R3: u8 = 8 | 128 | 64 | 32;
    const R2: u8 = 8 | 128 | 64;
    const R1: u8 = 8 | 128;
    const L1: u8 = 8 | 128;
    const L2: u8 = 8 | 128 | 4;
    const L3: u8 = 8 | 128 | 4 | 2;
    const L4: u8 = 8 | 128 | 4 | 2 | 1;

    pub fn classify(v1: f64, v2: f64) -> u8 {
        let mut c = 0;
        c |= if v1 < 25.0 {
            L1
        } else if v1 < 50.0 {
            L2
        } else if v1 < 75.0 {
            L3
        } else {
            L4
        };
        c |= if v2 < 25.0 {
            R1
        } else if v2 < 50.0 {
            R2
        } else if v2 < 75.0 {
            R3
        } else {
            R4
        };
        c
    }

    #[derive(Debug, Default)]
    pub struct ChartState {
        current_temp_min: f64,
        current_temp_max: f64,
    }

    impl ChartState {
        pub fn write_cpu_samples(
            &mut self,
            out: &mut [CpuSample],
            data: &[CpuSample],
            dmin: f64,
            dmax: f64,
        ) -> usize {
            let heat_rate = 0.9;
            let cool_rate = 0.05;

            if dmax >= 0.0 && dmin >= 0.0 {
                self.current_temp_min = dmin;
                self.current_temp_max = dmax;
            } else if let Some(first) = data.first() {
                let mut local_min = first.scalar;
                let mut local_max = first.scalar;
                for sample in data {
                    local_min = local_min.min(sample.scalar);
                    local_max = local_max.max(sample.scalar);
                }

                if local_max > self.current_temp_max {
                    self.current_temp_max = lerp(self.current_temp_max, local_max, heat_rate);
                } else {
                    self.current_temp_max = lerp(self.current_temp_max, local_max, cool_rate);
                }

                if local_min < self.current_temp_min {
                    self.current_temp_min = lerp(self.current_temp_min, local_min, heat_rate);
                } else {
                    self.current_temp_min = lerp(self.current_temp_min, local_min, cool_rate);
                }
            }

            let denom = self.current_temp_max - self.current_temp_min;
            let mut written = 0;
            let mut input_idx = 0;
            while written < out.len() && input_idx < data.len() {
                let s1 = data[input_idx];
                let s2 = data.get(input_idx + 1).copied().unwrap_or(s1);
                let perc1 = if denom.abs() < f64::EPSILON {
                    0.0
                } else {
                    ((s1.scalar - self.current_temp_min) / denom) * 100.0
                };
                let perc2 = if denom.abs() < f64::EPSILON {
                    0.0
                } else {
                    ((s2.scalar - self.current_temp_min) / denom) * 100.0
                };
                let code = classify(perc1, perc2);
                out[written] = CpuSample {
                    scalar: s1.scalar.max(s2.scalar),
                    chr: table(code),
                };
                written += 1;
                input_idx += 2;
            }
            written
        }
    }

    fn lerp(v0: f64, v1: f64, t: f64) -> f64 {
        (1.0 - t) * v0 + t * v1
    }
}

pub mod platform {
    #[cfg(feature = "net")]
    use std::ffi::CStr;
    use std::io;
    use std::mem::MaybeUninit;
    use std::os::fd::RawFd;
    use std::path::Path;
    use std::time::{Duration, Instant};

    #[derive(Clone, Copy, Debug, Default)]
    pub struct DiskUsage {
        pub total: u64,
        pub free: u64,
        pub avail: u64,
        pub used_free: u64,
        pub used_avail: u64,
        pub free_perc: f64,
        pub avail_perc: f64,
    }

    pub fn statvfs_usage(path: impl AsRef<Path>) -> io::Result<DiskUsage> {
        use std::os::unix::ffi::OsStrExt;

        let c_path = std::ffi::CString::new(path.as_ref().as_os_str().as_bytes())?;
        let mut vfs = MaybeUninit::<libc::statvfs>::uninit();
        let rc = unsafe { libc::statvfs(c_path.as_ptr(), vfs.as_mut_ptr()) };
        if rc != 0 {
            return Err(io::Error::last_os_error());
        }
        let vfs = unsafe { vfs.assume_init() };
        let total = vfs.f_blocks.saturating_mul(vfs.f_frsize);
        let free = vfs.f_bfree.saturating_mul(vfs.f_frsize);
        let avail = vfs.f_bavail.saturating_mul(vfs.f_frsize);
        let used_free = total.saturating_sub(free);
        let used_avail = total.saturating_sub(avail);
        let denom = if total == 0 { 1.0 } else { total as f64 };
        Ok(DiskUsage {
            total,
            free,
            avail,
            used_free,
            used_avail,
            free_perc: used_free as f64 / denom * 100.0,
            avail_perc: used_avail as f64 / denom * 100.0,
        })
    }

    pub fn select_readable(fd: RawFd, timeout: Duration) -> io::Result<bool> {
        let mut rfds = unsafe { MaybeUninit::<libc::fd_set>::zeroed().assume_init() };
        unsafe {
            libc::FD_ZERO(&mut rfds);
            libc::FD_SET(fd, &mut rfds);
        }

        let mut tv = libc::timeval {
            tv_sec: timeout.as_secs() as libc::time_t,
            tv_usec: timeout.subsec_micros() as libc::suseconds_t,
        };
        loop {
            let rc = unsafe {
                libc::select(
                    fd + 1,
                    &mut rfds,
                    std::ptr::null_mut(),
                    std::ptr::null_mut(),
                    &mut tv,
                )
            };
            if rc < 0 {
                let err = io::Error::last_os_error();
                if err.kind() == io::ErrorKind::Interrupted {
                    continue;
                }
                return Err(err);
            }
            return Ok(rc > 0);
        }
    }

    pub fn local_tm() -> libc::tm {
        let mut now = unsafe { libc::time(std::ptr::null_mut()) };
        let mut tm = unsafe { MaybeUninit::<libc::tm>::zeroed().assume_init() };
        unsafe {
            libc::localtime_r(&mut now, &mut tm);
        }
        tm
    }
    pub fn poll(fds: &mut [libc::pollfd], timeout: Option<Duration>) -> io::Result<usize> {
        let deadline = timeout.map(|timeout| Instant::now() + timeout);
        loop {
            let timeout_ms = match deadline {
                None => -1,
                Some(deadline) => {
                    let remaining = deadline.saturating_duration_since(Instant::now());
                    if remaining.is_zero() {
                        0
                    } else {
                        remaining.as_millis().max(1).min(i32::MAX as u128) as i32
                    }
                }
            };
            let rc = unsafe {
                libc::poll(fds.as_mut_ptr(), fds.len() as libc::nfds_t, timeout_ms)
            };
            if rc < 0 {
                let err = io::Error::last_os_error();
                if err.kind() == io::ErrorKind::Interrupted {
                    continue;
                }
                return Err(err);
            }
            if rc == 0 && deadline.is_some_and(|deadline| Instant::now() < deadline) {
                continue;
            }
            return Ok(rc as usize);
        }
    }

    pub fn set_nonblocking(fd: RawFd) -> io::Result<()> {
        let flags = unsafe { libc::fcntl(fd, libc::F_GETFL) };
        if flags < 0 {
            return Err(io::Error::last_os_error());
        }
        let rc = unsafe { libc::fcntl(fd, libc::F_SETFL, flags | libc::O_NONBLOCK) };
        if rc < 0 {
            return Err(io::Error::last_os_error());
        }
        Ok(())
    }

    pub fn so_error(fd: RawFd) -> io::Result<()> {
        let mut err: libc::c_int = 0;
        let mut len = std::mem::size_of::<libc::c_int>() as libc::socklen_t;
        let rc = unsafe {
            libc::getsockopt(
                fd,
                libc::SOL_SOCKET,
                libc::SO_ERROR,
                &mut err as *mut libc::c_int as *mut libc::c_void,
                &mut len,
            )
        };
        if rc < 0 {
            return Err(io::Error::last_os_error());
        }
        if err != 0 {
            return Err(io::Error::from_raw_os_error(err));
        }
        Ok(())
    }

    #[cfg(feature = "net")]
    pub(crate) unsafe fn cstr(ptr: *const libc::c_char) -> String {
        if ptr.is_null() {
            String::new()
        } else {
            unsafe { CStr::from_ptr(ptr).to_string_lossy().into_owned() }
        }
    }
}

pub mod click {
    #[derive(Clone, Debug, Default, Eq, PartialEq)]
    pub struct Click {
        pub name: Option<String>,
        pub instance: Option<String>,
        pub button: i32,
        pub x: i32,
        pub y: i32,
        pub relative_x: i32,
        pub relative_y: i32,
        pub output_x: i32,
        pub output_y: i32,
        pub width: i32,
        pub height: i32,
    }

    pub const LCLICK: i32 = 1;
    pub const MCLICK: i32 = 2;
    pub const RCLICK: i32 = 3;
    pub const WHEELUP: i32 = 4;
    pub const WHEELDOWN: i32 = 5;

    pub fn parse_click(input: &str) -> Click {
        Click {
            name: json_string(input, "name"),
            instance: json_string(input, "instance"),
            button: json_i32(input, "button").unwrap_or_default(),
            x: json_i32(input, "x").unwrap_or_default(),
            y: json_i32(input, "y").unwrap_or_default(),
            relative_x: json_i32(input, "relative_x").unwrap_or_default(),
            relative_y: json_i32(input, "relative_y").unwrap_or_default(),
            output_x: json_i32(input, "output_x").unwrap_or_default(),
            output_y: json_i32(input, "output_y").unwrap_or_default(),
            width: json_i32(input, "width").unwrap_or_default(),
            height: json_i32(input, "height").unwrap_or_default(),
        }
    }

    fn key_pos(input: &str, key: &str) -> Option<usize> {
        let needle = format!("\"{key}\"");
        input
            .find(&needle)
            .and_then(|idx| input[idx..].find(':').map(|colon| idx + colon + 1))
    }

    fn json_i32(input: &str, key: &str) -> Option<i32> {
        let mut rest = input.get(key_pos(input, key)?..)?.trim_start();
        if let Some(stripped) = rest.strip_prefix('-') {
            rest = stripped;
            let digits = rest.chars().take_while(|c| c.is_ascii_digit()).count();
            return rest.get(..digits)?.parse::<i32>().ok().map(|v| -v);
        }
        let digits = rest.chars().take_while(|c| c.is_ascii_digit()).count();
        rest.get(..digits)?.parse().ok()
    }

    fn json_string(input: &str, key: &str) -> Option<String> {
        let mut chars = input.get(key_pos(input, key)?..)?.trim_start().chars();
        if chars.next()? != '"' {
            return None;
        }
        let mut out = String::new();
        let mut escaped = false;
        for ch in chars {
            if escaped {
                out.push(match ch {
                    '"' => '"',
                    '\\' => '\\',
                    '/' => '/',
                    'n' => '\n',
                    'r' => '\r',
                    't' => '\t',
                    'b' => '\u{0008}',
                    'f' => '\u{000c}',
                    other => other,
                });
                escaped = false;
            } else if ch == '\\' {
                escaped = true;
            } else if ch == '"' {
                return Some(out);
            } else {
                out.push(ch);
            }
        }
        None
    }
    /// `None` if `width <= 0`, `cells == 0`, `relative_x < 0`, or `relative_x > width`.
    /// `relative_x == width` is the last cell. Arithmetic is `i64`.
    pub fn cell_at(click: &Click, cells: usize) -> Option<usize> {
        let width = i64::from(click.width);
        let relative_x = i64::from(click.relative_x);
        let cells = cells as i64;
        if width <= 0 || cells == 0 || relative_x < 0 || relative_x > width {
            return None;
        }
        let idx = relative_x.saturating_mul(cells) / width;
        Some(idx.min(cells - 1) as usize)
    }
}

pub mod text {
    /// Collapse each whitespace/control run to one space. Every other char
    /// outside printable ASCII (`0x20..=0x7E`) becomes `?`.
    pub fn sanitize_ascii(s: &str) -> String {
        let mut out = String::with_capacity(s.len());
        let mut in_run = false;
        for c in s.chars() {
            if c.is_whitespace() || c.is_control() {
                if !in_run {
                    out.push(' ');
                    in_run = true;
                }
            } else {
                in_run = false;
                out.push(if c.is_ascii() { c } else { '?' });
            }
        }
        out
    }

    /// Printable ASCII (`0x20..=0x7E`) is 1 even if listed in `wide`.
    /// Control is 0. A non-ASCII char in `wide` is 2. Anything else is 1.
    pub fn cell_width(c: char, wide: &[char]) -> usize {
        if ('\u{20}'..='\u{7e}').contains(&c) {
            1
        } else if c.is_control() {
            0
        } else if wide.contains(&c) {
            2
        } else {
            1
        }
    }

    pub fn cells(s: &str, wide: &[char]) -> usize {
        s.chars().map(|c| cell_width(c, wide)).sum()
    }
}

pub mod widget {
    use std::time::{Duration, Instant};

    use crate::click::Click;
    use crate::pango::Span;
    use crate::text;

    pub struct Expander {
        hold: Duration,
        until: Option<Instant>,
    }

    impl Expander {
        pub fn new(hold: Duration) -> Self {
            Self { hold, until: None }
        }

        pub fn expand(&mut self, now: Instant) {
            self.until = Some(now + self.hold);
        }

        /// Extend the hold if currently expanded. No-op otherwise.
        pub fn touch(&mut self, now: Instant) {
            if self.until.is_some_and(|until| now < until) {
                self.until = Some(now + self.hold);
            }
        }

        pub fn collapse(&mut self) {
            self.until = None;
        }

        /// Collapses lazily when `now >= until`.
        pub fn expanded(&mut self, now: Instant) -> bool {
            match self.until {
                Some(until) if now < until => true,
                Some(_) => {
                    self.until = None;
                    false
                }
                None => false,
            }
        }

        pub fn remaining(&self, now: Instant) -> Option<Duration> {
            let until = self.until?;
            if now < until {
                Some(until.saturating_duration_since(now))
            } else {
                None
            }
        }
    }

    pub struct Segment<T> {
        tag: T,
        runs: Vec<(String, Span)>,
        cells: usize,
    }

    pub struct SegmentBuilder<T> {
        tag: Option<T>,
        runs: Vec<(String, Span)>,
        cells: usize,
        wide: &'static [char],
    }

    impl<T> SegmentBuilder<T> {
        fn empty(wide: &'static [char]) -> Self {
            Self {
                tag: None,
                runs: Vec::new(),
                cells: 0,
                wide,
            }
        }

        pub fn run(&mut self, text: &str, span: Span) -> &mut Self {
            if self.tag.is_none() {
                return self;
            }
            self.cells += text::cells(text, self.wide);
            self.runs.push((text.to_string(), span));
            self
        }
    }

    pub struct Row<T> {
        segs: Vec<Segment<T>>,
        wide: &'static [char],
        building: SegmentBuilder<T>,
    }

    impl<T: Copy + Eq> Row<T> {
        pub fn new(wide: &'static [char]) -> Self {
            Self {
                segs: Vec::new(),
                wide,
                building: SegmentBuilder::empty(wide),
            }
        }

        pub fn seg(&mut self, tag: T) -> &mut SegmentBuilder<T> {
            self.flush();
            self.building.tag = Some(tag);
            self.building.runs.clear();
            self.building.cells = 0;
            self.building.wide = self.wide;
            &mut self.building
        }

        pub fn cells(&self) -> usize {
            self.segs.iter().map(|seg| seg.cells).sum::<usize>() + self.building.cells
        }

        pub fn layout(&self) -> Vec<(T, usize)> {
            let mut out: Vec<(T, usize)> =
                self.segs.iter().map(|seg| (seg.tag, seg.cells)).collect();
            if let Some(tag) = self.building.tag {
                out.push((tag, self.building.cells));
            }
            out
        }

        pub fn markup(&self) -> String {
            let mut out = String::new();
            for (text, span) in self.runs() {
                out.push_str(&crate::pango::format(text, 0, Some(span)));
            }
            out
        }

        pub fn hit(&self, click: &Click) -> Option<T> {
            let idx = crate::click::cell_at(click, self.cells())?;
            let mut acc = 0usize;
            for (tag, cells) in self.layout() {
                let next = acc + cells;
                if cells > 0 && idx < next {
                    return Some(tag);
                }
                acc = next;
            }
            None
        }

        fn flush(&mut self) {
            if let Some(tag) = self.building.tag.take() {
                let runs = std::mem::take(&mut self.building.runs);
                let cells = std::mem::take(&mut self.building.cells);
                self.segs.push(Segment { tag, runs, cells });
            }
        }

        fn runs(&self) -> impl Iterator<Item = (&str, &Span)> {
            self.segs
                .iter()
                .flat_map(|seg| seg.runs.iter())
                .chain(self.building.runs.iter())
                .map(|(text, span)| (text.as_str(), span))
        }
    }

    /// Floor modulo. `current = None` uses base `-step`, so either direction
    /// lands on 0. `len == 0` returns `None`.
    pub fn cycle_index(len: usize, current: Option<usize>, step: i32) -> Option<usize> {
        if len == 0 {
            return None;
        }
        let len = len as i128;
        let step = i128::from(step);
        let base = match current {
            Some(index) => index as i128,
            None => -step,
        };
        let idx = ((base + step) % len + len) % len;
        Some(idx as usize)
    }
}

pub mod volume {
    pub fn paint_slider(width: usize, volume: i32) -> String {
        let mut slider = vec!['⠶'; width];
        if width == 0 {
            return String::new();
        }
        let idxf = ((volume as f64 * width as f64) / 100.0).ceil();
        let idx = idxf.max(0.0).min((width - 1) as f64) as usize;
        slider[idx] = '⣿';
        slider.into_iter().collect()
    }
}

#[cfg(feature = "net")]
pub mod net {
    use std::fs;
    use std::io;
    use std::net::{Ipv4Addr, Ipv6Addr};
    use std::time::Duration;

    #[derive(Clone, Debug, Default)]
    pub struct IfStats {
        pub ipv4: String,
        pub ipv6: String,
        pub rx_bytes: u64,
        pub tx_bytes: u64,
        pub rx_rate: u64,
        pub tx_rate: u64,
    }

    #[repr(C)]
    struct RtnlLinkStats {
        rx_packets: u32,
        tx_packets: u32,
        rx_bytes: u32,
        tx_bytes: u32,
        rx_errors: u32,
        tx_errors: u32,
        rx_dropped: u32,
        tx_dropped: u32,
        multicast: u32,
        collisions: u32,
        rx_length_errors: u32,
        rx_over_errors: u32,
        rx_crc_errors: u32,
        rx_frame_errors: u32,
        rx_fifo_errors: u32,
        rx_missed_errors: u32,
        tx_aborted_errors: u32,
        tx_carrier_errors: u32,
        tx_fifo_errors: u32,
        tx_heartbeat_errors: u32,
        tx_window_errors: u32,
        rx_compressed: u32,
        tx_compressed: u32,
        rx_nohandler: u32,
    }

    pub fn iface_stats(iface: &str, sleep: Duration) -> IfStats {
        let mut out = read_getifaddrs(iface).unwrap_or_default();
        let (rx1, tx1) = if out.rx_bytes != 0 || out.tx_bytes != 0 {
            (out.rx_bytes, out.tx_bytes)
        } else {
            read_sysfs_bytes(iface).unwrap_or_default()
        };
        std::thread::sleep(sleep);
        let second = read_getifaddrs(iface).ok();
        let (rx2, tx2) = second
            .as_ref()
            .filter(|s| s.rx_bytes != 0 || s.tx_bytes != 0)
            .map(|s| (s.rx_bytes, s.tx_bytes))
            .or_else(|| read_sysfs_bytes(iface).ok())
            .unwrap_or((rx1, tx1));

        if out.ipv4.is_empty()
            && let Some(second) = second
        {
            out.ipv4 = second.ipv4;
            out.ipv6 = second.ipv6;
        }

        out.rx_bytes = rx2;
        out.tx_bytes = tx2;

        out.rx_rate = rx2.saturating_sub(rx1);
        out.tx_rate = tx2.saturating_sub(tx1);

        if out.ipv4.is_empty() {
            out.ipv4 = "N/A".to_string();
        }
        out
    }

    fn read_sysfs_bytes(iface: &str) -> io::Result<(u64, u64)> {
        let rx = fs::read_to_string(format!("/sys/class/net/{iface}/statistics/rx_bytes"))?
            .trim()
            .parse()
            .unwrap_or(0);

        let tx = fs::read_to_string(format!("/sys/class/net/{iface}/statistics/tx_bytes"))?
            .trim()
            .parse()
            .unwrap_or(0);

        Ok((rx, tx))
    }

    fn read_getifaddrs(iface: &str) -> io::Result<IfStats> {
        let mut ifap: *mut libc::ifaddrs = std::ptr::null_mut();
        let rc = unsafe { libc::getifaddrs(&mut ifap) };

        if rc != 0 {
            return Err(io::Error::last_os_error());
        }

        let mut out = IfStats::default();
        let mut cur = ifap;

        while !cur.is_null() {
            let ifa = unsafe { &*cur };
            let name = unsafe { crate::platform::cstr(ifa.ifa_name) };

            if name == iface && !ifa.ifa_addr.is_null() {
                let family = unsafe { (*ifa.ifa_addr).sa_family as i32 };

                match family {
                    libc::AF_INET => {
                        let addr = unsafe { *(ifa.ifa_addr as *const libc::sockaddr_in) };
                        out.ipv4 = Ipv4Addr::from(u32::from_be(addr.sin_addr.s_addr)).to_string();
                    }
                    libc::AF_INET6 => {
                        let addr = unsafe { *(ifa.ifa_addr as *const libc::sockaddr_in6) };
                        out.ipv6 = Ipv6Addr::from(addr.sin6_addr.s6_addr).to_string();
                    }
                    libc::AF_PACKET if !ifa.ifa_data.is_null() => {
                        let stats = unsafe { &*(ifa.ifa_data as *const RtnlLinkStats) };
                        out.rx_bytes = stats.rx_bytes as u64;
                        out.tx_bytes = stats.tx_bytes as u64;
                    }
                    _ => {}
                }
            }
            cur = ifa.ifa_next;
        }

        unsafe {
            libc::freeifaddrs(ifap);
        }
        Ok(out)
    }
}

#[cfg(feature = "net")]
pub mod weather {
    /// Where the weather is, from `WEATHER_LAT` and `WEATHER_LON`. i3blocks passes
    /// any property of a block to its command as an environment variable.
    pub fn location() -> Option<(f64, f64)> {
        let coordinate = |key| std::env::var(key).ok()?.trim().parse::<f64>().ok();
        Some((coordinate("WEATHER_LAT")?, coordinate("WEATHER_LON")?))
    }

    pub fn current_temperature_2m(timeout_seconds: u64) -> Option<f64> {
        if crate::no_net() {
            return None;
        }

        let Some((latitude, longitude)) = location() else {
            static ONCE: std::sync::Once = std::sync::Once::new();
            ONCE.call_once(|| eprintln!("no weather: set WEATHER_LAT and WEATHER_LON"));
            return None;
        };
        let url = format!(
            "https://api.open-meteo.com/v1/forecast/?latitude={latitude:.7}&longitude={longitude:.6}&current=temperature_2m",
        );

        let response = minreq::get(url).with_timeout(timeout_seconds).send().ok()?;
        let body = response.as_str().ok()?;
        parse_temperature_2m(body)
    }

    pub fn parse_temperature_2m(body: &str) -> Option<f64> {
        let body: serde_json::Value = serde_json::from_str(body).ok()?;
        body.get("current")?.get("temperature_2m")?.as_f64()
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct HumanSize {
    pub value: f64,
    pub suffix: char,
    pub precision: usize,
}

pub fn truncate_precision(x: f64, precision: usize) -> f64 {
    let factor = 10f64.powi(precision as i32);
    (x * factor).floor() / factor
}

pub fn human_size(bytes: u64) -> HumanSize {
    const SUFFIXES: &[char] = &['B', 'K', 'M', 'G', 'T', 'P'];
    let mut idx = 0;
    let mut value = bytes as f64;

    while idx < SUFFIXES.len() - 1 {
        if value < 100.0 {
            if idx == 0 {
                return HumanSize {
                    value,
                    suffix: SUFFIXES[idx],
                    precision: 0,
                };
            }
            let precision = if value < 10.0 { 2 } else { 1 };
            return HumanSize {
                value: truncate_precision(value, precision),
                suffix: SUFFIXES[idx],
                precision,
            };
        }
        value /= 1000.0;
        idx += 1;
    }

    HumanSize {
        value: truncate_precision(value, 2),
        suffix: SUFFIXES[idx],
        precision: 2,
    }
}

pub fn sleep_tick() {
    std::thread::sleep(USLEEP_FOR);
}

pub fn json_escape(input: &str) -> String {
    let mut out = String::with_capacity(input.len());
    for ch in input.chars() {
        match ch {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            ch if ch < '\u{20}' => {
                let _ = write!(out, "\\u{:04x}", ch as u32);
            }
            ch => out.push(ch),
        }
    }
    out
}

pub fn escape_markup(input: &str) -> String {
    let mut out = String::with_capacity(input.len());
    for ch in input.chars() {
        match ch {
            '&' => out.push_str("&amp;"),
            '<' => out.push_str("&lt;"),
            '>' => out.push_str("&gt;"),
            '"' => out.push_str("&quot;"),
            '\'' => out.push_str("&apos;"),
            ch => out.push(ch),
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::colors::*;
    use crate::pango::*;

    #[test]
    fn json_uses_i3bar_field_order_and_escaping() {
        let mut block = i3bar::Block::new("a\"b\\c");
        block.color = Some("#ffffff".to_string());
        block.separator = Some(false);
        block.markup = Some("pango".to_string());

        assert_eq!(
            block.to_json_line(),
            "{\"full_text\": \"a\\\"b\\\\c\", \"color\": \"#ffffff\", \"separator\": false, \"markup\": \"pango\"}\n"
        );
    }

    #[test]
    fn pango_nests_tags_and_span_like_c_helper() {
        let span = Span::default().foreground("#d79921");
        assert_eq!(
            pango::format("  1.00°C ", ITAL | SMALL, Some(&span)),
            "<i><small><span foreground=\"#d79921\" >  1.00°C </span></small></i>"
        );
    }

    #[test]
    fn gruvbox_hex_and_gradient_interpolate() {
        assert_eq!(hex(YELLOW), "#d79921");
        let steps = [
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
        assert_eq!(map_to_color(0.0, &steps), GREEN);
        assert_eq!(map_to_color(100.0, &steps), RED);
    }

    #[test]
    fn human_size_matches_c_thresholds() {
        assert_eq!(
            human_size(9),
            HumanSize {
                value: 9.0,
                suffix: 'B',
                precision: 0
            }
        );
        assert_eq!(
            human_size(99_999),
            HumanSize {
                value: 99.9,
                suffix: 'K',
                precision: 1
            }
        );
        assert_eq!(
            human_size(9_999_999),
            HumanSize {
                value: 9.99,
                suffix: 'M',
                precision: 2
            }
        );
    }

    #[test]
    fn braille_classification_maps_to_expected_cells() {
        assert_eq!(braille::table(braille::classify(0.0, 0.0)), '⣀');
        assert_eq!(braille::table(braille::classify(100.0, 100.0)), '⣿');
    }

    #[test]
    fn volume_slider_places_notch_with_ceiling() {
        assert_eq!(volume::paint_slider(4, 0), "⣿⠶⠶⠶");
        assert_eq!(volume::paint_slider(4, 50), "⠶⠶⣿⠶");
        assert_eq!(volume::paint_slider(4, 100), "⠶⠶⠶⣿");
    }

    #[test]
    fn parses_click_fields_without_json_dependency() {
        let click = click::parse_click(
            r#"{"name":"Volume","button":5,"relative_x":10,"width":120,"height":24}"#,
        );
        assert_eq!(click.name.as_deref(), Some("Volume"));
        assert_eq!(click.button, click::WHEELDOWN);
        assert_eq!(click.relative_x, 10);
        assert_eq!(click.width, 120);
        assert_eq!(click.height, 24);
    }

    #[cfg(feature = "net")]
    #[test]
    fn parses_open_meteo_temperature() {
        let json = r#"{
            "current_units":{"time":"iso8601","interval":"seconds","temperature_2m":"°C"},
            "current":{"time":"x","interval":900,"temperature_2m":17.25}
        }"#;
        assert_eq!(weather::parse_temperature_2m(json), Some(17.25));
    }

    #[cfg(feature = "net")]
    #[test]
    fn rejects_weather_without_current_temperature() {
        assert_eq!(weather::parse_temperature_2m(r#"{"current":{}}"#), None);
    }

    const WIDE: &[char] = &['◯', '◉', '●', '→', '…'];

    fn click_at(relative_x: i32, width: i32) -> click::Click {
        click::Click {
            relative_x,
            width,
            ..click::Click::default()
        }
    }

    #[test]
    fn cells_match_literal_widths() {
        assert_eq!(text::cell_width('A', WIDE), 1);
        assert_eq!(text::cell_width('~', WIDE), 1);
        assert_eq!(text::cell_width(' ', WIDE), 1);
        assert_eq!(text::cell_width('\n', WIDE), 0);
        assert_eq!(text::cell_width('\u{7f}', WIDE), 0);
        assert_eq!(text::cell_width('◯', WIDE), 2);
        assert_eq!(text::cell_width('→', WIDE), 2);
        assert_eq!(text::cell_width('◌', WIDE), 1);
        assert_eq!(text::cell_width('é', WIDE), 1);
        assert_eq!(text::cells("abc", WIDE), 3);
        assert_eq!(text::cells("◯ →", WIDE), 5);
        assert_eq!(text::cells("a\nb", WIDE), 2);
        assert_eq!(text::cells("", WIDE), 0);
    }

    #[test]
    fn cell_at_uses_i64_ratio_and_rejects_bad_geometry() {
        assert_eq!(click::cell_at(&click_at(0, 100), 10), Some(0));
        assert_eq!(click::cell_at(&click_at(50, 100), 10), Some(5));
        assert_eq!(click::cell_at(&click_at(99, 100), 10), Some(9));
        assert_eq!(click::cell_at(&click_at(100, 100), 10), Some(9));
        assert_eq!(click::cell_at(&click_at(101, 100), 10), None);
        assert_eq!(click::cell_at(&click_at(-1, 100), 10), None);
        assert_eq!(click::cell_at(&click_at(0, 0), 10), None);
        assert_eq!(click::cell_at(&click_at(1, -4), 10), None);
        assert_eq!(click::cell_at(&click_at(0, 100), 0), None);
        assert_eq!(click::cell_at(&click_at(1, 23), 23), Some(1));
    }

    #[test]
    fn sanitize_ascii_collapses_controls_and_marks_non_ascii() {
        assert_eq!(text::sanitize_ascii("a\nb"), "a b");
        assert_eq!(text::sanitize_ascii("a\tb"), "a b");
        assert_eq!(text::sanitize_ascii("a\n\t b"), "a b");
        assert_eq!(text::sanitize_ascii("a<b>"), "a<b>");
        assert_eq!(text::sanitize_ascii("<"), "<");
        assert_eq!(text::sanitize_ascii("café"), "caf?");
        assert_eq!(text::sanitize_ascii("a→b"), "a?b");
        assert_eq!(text::sanitize_ascii("  x  "), " x ");
        assert_eq!(text::sanitize_ascii(""), "");
    }

    #[test]
    fn cycle_index_floor_modulo() {
        assert_eq!(widget::cycle_index(0, Some(0), 1), None);
        assert_eq!(widget::cycle_index(0, None, -1), None);
        assert_eq!(widget::cycle_index(3, None, 1), Some(0));
        assert_eq!(widget::cycle_index(3, None, -1), Some(0));
        assert_eq!(widget::cycle_index(3, Some(0), -1), Some(2));
        assert_eq!(widget::cycle_index(3, Some(2), 1), Some(0));
        assert_eq!(widget::cycle_index(3, Some(1), -1), Some(0));
        assert_eq!(widget::cycle_index(5, Some(0), -2), Some(3));
        assert_eq!(widget::cycle_index(4, Some(1), 5), Some(2));
    }

    #[test]
    fn expander_expands_touches_and_collapses_lazily() {
        let hold = std::time::Duration::from_secs(6);
        let t0 = std::time::Instant::now();
        let mut expander = widget::Expander::new(hold);

        assert!(!expander.expanded(t0));
        assert_eq!(expander.remaining(t0), None);
        expander.touch(t0);
        assert!(!expander.expanded(t0));

        expander.expand(t0);
        assert!(expander.expanded(t0));
        assert_eq!(expander.remaining(t0), Some(hold));
        assert!(expander.expanded(t0 + hold - std::time::Duration::from_nanos(1)));
        assert!(!expander.expanded(t0 + hold));
        assert_eq!(expander.remaining(t0 + hold), None);
        assert!(!expander.expanded(t0 + hold + std::time::Duration::from_secs(1)));

        expander.expand(t0);
        expander.touch(t0 + std::time::Duration::from_secs(5));
        assert_eq!(
            expander.remaining(t0 + std::time::Duration::from_secs(5)),
            Some(hold)
        );
        assert!(expander.expanded(t0 + std::time::Duration::from_secs(10)));
        assert!(!expander.expanded(t0 + std::time::Duration::from_secs(11)));

        expander.expand(t0);
        expander.collapse();
        assert!(!expander.expanded(t0));
        assert_eq!(expander.remaining(t0), None);
        expander.touch(t0 + std::time::Duration::from_secs(1));
        assert!(!expander.expanded(t0 + std::time::Duration::from_secs(1)));
    }

    #[test]
    fn row_cells_layout_markup_and_hit() {
        #[derive(Clone, Copy, Debug, PartialEq, Eq)]
        enum Tag {
            Glyph,
            Gap,
            Name,
        }

        let span = pango::Span::default().foreground("#ffffff");
        let mut row = widget::Row::new(WIDE);
        row.seg(Tag::Glyph).run("◯", span.clone());
        row.seg(Tag::Gap).run(" ", span.clone());
        row.seg(Tag::Name).run("hi", span.clone());

        assert_eq!(row.cells(), 5);
        assert_eq!(
            row.layout(),
            vec![(Tag::Glyph, 2), (Tag::Gap, 1), (Tag::Name, 2)]
        );
        assert_eq!(
            row.markup(),
            format!(
                "{}{}{}",
                pango::format("◯", 0, Some(&span)),
                pango::format(" ", 0, Some(&span)),
                pango::format("hi", 0, Some(&span)),
            )
        );

        assert_eq!(row.hit(&click_at(0, 50)), Some(Tag::Glyph));
        assert_eq!(row.hit(&click_at(20, 50)), Some(Tag::Gap));
        assert_eq!(row.hit(&click_at(30, 50)), Some(Tag::Name));
        assert_eq!(row.hit(&click_at(50, 50)), Some(Tag::Name));
        assert_eq!(row.hit(&click_at(51, 50)), None);
        assert_eq!(row.hit(&click_at(-1, 50)), None);
        assert_eq!(row.hit(&click_at(0, 0)), None);
    }
}
