use std::process::Command;
use sysinfo::System;

pub struct SysStats {
    pub cpu_pct: f32,
    pub ram_used_gb: f32,
    pub ram_total_gb: f32,
    pub gpu_name: String,
    pub vram_used_mb: u32,
    pub vram_total_mb: u32,
    pub gpu_util_pct: u32,
}

impl Default for SysStats {
    fn default() -> Self {
        Self {
            cpu_pct: 0.0,
            ram_used_gb: 0.0,
            ram_total_gb: 0.0,
            gpu_name: "Detecting...".into(),
            vram_used_mb: 0,
            vram_total_mb: 0,
            gpu_util_pct: 0,
        }
    }
}

pub fn poll_stats(sys: &mut System) -> SysStats {
    sys.refresh_cpu_usage();
    sys.refresh_memory();

    let cpu_pct = sys.global_cpu_usage();
    let ram_used_gb = sys.used_memory() as f32 / (1024.0 * 1024.0 * 1024.0);
    let ram_total_gb = sys.total_memory() as f32 / (1024.0 * 1024.0 * 1024.0);

    let (gpu_name, vram_used_mb, vram_total_mb, gpu_util_pct) = query_nvidia_smi()
        .unwrap_or_else(|| ("nvidia-smi unavailable".into(), 0, 0, 0));

    SysStats {
        cpu_pct,
        ram_used_gb,
        ram_total_gb,
        gpu_name,
        vram_used_mb,
        vram_total_mb,
        gpu_util_pct,
    }
}

fn query_nvidia_smi() -> Option<(String, u32, u32, u32)> {
    let out = Command::new("nvidia-smi")
        .args([
            "--query-gpu=name,memory.used,memory.total,utilization.gpu",
            "--format=csv,noheader,nounits",
        ])
        .output()
        .ok()?;

    if !out.status.success() {
        return None;
    }
    let line = String::from_utf8_lossy(&out.stdout);
    let parts: Vec<&str> = line.lines().next()?.split(',').map(|s| s.trim()).collect();
    if parts.len() < 4 {
        return None;
    }
    Some((
        parts[0].to_string(),
        parts[1].parse().ok()?,
        parts[2].parse().ok()?,
        parts[3].parse().ok()?,
    ))
}
