# Volume

**Versions:** `c` (default), `rs`

Rests on the bar as a single speaker icon (dimmed when muted, red above 100%, aqua otherwise). Scrolling or clicking opens a 16-character braille slider (`⠶` track, `⣿` notch) with a numeric percentage, which closes back to the icon roughly two seconds later.

Controls (via `wpctl` on `@DEFAULT_AUDIO_SINK@`):

- **Scroll up / down:** change volume by 5%.
- **Right click:** toggle mute.

## Build and install

Requires `wpctl` (WirePlumber) at runtime.

```sh
make volume          # C version -> build/c/volume
make volume IMPL=rs  # Rust version -> build/rs/volume
make install BLOCKS=volume     # Install the C version
make install BLOCKS=volume:rs  # or the Rust one
```

i3blocks entry:

```ini
[Volume]
command=$HOME/.config/i3blocks/blocks/volume
interval=persist
format=json
```

## C vs Rust

Right-clicking a collapsed icon toggles mute and expands the slider in C. In Rust, right-clicking while collapsed toggles mute without opening the slider, matching the spring 2026 rewrite below.

## The unfinished rewrite

`src/c/unfinished/` is a newer C version written in spring 2026, whose last commit message is `"non functional"`. It moves from `select` to `poll`, adds left-click seeking along the slider (`map_relative_index`) and a middle-click volume clamp (`^`), and changes the track character to `⠤`. It keeps its own copies of `common.h`, `i3bar.h`, and `color/` because it was written against them. It compiles.

## On the wall

### One `fscanf`, No `awk`
*`fscanf` on a `popen` pipe, 12 lines.*

The older shell blocks in the other rooms hand their parsing to `awk`. Here `get_volume` reads both the floating-point volume and the mute flag in one `fscanf` call, checking whether the final `D` of `[MUTED]` arrived in `mute_char`.

[`exhibits/volume/src/c/volume.c:38-49`](src/c/volume.c#L38-L49) · committed 2026-01-17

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
