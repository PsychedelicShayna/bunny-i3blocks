# Memory

**Versions:** `c` (default), `rs`

Reads `MemTotal`, `MemFree`, and `MemAvailable` from `/proc/meminfo` once a second and prints used RAM as a percentage and in GiB (`MemTotal - MemAvailable`). An earlier `bash` version using `free -m` sits in `src/sh/memory.sh`.

The C version pulls all three values from `/proc/meminfo` in a single `fscanf`. Its colour gradient keys on **GiB used** with fixed thresholds at `32` (green), `64` (orange), and `100` (red). On a machine with 16 GiB of RAM, you can run out of memory entirely in green.

## Build and install

```sh
make memory          # C version -> build/c/memory
make memory IMPL=rs  # Rust version -> build/rs/memory
make install BLOCKS=memory     # Install the C version
make install BLOCKS=memory:rs  # or the Rust one
```

i3blocks entry:

```ini
[Memory]
command=$HOME/.config/i3blocks/blocks/memory
interval=persist
format=json
```

## On the wall

### One-Shot `/proc/meminfo`
*Single `fscanf` over three lines, 18 lines.*

Assumes `MemTotal`, `MemFree`, and `MemAvailable` will always arrive in that order at the top of `/proc/meminfo`.

[`exhibits/memory/src/c/memory.c:22-39`](src/c/memory.c#L22-L39) · committed 2025-12-23 to 2026-01-07

```c
memory_sample_t sample_memory(void)
{
    memory_sample_t ret;

    FILE* f = fopen("/proc/meminfo", "r");

    fscanf(f, /* these are in KiB */
           "MemTotal: %lf kB\n"
           "MemFree: %lf kB\n"
           "MemAvailable: %lf kB\n",
           &ret.memtotal,
           &ret.memfree,
           &ret.memavail);

    fclose(f);
    return ret;
}

```
