//! Nghiệm thu P-K16: ghi chú đi theo sao lưu, phục hồi và nhập gói.
use super::{fixture::*, invalid::forged};
use std::{collections::BTreeMap, fs, path::Path};
use unicode_normalization::UnicodeNormalization;

/// Khoảng trắng hai đầu, xuống dòng kiểu Windows và chữ NFD: mọi cách chuẩn hóa đều lộ ra.
fn typed() -> String {
    let text: String = "Để tới Chương 40 mới hé,\r\nnhớ gài mùi dầu ở Chương 12."
        .nfd()
        .collect();
    format!("  {text}\n\t ")
}

fn ask(c: &Case, question: &str, note: &str) -> Uuid {
    create_proposition(
        &c.v,
        &WikiReadProvider,
        &TimelineReadProvider,
        &CreateProposition {
            op_id: OpId::new(),
            context_id: c.id.ctx,
            question: question.into(),
            note: note.into(),
            start: NarrativePlace::Chapter(c.id.ch[0]),
            answers: vec!["Thằng Tư".into()],
            participants: vec![],
        },
        3,
    )
    .unwrap()
}

fn set(c: &Case, id: Uuid, note: &str) {
    edit_note(&c.v, c.id.ctx, id, note).unwrap();
}

fn note(c: &Case, id: Uuid) -> String {
    c.get(id).note
}

/// Mọi tệp bản ghi của gói, bỏ `manifest.json` vì tệp đó mang mã gói và giờ chụp.
fn record_files(package: &Path) -> BTreeMap<String, Vec<u8>> {
    let opened = open_package(package, &writers()).unwrap();
    let files = opened.manifest.files.iter();
    files
        .filter(|f| f.path.starts_with("records/"))
        .map(|f| (f.path.clone(), fs::read(package.join(&f.path)).unwrap()))
        .collect()
}

fn proposition_records(package: &Path) -> Vec<Value> {
    let mut records = open_package(package, &writers()).unwrap().records;
    records.retain(|r| r["kind"] == "prop_proposition");
    records
}

// Ca 1, 2.
#[test]
fn a_note_survives_reopening_backup_and_restore_unchanged() {
    let c = Case::new();
    let long = "ữ".repeat(10_000);
    let id = ask(&c, "Ai đốt ghe đêm đó?", &typed());
    let longest = ask(&c, "Ai thấy lửa trước?", &long);
    let bare = ask(&c, "Ai báo làng?", "");
    let c = c.reopen();
    let restored = c.twin();
    for c in [&c, &restored] {
        assert_eq!(note(c, id), typed());
        assert!(note(c, longest) == long);
        assert_eq!(note(c, bare), "");
        assert_eq!(note(c, c.id.fire), "");
    }
    assert_eq!(restored.seen(), c.seen());
    assert_eq!(restored.state(), c.state());
}

// Ca 7. Hai bên chỉ khác ghi chú.
#[test]
fn a_note_alone_makes_a_difference_and_follows_the_decision() {
    let theirs = Case::new();
    let ours = theirs.twin();
    let i = ours.id;
    set(&theirs, i.fire, &typed());
    set(&ours, i.fire, "Của máy");
    let package = theirs.package();
    assert_eq!(ours.differing(&package), [i.fire]);

    let before = ours.state();
    ours.import(&package, &[(i.fire, KeepLocal)]).unwrap();
    assert_eq!(ours.state(), before);

    ours.import(&package, &[(i.fire, Copy), (i.key, KeepLocal)])
        .unwrap();
    assert_eq!(note(&ours, i.fire), "Của máy");
    let copy = Uuid::from_bytes(ours.one(
        "SELECT proposition_id FROM prop_propositions WHERE proposition_id NOT IN (?1, ?2)",
        &[&bytes(i.fire), &bytes(i.key)],
    ));
    assert_eq!(note(&ours, copy), typed());

    let ours = theirs.twin();
    set(&ours, i.fire, "Của máy");
    ours.import(&package, &[(i.fire, TakeIncoming)]).unwrap();
    assert_eq!(note(&ours, i.fire), typed());
    assert_eq!(ours.state(), theirs.state());
    assert!(ours.differing(&package).is_empty());
}

// Ca 7. Sao chép cả Truyện.
#[test]
fn a_copied_story_carries_its_notes() {
    let c = Case::new();
    set(&c, c.id.fire, &typed());
    let copy = c.copied(c.copy_story());
    let copied: String = c.one(
        "SELECT note FROM prop_propositions WHERE proposition_id=?1",
        &[&bytes(copy.fire)],
    );
    assert_eq!(copied, typed());
}

// Ca 8. Gói cũ không có trường; ca `null` và sai kiểu ở `invalid.rs`.
#[test]
fn a_package_without_the_field_reads_as_no_note() {
    let c = Case::new();
    set(&c, c.id.fire, &typed());
    let mut records = proposition_records(&c.package());
    for record in &mut records {
        record.as_object_mut().unwrap().remove("note");
    }
    let old = forged(&c, records);
    let restored = c.restore(&old).unwrap();
    assert_eq!(note(&restored, c.id.fire), "");
    let target = Case::plain();
    target.import(&old, &[]).unwrap();
    assert_eq!(target.state(), restored.state());
}

// Ca 10. Bộ đọc của app cũ từ chối mọi trường lạ, nên thừa một khóa rỗng là mất cả gói.
#[test]
fn a_vault_without_notes_is_captured_in_the_old_form() {
    let c = Case::new();
    let before = record_files(&c.package());
    assert!(before.keys().any(|path| path.contains("m06_prop")));
    let mentions = |files: &BTreeMap<String, Vec<u8>>| {
        let has_key = |b: &Vec<u8>| String::from_utf8_lossy(b).contains("\"note\"");
        files.values().filter(|b| has_key(b)).count()
    };
    assert_eq!(mentions(&before), 0);
    set(&c, c.id.fire, "Nhớ mùi dầu");
    assert_eq!(mentions(&record_files(&c.package())), 1);
    set(&c, c.id.fire, "");
    assert_eq!(record_files(&c.package()), before);
}

// Ca 11. Lấy là theo trọn gói, kể cả khi gói không biết tới ghi chú.
#[test]
fn taking_a_package_without_the_note_clears_ours() {
    let theirs = Case::new();
    let ours = theirs.twin();
    let i = ours.id;
    set(&ours, i.fire, &typed());
    let package = theirs.package();
    assert_eq!(ours.differing(&package), [i.fire]);
    ours.import(&package, &[(i.fire, TakeIncoming)]).unwrap();
    assert_eq!(note(&ours, i.fire), "");
    assert_eq!(ours.state(), theirs.state());
}
