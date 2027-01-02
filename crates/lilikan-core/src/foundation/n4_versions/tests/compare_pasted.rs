use std::{
    collections::BTreeSet,
    time::{Duration, Instant},
};

use serde_json::{Value, json};
use unicode_normalization::UnicodeNormalization;

use super::{
    super::compare::{PARAGRAPH_PAIR_LIMIT, compare_paragraphs},
    *,
};
use crate::foundation::n3_editor::SaveKind;

const SYLLABLES: &str = "chị anh em ông bà cha mẹ con thuyền sông núi rừng biển trời đất mưa gió nắng \
    đêm ngày sáng chiều tối trăng sao đèn lửa khói sương lạnh ấm nóng buồn vui giận sợ thương nhớ \
    quên đi về đến ở lại đứng ngồi nằm chạy nhìn nghe nói hỏi đáp cười khóc im gọi cầm buông mở \
    đóng cửa nhà sân vườn đường cầu bến chợ làng phố trường lớp sách bút thư giấy mực áo khăn nón \
    giày gạo cơm nước trà rượu bánh cá thịt rau quả hoa lá cành gốc rễ chim mèo chó ngựa trâu bò \
    kiếm giáo cung tên trống chuông vàng bạc sắt đá gỗ tre một hai ba bốn năm sáu bảy tám chín \
    mười trăm nghìn xanh đỏ tím trắng đen cao thấp dài ngắn rộng hẹp sâu nông già trẻ lớn nhỏ";

/// Sinh chữ theo hạt cố định, tiếng đứng đầu bảng gặp nhiều hơn như văn thật.
struct Writer(u64);

impl Writer {
    fn below(&mut self, bound: usize) -> usize {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        usize::try_from(self.0 % u64::try_from(bound).unwrap()).unwrap()
    }

    fn sentence(&mut self, words: usize) -> String {
        let syllables: Vec<_> = SYLLABLES.split_whitespace().collect();
        let text: Vec<_> = (0..words)
            .map(|_| {
                let bound = self.below(syllables.len()) + 1;
                syllables[self.below(bound)]
            })
            .collect();
        format!("{}.", text.join(" "))
    }

    fn chapter(&mut self, count: usize) -> Vec<String> {
        (0..count)
            .map(|_| format!("{} {}", self.sentence(17), self.sentence(16)))
            .collect()
    }
}

fn paragraph(id: &str, text: &str) -> Value {
    json!({
        "type": "paragraph",
        "attrs": { "id": id },
        "content": [{ "type": "text", "text": text }],
    })
}

/// Các đoạn mang ID `<tiền tố>-<vị trí>`; tiền tố khác nhau thì không đoạn nào chung ID.
fn chapter_of<T: AsRef<str>>(prefix: &str, texts: &[T]) -> Value {
    let content: Vec<_> = texts
        .iter()
        .enumerate()
        .map(|(index, text)| paragraph(&format!("{prefix}-{index}"), text.as_ref()))
        .collect();
    json!({ "type": "doc", "content": content })
}

/// Sửa vài chữ cuối đoạn, như chị Lam chữa một câu.
fn edit(text: &str) -> String {
    let words: Vec<_> = text.split(' ').collect();
    format!("{} vừa mới chữa.", words[..words.len() - 3].join(" "))
}

fn edit_at(texts: &[String], places: &[usize]) -> Vec<String> {
    let mut texts = texts.to_vec();
    for &place in places {
        texts[place] = edit(&texts[place]);
    }
    texts
}

fn pasted<T: AsRef<str>, U: AsRef<str>>(before: &[T], after: &[U]) -> VerCompareRes {
    compare_paragraphs(&chapter_of("old", before), &chapter_of("new", after))
}

#[derive(Debug, PartialEq)]
struct Counts {
    added: usize,
    removed: usize,
    changed: usize,
    moved: usize,
    unchanged: usize,
}

fn counts(res: &VerCompareRes) -> Counts {
    Counts {
        added: res.added.len(),
        removed: res.removed.len(),
        changed: res.changed.len(),
        moved: res.moved.len(),
        unchanged: res.unchanged.len(),
    }
}

fn changed_pairs(res: &VerCompareRes) -> Vec<(usize, usize)> {
    res.changed
        .iter()
        .map(|item| (item.before_position.unwrap(), item.after_position.unwrap()))
        .collect()
}

