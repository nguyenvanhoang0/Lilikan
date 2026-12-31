//! Đo lượt dựng lại chỉ mục sau khi đổi bộ phân tích trên kho nhiều Chương (P-G16 ca 9).

use std::{
    num::NonZeroU32,
    sync::Arc,
    thread,
    time::{Duration, Instant},
};

use serde_json::json;

use crate::foundation::{
    n1_vault::storage::DbFile, n2_library::LibChapterCreateRes, n3_editor::DocTarget,
};

use super::super::{SearchScope, run_search_index, search_status};
use super::{NOW, counts::SearchFixture, save_content};

const CHAPTERS: usize = 3_000;
const PARAGRAPHS: usize = 12;
/// Cỡ lô của worker thật: `[tim] lo_cap_nhat_chi_muc`.
const BATCH: NonZeroU32 = NonZeroU32::new(200).unwrap();
const SENTENCE: &str = "Chiều xuống chậm trên bến, Hòa khép cửa rồi ngồi nghe mưa rơi ngoài hiên, \
    còn chú Thúy thì vẫn chèo đò sang sông như mọi ngày, chẳng ai hỏi han gì thêm nữa cả.";

fn save_chapter(fixture: &SearchFixture, chapter: &LibChapterCreateRes, n: usize) {
    let paragraphs: Vec<_> = (0..PARAGRAPHS)
        .map(|index| {
            json!({"type": "paragraph", "attrs": {"id": format!("p{index}")},
                "content": [{"type": "text", "text": format!("Đoạn {n} {index}. {SENTENCE}")}]})
        })
        .collect();
    let target = DocTarget {
        context_id: fixture.context,
        doc_id: chapter.doc_id,
    };
    save_content(&fixture.workspace.editor(), target, json!(paragraphs));
}

fn summary(mut times: Vec<Duration>) -> String {
    times.sort_unstable();
    format!(
        "{} lượt, giữa {:.1?}, lâu nhất {:.1?}",
        times.len(),
        times[times.len() / 2],
        times[times.len() - 1]
    )
}

// Nghiệm thu P-G16 ca 9: đo thời gian dựng lại 3.000 Chương; lưu và tìm vẫn chạy trong lúc đó.
#[test]
#[ignore = "measurement, about a minute"]
fn rebuilding_three_thousand_chapters_leaves_saving_free() {
    let fixture = SearchFixture::new();
    let vault = fixture.workspace.vault();
    let started = Instant::now();
    let chapters: Vec<_> = (0..CHAPTERS)
        .map(|n| {
            let chapter = fixture.chapter(None);
            save_chapter(&fixture, &chapter, n);
            chapter
        })
        .collect();
    eprintln!("dựng kho mẫu: {:.1?}", started.elapsed());
    let index = fixture.workspace.search();
    run_search_index(index, BATCH, NOW, &Arc::default()).unwrap();
    let mut save_number = CHAPTERS;
    let mut save_once = || {
        save_number += 1;
        let started = Instant::now();
        save_chapter(&fixture, &chapters[0], save_number);
        started.elapsed()
    };
    let baseline: Vec<_> = (0..50).map(|_| save_once()).collect();
    run_search_index(index, BATCH, NOW, &Arc::default()).unwrap();

    vault
        .write(DbFile::Index, |tx| {
            tx.execute("UPDATE search_meta SET analyzer_version = 1", [])?;
            Ok(())
        })
        .unwrap();
    let story = SearchScope::Context(fixture.context);
    let (rebuild, saves, searches) = thread::scope(|scope| {
        let running = scope.spawn(|| {
            let started = Instant::now();
            run_search_index(index, BATCH, NOW, &Arc::default()).unwrap();
            started.elapsed()
        });
        let (mut saves, mut searches) = (Vec::new(), Vec::new());
        while !running.is_finished() {
            saves.push(save_once());
            let started = Instant::now();
            // Chỉ đổi số phiên bản nên khóa có dấu chưa phải của phiên bản 1; tìm không dấu thì như thật.
            let found = fixture.query("cheo do", story, 10, None);
            searches.push(started.elapsed());
            assert_eq!(found.hits.len(), 10);
            // Nhịp dày hơn tay viết nhiều lần nhưng vẫn để lượt dựng bắt kịp.
            thread::sleep(Duration::from_millis(100));
        }
        (running.join().unwrap(), saves, searches)
    });
    eprintln!("dựng lại {CHAPTERS} Chương: {rebuild:.1?}");
    eprintln!("lưu khi rảnh: {}", summary(baseline));
    eprintln!("lưu trong lúc dựng: {}", summary(saves));
    eprintln!("tìm trong lúc dựng: {}", summary(searches));
    assert_eq!(search_status(vault).unwrap().analyzer_version, Some(2));
}
