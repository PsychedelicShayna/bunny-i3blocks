# GPU

**Versions:** `c` (default), `rs`

Polls GPU 0 through NVIDIA's NVML library once a second and displays utilisation percentage and temperature in °C, coloured by temperature (`45°C` green, `60°C` orange, `100°C` red). An earlier `dash` script shelling out to `nvidia-smi` survives in `src/sh/gpu.sh`.

## Build and install

Both versions link against `libnvidia-ml`, which comes with the NVIDIA driver; the C also needs `nvml.h`. Override `NVML_CFLAGS` and `NVML_LIBS` if `pkg-config` does not know where yours live, and give them to `make install` too, or it compiles again without them:

```sh
make gpu
make gpu IMPL=rs
make install BLOCKS=gpu     # Install the C version
make install BLOCKS=gpu:rs  # or the Rust one
make install BLOCKS=gpu NVML_CFLAGS=-I/opt/cuda/include NVML_LIBS=-lnvidia-ml
```

i3blocks entry:

```ini
[GPU]
command=$HOME/.config/i3blocks/blocks/gpu
interval=persist
format=json
```

## C vs Rust

- **When NVML fails:** `safeNvmlCall` prints the error to `stderr` and carries on, so `sample_gpu` copies `use.gpu` out of an uninitialised stack struct. [`shared/docs/reference/gpu.stdout`](../../shared/docs/reference/gpu.stdout) captures the result: `3494596799% 0°C`, calmly tinted green because the colour follows the temperature, which starts at `0` and stays there when the query fails. The Rust version prints `0` for whatever it could not read, and calls `nvmlShutdown()` if NVML had started.
- **At 0% load:** the C format specifier `%2.u` has precision zero and prints spaces with no digit (`  % 35°C`); the Rust version prints ` 0%`.

## On the wall

### `safeNvmlCall`
*Macro and uninitialised `nvmlUtilization_t`, 42 lines.*

Written *"to avoid error handling boilerplate repetition (:"*, it logs any NVML failure and marches straight on to copy `use.gpu`.

[`exhibits/gpu/src/c/gpu.c:16-57`](src/c/gpu.c#L16-L57) · committed 2025-12-23 to 2026-01-12

```c
// to avoid error handling boilerplate repetition (:
#define safeNvmlCall(err, call)             \
    err = call;                             \
    if(err != NVML_SUCCESS) {               \
        fprintf(stderr,                     \
                "%s:%d NVML Failure: %s\n", \
                __FILE__,                   \
                __LINE__,                   \
                nvmlErrorString(err));      \
    }

typedef struct {
    unsigned temperature;
    unsigned utilization;
    unsigned memoryusage;
} gpu_metrics_t;

gpu_metrics_t sample_gpu(void)
{
    nvmlDevice_t      dev; // handle to GPU
    nvmlReturn_t      err; // error code if any
    nvmlUtilization_t use; // % utilization for vram and gpu

    gpu_metrics_t ret = { /* return value */
                          .temperature = 0,
                          .memoryusage = 0,
                          .utilization = 0
    };

    safeNvmlCall(err, nvmlInit_v2());
    safeNvmlCall(err, nvmlDeviceGetHandleByIndex(0, &dev));

    safeNvmlCall(
      err,
      nvmlDeviceGetTemperature(dev, NVML_TEMPERATURE_GPU, &ret.temperature));

    safeNvmlCall(err, nvmlDeviceGetUtilizationRates(dev, &use));

    ret.utilization = use.gpu;
    ret.memoryusage = use.memory;

    return ret;
```
