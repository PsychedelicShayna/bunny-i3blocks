# Xorg Clients

**Versions:** `rs` only (with a Python helper in `src/py/check-xorg-clients`)

Watches how many clients the local Xorg server has open against its configured limit, because X refuses new connections once the limit is reached. Refreshes every 5 seconds.

The helper finds the server's client limit from its command line or log and queries `XResQueryClients` through `libX11.so.6` and `libXRes.so.1`. Because the counter has to connect to X in order to count, it subtracts itself (`queried.value - 1`) before reporting `count/maximum/percent%`. The block displays the client count (`<count> 󰆍 `) in green, turning orange at `>= 75%` or `<= 64` slots remaining, and red with `urgent: true` at `>= 90%` or `<= 24` slots remaining (or `? 󰆍 ` if the helper fails).

## Build and install

Requires Cargo for the block, plus Python 3.10 or newer, `libX11.so.6`, and `libXRes.so.1` for the helper.

```sh
make xorg-clients
make install BLOCKS=xorg-clients
```

`make install` puts the helper, [`src/py/check-xorg-clients`](src/py/check-xorg-clients), beside the block, which looks there first and then on `PATH`. To keep it somewhere else, set `XORG_CLIENTS_HELPER` in the entry:

```ini
[XorgClients]
command=$HOME/.config/i3blocks/blocks/xorg-clients
# XORG_CLIENTS_HELPER=/path/to/check-xorg-clients
interval=persist
format=json
```