fn unchanged_pairs(res: &VerCompareRes) -> Vec<(usize, usize)> {
    res.unchanged
        .iter()
        .map(|pair| (pair.before_position, pair.after_position))
        .collect()
}

/// Mỗi đoạn của mỗi bên ở đúng một nhóm; một cặp được ở cả «dời» và «sửa».
fn assert_partition(res: &VerCompareRes, before: usize, after: usize) {
    let mut seen_before = BTreeSet::new();
    let mut seen_after = BTreeSet::new();
    let pairs: BTreeSet<_> = res
        .moved
        .iter()
        .chain(&res.changed)
        .map(|item| (item.before_position.unwrap(), item.after_position.unwrap()))
        .chain(unchanged_pairs(res))
        .collect();
    for (old, new) in pairs {
        assert!(seen_before.insert(old), "before {old} counted twice");
        assert!(seen_after.insert(new), "after {new} counted twice");
    }
    for item in &res.added {
        assert!(seen_after.insert(item.after_position.unwrap()));
    }
    for item in &res.removed {
        assert!(seen_before.insert(item.before_position.unwrap()));
    }
    assert!(seen_before.into_iter().eq(0..before));
    assert!(seen_after.into_iter().eq(0..after));
}

/// So qua Kho thật, trả cả thời gian của lệnh.
fn compare_saved(before: Value, after: Value) -> (VerCompareRes, Duration) {
    let dir = TestDirectory::new();
    let vault = dir.open();
    let editor = Editor::new(dir.open());
    let target = doc(&editor, context(&vault));
    let before_revision_id = save_content(&editor, target, before, SaveKind::Auto);
    let after_revision_id = save_content(&editor, target, after, SaveKind::Auto);
    let started = Instant::now();
    let res = ver_compare(
        &vault,
        VerCompareReq {
            context_id: target.context_id,
            doc_id: target.doc_id,
            before_revision_id,
            after_revision_id,
        },
    )
    .unwrap();
    (res, started.elapsed())
}

const EDITED: [usize; 8] = [3, 11, 24, 37, 50, 63, 76, 88];

// Nghiệm thu P-G18 (ca 1): sửa 8 câu trong 90 đoạn bằng Word rồi dán về.
#[test]
fn pasting_back_an_edited_chapter_shows_only_the_edits() {
    let before = Writer(0x6018_0001).chapter(90);
    let after = edit_at(&before, &EDITED);
    let (res, _) = compare_saved(chapter_of("old", &before), chapter_of("new", &after));
    assert_eq!(changed_pairs(&res), EDITED.map(|place| (place, place)));
    assert_eq!(
        counts(&res),
        Counts {
            added: 0,
            removed: 0,
            changed: 8,
            moved: 0,
            unchanged: 82,
        }
    );
    // Mục «Sửa» mang ID của bản sau và nguyên nội dung hai bên.
    assert_eq!(res.changed[0].paragraph_id.as_deref(), Some("new-3"));
    assert_eq!(res.changed[0].before, Some(paragraph("old-3", &before[3])));
    assert_eq!(res.changed[0].after, Some(paragraph("new-3", &after[3])));
}

// Nghiệm thu P-G18 (ca 2): thêm hai đoạn, bỏ một đoạn.
#[test]
fn pasted_insertions_and_removals_are_counted_exactly() {
    let mut writer = Writer(0x6018_0002);
    let before = writer.chapter(30);
    let mut after = before.clone();
    after.remove(20);
    after.insert(12, writer.sentence(30));
    after.insert(0, writer.sentence(30));
    let res = pasted(&before, &after);
    let places = |items: &[ParagraphChange]| -> Vec<_> {
        items
            .iter()
            .map(|item| (item.before_position, item.after_position))
            .collect()
    };
    assert_eq!(places(&res.added), [(None, Some(0)), (None, Some(13))]);
    assert_eq!(places(&res.removed), [(Some(20), None)]);
    assert_eq!(res.unchanged.len(), 29);
    assert!(res.changed.is_empty() && res.moved.is_empty());
}

// Nghiệm thu P-G18 (ca 3): đảo hai đoạn trong bản dán là thêm và bớt, không «dời».
#[test]
fn swapped_pasted_paragraphs_are_added_and_removed_not_moved() {
    let before = Writer(0x6018_0003).chapter(20);
    for (first, second, moved_out) in [(6, 7, 1), (4, 15, 2)] {
        let mut after = before.clone();
        after.swap(first, second);
        let res = pasted(&before, &after);
        assert_eq!(
            counts(&res),
            Counts {
                added: moved_out,
                removed: moved_out,
                changed: 0,
                moved: 0,
                unchanged: 20 - moved_out,
            }
        );
        assert_partition(&res, 20, 20);
    }
}

