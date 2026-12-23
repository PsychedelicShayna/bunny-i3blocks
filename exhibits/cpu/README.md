# CPU

**Versions:** `c` (default), `rs`

Plots CPU usage as 32 scrolling braille characters (two usage measurements per character, 64 of history), coloured cell by cell from green (`10%`) through orange (`50%`) to red (`100%`), followed by the current percentage and `cpu0` frequency in GHz.

The chart scales dynamically using what Shayna named *temperature* in `shared/src/c/braille.h`: the ceiling rises quickly on spikes (`heat_rate = 0.9`) and cools down slowly afterwards (`cool_rate = 0.05`).

The C version crashes on machines without `/sys/devices/system/cpu/cpu0/cpufreq/scaling_cur_freq`, as in many virtual machines. The Rust version shows a frequency of zero there.

## Build and install

```sh
make cpu             # C version -> build/c/cpu
make cpu IMPL=rs     # Rust version -> build/rs/cpu
make install BLOCKS=cpu     # Install the C version
make install BLOCKS=cpu:rs  # or the Rust one
```

i3blocks entry:

```ini
[CPU]
command=$HOME/.config/i3blocks/blocks/cpu
interval=persist
format=json
```

## Earlier attempts

Before landing on C, Shayna wrote the CPU block in `dash` (`src/sh/cpu.sh`, `src/sh/cpufreq.sh`), Perl (`src/pl/cpu.pl`), LuaJIT (`src/lua/cpu.lua`), and Python 3 (`src/py/cpu.py`), and left two sub-second multi-sampling experiments in `src/c/unused/` (`cpu_sampling1.c`, `cpu_sampling2.c`) alongside an earlier chartless `cpu.h`. Why five languages for one percentage? The repository does not say, though the comments in the Python one do worry about speed.

The shell script includes a long meditation on why CPU load requires two samples, ending with *"Increase is a relative concept."* Right next door sits the Perl draft, which forgot its own reference point.

## On the wall

### Losing the Reference Point
*15 lines of Perl.*

The Perl draft reads the real previous sample into `$prev_line` and immediately abandons it. It then writes the current reading to `/tmp/.i3blocks_cpu`, reads it back as the past, writes it again, and crashes downstream with `Illegal division by zero`.

[`exhibits/cpu/src/pl/cpu.pl:20-34`](src/pl/cpu.pl#L20-L34) · committed 2025-12-22

```perl
open(my $fh_tmp, "<", "/tmp/.i3blocks_cpu");
my $prev_line = <$fh_tmp>;
close($fh_tmp);

open(my $fh_tmp_out, ">", "/tmp/.i3blocks_cpu");
print $fh_tmp_out $current;
close($fh_tmp_out);

chomp($current);

my $prev_data = `cat /tmp/.i3blocks_cpu`;

open(my $fh_prev_out, ">", "/tmp/.i3blocks_cpu");
print $fh_prev_out $current . "\n";
close($fh_prev_out);
```
