# Datetime

**Versions:** `c` (default), `rs`

Shows the day and date, a season icon and colour, the `HH:MM:SS` time, the hour, minute, and second a second time as three braille characters from `BRAILLE_TABLE` (making it a binary clock too), and a clock-face icon for the current hour. An earlier `bash` version sits in `src/sh/clock.sh`.

## Build and install

```sh
make datetime          # C version -> build/c/datetime
make datetime IMPL=rs  # Rust version -> build/rs/datetime
make install BLOCKS=datetime     # Install the C version
make install BLOCKS=datetime:rs  # or the Rust one
```

i3blocks entry:

```ini
[Time]
command=$HOME/.config/i3blocks/blocks/datetime
interval=persist
format=json
```

## C vs Rust

The Rust version also fetches the current temperature from Open-Meteo every 120 ticks and prepends it in small italic yellow text. Set `WEATHER_LAT` and `WEATHER_LON` in the environment (or directly under `[Time]` in your i3blocks config, which i3blocks passes to the command); when unset or offline, the Rust clock displays `-1.00°C`.

## On the wall

The unused `printf`-to-`wprintf` macro redefinition from the top of this file hangs in [`gallery/README.md`](../../gallery/README.md). Here is what the clock actually prints with.

### Ordering the Date by Hand
*`strftime` buffer of 24 bytes, unpacked into 14 `%c` conversions.*

The shell ancestor printed `%a %d %b`, and the comment above the C format string still reads `Fri 09 Jan`, but when Shayna wired the indices into `wpomf` they swapped the month to the front so the bar reads `Jan 09 Fri`.

[`exhibits/datetime/src/c/datetime.c:68-100`](src/c/datetime.c#L68-L100) · committed 2026-01-12 to 2026-01-16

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
