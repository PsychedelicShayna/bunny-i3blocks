# Disk

**Versions:** `c` (default), `rs`

Reports 1-second read (`↑`) and write (`↓`) rates for `nvme0n1` alongside used percentage and available GiB for `/` and `/mnt/alias/m2/`, all in Gruvbox yellow. Earlier shell and Perl versions sit in `src/sh/` and `src/pl/disk.pl`.

If `/mnt/alias/m2/` does not exist on your machine, the C version does not stop to check `get_disk_usage`'s `-1` return value and prints whatever happened to be sitting on the stack for the second drive. One test run cheerfully claimed **121754G free**. The Rust version prints `0% 0G`.

If there is no `nvme0n1`, the C version crashes, because it reads `/sys/block/nvme0n1/stat` without checking that it opened. The Rust version shows rates of zero.

## Changing the device or mounts

The device and both mount points are compiled into the source:

- `nvme0n1`, `/`, and `/mnt/alias/m2/` at `src/c/disk.c:138,144,145` (or `src/rs/main.rs:52,56,57`).

Edit those lines before building if your machine has different storage.

## Build and install

The C version includes `<unistdio.h>` (unused), so it needs `libunistring` headers installed.

```sh
make disk            # C version -> build/c/disk
make disk IMPL=rs    # Rust version -> build/rs/disk
make install BLOCKS=disk     # Install the C version
make install BLOCKS=disk:rs  # or the Rust one
```

i3blocks entry:

```ini
[Disk]
command=$HOME/.config/i3blocks/blocks/disk
interval=persist
format=json
```
