use std::process::{Command, Stdio};
use sysinfo::System;

#[derive(Default, Clone)]
pub struct SysStats {
    pub cpu_pct: f32,
    pub ram_used_gb: f32,
    pub ram_total_gb: f32,
    pub vram_used_mb: u64,
    pub vram_total_mb: u64,
}

pub fn poll_stats(sys: &mut System) -> SysStats {
    sys.refresh_cpu_all();
    sys.refresh_memory();

    let cpu_pct = sys.global_cpu_usage();
    let ram_total_gb = sys.total_memory() as f32 / (1024.0 * 1024.0 * 1024.0);
    let ram_used_gb = sys.used_memory() as f32 / (1024.0 * 1024.0 * 1024.0);

    let (vram_used_mb, vram_total_mb) = poll_nvidia_vram();

    SysStats {
        cpu_pct,
        ram_used_gb,
        ram_total_gb,
        vram_used_mb,
        vram_total_mb,
    }
}

fn poll_nvidia_vram() -> (u64, u64) {
    let out = Command::new("nvidia-smi")
        .args([
            "--query-gpu=memory.used,memory.total",
            "--format=csv,noheader,nounits",
        ])
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::null())
        .output();

    if let Ok(o) = out {
        if o.status.success() {
            let text = String::from_utf8_lossy(&o.stdout);
            if let Some(line) = text.lines().next() {
                let parts: Vec<&str> = line.split(',').collect();
                let used = parts
                    .first()
                    .and_then(|s| s.trim().parse::<u64>().ok())
                    .unwrap_or(0);
                let total = parts
                    .get(1)
                    .and_then(|s| s.trim().parse::<u64>().ok())
                    .unwrap_or(0);
                return (used, total);
            }
        }
    }
    (0, 0)
}

pub fn poll_remote_stats(ssh_target: &str) -> Option<SysStats> {
    if ssh_target.trim().is_empty() {
        return None;
    }

    // Use Get-Command to check for nvidia-smi safely without throwing
    let ps_cmd = "powershell -NoProfile -NonInteractive -Command \"$c=(Get-CimInstance Win32_Processor|Measure-Object LoadPercentage -Average).Average;$o=Get-CimInstance Win32_OperatingSystem;$t=[math]::Round($o.TotalVisibleMemorySize/1048576,1);$u=[math]::Round(($o.TotalVisibleMemorySize-$o.FreePhysicalMemory)/1048576,1);$g='0,0';if(Get-Command nvidia-smi -ErrorAction SilentlyContinue){$g=(nvidia-smi --query-gpu=memory.used,memory.total --format=csv,noheader,nounits|Select-Object -First 1)};Write-Output ($c.ToString()+'|'+$u.ToString()+'|'+$t.ToString()+'|'+$g)\"";

    let out = Command::new("ssh")
        .args([
            "-o",
            "BatchMode=yes",
            "-o",
            "ConnectTimeout=3",
            ssh_target.trim(),
            ps_cmd,
        ])
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::null())
        .output()
        .ok()?;

    if !out.status.success() {
        return None;
    }

    let raw = String::from_utf8_lossy(&out.stdout);
    let line = raw.lines().rev().find(|l| l.contains('|'))?;
    let parts: Vec<&str> = line.trim().split('|').collect();
    if parts.len() < 4 {
        return None;
    }

    let cpu_pct = parts[0].trim().parse::<f32>().unwrap_or(0.0);
    let ram_used_gb = parts[1].trim().parse::<f32>().unwrap_or(0.0);
    let ram_total_gb = parts[2].trim().parse::<f32>().unwrap_or(0.0);

    let gpu_parts: Vec<&str> = parts[3].split(',').collect();
    let vram_used_mb = gpu_parts
        .first()
        .and_then(|s| s.trim().parse::<u64>().ok())
        .unwrap_or(0);
    let vram_total_mb = gpu_parts
        .get(1)
        .and_then(|s| s.trim().parse::<u64>().ok())
        .unwrap_or(0);

    Some(SysStats {
        cpu_pct,
        ram_used_gb,
        ram_total_gb,
        vram_used_mb,
        vram_total_mb,
    })
}
