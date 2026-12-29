use std::time::{Duration, Instant};
#[derive(Default)]
pub struct Resources {
    previous: Option<(Instant, u64)>,
    pub memory_mib: Option<f64>,
    pub cpu_percent: Option<f64>,
}
impl Resources {
    pub fn tick(&mut self, ctx: &eframe::egui::Context) {
        ctx.request_repaint_after(Duration::from_secs(2));
        let now = Instant::now();
        if self
            .previous
            .is_some_and(|(at, _)| now.duration_since(at) < Duration::from_secs(2))
        {
            return;
        }
        if let Some((memory, cpu, cores)) = sample() {
            self.memory_mib = Some(memory as f64 / 1048576.0);
            if let Some((at, old_cpu)) = self.previous {
                self.cpu_percent = Some(cpu_usage(
                    cpu.saturating_sub(old_cpu),
                    now.duration_since(at).as_secs_f64(),
                    cores,
                ));
            }
            self.previous = Some((now, cpu));
        }
    }
    pub fn text(&self) -> String {
        let ram = self
            .memory_mib
            .map(|v| format!("{v:.1} MiB"))
            .unwrap_or_else(|| "—".into());
        let cpu = self
            .cpu_percent
            .map(|v| format!("{v:.1}%"))
            .unwrap_or_else(|| "—".into());
        format!("RAM แอป {ram} · CPU แอป {cpu}")
    }
}
fn cpu_usage(ticks: u64, elapsed: f64, cores: u32) -> f64 {
    if elapsed <= 0.0 || cores == 0 {
        return 0.0;
    }
    (ticks as f64 / 10_000_000.0 / elapsed / cores as f64 * 100.0).clamp(0.0, 100.0)
}
#[cfg(windows)]
fn sample() -> Option<(usize, u64, u32)> {
    use std::ffi::c_void;
    #[repr(C)]
    #[derive(Default, Copy, Clone)]
    struct FileTime {
        low: u32,
        high: u32,
    }
    impl FileTime {
        fn ticks(self) -> u64 {
            (self.high as u64) << 32 | self.low as u64
        }
    }
    #[repr(C)]
    #[derive(Default)]
    struct Memory {
        cb: u32,
        faults: u32,
        peak_working: usize,
        working: usize,
        peak_pool: usize,
        pool: usize,
        peak_nonpaged: usize,
        nonpaged: usize,
        pagefile: usize,
        peak_pagefile: usize,
    }
    #[link(name = "kernel32")]
    extern "system" {
        fn GetCurrentProcess() -> *mut c_void;
        fn GetProcessTimes(
            process: *mut c_void,
            created: *mut FileTime,
            exit: *mut FileTime,
            kernel: *mut FileTime,
            user: *mut FileTime,
        ) -> i32;
        fn K32GetProcessMemoryInfo(process: *mut c_void, counters: *mut Memory, size: u32) -> i32;
        fn GetActiveProcessorCount(group: u16) -> u32;
    }
    let mut mem = Memory::default();
    mem.cb = std::mem::size_of::<Memory>() as u32;
    let (mut created, mut exit, mut kernel, mut user) = (
        FileTime::default(),
        FileTime::default(),
        FileTime::default(),
        FileTime::default(),
    );
    // All buffers have the documented Win32 layouts and remain alive for each call.
    unsafe {
        let process = GetCurrentProcess();
        if K32GetProcessMemoryInfo(process, &mut mem, std::mem::size_of::<Memory>() as u32) == 0
            || GetProcessTimes(process, &mut created, &mut exit, &mut kernel, &mut user) == 0
        {
            return None;
        }
        Some((
            mem.working,
            kernel.ticks() + user.ticks(),
            GetActiveProcessorCount(0xffff).max(1),
        ))
    }
}
#[cfg(not(windows))]
fn sample() -> Option<(usize, u64, u32)> {
    None
}
#[cfg(test)]
mod tests {
    #[test]
    fn cpu_is_normalized_across_logical_processors() {
        assert_eq!(super::cpu_usage(20_000_000, 2.0, 4), 25.0);
        assert_eq!(super::cpu_usage(200_000_000, 1.0, 1), 100.0);
    }
    #[cfg(windows)]
    #[test]
    fn reads_this_process() {
        let (ram, _, cores) = super::sample().expect("Win32 process metrics");
        assert!(ram > 0 && cores > 0);
    }
}
