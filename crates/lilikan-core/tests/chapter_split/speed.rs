//! Ca 16: Chương 50.000 tiếng, 500 neo.
use super::fixture::*;
use std::time::Instant;

/// Trần của phiếu là 1 giây trên máy đo, tính ở bản tối ưu:
/// `cargo test --release -p lilikan-core --test chapter_split fifty_thousand`.
/// Bản thử thường chậm hơn nhiều lần nên chỉ chặn chi phí tăng theo cấp số.
const SLACK: u128 = if cfg!(debug_assertions) { 12 } else { 1 };

#[test]
fn splits_fifty_thousand_words_with_five_hundred_anchors() {
    let book = Book::new();
    let text = "Hạnh nhóm bếp đợi ông Sáu chống sào về bến vắng ".repeat(5);
    let blocks: Vec<_> = (0..1_000)
        .map(|n| paragraph(&format!("p{n}"), &text))
        .collect();
    book.write(json!({"type": "doc", "content": blocks}));
    for n in 0..500 {
        let at = n * 2;
        let range = ((at, 5), (at, 9));
        match n % 5 {
            0 => drop(book.scene(((at, 0), (at + 9, 20)))),
            1 | 2 => drop(book.link(range)),
            3 => drop(book.idea_use(range)),
            _ => drop(book.doc_note(range)),
        }
    }
    let point = book.point(500, 9);
    let started = Instant::now();
    let req = LibChapterSplitReq {
        op_id: OpId::new(),
        point,
    };
    lib_chapter_split(&book.editor, &req, 50, HOOKS, &narrative()).unwrap();
    let split = started.elapsed();
    let started = Instant::now();
    book.undo(req.op_id).unwrap();
    let undo = started.elapsed();
    assert!(
        split.max(undo).as_millis() < 1_000 * SLACK,
        "split {split:?}, undo {undo:?}"
    );
}
