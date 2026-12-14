//! Đo lặp các ca Windows thật theo yêu cầu của P-B37.

use std::{io::Write, process::Command, time::Instant};

const RUNS: usize = 30;
const CI_CASES: &[usize] = &[3, 6, 9, 12, 13, 16, 18];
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
fn summary(case: &str, samples: &[Option<u128>]) -> String {
    let mut timings: Vec<_> = samples.iter().flatten().copied().collect();
    timings.sort_unstable();
    let red = samples.len() - timings.len();
    let Some(max) = timings.last() else {
        return format!("B37 {case} {} runs: thiếu số đo, red={red}", samples.len());
    };
    let percentile = |p: usize| timings[(timings.len() * p).div_ceil(100) - 1];
    format!(
        "B37 {case} {} runs p50={}ms p95={}ms max={max}ms red={red}",
        samples.len(),
        percentile(50),
        percentile(95)
    )
}

// Nghiệm thu P-B37, ca 8: loại cả 30 lượt thì báo thiếu số đo.
#[test]
fn b37_all_excluded_runs_report_no_measurement() {
    let report = summary("b34_5e", &[None; RUNS]);
    assert!(report.contains("30 runs: thiếu số đo"));
    assert!(!report.contains("p50="));
    assert!(!report.contains("p95="));
    assert!(!report.contains("max="));
}

#[test]
fn b37_measure_reopen_windows() {
    if std::env::var_os("LILIKAN_MEASURE_REOPEN").is_none() && CI_CASES.is_empty() {
        return;
    }
    let _desktop = super::fixture::DESKTOP
        .lock()
        .unwrap_or_else(|error| error.into_inner());
    let executable = std::env::current_exe().unwrap();
    let mut log = std::io::stderr();
    let mut unmeasured = Vec::new();
    for (index, case) in CASES.iter().enumerate() {
        if !CI_CASES.is_empty() && !CI_CASES.contains(&index) {
            continue;
        }
        let mut samples = Vec::new();
        for number in 1..=RUNS {
            let start = Instant::now();
            let sample = Command::new(&executable)
                .args(["--exact", case, "--nocapture"])
                .env_remove("LILIKAN_MEASURE_REOPEN")
                .output()
                .unwrap();
            let elapsed = start.elapsed().as_millis();
            samples.push(sample.status.success().then_some(elapsed));
            if !sample.status.success() {
                writeln!(
                    log,
                    "B37 FAILURE {case} run={number} elapsed={elapsed}ms exit={}\n{}\n{}",
                    sample.status,
                    String::from_utf8_lossy(&sample.stdout),
                    String::from_utf8_lossy(&sample.stderr)
                )
                .unwrap();
            }
        }
        writeln!(log, "{}", summary(case, &samples)).unwrap();
        if samples.iter().all(Option::is_none) {
            unmeasured.push(case);
        }
    }
    assert!(
        unmeasured.is_empty(),
        "missing measurements: {unmeasured:?}"
    );
}