// Nghiệm thu P-G18 (ca 4): tách một đoạn, nhập hai đoạn không kéo lệch các đoạn sau.
#[test]
fn splitting_or_joining_a_paragraph_does_not_shift_the_rest() {
    let before = Writer(0x6018_0004).chapter(12);
    let (head, tail) = before[5].split_once(". ").unwrap();
    let mut split = before.clone();
    split.splice(5..=5, [format!("{head}."), tail.to_owned()]);

    for (left, right) in [(&before, &split), (&split, &before)] {
        let res = pasted(left, right);
        let one_sided = res.added.len() + res.removed.len();
        assert_eq!((res.changed.len(), one_sided), (1, 1));
        let rest: Vec<_> = (0..12)
            .filter(|&place| place != 5)
            .map(|place| {
                let shifted =
                    |texts: &Vec<String>| place + usize::from(texts.len() > 12 && place > 5);
                (shifted(left), shifted(right))
            })
            .collect();
        assert_eq!(unchanged_pairs(&res), rest);
        assert_partition(&res, left.len(), right.len());
    }
}

// Nghiệm thu P-G18 (ca 5): đoạn giống hệt nhau ghép theo thứ tự.
#[test]
fn repeated_paragraphs_pair_in_order() {
    let mut writer = Writer(0x6018_0005);
    let texts = writer.chapter(3);
    let before = ["—", &texts[0], "Im lặng.", "Im lặng.", &texts[1], "—", "—"];
    let after = [
        "—",
        &texts[0],
        "Im lặng.",
        "Im lặng.",
        "Im lặng.",
        &texts[1],
        "—",
        "—",
    ];
    let res = pasted(&before, &after);
    assert_eq!(
        unchanged_pairs(&res),
        [(0, 0), (1, 1), (2, 2), (3, 3), (4, 5), (5, 6), (6, 7)]
    );
    assert_eq!(res.added.len(), 1);
    assert_eq!(res.added[0].after_position, Some(4));
    assert!(res.removed.is_empty() && res.changed.is_empty() && res.moved.is_empty());

    let back = pasted(&after, &before);
    assert_eq!((back.unchanged.len(), back.removed.len()), (7, 1));
    assert!(back.added.is_empty() && back.changed.is_empty() && back.moved.is_empty());
}

/// Chương cứ `every` đoạn có một dấu ngăn «—», và tám đoạn văn đứng ngay trước dấu ngăn được chữa.
fn chapter_with_dividers(
    writer: &mut Writer,
    count: usize,
    every: usize,
) -> (Vec<String>, Vec<String>) {
    let mut before = writer.chapter(count);
    for text in before.iter_mut().step_by(every) {
        *text = "—".to_owned();
    }
    let step = count / 9 / every * every;
    let edited: Vec<_> = (1..=8).map(|turn| turn * step + every - 1).collect();
    let after = edit_at(&before, &edited);
    (before, after)
}

// Nghiệm thu P-G18 (ca 5b): thêm một «—» ở đầu không làm mất các chỗ «Sửa» phía sau.
#[test]
fn an_extra_divider_does_not_hide_the_edits() {
    let (before, mut after) = chapter_with_dividers(&mut Writer(0x6018_005B), 90, 3);
    after.insert(0, "—".to_owned());
    let res = pasted(&before, &after);
    assert_eq!(
        counts(&res),
        Counts {
            added: 1,
            removed: 0,
            changed: 8,
            moved: 0,
            unchanged: 82,
        }
    );
}

// Nghiệm thu P-G18 (ca 6): viết lại hoàn toàn thì không ghép gượng. Ca giữ, xanh trên mã cũ.
#[test]
fn a_full_rewrite_is_not_forced_into_pairs() {
    let mut writer = Writer(0x6018_0006);
    let before: Vec<_> = (0..12).map(|_| writer.sentence(33)).collect();
    let after: Vec<_> = (0..12)
        .map(|index| format!("Trang {index} kể chuyện khác hẳn, thứ {index}{index} trong sổ tay"))
        .collect();
    let res = pasted(&before, &after);
    assert_eq!((res.added.len(), res.removed.len()), (12, 12));
    assert!(res.changed.is_empty() && res.unchanged.is_empty() && res.moved.is_empty());
}

