# Eva

**Versions:** `rs` only

Shows what Shayna's `eva-ears` voice pipeline is doing: down (`◯`, dim), muted (`◌ muted`, dim), idle (`◯`, aqua), errored (`● err`, red), or busy, where the circle pulses `◯ → ◉ → ●` between Gruvbox yellow and orange beside a compact label of the active leg (such as `xai·cmpl·composer` or `acp·g`). When the RP-dictation context file reports non-zero cleaner token counts, it appends `↑1.2k ↓0.3k` in dim text.

It is wired to Shayna's own pipeline and of little use to anyone else.

## State files and controls

By default, `eva` reads three files under `/home/shayna/.local/share/eva-ears/`, overridable through environment variables:

- `EVA_STATE_TOML` (`i3eva-state.toml`): liveness PIDs and mute state.
- `EVA_PIPELINE_JSON` (`eva-pipeline-state.json`): stage and active endpoint/model.
- `EVA_RP_CONTEXT` (`eva-rp-context.json`, optional): cleaner token counts.

Clicks trigger Shayna's local tools: left click tails `route.log` with `less +F` in `alacritty`, middle click sends `SIGUSR2` to `route_pid` to clear context, and right click runs `i3eva.py` to toggle mute.

## Build and install

```sh
make eva
make install BLOCKS=eva
```

i3blocks entry:

```ini
[Eva]
command=$HOME/.config/i3blocks/blocks/eva
interval=persist
format=json
```
