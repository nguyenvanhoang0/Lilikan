//! Đo nhóm ca hiện tại trước khi đổi cách chờ.

use std::{
    fs,
    io::Write,
    path::Path,
    process::{Command, ExitStatus, Stdio},
    sync::{
        Arc,
        atomic::{AtomicBool, Ordering},
    },
    thread::{self, JoinHandle},
    time::{Duration, Instant},
};

const MEASURE: &str = "LILIKAN_TEST_B37_BASELINE";
const RUNS: usize = 30;
const CASES: &[&str] = &[
    "tests::reopen::b17_second_launch_does_not_start_a_recorder",
    "tests::reopen::b17_reopens_the_minimized_maximized_window",
    "tests::reopen::b17_second_launch_does_not_cancel_the_acknowledged_close",
    "tests::reopen::b17_second_launch_times_out_a_webview_that_holds_its_reply",
    "tests::reopen::b17_close_ack_suppresses_queued_presentation",
    "tests::reopen::b17_close_ack_hides_a_visible_native_incident",
    "tests::reopen::b17_two_quick_launches_only_activate_the_primary",
    "tests::reopen::b17_startup_overlap_forwards_once_or_exits_at_the_deadline",
    "tests::reopen::b17_keeps_the_first_launch_until_the_webview_can_listen",
    "tests::reopen::b17_focuses_and_times_out_before_the_webview_is_ready",
    "tests::reopen::b17_resumes_a_launch_when_the_native_window_is_built",
    "tests::reopen::b17_an_external_vault_holder_still_produces_vault_locked",
    "tests::reopen::replacement::b34_5a_replacement_focuses_and_pings_after_ready",
    "tests::reopen::replacement::b34_5b_replacement_keeps_the_original_deadline",
    "tests::reopen::replacement::b34_5c_replacement_can_be_installed_after_the_deadline",
    "tests::reopen::replacement::b34_5d_replacement_failure_releases_the_held_probe",
    "tests::reopen::replacement::b34_5e_two_launches_share_the_first_deadline",
    "tests::reopen::replacement::b34_5f_old_ready_cannot_unlock_a_ping_to_the_replacement",
    "tests::reopen::replacement::b34_5g_close_ack_cancels_the_replacement_probe",
    "tests::reopen::replacement::b34_5g_close_ack_invalidates_the_actual_queued_presenter",
];

pub(super) struct Observation {
    role: String,
    started: Instant,
    stderr: std::path::PathBuf,
    stop: Arc<AtomicBool>,
    stages: JoinHandle<[Option<u128>; 2]>,
}

impl Observation {
    pub(super) fn start(command: &mut Command, data: &Path, role: &str) -> Option<Self> {
        std::env::var_os(MEASURE)?;
        let stderr = data.join(format!("{role}-baseline-stderr"));
        command
            .stdout(Stdio::null())
            .stderr(fs::File::create(&stderr).unwrap());
        let markers = match role {
            "foreign" => [data.join("foreign-locked"), data.join("foreign-ready")],
            "receiver" => [
                data.join("receiver-mutex-held"),
                data.join("receiver-registered"),
            ],
            "a" => [data.join("prepared"), data.join("a-ready")],
            _ => [
                data.join(format!("{role}-prepared")),
                data.join(format!("{role}-ready")),
            ],
        };
        let started = Instant::now();
        let stop = Arc::new(AtomicBool::new(false));
        let finished = Arc::clone(&stop);
        let stages = thread::spawn(move || {
            let mut observed = [None; 2];
            loop {
                for (index, marker) in markers.iter().enumerate() {
                    if observed[index].is_none() && marker.is_file() {
                        observed[index] = Some(started.elapsed().as_millis());
                    }
                }
                if finished.load(Ordering::Acquire) {
                    return observed;
                }
                thread::sleep(Duration::from_millis(10));
            }
        });
        Some(Self {
            role: role.into(),
            started,
            stderr,
            stop,
            stages,
        })
    }

    pub(super) fn report(self, exit: Option<ExitStatus>) {
        let elapsed = self.started.elapsed().as_millis();
        self.stop.store(true, Ordering::Release);
        let [prepared, ready] = self.stages.join().unwrap();
        let last = match (prepared, ready) {
            (Some(prepared), Some(ready)) if ready < prepared => "prepared",
            (_, Some(_)) => "ready",
            (Some(_), None) => "prepared",
            (None, None) => "spawned",
        };
        let stderr = fs::read(&self.stderr).unwrap_or_default();
        let tail: Vec<_> = String::from_utf8_lossy(&stderr)
            .lines()
            .rev()
            .take(20)
            .map(str::to_owned)
            .collect();
        eprintln!(
            "B37 child {} spawned=0ms prepared={prepared:?} ready={ready:?} observed={elapsed}ms stage={last} exit={exit:?}\n{}",
            self.role,
            tail.into_iter().rev().collect::<Vec<_>>().join("\n")
        );
    }
}

#[test]
fn b37_windows_baseline() {
    if std::env::var_os("LILIKAN_RUN_B37_BASELINE").is_none() {
        return;
    }
    let _desktop = super::fixture::DESKTOP
        .lock()
        .unwrap_or_else(|error| error.into_inner());
    let current = std::env::current_exe().unwrap();
    let mut log = std::io::stderr();
    for case in CASES {
        let mut timings = Vec::new();
        for run in 1..=RUNS {
            let start = Instant::now();
            let sample = Command::new(&current)
                .args(["--exact", case, "--nocapture"])
                .env(MEASURE, "1")
                .output()
                .unwrap();
            if sample.status.success() {
                timings.push(start.elapsed().as_millis());
            } else {
                writeln!(
                    log,
                    "B37 BASELINE FAILURE {case} run={run} elapsed={}ms\n{}\n{}",
                    start.elapsed().as_millis(),
                    String::from_utf8_lossy(&sample.stdout),
                    String::from_utf8_lossy(&sample.stderr)
                )
                .unwrap();
            }
        }
        timings.sort_unstable();
        if timings.is_empty() {
            writeln!(log, "B37 BASELINE {case} {RUNS} runs: thiếu số đo").unwrap();
        } else {
            let percentile = |p: usize| timings[(timings.len() * p).div_ceil(100) - 1];
            writeln!(
                log,
                "B37 BASELINE {case} {RUNS} runs p50={}ms p95={}ms max={}ms red={}",
                percentile(50),
                percentile(95),
                timings.last().unwrap(),
                RUNS - timings.len()
            )
            .unwrap();
        }
    }
}