// Nghiệm thu P-G18 (Hợp đồng): đúng nửa số tiếng chung thì ghép, dưới nửa thì không.
#[test]
fn half_shared_words_is_the_pairing_threshold() {
    let at_half = pasted(&["Đi."], &["Đi thôi con."]);
    assert_eq!(changed_pairs(&at_half), [(0, 0)]);
    let below = pasted(&["Đi."], &["Đi thôi con à."]);
    assert_eq!((below.added.len(), below.removed.len()), (1, 1));
    assert!(below.changed.is_empty());
    // Đoạn chỉ có dấu, không có tiếng nào, chỉ ghép khi giống hệt.
    let signs = pasted(&["***"], &["—"]);
    assert_eq!((signs.added.len(), signs.removed.len()), (1, 1));
}

// Nghiệm thu P-G18 (ca 7, Bất biến 3): khác thứ mắt không thấy là không đổi, khác dấu nháy là «Sửa».
#[test]
fn word_typography_still_pairs_and_only_visible_differences_are_edits() {
    let mut writer = Writer(0x6018_0007);
    let before: Vec<_> = (0..90)
        .map(|_| format!("Chị nói: \"{}\" Rồi  thôi.", writer.sentence(20)))
        .collect();
    let decomposed: Vec<String> = before.iter().map(|text| text.nfd().collect()).collect();
    let trailing: Vec<_> = before.iter().map(|text| format!("{text} \u{a0}")).collect();
    for after in [&decomposed, &trailing] {
        assert_ne!(after, &before);
        for res in [pasted(&before, after), pasted(after, &before)] {
            assert_eq!(res.unchanged.len(), 90);
            assert_partition(&res, 90, 90);
        }
    }
    let curly: Vec<_> = before
        .iter()
        .map(|text| text.replacen('"', "“", 1).replacen('"', "”", 1))
        .collect();
    let spacing: Vec<_> = before.iter().map(|text| text.replace("  ", " ")).collect();
    for after in [&curly, &spacing] {
        assert_ne!(after, &before);
        let res = pasted(&before, after);
        assert_eq!(res.changed.len(), 90);
        assert_partition(&res, 90, 90);
    }
}

// Nghiệm thu P-G18 (Bất biến 1, 3): ngoại lệ NFC chỉ cho cặp ghép theo chữ; định dạng khác vẫn là «Sửa».
#[test]
fn invisible_differences_do_not_hide_formatting_or_change_id_pairs() {
    let composed = "Chị Lam gấp thư lại";
    let decomposed: String = composed.nfd().collect();
    let runs = |id: &str, first: &str, second: &str, mark: &str| {
        json!({
            "type": "paragraph",
            "attrs": { "id": id },
            "content": [
                { "type": "text", "text": first },
                { "type": "text", "text": second, "marks": [{ "type": mark }] },
            ],
        })
    };
    let compare = |before: Value, after: Value| {
        compare_paragraphs(
            &json!({ "type": "doc", "content": [before] }),
            &json!({ "type": "doc", "content": [after] }),
        )
    };

    // Cùng ID thì giữ đúng như trước phiếu: khác byte là «Sửa».
    let same_id = compare(paragraph("p", composed), paragraph("p", &decomposed));
    assert_eq!(same_id.changed.len(), 1);

    let bold = compare(
        runs("a", composed, " rồi đi", "bold"),
        runs("b", &decomposed, " rồi đi  ", "bold"),
    );
    assert_eq!(bold.unchanged.len(), 1);
    // Khoảng trắng cuối đoạn nằm riêng một nút chữ cũng không thấy được.
    let blank_run = compare(paragraph("a", composed), runs("b", composed, "  ", "bold"));
    assert_eq!(blank_run.unchanged.len(), 1);

    // Dòng trống trong bản thảo không có `content`; dán về thì thành một khoảng trắng.
    let mut empty = paragraph("a", "");
    empty.as_object_mut().unwrap().remove("content");
    assert_eq!(compare(empty, paragraph("b", " ")).unchanged.len(), 1);

    let italic = compare(
        runs("a", composed, " rồi đi", "bold"),
        runs("b", composed, " rồi đi", "italic"),
    );
    assert_eq!(italic.changed.len(), 1);
    let mut heading = paragraph("b", composed);
    heading["type"] = json!("heading");
    heading["attrs"]["level"] = json!(2);
    assert_eq!(compare(paragraph("a", composed), heading).changed.len(), 1);
}

