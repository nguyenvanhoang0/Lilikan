//! Thống kê từng nhóm đo, bảng chữ và dòng JSON kèm thông tin máy.

use std::{path::Path, process::Command, time::Duration};

use serde_json::{Value, json};

use super::{corpus::Size, setting, vault::Audit};

const NAME_WIDTH: usize = 38;

/// Một phép đo trên một cỡ kho.
pub struct Group {
    pub name: String,
    pub samples: Vec<Duration>,
    /// Mục tiêu `[hieu_nang]` tính bằng ms, nếu có. Vượt mục tiêu chỉ được ghi lại.
    pub target_ms: Option<i64>,
    pub note: String,
}

impl Group {
    pub fn new(name: impl Into<String>, samples: Vec<Duration>) -> Self {
        assert!(!samples.is_empty(), "measurement without samples");
        Self {
            name: name.into(),
            samples,
            target_ms: None,
            note: String::new(),
        }
    }

    pub fn target(mut self, target_ms: i64) -> Self {
        self.target_ms = Some(target_ms);
        self
    }

    pub fn note(mut self, note: impl Into<String>) -> Self {
        self.note = note.into();
        self
    }

    /// Giá trị nhỏ nhất mà ít nhất `percent` phần trăm số lượt không vượt quá.
    fn percentile(&self, percent: usize) -> f64 {
        let mut sorted = self.samples.clone();
        sorted.sort();
        milliseconds(sorted[(sorted.len() * percent).div_ceil(100) - 1])
    }

    pub fn p50(&self) -> f64 {
        self.percentile(50)
    }

    /// Trống khi chưa đủ `mau_p95` lượt: ít hơn thì không gọi là p95.
    pub fn p95(&self) -> Option<f64> {
        let enough = self.samples.len() as i64 >= setting("hieu_nang", "mau_p95");
        enough.then(|| self.percentile(95))
    }

    pub fn max(&self) -> f64 {
        self.percentile(100)
    }

    fn row(&self) -> String {
        let p95 = self.p95().map_or("-".into(), |value| format!("{value:.2}"));
        let target = self.target_ms.map_or("-".into(), |value| value.to_string());
        format!(
            "{:NAME_WIDTH$} {:>5} {:>11.2} {:>11} {:>11.2} {:>7}  {}",
            self.name,
            self.samples.len(),
            self.p50(),
            p95,
            self.max(),
            target,
            self.note
        )
    }

    fn json(&self) -> Value {
        json!({
            "name": self.name,
            "runs": self.samples.len(),
            "p50_ms": self.p50(),
            "p95_ms": self.p95(),
            "max_ms": self.max(),
            "target_ms": self.target_ms,
            "note": self.note,
        })
    }
}

/// Các nhóm đã đo. In từng nhóm ngay khi xong: lượt đo dài bị ngắt vẫn còn số.
#[derive(Default)]
pub struct Groups(Vec<Group>);

impl Groups {
    pub fn push(&mut self, group: Group) {
        if self.0.is_empty() {
            eprintln!(
                "{:NAME_WIDTH$} {:>5} {:>11} {:>11} {:>11} {:>7}  note",
                "measurement", "runs", "p50 ms", "p95 ms", "max ms", "target"
            );
        }
        eprintln!("{}", group.row());
        self.0.push(group);
    }

    pub fn as_slice(&self) -> &[Group] {
        &self.0
    }
}

fn milliseconds(duration: Duration) -> f64 {
    // Giữ hai số lẻ cho dòng JSON dễ đọc.
    (duration.as_secs_f64() * 100_000.0).round() / 100.0
}

/// In một dòng JSON có đủ các nhóm và thông tin máy. Chạy với `--nocapture` để thấy.
pub fn print(size: &Size, audit: &Audit, groups: &[Group], machine: &Machine) {
    eprintln!(
        "\n{}: {} chapters, {} words, content {}",
        size.name, audit.docs, audit.words, audit.sha256
    );
    if cfg!(debug_assertions) {
        eprintln!("WARNING: not a --release build, do not compare these numbers with any target");
    }
    let line = json!({
        "size": size.name,
        "seed": size.seed,
        "chapters": audit.docs,
        "words": audit.words,
        "content_sha256": audit.sha256,
        "commit": machine.commit,
        "profile": if cfg!(debug_assertions) { "debug" } else { "release" },
        "os": machine.os,
        "cpu": machine.cpu,
        "ram_mb": machine.ram_mb,
        "disk": machine.disk,
        "groups": groups.iter().map(Group::json).collect::<Vec<_>>(),
    });
    eprintln!("{line}");
}

