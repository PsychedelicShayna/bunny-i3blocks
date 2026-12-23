# NetIP

**Versions:** `c` (default), `rs`

Shows 1-second download (`↓`) and upload (`↑`) rates in MiB/s, the LAN IPv4 address of the monitored interface, and the public IPv4 address fetched from `https://myip.wtf/` every 30 rounds (roughly every 30 seconds), in Gruvbox blue. Earlier `dash` scripts for the three separate pieces (`net.sh`, `ip.sh`, `pubip.sh`) remain in `src/sh/`.

The interface is hardcoded as `MONITOR_IFACE` (`"enp7s0"`) in `src/c/netip.c` (line 30) and `src/rs/main.rs` (line 8). Change it to match your own interface before building.

## Build and install

The C version needs `libcurl`, `libunistring` headers (`<unistdio.h>`, `<unitypes.h>`), and DPDK headers (because `src/c/netip.c` includes `<rte_common.h>` without calling anything from it; that include and the unreachable loop at the bottom of `main()` hang in [`gallery/README.md`](../../gallery/README.md)).

```sh
make netip           # C version -> build/c/netip
make netip IMPL=rs   # Rust version -> build/rs/netip
make install BLOCKS=netip     # Install the C version
make install BLOCKS=netip:rs  # or the Rust one
```

i3blocks entry:

```ini
[NETIP]
command=$HOME/.config/i3blocks/blocks/netip
interval=persist
format=json
```

## C vs Rust

When the machine is offline, `_curl_recv_ip` never runs, leaving `struct in_addr ipv4` uninitialised on the stack. `inet_ntoa` formats those random stack bytes as a real-looking IPv4 address, so the `strlen(pub) < 1` fallback to `"N/A"` can never fire. The Rust version prints `N/A` (and skips the HTTP call under `RUSTBLOCKS_NO_NET=1`).

## On the wall

### What Happens When It Fails
*Seven-line `void` callback registered with libcurl.*

Even when the network is up, libcurl expects a write callback to return the number of bytes it consumed; `_curl_recv_ip` returns `void`, so whether libcurl calls the transfer a success depends on whatever happens to remain in the return register after `inet_addr`. The address is stored by then, and nobody asks libcurl how it went.

[`exhibits/netip/src/c/netip.c:167-173`](src/c/netip.c#L167-L173) · committed 2026-01-10

```c
void _curl_recv_ip(const void* data, ulong size, ulong n, struct in_addr* out)
{
    char buffer[NI_MAXHOST];
    memset(buffer, 0, NI_MAXHOST);
    snprintf(buffer, size * n, "%s", (char*)data);
    out->s_addr = inet_addr(buffer);
}
```