// Nghiệm thu P-G18 (ca 8): 20.000 tiếng, 600 đoạn, không đoạn nào chung ID. Hạn đo ở bản phát hành.
#[test]
fn a_long_pasted_chapter_compares_within_the_time_limit() {
    let mut writer = Writer(0x6018_0008);
    let before = writer.chapter(600);
    let words: usize = before.iter().map(|text| text.split(' ').count()).sum();
    assert!((19_000..21_000).contains(&words));
    let few = edit_at(&before, &[5, 120, 300, 599]);
    let every: Vec<_> = (0..600).collect();
    for (after, changed) in [(few, 4), (edit_at(&before, &every), 600)] {
        let (res, elapsed) = compare_saved(chapter_of("old", &before), chapter_of("new", &after));
        eprintln!("600 paragraphs, {changed} edited: {elapsed:?}");
        assert_eq!(res.changed.len(), changed);
        assert_eq!(res.unchanged.len(), 600 - changed);
        if !cfg!(debug_assertions) {
            assert!(elapsed.as_millis() < 200, "took {elapsed:?}");
        }
    }
}

// Nghiệm thu P-G18 (ca 8b): khoảng quá trần chỉ ghép chữ giống hệt, nhưng khoảng con dưới trần vẫn như thường.
#[test]
fn a_gap_over_the_limit_pairs_only_identical_text() {
    let mut writer = Writer(0x6018_008B);
    let before = writer.chapter(3_000);
    let every: Vec<_> = (0..3_000).collect();
    let started = Instant::now();
    let rewritten = pasted(&before, &edit_at(&before, &every));
    assert_eq!(
        (rewritten.added.len(), rewritten.removed.len()),
        (3_000, 3_000)
    );
    eprintln!("3000 paragraphs, all edited: {:?}", started.elapsed());

    let edited = [0, 7, 8, 900, 1_500, 2_100, 2_998, 2_999];
    let few = pasted(&before, &edit_at(&before, &edited));
    assert_eq!(changed_pairs(&few), edited.map(|place| (place, place)));
    assert_eq!(few.unchanged.len(), 2_992);

    // Dấu ngăn chiếm nửa Chương cũng không được lấn các đoạn chỉ có một.
    for every in [3, 2] {
        let (before, mut after) = chapter_with_dividers(&mut writer, 3_000, every);
        after.insert(0, "—".to_owned());
        let started = Instant::now();
        let divided = pasted(&before, &after);
        eprintln!("3000 paragraphs with dividers: {:?}", started.elapsed());
        assert_eq!(
            counts(&divided),
            Counts {
                added: 1,
                removed: 0,
                changed: 8,
                moved: 0,
                unchanged: 2_992,
            }
        );
    }

    // Không đoạn nào có chữ riêng để làm mốc: vẫn ghép theo thứ tự.
    let same = vec!["—"; 1_200];
    let repeated = pasted(&same, &same[..1_100]);
    assert_eq!(
        (repeated.unchanged.len(), repeated.removed.len()),
        (1_100, 100)
    );
}

// Nghiệm thu P-G18 (ca 9): dán lại nửa Chương, nửa kia giữ ID.
#[test]
fn half_pasted_chapter_keeps_id_pairs_and_matches_the_rest_by_text() {
    let texts = Writer(0x6018_0009).chapter(40);
    let before = chapter_of("old", &texts);
    let mut after = chapter_of("old", &edit_at(&texts, &[2, 30]));
    for place in 20..40 {
        after["content"][place]["attrs"]["id"] = json!(format!("new-{place}"));
    }
    // Đoạn giữ ID mà viết lại hẳn vẫn là cặp cũ.
    after["content"][10]["content"][0]["text"] = json!("Khác hẳn.");
    let res = compare_paragraphs(&before, &after);
    assert_eq!(changed_pairs(&res), [(2, 2), (10, 10), (30, 30)]);
    assert_eq!(res.unchanged.len(), 37);
    assert_partition(&res, 40, 40);
}