fn unknown() -> String {
    "unknown".into()
}

fn output(program: &str, arguments: &[&str]) -> String {
    Command::new(program)
        .args(arguments)
        .output()
        .ok()
        .filter(|output| output.status.success())
        .map(|output| String::from_utf8_lossy(&output.stdout).trim().to_owned())
        .filter(|text| !text.is_empty())
        .unwrap_or_else(unknown)
}

fn commit() -> String {
    let arguments = [
        "describe",
        "--always",
        "--abbrev=40",
        "--exclude=*",
        "--dirty",
    ];
    output("git", &arguments)
}

/// Bản mã và thông tin máy. Mục nào không đọc được thì ghi `unknown`, người chạy tự điền.
pub struct Machine {
    commit: String,
    os: String,
    cpu: String,
    ram_mb: Option<u64>,
    disk: String,
}

impl Machine {
    /// Cho lượt thử thường ngày: gọi `git` và `powershell` chậm mà không kiểm được gì.
    pub fn unread() -> Self {
        Self {
            commit: unknown(),
            os: unknown(),
            cpu: unknown(),
            ram_mb: None,
            disk: unknown(),
        }
    }

    #[cfg(windows)]
    pub fn read(_: &Path) -> Self {
        // Gọi powershell một lần, mỗi mục một dòng. Loại ổ là của ổ vật lý đầu tiên.
        let script = "[Console]::OutputEncoding = [Text.Encoding]::UTF8; \
            \"os=$([Environment]::OSVersion.VersionString)\"; \
            \"cpu=$((Get-CimInstance Win32_Processor | Select-Object -First 1).Name)\"; \
            \"ram=$((Get-CimInstance Win32_ComputerSystem).TotalPhysicalMemory)\"; \
            \"disk=$((Get-PhysicalDisk | Select-Object -First 1).MediaType)\"";
        let text = output("powershell", &["-NoProfile", "-Command", script]);
        let value = |key: &str| {
            text.lines()
                .find_map(|line| line.trim().strip_prefix(key))
                .map(|value| value.trim().to_owned())
                .filter(|value| !value.is_empty())
        };
        Self {
            commit: commit(),
            os: value("os=").unwrap_or_else(unknown),
            cpu: value("cpu=").unwrap_or_else(unknown),
            ram_mb: value("ram=")
                .and_then(|bytes| bytes.parse::<u64>().ok())
                .map(|bytes| bytes / 1_048_576),
            disk: value("disk=").unwrap_or_else(unknown),
        }
    }

    #[cfg(not(windows))]
    pub fn read(folder: &Path) -> Self {
        let file = |path: &str| std::fs::read_to_string(path).unwrap_or_default();
        let field = |text: &str, key: &str| {
            text.lines()
                .find(|line| line.starts_with(key))
                .and_then(|line| line.split_once(':'))
                .map(|(_, value)| value.trim().to_owned())
        };
        // /proc chỉ cho biết hệ tệp và thiết bị chứa kho, không cho biết SSD hay HDD.
        let mounts = file("/proc/mounts");
        let disk = mounts
            .lines()
            .filter_map(|line| {
                let mut parts = line.split(' ');
                let (device, mount, kind) = (parts.next()?, parts.next()?, parts.next()?);
                folder
                    .starts_with(mount)
                    .then(|| (mount.len(), format!("{kind} on {device}")))
            })
            .max_by_key(|(length, _)| *length)
            .map(|(_, disk)| disk);
        let kernel = file("/proc/sys/kernel/osrelease");
        Self {
            commit: commit(),
            os: format!("{} {}", std::env::consts::OS, kernel.trim()),
            cpu: field(&file("/proc/cpuinfo"), "model name").unwrap_or_else(unknown),
            ram_mb: field(&file("/proc/meminfo"), "MemTotal")
                .and_then(|value| value.split(' ').next()?.parse::<u64>().ok())
                .map(|kilobytes| kilobytes / 1_024),
            disk: disk.unwrap_or_else(unknown),
        }
    }
}
