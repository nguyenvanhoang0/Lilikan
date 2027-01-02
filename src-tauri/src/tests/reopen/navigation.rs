//! P-B89: mốc tải trang của từng cửa sổ và phân loại lượt tải không tới đích.

use std::{
    fs::{self, OpenOptions},
    io::{self, Write},
    path::Path,
    time::Duration,
};

use serde::{Deserialize, Serialize};

const JOURNAL: &str = "navigation-marks";

/// Mốc của một lượt tải. Mốc `Starting`, `Completed` lấy từ sự kiện gốc của WebView2, vì Wry
/// phát `Started` từ `ContentLoading` và phát `Finished` cả khi điều hướng lỗi.
#[derive(Clone, Copy, Debug, Deserialize, PartialEq, Serialize)]
#[serde(tag = "event", rename_all = "snake_case")]
pub(in crate::tests) enum Event {
    ListenerAttached,
    NavigateCalled,
    Starting {
        id: u64,
    },
    /// WebView2 xin `index.html` qua giao thức của Tauri.
    PageRequested,
    Completed {
        id: u64,
        success: bool,
        status: i32,
    },
    TauriFinished,
    PageReady,
}

#[derive(Clone, Copy, Debug, Deserialize, PartialEq, Serialize)]
pub(in crate::tests) struct Mark {
    /// Thế hệ cửa sổ mà adapter gắn vào trang: 0 là cửa sổ ban đầu, 1 là cửa sổ thay đầu tiên.
    generation: u32,
    at_us: u64,
    #[serde(flatten)]
    event: Event,
}

#[derive(Clone, Copy, Debug, PartialEq, Serialize)]
#[serde(tag = "verdict", rename_all = "snake_case")]
pub(in crate::tests) enum Verdict {
    NotStarted,
    Hung {
        last: Mark,
    },
    Failed {
        status: i32,
    },
    MissingFinished,
    /// Tauri đã báo tải xong nhưng trang chưa gửi tín hiệu qua IPC.
    PageSilent,
    Loaded,
    /// Lượt chờ kết thúc trước hạn khi trang còn đang tải.
    Pending,
    Inconclusive {
        reason: &'static str,
    },
}

/// Phân loại lượt tải của một cửa sổ theo các mốc ghi trước `cutoff`, trên cùng đồng hồ.
/// Mốc thiếu hoặc mâu thuẫn cho `Inconclusive`, không suy ra bên nào hỏng.
pub(in crate::tests) fn classify(marks: &[Mark], generation: u32, cutoff: Duration) -> Verdict {
    let marks: Vec<_> = marks
        .iter()
        .filter(|mark| mark.generation == generation && Duration::from_micros(mark.at_us) < cutoff)
        .collect();
    let first = |event: Event| {
        marks
            .iter()
            .filter(|m| m.event == event)
            .map(|m| m.at_us)
            .min()
    };
    let called = first(Event::NavigateCalled);
    // Trang trống dựng trước để gắn listener cũng có mốc riêng: chỉ xét từ lúc gọi điều hướng.
    let current = || {
        marks
            .iter()
            .filter(|mark| called.is_none_or(|called| mark.at_us >= called))
    };
    let start = current()
        .filter_map(|mark| match mark.event {
            Event::Starting { id } => Some((mark.at_us, id)),
            _ => None,
        })
        .max();
    let Some((started, id)) = start else {
        let loading = current().any(|mark| {
            matches!(
                mark.event,
                Event::Completed { .. } | Event::TauriFinished | Event::PageReady
            )
        });
        return if loading {
            Verdict::Inconclusive {
                reason: "load evidence without a start mark",
            }
        } else if first(Event::ListenerAttached)
            .zip(called)
            .is_some_and(|(attached, called)| attached < called)
        {
            Verdict::NotStarted
        } else {
            Verdict::Inconclusive {
                reason: "listener not proven to precede the navigation",
            }
        };
    };
    let after_start = |event: Event| {
        marks
            .iter()
            .any(|mark| mark.event == event && mark.at_us >= started)
    };
    let finished = after_start(Event::TauriFinished);
    let ready = after_start(Event::PageReady);
    let completed = marks.iter().find_map(|mark| match mark.event {
        Event::Completed {
            id: completed,
            success,
            status,
        } if completed == id => Some((success, status)),
        _ => None,
    });
    match completed {
        Some((false, status)) => Verdict::Failed { status },
        Some((true, _)) if !finished => Verdict::MissingFinished,
        Some((true, _)) if !ready => Verdict::PageSilent,
        Some((true, _)) => Verdict::Loaded,
        None if finished || ready => Verdict::Inconclusive {
            reason: "page loaded without a WebView2 completion",
        },
        None => Verdict::Hung {
            last: **marks.iter().max_by_key(|mark| mark.at_us).unwrap(),
        },
    }
}