// Nghiệm thu P-G18 (ca 10): đoạn dời theo ID vẫn «dời», không cắt khoảng của các đoạn dán lại.
#[test]
fn a_moved_paragraph_stays_moved_beside_a_pasted_range() {
    let texts = Writer(0x6018_0010).chapter(90);
    let before = chapter_of("old", &texts);
    let mut content = before["content"].as_array().unwrap().clone();
    for (place, node) in content.iter_mut().enumerate().take(60).skip(39) {
        node["attrs"]["id"] = json!(format!("new-{place}"));
    }
    let moved = content.remove(4);
    content.push(moved);
    let res = compare_paragraphs(&before, &json!({ "type": "doc", "content": content }));
    assert_eq!(
        counts(&res),
        Counts {
            added: 0,
            removed: 0,
            changed: 0,
            moved: 1,
            unchanged: 89,
        }
    );
    assert_eq!(res.moved[0].paragraph_id.as_deref(), Some("old-4"));
}

// Nghiệm thu P-G18 (ca 10b): cặp theo vị trí chéo cặp theo ID thì không cùng làm mốc chia khoảng.
#[test]
fn crossing_id_and_position_pairs_do_not_break_the_partition() {
    let texts = Writer(0x6018_010B).chapter(4);
    let mut before = chapter_of("old", &texts);
    before["content"][1]
        .as_object_mut()
        .unwrap()
        .remove("attrs");
    let after = json!({
        "type": "doc",
        "content": [
            paragraph("old-2", &texts[2]),
            paragraph("new-1", &texts[1]),
            paragraph("new-0", &texts[0]),
            paragraph("new-3", &texts[3]),
        ],
    });
    let res = compare_paragraphs(&before, &after);
    assert_partition(&res, 4, 4);
    assert_eq!(
        counts(&res),
        Counts {
            added: 1,
            removed: 1,
            changed: 0,
            moved: 0,
            unchanged: 3,
        }
    );

    // Đoạn 3 của bản cũ nằm trong tầm của cả hai cặp chéo nhau: chỉ được ghép một lần.
    let texts = Writer(0x6018_010C).chapter(5);
    let mut before = chapter_of("old", &texts);
    before["content"][2]
        .as_object_mut()
        .unwrap()
        .remove("attrs");
    let after = json!({
        "type": "doc",
        "content": [
            paragraph("new-0", &texts[3]),
            paragraph("old-4", &texts[4]),
            paragraph("new-2", &texts[2]),
            paragraph("new-3", &texts[3]),
            paragraph("new-4", &texts[0]),
        ],
    });
    let res = compare_paragraphs(&before, &after);
    assert_partition(&res, 5, 5);
    assert_eq!(unchanged_pairs(&res), [(4, 1), (2, 2), (3, 3)]);
}

// Nghiệm thu P-G18 (ca 11): xóa một đoạn rồi gõ lại gần như cũ là một «Sửa».
#[test]
fn retyping_a_deleted_paragraph_is_one_edit() {
    let texts = Writer(0x6018_0011).chapter(10);
    let before = chapter_of("old", &texts);
    let mut after = before.clone();
    after["content"][6] = paragraph("typed", &edit(&texts[6]));
    let res = compare_paragraphs(&before, &after);
    assert_eq!(changed_pairs(&res), [(6, 6)]);
    assert_eq!(res.unchanged.len(), 9);
    assert!(res.added.is_empty() && res.removed.is_empty() && res.moved.is_empty());
}

// Nghiệm thu P-G18 (Bất biến 1): hai đoạn trùng ID ghép theo chữ thì không thành «dời».
#[test]
fn text_pairs_with_duplicate_ids_are_not_moved() {
    let texts = Writer(0x6018_0012).chapter(4);
    let content = |order: [(&str, usize); 4]| {
        let nodes = order.map(|(id, index)| paragraph(id, &texts[index]));
        json!({ "type": "doc", "content": nodes })
    };
    // ID chỉ nhận diện được đoạn «dup» đứng sau; đoạn «dup» kia tìm theo chữ, không đứng lệch chỗ.
    let res = compare_paragraphs(
        &content([("dup", 0), ("a", 1), ("b", 2), ("dup", 3)]),
        &content([("dup", 3), ("dup", 0), ("a", 1), ("b", 2)]),
    );
    assert_eq!(unchanged_pairs(&res), [(0, 1), (1, 2), (2, 3)]);
    assert_eq!(res.moved.len(), 1);
    assert_eq!(res.moved[0].before_position, Some(3));
    assert_partition(&res, 4, 4);
}

