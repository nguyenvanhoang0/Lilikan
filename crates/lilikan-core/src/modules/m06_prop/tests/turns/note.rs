//! Nghiệm thu P-K16: ghi chú của tác giả ở mệnh đề. Ca 7, 8, 10, 11 (gói) ở
//! `tests/proposition_package/`.
use super::*;
use unicode_normalization::UnicodeNormalization;

const PLAN: &str = "Để tới Chương 40 mới hé, nhớ gài mùi dầu ở Chương 12.";

impl Story {
    fn noted(&self, question: &str, note: &str) -> CreateProposition {
        CreateProposition {
            op_id: OpId::new(),
            context_id: self.context,
            question: question.into(),
            note: note.into(),
            start: place(Some(self.chapters[0]), Some(self.s20_1)),
            answers: vec!["Thằng Tư".into(), "Sét đánh".into()],
            participants: vec![],
        }
    }
    fn send(&self, r: &CreateProposition) -> Result<Uuid, AppError> {
        create_proposition(&self.vault, self, self, r, 2)
    }
    fn set_note(&self, id: Uuid, note: &str) -> Result<(), AppError> {
        edit_note(&self.vault, self.context, id, note)
    }
    fn note(&self, id: Uuid) -> String {
        self.get(id).unwrap().note
    }
    /// Mọi hàng của bảng mệnh đề, để biết lượt bị từ chối không để lại gì.
    fn propositions(&self) -> Vec<(Vec<u8>, String, String, String)> {
        self.vault
            .read(DbFile::Workspace, |c| {
                Ok(c.prepare(
                    "SELECT proposition_id, question, note, status
                     FROM prop_propositions ORDER BY rowid",
                )?
                .query_map([], |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?, r.get(3)?)))?
                .collect::<Result<_, _>>()?)
            })
            .unwrap()
    }
}

fn code<T: std::fmt::Debug>(result: Result<T, AppError>) -> String {
    result.unwrap_err().code
}

// Ca 1, 2, Bất biến 2. Đúng 10.000 chữ, chữ NFD, xuống dòng và khoảng trắng hai đầu.
#[test]
fn the_note_is_kept_exactly_as_typed() {
    let f = Story::new();
    let decomposed: String = PLAN.nfd().collect();
    let notes = [
        String::new(),
        PLAN.to_string(),
        format!("  {decomposed}\r\n\n\tmùi dầu \u{a0}"),
        "ữ".repeat(10_000),
        " ".into(),
    ];
    let ids: Vec<_> = notes
        .iter()
        .enumerate()
        .map(|(i, note)| f.send(&f.noted(&format!("Câu {i}?"), note)).unwrap())
        .collect();
    let edited = f.send(&f.noted("Câu sửa?", "")).unwrap();
    let f = f.reopen();
    for (id, note) in ids.iter().zip(&notes) {
        assert!(f.note(*id) == *note, "{note:.40}");
        f.set_note(edited, note).unwrap();
        assert!(f.note(edited) == *note, "{note:.40}");
    }
    let listed = f.list(Filter::default()).unwrap();
    assert!(listed.iter().any(|p| p.id == ids[1] && p.note == PLAN));
}

// Ca 3, Bất biến 1. Sửa ghi chú không đụng câu hỏi, đáp án, vai hay lượt nào.
#[test]
fn editing_the_note_changes_nothing_else() {
    let f = Story::new();
    let id = f.send(&f.noted("Ai đốt ghe của ông Sáu?", PLAN)).unwrap();
    let other = f.send(&f.noted("Ai giữ chìa khóa?", PLAN)).unwrap();
    f.create(id, &f.witness(TurnSubject::Reader)).unwrap();
    let mut expected = f.get(id).unwrap();
    assert_eq!(expected.note, PLAN);
    let turns = f.turns(id);
    // Trùng câu hỏi của mệnh đề khác cũng được: ghi chú không vào phép tìm trùng.
    for note in ["Ai giữ chìa khóa?", "Ai giữ chìa khóa?", "", ""] {
        f.set_note(id, note).unwrap();
        expected.note = note.into();
        assert_eq!(f.get(id).unwrap(), expected);
        assert_eq!(f.turns(id), turns);
        assert_eq!(f.note(other), PLAN);
    }
    // Trùng ghi chú không làm trùng mệnh đề, và câu hỏi vẫn so như cũ.
    f.set_note(id, PLAN).unwrap();
    let repeated = f.noted("Ai đốt ghe của ông Sáu", "Khác");
    assert_eq!(code(f.send(&repeated)), "conflict.state");
}

