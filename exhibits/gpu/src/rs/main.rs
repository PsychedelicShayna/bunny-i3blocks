use bnuuy_rustblocks::colors::{self, GREEN, GradientStep, ORANGE, RED};
use bnuuy_rustblocks::i3bar::{self, Block};
use bnuuy_rustblocks::{run_once, sleep_tick};
use std::ffi::c_void;
use std::os::raw::c_uint;

const NVML_SUCCESS: c_uint = 0;
const NVML_TEMPERATURE_GPU: c_uint = 0;

type NvmlDevice = *mut c_void;

#[repr(C)]
#[derive(Clone, Copy, Debug, Default)]
struct NvmlUtilization {
    gpu: c_uint,
    memory: c_uint,
}

#[link(name = "nvidia-ml")]
unsafe extern "C" {
    fn nvmlInit_v2() -> c_uint;
    fn nvmlShutdown() -> c_uint;
    fn nvmlDeviceGetHandleByIndex_v2(index: c_uint, device: *mut NvmlDevice) -> c_uint;
    fn nvmlDeviceGetTemperature(
        device: NvmlDevice,
        sensor_type: c_uint,
        temp: *mut c_uint,
    ) -> c_uint;
    fn nvmlDeviceGetUtilizationRates(
        device: NvmlDevice,
        utilization: *mut NvmlUtilization,
    ) -> c_uint;
}

#[derive(Clone, Copy, Debug, Default)]
struct GpuMetrics {
    temperature: c_uint,
    utilization: c_uint,
    #[allow(dead_code)]
    memory_usage: c_uint,
}

fn sample_gpu() -> GpuMetrics {
    let mut metrics = GpuMetrics::default();
    unsafe {
        if nvmlInit_v2() != NVML_SUCCESS {
            return metrics;
        }

        let mut device: NvmlDevice = std::ptr::null_mut();
        if nvmlDeviceGetHandleByIndex_v2(0, &mut device) != NVML_SUCCESS || device.is_null() {
            let _ = nvmlShutdown();
            return metrics;
        }

        let mut temperature = 0;
        if nvmlDeviceGetTemperature(device, NVML_TEMPERATURE_GPU, &mut temperature) == NVML_SUCCESS
        {
            metrics.temperature = temperature;
        }

        let mut utilization = NvmlUtilization::default();
        if nvmlDeviceGetUtilizationRates(device, &mut utilization) == NVML_SUCCESS {
            metrics.utilization = utilization.gpu;
            metrics.memory_usage = utilization.memory;
        }

        let _ = nvmlShutdown();
    }
    metrics
}

fn main() -> std::io::Result<()> {
    let gradient = [
        GradientStep {
            thresh: 45.0,
            color: GREEN,
        },
        GradientStep {
            thresh: 60.0,
            color: ORANGE,
        },
        GradientStep {
            thresh: 100.0,
            color: RED,
        },
    ];

    loop {
        let metrics = sample_gpu();
        let mut block = Block::new(format!(
            "{:2}% {}°C  ",
            metrics.utilization, metrics.temperature
        ));
        block.color = Some(colors::map_to_hex(metrics.temperature as f64, &gradient));
        block.separator = Some(false);
        i3bar::emit(&block)?;

        if run_once() {
            break;
        }
        sleep_tick();
    }

    Ok(())
}