// Nghiệm thu P-G18 (Bất biến 1, 2, 4): 500 cặp ngẫu nhiên hạt cố định, chữ lặp, ID trùng, thiếu và mới.
#[test]
fn random_pasted_chapters_keep_id_pairs_and_give_one_stable_partition() {
    let mut writer = Writer(0x6018_2026_1230_0004);
    for case in 0..500 {
        let pool = writer.chapter(5);
        let count = writer.below(14);
        let mut before = Vec::new();
        for index in 0..count {
            let text = match writer.below(3) {
                0 => "—".to_owned(),
                _ => pool[writer.below(pool.len())].clone(),
            };
            let mut node = paragraph(&format!("p{index}"), &text);
            if writer.below(6) == 0 {
                node.as_object_mut().unwrap().remove("attrs");
            }
            before.push(node);
        }
        let mut after = before.clone();
        for (index, node) in after.iter_mut().enumerate() {
            if writer.below(2) == 0 {
                node["attrs"] = json!({ "id": format!("n{index}") });
            }
            if writer.below(4) == 0 {
                let text = edit(&pool[writer.below(pool.len())]);
                node["content"][0]["text"] = json!(text);
            }
            if writer.below(8) == 0 {
                node["attrs"] = json!({ "id": format!("p{}", writer.below(count)) });
            }
        }
        for _ in 0..writer.below(4) {
            if after.len() > 1 {
                let (left, right) = (writer.below(after.len()), writer.below(after.len()));
                after.swap(left, right);
                after.remove(writer.below(after.len()));
            }
        }
        let (old, new) = (before.len(), after.len());
        let id_of = |node: &Value| node["attrs"]["id"].as_str().map(str::to_owned);
        let mut seen = BTreeSet::new();
        let mut id_pairs = Vec::new();
        for (place, node) in after.iter().enumerate() {
            let Some(id) = id_of(node) else { continue };
            let found = before
                .iter()
                .position(|node| id_of(node).as_ref() == Some(&id));
            if let Some(found) = found
                && seen.insert(found)
            {
                id_pairs.push((found, place));
            }
        }
        let before = json!({ "type": "doc", "content": before });
        let after = json!({ "type": "doc", "content": after });
        let res = compare_paragraphs(&before, &after);
        assert_partition(&res, old, new);
        assert_eq!(res, compare_paragraphs(&before, &after), "case {case}");
        let pairs: BTreeSet<_> = changed_pairs(&res)
            .into_iter()
            .chain(unchanged_pairs(&res))
            .chain(
                res.moved
                    .iter()
                    .map(|item| (item.before_position.unwrap(), item.after_position.unwrap())),
            )
            .collect();
        assert!(
            id_pairs.iter().all(|pair| pairs.contains(pair)),
            "case {case}"
        );
        let moves_by_id = res.moved.iter().all(|item| {
            id_pairs.contains(&(item.before_position.unwrap(), item.after_position.unwrap()))
        });
        assert!(moves_by_id, "case {case}: moved without a shared id");
    }
}

#[test]
fn pair_limit_matches_the_catalog() {
    let catalog: toml::Table = toml::from_str(include_str!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../docs/phat-trien/sqlite/tham_so_mac_dinh.toml"
    )))
    .unwrap();
    assert_eq!(
        catalog["so_sanh"]["cap_doan_toi_da"]["gia_tri"].as_integer(),
        i64::try_from(PARAGRAPH_PAIR_LIMIT).ok()
    );
}

// Nghiệm thu P-F77 ca 10: đoạn giống hệt được giữ trước khi xét đoạn gần giống.
#[test]
fn an_identical_paragraph_wins_over_a_similar_one() {
    let res = pasted(&["Đi."], &["Đi!", "Đi."]);
    assert_eq!(unchanged_pairs(&res), [(0, 1)]);
    assert_eq!(res.added.len(), 1);
    assert!(res.changed.is_empty() && res.removed.is_empty() && res.moved.is_empty());
}

// Nghiệm thu P-F77 ca 10: chữ hoa không tính là tiếng khác, nên cặp đúng ngưỡng vẫn ghép.
#[test]
fn letter_case_does_not_count_against_the_threshold() {
    let at_half = pasted(&["Đi."], &["ĐI thôi con."]);
    assert_eq!(changed_pairs(&at_half), [(0, 0)]);
    let only_case = pasted(&["Đi thôi con."], &["ĐI THÔI CON."]);
    assert_eq!(changed_pairs(&only_case), [(0, 0)]);
}
