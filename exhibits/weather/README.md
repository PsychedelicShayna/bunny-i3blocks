# Weather

**Versions:** `c` (default), `rs`

Polls [Open-Meteo](https://open-meteo.com/) every two minutes for `temperature_2m` and prints the temperature in small italic Gruvbox yellow (`%.02lf°C`). An earlier two-line `dash` script calling `wttr.in` sits in `src/sh/weather.sh`.

## Coordinates

- **C version:** reads `LOCATION1_LAT` and `LOCATION1_LON` from `shared/src/c/private.h` at compile time. If `private.h` is missing, `make` copies [`shared/src/c/private.h.example`](../../shared/src/c/private.h.example), which is `0.0, 0.0` (Null Island, in the Gulf of Guinea). `private.h` is gitignored, and the numbers end up inside the compiled binary, so do not share a binary built with your own coordinates.
- **Rust version:** reads `WEATHER_LAT` and `WEATHER_LON` from the environment at runtime (i3blocks exports custom keys from a block's config section as environment variables). When unset or offline, it prints `0.00°C`; when unset, it also says so once on stderr.

## Build and install

The C version requires `libcurl`.

```sh
make weather          # C version -> build/c/weather
make weather IMPL=rs  # Rust version -> build/rs/weather
make install BLOCKS=weather     # Install the C version
make install BLOCKS=weather:rs  # or the Rust one
```

i3blocks entry (with optional Rust coordinate properties):

```ini
[Weather]
command=$HOME/.config/i3blocks/blocks/weather
interval=persist
format=json
# For the Rust version:
# WEATHER_LAT=0.0
# WEATHER_LON=0.0
```
