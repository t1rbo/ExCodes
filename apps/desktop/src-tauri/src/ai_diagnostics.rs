use serde::Serialize;
use std::{fs, process::Command, time::{Duration, Instant}};

#[derive(Serialize)]
pub struct AiDiagnostics {
    pub cpu_model: String,
    pub logical_cores: usize,
    pub memory_bandwidth_gbps: Option<f64>,
    pub bandwidth_method: String,
    pub gpu_name: Option<String>,
    pub gpu_vram_total_mb: Option<u64>,
    pub gpu_vram_free_mb: Option<u64>,
    pub gpu_vendor: Option<String>,
    pub gpu_detection: String,
}

fn first_line(value: &str) -> Option<String> {
    value.lines().map(str::trim).find(|line| !line.is_empty()).map(str::to_string)
}

fn command_output(program: &str, args: &[&str]) -> Option<String> {
    let output = Command::new(program).args(args).output().ok()?;
    if !output.status.success() { return None; }
    first_line(&String::from_utf8_lossy(&output.stdout))
}

fn cpu_model() -> String {
    #[cfg(target_os = "linux")]
    {
        if let Ok(data) = fs::read_to_string("/proc/cpuinfo") {
            if let Some(line) = data.lines().find(|line| line.starts_with("model name") || line.starts_with("Hardware")) {
                if let Some((_, value)) = line.split_once(':') { return value.trim().to_string(); }
            }
        }
    }
    #[cfg(target_os = "macos")]
    {
        if let Some(value) = command_output("sysctl", &["-n", "machdep.cpu.brand_string"]) { return value; }
        if let Some(value) = command_output("sysctl", &["-n", "hw.model"]) { return value; }
    }
    #[cfg(target_os = "windows")]
    {
        if let Some(value) = command_output("powershell", &["-NoProfile", "-NonInteractive", "-Command", "(Get-CimInstance Win32_Processor | Select-Object -First 1 -ExpandProperty Name)"]) { return value; }
    }
    "Не удалось определить модель процессора".into()
}

// Measures a bounded sequential copy workload. This is a practical memory-copy
// throughput indicator, not a DIMM specification or a guaranteed LLM token rate.
fn measure_copy_bandwidth() -> Option<f64> {
    const MIB: usize = 1024 * 1024;
    const SIZE: usize = 16 * MIB;
    const PASSES: usize = 12;
    let source = vec![0x5a_u8; SIZE];
    let mut target = vec![0_u8; SIZE];
    let started = Instant::now();
    for _ in 0..PASSES {
        target.copy_from_slice(std::hint::black_box(&source));
        std::hint::black_box(&target);
    }
    let elapsed = started.elapsed().as_secs_f64();
    if elapsed <= 0.0 { return None; }
    let bytes = (SIZE as f64) * (PASSES as f64) * 2.0;
    Some((bytes / elapsed) / 1_000_000_000.0)
}

fn nvidia_gpu() -> Option<(String, u64, u64)> {
    let output = Command::new("nvidia-smi")
        .args(["--query-gpu=name,memory.total,memory.free", "--format=csv,noheader,nounits"])
        .output().ok()?;
    if !output.status.success() { return None; }
    String::from_utf8_lossy(&output.stdout).lines().filter_map(|line| {
        let mut fields = line.split(',').map(str::trim);
        let name = fields.next()?.to_string();
        let total = fields.next()?.parse::<u64>().ok()?;
        let free = fields.next()?.parse::<u64>().ok()?;
        Some((name, total, free))
    }).max_by_key(|(_, _, free)| *free)
}

fn amd_gpu() -> Option<(String, u64, u64)> {
    #[cfg(target_os = "linux")]
    {
        (0..8).filter_map(|index| {
            let base = format!("/sys/class/drm/card{index}/device");
            let name = fs::read_to_string(format!("{base}/product_name")).ok()
                .and_then(|v| first_line(&v)).unwrap_or_else(|| format!("AMD GPU {index}"));
            let total = fs::read_to_string(format!("{base}/mem_info_vram_total")).ok()?.trim().parse::<u64>().ok()? / (1024 * 1024);
            let used = fs::read_to_string(format!("{base}/mem_info_vram_used")).ok()?.trim().parse::<u64>().ok()?;
            Some((name, total, total.saturating_sub(used / (1024 * 1024))))
        }).max_by_key(|(_, _, free)| *free)
    }
    #[cfg(not(target_os = "linux"))]
    { None }
}

pub fn collect() -> AiDiagnostics {
    let logical_cores = std::thread::available_parallelism().map(|n| n.get()).unwrap_or(1);
    let gpu = nvidia_gpu().map(|g| (g, "NVIDIA".to_string()))
        .or_else(|| amd_gpu().map(|g| (g, "AMD".to_string())));
    let (gpu_name, gpu_vram_total_mb, gpu_vram_free_mb, gpu_vendor, gpu_detection) = match gpu {
        Some(((name, total, free), vendor)) => (Some(name), Some(total), Some(free), Some(vendor), "Дискретная VRAM измерена через драйвер".to_string()),
        None => {
            #[cfg(target_os = "macos")]
            {
                let details = Command::new("system_profiler").args(["SPDisplaysDataType"]).output().ok()
                    .map(|o| String::from_utf8_lossy(&o.stdout).into_owned()).unwrap_or_default();
                let name = details.lines().find(|line| line.trim_start().starts_with("Chipset Model:"))
                    .and_then(|line| line.split_once(':')).map(|(_, value)| value.trim().to_string());
                (name, None, None, Some("Apple GPU".to_string()), "Apple Silicon использует unified memory; отдельная свободная VRAM не измеряется".to_string())
            }
            #[cfg(not(target_os = "macos"))]
            (None, None, None, None, "Совместимый адаптер VRAM не найден; неизвестно не означает 0 МБ".to_string())
        }
    };
    AiDiagnostics {
        cpu_model: cpu_model(),
        logical_cores,
        memory_bandwidth_gbps: measure_copy_bandwidth(),
        bandwidth_method: "Тест последовательного копирования 32 MiB × 8; ориентир пропускной способности, не спецификация RAM".into(),
        gpu_name,
        gpu_vram_total_mb,
        gpu_vram_free_mb,
        gpu_vendor,
        gpu_detection,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn memory_copy_benchmark_returns_a_positive_measurement() {
        let result = measure_copy_bandwidth();
        assert!(result.is_some_and(|value| value.is_finite() && value > 0.0));
    }

    #[test]
    fn logical_core_count_is_nonzero() {
        assert!(std::thread::available_parallelism().map(|n| n.get()).unwrap_or(1) > 0);
    }
}
