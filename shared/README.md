# Shared

The common plumbing behind the rooms: Shayna's C headers, the `bnuuy-rustblocks` Rust crate, nine original C test files, notes and reference captures, and `block.mk`, the build rules every exhibit includes.

## What lives here

- **`block.mk`**: shared GNU Make rules included by every room. Keeps Shayna's warning flags, passes `-DJSON_MACROS=` so the untouched C builds, copies `private.h.example` to `private.h` if absent and needed, builds Rust via Cargo, and prepends a Python 3 shebang to script copies.
- **`src/c/`**: `pango.h`, `braille.h`, `i3bar.h`, `common.h`, `meteo.h`, `color/` (Gruvbox palette and gradient interpolation), `private.h.example` (Null Island coordinates), and `unused/pango.h` (the retired arena-backed Pango string builder).
- **`src/rs/`**: `lib.rs` (shared library code and unit tests for the Rust blocks) and `anim.rs` (the 4-row braille canvas and mood creatures previewed by [`creatures`](../exhibits/creatures/README.md), plus `lerp_color`, which `eva` borrows).
- **`docs/`**: [`braille-table.md`](docs/braille-table.md), [`json_example.json`](docs/json_example.json), and `reference/*.stdout` captures from the blocks.
- **`tests/rs/smoke.rs`**: checks that the eight blocks translated from C each print one line of JSON with a `full_text` string under `RUSTBLOCKS_ONCE=1 RUSTBLOCKS_NO_NET=1`.

## Shayna's C tests

The nine files in `tests/c/` are small `main()` experiments meant for human eyes rather than an automated suite, so `make -C shared test` (and root `make test`) only checks that the five surviving ones still compile:

- **Compiles (5):** `testcolor.c`, `testgeneric.c`, `stackframe.c`, `test_i3block_click_json.c` (given a symlinked `old/src/include` directory for its `../src/include/i3bar.h` include), and `test_pangov1.c` (built against `unused/pango.h`).
- **Here to be read (4, do not compile):** `pango2.c` (includes a missing `pango2.h`), `pt.c` (targets an intermediate `pango.h` between the retired one and the current one), `testblock.c` (pasted `swprintf` signature), and `testbraille.c` (calls `braille_inline_chart`, no longer in `braille.h`).

## On the wall

### Comma Space
*22 lines of C, three colours prepared.*

Prepares red, green, and blue, overwrites the first byte of the shared static hex buffer, prints two zeroed strings with a comma between them, and returns before the part that actually writes out the colours. Run today, its whole output is `, `.

[`shared/tests/c/testcolor.c:7-28`](tests/c/testcolor.c#L7-L28) · committed 2025-12-30

```c
int main(void) {

    Color a = (Color) { 255, 0, 0 };
    Color b = (Color) { 0, 255, 0 };
    Color c = (Color) { 0, 0, 255 };

    char* hexes[3];
    hexes[0] = rgbx(a);
    hexes[1] = rgbx(b);
    rgbx(c);

    hexes[1][0] = 1;

    char buff[3][9];
    memset(buff, 0, 3 * 4);

    // sprintfhex(buff[0], a);
    // sprintfhex(buff[1], b);

    printf("%s, %s", buff[0], buff[1]);

    return 0;
```