/// Như [`classify`], nhưng chỉ kết luận thiếu mốc khi `observed` đã tới hạn.
fn classify_at(marks: &[Mark], generation: u32, cutoff: Duration, observed: Duration) -> Verdict {
    match classify(marks, generation, cutoff) {
        Verdict::NotStarted
        | Verdict::Hung { .. }
        | Verdict::MissingFinished
        | Verdict::PageSilent
            if observed < cutoff =>
        {
            Verdict::Pending
        }
        verdict => verdict,
    }
}

/// Tên mốc của trang nếu mốc thuộc cửa sổ hiện hành. Trang không gửi thế hệ thì nhận như trước.
pub(in crate::tests) fn accept_checkpoint(payload: &str, current: u32) -> Option<String> {
    #[derive(Deserialize)]
    #[serde(untagged)]
    enum Checkpoint {
        Plain(String),
        Scoped { name: String, generation: u32 },
    }
    match serde_json::from_str(payload).unwrap() {
        Checkpoint::Plain(name) => Some(name),
        Checkpoint::Scoped { name, generation } => (generation == current).then_some(name),
    }
}

/// Ghi thêm một mốc. Mỗi mốc là một lần ghi nối nên các luồng của A không xen dòng của nhau.
pub(in crate::tests) fn record(data: &Path, generation: u32, at: Duration, event: Event) {
    let mark = Mark {
        generation,
        at_us: at.as_micros().try_into().unwrap(),
        event,
    };
    let mut line = serde_json::to_string(&mark).unwrap();
    line.push('\n');
    OpenOptions::new()
        .create(true)
        .append(true)
        .open(data.join(JOURNAL))
        .unwrap()
        .write_all(line.as_bytes())
        .unwrap();
}

fn read(data: &Path) -> Vec<Mark> {
    // Lượt đọc có thể gặp dòng đang ghi dở: bỏ dòng đó, thiếu mốc thì ra «chưa kết luận».
    fs::read_to_string(data.join(JOURNAL))
        .unwrap_or_default()
        .lines()
        .filter_map(|line| serde_json::from_str(line).ok())
        .collect()
}

/// In kết luận kèm mọi mốc, để một lượt đỏ và một lượt xanh so được với nhau. Cửa sổ không gắn bộ nghe điều
/// hướng thì `result` chỉ ra «chưa kết luận»: khi đó đọc `marks` để biết trang dừng ở chặng nào.
pub(in crate::tests) fn report(
    output: &mut impl Write,
    data: &Path,
    generation: u32,
    cutoff: Duration,
    observed: Duration,
) -> io::Result<()> {
    let marks = read(data);
    let trace = serde_json::json!({
        "test": std::thread::current().name(),
        "generation": generation,
        "cutoff_us": cutoff.as_micros(),
        "observed_us": observed.as_micros(),
        "result": classify_at(&marks, generation, cutoff, observed),
        "marks": marks,
    });
    writeln!(output, "B89_NAVIGATION {trace}")
}

#[cfg(test)]
#[path = "navigation_tests.rs"]
mod tests;
