//! Nhánh đo tạm của P-B54, không gộp: thời gian mở và đóng kho (Quyết định TL 29/12 17:24, #484).
mod side;

use super::*;
use lilikan_core::{
    b54_trace,
    foundation::n1_vault::storage::{DbFile, Vault},
};
use std::time::{Duration, Instant};

const CHAPTERS: i64 = 200;
const PARAGRAPHS: usize = 40;
const WAIT: Duration = Duration::from_secs(120);

// Khoảng 3.000 chữ mỗi Chương, chia đoạn như bản văn thật.
fn chapter_text(seed: usize) -> Value {
    const WORDS: [&str; 15] = [
        "gió",
        "lại",
        "về",
        "bến",
        "sông",
        "người",
        "lái",
        "đò",
        "nhìn",
        "mưa",
        "đường",
        "xa",
        "chiều",
        "nhớ",
        "nhà",
    ];
    let paragraphs: Vec<Value> = (0..PARAGRAPHS)
        .map(|p| {
            let text: Vec<&str> = (0..75)
                .map(|w| WORDS[(seed * 7 + p * 11 + w * w) % WORDS.len()])
                .collect();
            json!({"type":"paragraph","attrs":{"id":format!("p-{p}")},
                "content":[{"type":"text","text":text.join(" ")}]})
        })
        .collect();
    json!({"type":"doc","content":paragraphs})
}

struct Probe {
    app: Harness,
    workspace: PathBuf,
    root: tempfile::TempDir,
}

impl Probe {
    fn new() -> Self {
        let root = tempfile::tempdir().unwrap();
        let (app, id) = journal::start(root.path());
        let story = app.create_story(CHAPTERS as usize);
        for (n, target) in story.docs.iter().enumerate() {
            let opened = app.open_main(target);
            app.call(
                "ed_doc_save",
                json!({"op_id":op(),"context_id":target["context_id"],"doc_id":target["doc_id"],
                    "pane_id":PANE_ID,"expected_rev":opened["revision_id"],"save_kind":"auto",
                    "content":chapter_text(n)}),
            );
        }
        side::settle(&app);
        app.state().close_vault();
        let workspace = root.path().join("data/vaults").join(id.as_str().unwrap());
        Self {
            app,
            workspace,
            root,
        }
    }

    // Sửa dữ liệu khi không có phiên, nên không worker nào được đánh thức.
    fn offline<T>(&self, run: impl FnOnce(&Vault) -> T) -> T {
        let vault = Vault::open(&self.workspace).unwrap();
        run(&vault)
    }

    // Bảo đảm có đúng `count` lượt lưu Chương khác nhau đang chờ, như tác giả vừa lưu.
    fn pend(&self, count: i64) {
        self.offline(|vault| {
            vault
                .write(DbFile::Workspace, |tx| {
                    tx.execute(
                        "UPDATE event_consumers SET last_seq =
                           (SELECT seq FROM sqlite_sequence WHERE name = 'core_events')
                         WHERE consumer_key = 'search'",
                        [],
                    )?;
                    let added = tx.execute(
                        "INSERT INTO core_events (event_kind, scope_id, context_id, object_id,
                           object_kind, payload, committed_utc_ms)
                         SELECT event_kind, scope_id, context_id, object_id, object_kind, payload,
                           committed_utc_ms
                         FROM core_events WHERE seq IN (
                           SELECT max(seq) FROM core_events WHERE event_kind = 'doc.saved'
                           GROUP BY object_id ORDER BY 1 DESC LIMIT ?1)",
                        [count],
                    )?;
                    assert_eq!(added as i64, count);
                    Ok(())
                })
                .unwrap();
        });
    }

    // Kho chưa từng có chỉ mục: worker phải dựng từ đầu, như lần mở đầu tiên sau khi có worker.
    fn forget_index(&self) {
        self.offline(|vault| {
            vault
                .write(DbFile::Workspace, |tx| {
                    tx.execute(
                        "DELETE FROM event_consumers WHERE consumer_key = 'search'",
                        [],
                    )?;
                    Ok(())
                })
                .unwrap();
        });
    }

    fn prepare(&self, case: &str) {
        match case {
            "idle" => {}
            "pending20" => self.pend(20),
            "pending200" => self.pend(CHAPTERS),
            "never" => self.forget_index(),
            other => panic!("unknown case {other}"),
        }
    }

    fn open(&self) -> Duration {
        b54_trace::take();
        let start = Instant::now();
        let opened = self.app.open_vault();
        let elapsed = start.elapsed();
        assert_eq!(opened["status"], "opened");
        elapsed
    }

    // Thời gian một lượt bắt kịp không bị ngắt, để rải lúc đóng đều trên cả lượt.
    fn full_pass(&self, case: &str) -> Duration {
        self.prepare(case);
        self.open();
        let started = side::wait_until_busy();
        side::settle(&self.app);
        let elapsed = started.elapsed();
        self.app.state().close_vault();
        elapsed
    }

    fn sample(&self, case: &str, mode: &str, delay: Duration) {
        self.prepare(case);
        let open = self.open();
        if case == "idle" {
            side::settle(&self.app);
        } else {
            side::wait_until_busy();
            std::thread::sleep(delay);
        }
        let start = Instant::now();
        self.app.state().close_vault();
        let closed = start.elapsed();
        let since = |at: Instant| {
            (at.saturating_duration_since(start).as_secs_f64()
                - start.saturating_duration_since(at).as_secs_f64())
                * 1000.0
        };
        let marks: Vec<Value> = b54_trace::take()
            .into_iter()
            .map(|(at, name)| json!([name, since(at)]))
            .collect();
        println!(
            "B54_OPEN_CLOSE {}",
            json!({"side":side::NAME,"case":case,"mode":mode,
                "delay_ms":delay.as_secs_f64()*1000.0,"open_ms":open.as_secs_f64()*1000.0,
                "close_ms":closed.as_secs_f64()*1000.0,"marks":marks})
        );
    }
}

#[test]
fn b54_open_close() {
    let Ok(rounds) = std::env::var("B54_ROUNDS") else {
        return;
    };
    let rounds: u32 = rounds.parse().unwrap();
    let start = Instant::now();
    let probe = Probe::new();
    println!(
        "B54_PREPARED side={} {:?} {:?}",
        side::NAME,
        start.elapsed(),
        probe.root.path()
    );
    // Một lượt bỏ đi để làm ấm.
    probe.open();
    side::settle(&probe.app);
    probe.app.state().close_vault();
    // Một đợt đủ bảy tình huống để chắc không lùi; các đợt còn lại chỉ đo hai tình huống TL giao.
    let all = std::env::var("B54_CASES").as_deref() == Ok("all");
    if all {
        for _ in 0..rounds {
            probe.sample("idle", "settled", Duration::ZERO);
        }
    }
    let cases: &[&str] = if all {
        &["pending20", "pending200", "never"]
    } else {
        &["pending200", "never"]
    };
    // Mỗi đợt lệch pha để các đợt cùng cỡ lô rải trên những điểm đóng khác nhau.
    let phase: f64 = std::env::var("B54_PHASE").unwrap().parse().unwrap();
    for &case in cases {
        let pass = probe.full_pass(case);
        println!("B54_PASS side={} case={case} {pass:?}", side::NAME);
        for n in 0..rounds {
            if all {
                probe.sample(case, "now", Duration::ZERO);
            }
            let at = (f64::from(n) + phase) / f64::from(rounds);
            probe.sample(case, "sweep", pass.mul_f64(at));
        }
    }
}