// Ca 4.
#[test]
fn resending_with_another_note_is_a_conflict() {
    let f = Story::new();
    let mut r = f.noted("Ai đốt ghe của ông Sáu?", PLAN);
    let id = f.send(&r).unwrap();
    assert_eq!(f.send(&r), Ok(id));
    let before = f.propositions();
    for note in ["", "Để tới Chương 41", &PLAN.nfd().collect::<String>()] {
        r.note = note.into();
        let error = f.send(&r).unwrap_err();
        assert_eq!(error.code, "conflict.state", "{note}");
    }
    assert_eq!(f.propositions(), before);
}

// Ca 5.
#[test]
fn a_closed_proposition_takes_a_note_and_an_archived_one_does_not() {
    let f = Story::new();
    let id = f.send(&f.noted("Ai đốt ghe của ông Sáu?", "")).unwrap();
    set_closed(&f.vault, f.context, id, true).unwrap();
    f.set_note(id, PLAN).unwrap();
    let closed = f.get(id).unwrap();
    assert_eq!((closed.closed, &*closed.note), (true, PLAN));
    f.set_archived(id, true);
    assert_eq!(code(f.set_note(id, "Khác")), "notfound.object");
    assert_eq!(code(f.set_note(Uuid::new_v4(), "Khác")), "notfound.object");
    f.set_archived(id, false);
    assert_eq!(f.note(id), PLAN);
}

// Ca 6.
#[test]
fn a_disabled_feature_or_read_only_vault_refuses_notes() {
    let f = Story::new();
    let id = f.send(&f.noted("Ai đốt ghe của ông Sáu?", PLAN)).unwrap();
    let before = f.propositions();
    feature(&f.vault, f.story, "wiki.prop", false);
    let another = f.noted("Ai bắn?", "Khác");
    assert_eq!(code(f.set_note(id, "Khác")), "module.off");
    assert_eq!(code(f.send(&another)), "module.off");
    feature(&f.vault, f.story, "wiki.prop", true);
    // Khả năng lạ cần để ghi làm kho chỉ còn đọc được từ lần mở sau.
    f.sql(
        "INSERT INTO vault_capabilities(capability_key, owner_part, format_version,
             need_to_write, first_app_version, added_utc_ms)
         VALUES('test.unknown', 'test', 1, 1, '9.0.0', 1)",
    );
    let f = f.reopen();
    assert!(f.vault.is_read_only());
    assert_eq!(code(f.set_note(id, "Khác")), "vault.read_only");
    assert_eq!(code(f.send(&another)), "vault.read_only");
    assert_eq!(f.propositions(), before);
}

// Ca 9, Bất biến 3.
#[test]
fn an_older_vault_gains_empty_notes_and_the_older_app_refuses_a_newer_vault() {
    let dir = TempDir::new();
    let old = open_with_workspace_migrations_through(&dir.0, "m06_prop", 5).unwrap();
    let f = Story::in_vault(dir, old);
    let ids: Vec<_> = (0..3)
        .map(|i| f.old_proposition(&format!("Câu {i}?"), Some(f.s20_1), &["Dũng"]))
        .collect();
    let f = f.reopen();
    for (i, &id) in ids.iter().enumerate() {
        let p = f.get(id).unwrap();
        assert_eq!((p.question, p.note), (format!("Câu {i}?"), String::new()));
        assert_eq!((p.answers.len(), p.scene), (1, Some(f.s20_1)));
    }
    f.set_note(ids[1], PLAN).unwrap();

    let Story { vault, dir, .. } = f;
    drop(vault);
    let database = dir.0.join("workspace.sqlite3");
    let bytes = std::fs::read(&database).unwrap();
    let refused = open_with_workspace_migrations_through(&dir.0, "m06_prop", 5);
    assert_eq!(refused.err().unwrap().code, "vault.format_newer");
    assert!(std::fs::read(&database).unwrap() == bytes);
    let stored: String = Vault::open(&dir.0)
        .unwrap()
        .read(DbFile::Workspace, |c| {
            Ok(c.query_row(
                "SELECT note FROM prop_propositions WHERE proposition_id=?1",
                [ids[1].as_bytes()],
                |r| r.get(0),
            )?)
        })
        .unwrap();
    assert_eq!(stored, PLAN);
}
