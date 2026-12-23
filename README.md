# bunny-i3blocks

A small working museum of status bar blocks for [i3blocks](https://github.com/vivien/i3blocks), written by hand in C by Shayna and kept running alongside their Rust counterparts. If you have ever looked at a panel widget and wondered whether it would really be such a hassle to build your own from scratch, this is what happens when someone decides to find out.

Just want a block? Jump straight to [Quick start](#quick-start).

![A museum visitor stands between two paintings: a large dark canvas lettered with a table that is almost entirely NULL, and a scorched canvas splattered with yellow and orange paint, with a small unimpressed face.](gallery/tagmap-cstr.jpg)

*Left: `TAGMAP_CSTR`, [`shared/src/c/pango.h`](shared/src/c/pango.h#L16-L39), lines 16 to 39. 257 entries, 9 in use. The picture was generated; the code on the canvas is Shayna's, line for line.*

## Selected works

Five pieces from the collection. The full catalogue hangs in [`gallery/README.md`](gallery/README.md).

### Detection of the Letter D
*`fscanf` format string and one `char` on the stack, 12 lines.*

To find out whether `wpctl get-volume` appended `[MUTED]`, the volume block scans for `[MUTE%c]` and checks whether `mute_char` is still `'\0'`. If the `D` turns up, the audio sink is muted. It works.

[`exhibits/volume/src/c/volume.c:38-49`](exhibits/volume/src/c/volume.c#L38-L49) · committed 2026-01-17

```c
    char mute_char = '\0';
    int  n         = fscanf(fd, "Volume: %lf [MUTE%c]", &vol, &mute_char);

    pclose(fd);

    if(out != NULL) {
        *out = (int)round(vol * 100);
    }

    if(muted != NULL) {
        *muted = mute_char != '\0';
    }
```

### `wpomf`
*C preprocessor on two static wide-character buffers (128 `wchar_t`s used, allocated four times wider).*

A GNU statement expression that formats wide Pango markup inline for `i3bcat`. The usage note starts with `Usagi:` and names an enum constant from an earlier header; Shayna's comment explains the rest.

[`shared/src/c/pango.h:224-238`](shared/src/c/pango.h#L224-L238) · committed 2026-01-09

```c
// Usagi: wpomf(mkspan(.foreground="red"), PSBT_BOLD, "Hello %s", "World");
// wpomf = (w)ide, (p)ang(o) (m)arkup (f)ormat~ cute!! even if I did force
// the name a little! hehe

#define wpomf(span, tags, format, ...)                                \
    ({                                                                \
        panspan        s = span;                                      \
        static wchar_t buffer[sizeof(wchar_t) * WPOMF_BUFFER_SIZE];   \
        static wchar_t buffer2[sizeof(wchar_t) * WPOMF_BUFFER_SIZE];  \
        memset(buffer, 0, sizeof(wchar_t) * WPOMF_BUFFER_SIZE);       \
        memset(buffer2, 0, sizeof(wchar_t) * WPOMF_BUFFER_SIZE);      \
        swprintf(buffer, WPOMF_BUFFER_SIZE, L"" format, __VA_ARGS__); \
        pango_format(buffer2, WPOMF_BUFFER_SIZE, buffer, tags, &s);   \
        buffer2;                                                      \
    })
```

### Keyword Arguments in C99
*Compound literal and variadic macro, 10 lines.*

`mkspan` fills every field of `panspan` with its default and splices `__VA_ARGS__` at the end, using C99 designated-initialiser overrides to give C named optional arguments. Right below it, `modspan` does the same for updates against an existing span.

[`shared/src/c/pango.h:169-178`](shared/src/c/pango.h#L169-L178) · committed 2026-01-09

```c
#define mkspan(...)                                                          \
    (panspan)                                                                \
    {                                                                        \
        .foreground = PANGO_DEFAULT_CSTR, .background = PANGO_DEFAULT_CSTR,  \
        .font_desc = PANGO_DEFAULT_CSTR, .size = PANGO_DEFAULT_INT,          \
        .weight = PANGO_DEFAULT_CSTR, .style = PANGO_DEFAULT_CSTR,           \
        .underline = PANGO_DEFAULT_CSTR, .strikethrough = PANGO_DEFAULT_INT, \
        .rise = PANGO_DEFAULT_INT, .letter_spacing = PANGO_DEFAULT_INT,      \
        .scale = PANGO_DEFAULT_FLT, __VA_ARGS__                              \
    }
```

### `BRAILLE_TABLE`
*256 patterns in 16 rows of 16, plus the terminator.*

Every 8-dot Unicode braille character packed into a single concatenated wide string literal so any byte indexes straight to its glyph. Shayna noted in `shared/docs/braille-table.md` that laying out the logical mapping from the numerical one took hours.

[`shared/src/c/braille.h:32-50`](shared/src/c/braille.h#L32-L50) · committed 2025-12-29

```c
const wchar_t BRAILLE_TABLE[257] = {
    /* ____0123456789ABCDEF*/
    /*0*/L"⠀⠁⠂⠃⠄⠅⠆⠇⡀⡁⡂⡃⡄⡅⡆⡇"
    /*1*/ "⠈⠉⠊⠋⠌⠍⠎⠏⡈⡉⡊⡋⡌⡍⡎⡏"
    /*2*/ "⠐⠑⠒⠓⠔⠕⠖⠗⡐⡑⡒⡓⡔⡕⡖⡗"
    /*3*/ "⠘⠙⠚⠛⠜⠝⠞⠟⡘⡙⡚⡛⡜⡝⡞⡟"
    /*4*/ "⠠⠡⠢⠣⠤⠥⠦⠧⡠⡡⡢⡣⡤⡥⡦⡧"
    /*5*/ "⠨⠩⠪⠫⠬⠭⠮⠯⡨⡩⡪⡫⡬⡭⡮⡯"
    /*6*/ "⠰⠱⠲⠳⠴⠵⠶⠷⡰⡱⡲⡳⡴⡵⡶⡷"
    /*7*/ "⠸⠹⠺⠻⠼⠽⠾⠿⡸⡹⡺⡻⡼⡽⡾⡿"
    /*8*/ "⢀⢁⢂⢃⢄⢅⢆⢇⣀⣁⣂⣃⣄⣅⣆⣇"
    /*9*/ "⢈⢉⢊⢋⢌⢍⢎⢏⣈⣉⣊⣋⣌⣍⣎⣏"
    /*A*/ "⢐⢑⢒⢓⢔⢕⢖⢗⣐⣑⣒⣓⣔⣕⣖⣗"
    /*B*/ "⢘⢙⢚⢛⢜⢝⢞⢟⣘⣙⣚⣛⣜⣝⣞⣟"
    /*C*/ "⢠⢡⢢⢣⢤⢥⢦⢧⣠⣡⣢⣣⣤⣥⣦⣧"
    /*D*/ "⢨⢩⢪⢫⢬⢭⢮⢯⣨⣩⣪⣫⣬⣭⣮⣯"
    /*E*/ "⢰⢱⢲⢳⢴⢵⢶⢷⣰⣱⣲⣳⣴⣵⣶⣷"
    /*F*/ "⢸⢹⢺⢻⢼⢽⢾⢿⣸⣹⣺⣻⣼⣽⣾⣿"
};
```

### The Reassembled Date
*`strftime` buffer of 24 bytes, dismantled into 14 `%c` conversions.*

The clock formats `%a%d%b%H%M%S` into one buffer, writes `Fri 09 Jan` above the format string, and passes the individual bytes back in to print `Jan 09 Fri` followed by `HH:MM:SS`, each pair annotated with its own letter.

[`exhibits/datetime/src/c/datetime.c:68-100`](exhibits/datetime/src/c/datetime.c#L68-L100) · committed 2026-01-12 to 2026-01-16

```c
        char tf[24] = { 0 };
        strftime(tf, sizeof(tf) / sizeof(tf[0]), "%a%d%b%H%M%S", lt);

        // clang-format off
        i3bcat(
          &i3b,

          wpomf(modspan(psa, .foreground = rgbx(FG_DIM)),
                PAT_ITAL,
                // F r i  0 9  J a n 
                "%c%c%c %c%c %c%c%c",
                // J       a       n
                tf[5],  tf[6],  tf[7],  
                // 0       9
                tf[3],  tf[4],  
                // F       r       i
                tf[0],  tf[1],  tf[2]), 

          wpomf(modspan(psa, .foreground = rgbx(season_colors[lt->tm_mon])),
                PAT_NULL,
                " %s  ",
                seasons[lt->tm_mon]),

          wpomf(modspan(psa, .foreground = rgbx(FG_DIM)),
                PAT_ITAL,
               // 2 3: 5 1: 4 2
                "%c%c:%c%c:%c%c ",
                // H       H
                tf[8],  tf[9],
                // M       M
                tf[10], tf[11],
                // S       S
                tf[12], tf[13]),
```

See the rest in the [full gallery catalogue](gallery/README.md).

## Provenance

Shayna wrote the C blocks by hand between December 2025 and January 2026 (first commit 22 December 2025, with a later rewrite of the volume block in spring 2026), bugs included, along with two memory arenas no block uses, built out of boredom, and the Pango macro headers. Apart from a few tweaks here and there, the Rust versions are AI conversions of that C.

**The C is untouched.** Not a line of Shayna's C has been changed, so every line number in these pages is the original one. Seven of the eight C blocks had stopped compiling under their old Makefile because `color.h` includes `common.h` before `i3bar.h` gets to define `JSON_MACROS`, and `common.h`'s include guard makes that final. The new Makefile defines `-DJSON_MACROS=` on the command line instead so the source can stay as Shayna left it.

## The rooms

| Room | Versions | On the bar |
| --- | --- | --- |
| [`cpu`](exhibits/cpu/README.md) | `c`, `rs` | 32-character braille load chart, percentage, frequency |
| [`gpu`](exhibits/gpu/README.md) | `c`, `rs` | NVIDIA utilisation and temperature via NVML |
| [`memory`](exhibits/memory/README.md) | `c`, `rs` | RAM usage percentage and GiB from `/proc/meminfo` |
| [`disk`](exhibits/disk/README.md) | `c`, `rs` | Read/write throughput for `nvme0n1` and free space for two mounts |
| [`netip`](exhibits/netip/README.md) | `c`, `rs` | Interface traffic, LAN IPv4, and public IPv4 |
| [`volume`](exhibits/volume/README.md) | `c`, `rs` | Icon that opens into a 16-character braille slider on scroll or click |
| [`datetime`](exhibits/datetime/README.md) | `c`, `rs` | Date, season glyph, clock, three-braille binary clock, clock face |
| [`weather`](exhibits/weather/README.md) | `c`, `rs` | Current temperature from Open-Meteo |
| [`moon`](exhibits/moon/README.md) | `py` | Current lunar phase emoji (plain text, not JSON) |
| [`eva`](exhibits/eva/README.md) | `rs` | Pulsing status indicator for Shayna's voice pipeline |
| [`xorg-clients`](exhibits/xorg-clients/README.md) | `rs` (+ `py` helper) | Connected Xorg client count, coloured against the server limit |
| [`creatures`](exhibits/creatures/README.md) | `rs` | Terminal animation preview (not a status bar block) |

Other rooms: [`gallery/`](gallery/README.md) (the full catalogue), [`arena/`](arena/README.md) (two allocators used by no block), and [`shared/`](shared/README.md) (the C headers, the Rust crate, the old C tests, and `block.mk`).

## Quick start

You need GNU `make`, `gcc`, `json-c` and glibc 2.38 or newer for this one. It reads the CPU frequency from `/sys/devices/system/cpu/cpu0/cpufreq/scaling_cur_freq` and crashes where that file is missing, as in many virtual machines; the Rust version shows `0` there instead, and `make install BLOCKS=cpu:rs` builds and installs it in place of the last two lines.

```sh
git clone https://github.com/PsychedelicShayna/bunny-i3blocks
cd bunny-i3blocks
make cpu
make install BLOCKS=cpu
```

Add it to your i3blocks config (the blocks run for ever and speak JSON, hence `persist` and `json`):

```ini
[CPU]
command=$HOME/.config/i3blocks/blocks/cpu
interval=persist
format=json
```

`make install` copies to `BLOCK_DIR` (by default `~/.config/i3blocks/blocks`) and **overwrites** what is already there.

### Build commands

```sh
make                                   # Print help
make list                              # Every piece and the versions it comes in
make cpu                               # Build one piece
make cpu IMPL=rs                       # Build the same piece in Rust
make build BLOCKS="cpu:c volume:rs"    # Build a selection, picking each version
make build SKIP="gpu eva"              # Build everything except these
make install BLOCKS="cpu:c volume:rs"  # Same choices, then copy to BLOCK_DIR
make test                              # Rust tests, arena suite, old C tests compile, excerpts match
```

- `IMPL` defaults to `c`. A room without a C version builds the one it has.
- `BUILD=release` turns on `-O3` for the C builds.
- Outputs go to `build/<version>/<name>`. There is no `make clean`: delete `build/` and `target/`.
- [`config`](config) in the root is Shayna's own config. It expects i3blocks to be started from its folder and the blocks in `blocks/` beside it: `make install BLOCK_DIR=blocks`.

### Requirements

- **Core (C):** GNU `make`, `gcc` (or `clang`), `json-c`, and glibc 2.38 or newer (for `strlcat` and `wcslcat`).
- **Per-block C headers and libraries:**
  - `gpu`: `nvml.h`, which comes with the CUDA toolkit, and `libnvidia-ml`, which comes with the NVIDIA driver (set `NVML_CFLAGS`/`NVML_LIBS` if `pkg-config` does not know where yours live).
  - `netip` and `weather`: `libcurl`.
  - `disk` and `netip`: `libunistring` headers (`<unistdio.h>`, and `<unitypes.h>` for `netip`).
  - `netip`: DPDK headers (`<rte_common.h>` is included and never appears to be used).
  - `volume`: `wpctl` (WirePlumber) at runtime.
- **Rust:** Rust 1.88 or newer with Cargo, and `libnvidia-ml` for `gpu`.
- **`make test`:** all of the Rust requirements, `json-c`, the `libunistring` headers and Python 3.9 or newer. `make test SKIP=gpu` does without `libnvidia-ml`.
- **Python:** 3.9 or newer for `moon`, and 3.10 or newer for `xorg-clients`'s helper (`check-xorg-clients`, which also loads `libX11.so.6` and `libXRes.so.1`).
- **Fonts:** a Nerd Font for the icons.

## C and Rust side by side

Run side by side, both versions printed the same thing except where listed here. Some of these came from reading the code, so there may be more:

- Where the C prints uninitialised memory (`gpu`, `disk`, `netip`), the Rust prints `0` or `N/A`.
- Where a file the C reads is missing (the frequency file for `cpu`, the drive's `stat` for `disk`), the C crashes; the Rust shows `0`.
- At `0%` GPU load, the C prints no digit (`%2.u`); the Rust prints `0`.
- The Rust `datetime` block also shows the temperature.
- `color.h` still has a debugging `printf` for values at or past the middle threshold. If a C block's first reading is that high (GPU at 60 °C, CPU at 50%, 64 GiB of memory in use), it prints before any `wprintf` does, glibc settles on narrow output, and every `wprintf` after that fails: the block shows nothing on the bar until it is restarted. The Rust has no such line.
- Right-clicking a collapsed `volume` block expands the slider in C, and stays collapsed in Rust.

## Rust library

The shared Rust crate in [`Cargo.toml`](Cargo.toml) is still called `bnuuy-rustblocks`. Other projects can depend on it by Git address and revision:

```toml
bnuuy-rustblocks = { git = "https://github.com/PsychedelicShayna/bunny-i3blocks", rev = "<commit>", default-features = false }
```

The default features are `net`, for the blocks that go online, and `nvml`, which builds the `gpu` block and links `libnvidia-ml`.

## Licence

Licensed under the [GNU General Public License v2.0](LICENSE).
