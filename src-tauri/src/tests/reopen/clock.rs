//! Mốc đơn điệu dùng chung giữa các tiến trình thử trên cùng máy Windows.

use std::{fs, path::Path, time::Duration};

pub(super) fn now() -> Duration {
    Duration::from_nanos(zeitstempel::now())
}

pub(super) fn publish(path: &Path) {
    let temporary = path.with_extension("mark-tmp");
    fs::write(&temporary, now().as_nanos().to_string()).unwrap();
    fs::rename(temporary, path).unwrap();
}

pub(super) fn read(path: &Path) -> Option<Duration> {
    let nanos = fs::read_to_string(path).ok()?.parse().ok()?;
    Some(Duration::from_nanos(nanos))
}

/// Dùng cùng bộ ghi mốc QPC cho các tiến trình thử viết bằng PowerShell.
pub(super) fn with_marker_writer(script: &str) -> String {
    script.replace("// FIXTURE_MARKER_CLOCK", include_str!("marker_clock.cs"))
}
