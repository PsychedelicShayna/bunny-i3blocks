# Moon

**Versions:** `py` only

Calculates the Moon's age in UTC from the Julian Day and prints one moon phase emoji (`🌑` through `🌘`).

Unlike the other rooms, this block outputs plain text and exits rather than looping on JSON. Give it an interval and omit `format=json`:

```ini
[Moon]
command=$HOME/.config/i3blocks/blocks/moon
interval=3600
```

## Build and install

Requires Python 3.9 or newer.

```sh
make moon
make install BLOCKS=moon
```

`src/py/moon.py` has no `#!` line. Made executable and run as it is, it goes to the shell, where `import math` turns out to be ImageMagick's screenshot tool waiting for you to click a window. `make` adds `#!/usr/bin/env python3` to its copy in `build/py/moon`.

## On the wall

### The Full Moon KeyError
*Dictionary of 8 lunar phases and two `elif` lines.*

`current_moon_phase()` returns `"Full Moon"` while `phase_icons` files the emoji under `"Full"`, so every full moon fails with `KeyError: 'Full Moon'`. Verified on the night of 23 December 2026, which was one of those nights. For two days every month, the moon disappears from the bar.

[`exhibits/moon/src/py/moon.py:33-42`](src/py/moon.py#L33-L42) · committed 2026-05-19

```python
phase_icons: dict[str, str] = {
    "New Moon": "🌑",
    "Waxing Crescent": "🌒",
    "First Quarter": "🌓",
    "Waxing Gibbous": "🌔",
    "Full": "🌕",
    "Waning Gibbous": "🌖",
    "Last Quarter": "🌗",
    "Waning Crescent": "🌘"
}
```

[`exhibits/moon/src/py/moon.py:59-60`](src/py/moon.py#L59-L60) · committed 2026-05-19

```python
    elif age < 15.76:
        return "Full Moon"
```
