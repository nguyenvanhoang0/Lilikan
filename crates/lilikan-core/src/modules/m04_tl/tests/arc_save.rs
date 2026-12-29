//! Nghiệm thu P-E19 trên kho thật: lưu Arc trong một giao dịch, gửi lại và phần thật sự ghi.
use super::*;
use crate::foundation::n1_vault::archive::{ArchiveOperation, archive};

const COLOR: Option<&str> = Some("#336699");

impl Fixture {
    fn save(&self, op: OpId, change: ArcChange<'_>) -> Result<ArcSaved, AppError> {
        save_arc(&self.vault, self.context, op, change, NOW)
    }
    fn chapter_targets(&self, count: usize) -> Vec<ArcTarget> {
        (0..count)
            .map(|_| ArcTarget::Chapter(self.chapter(None)))
            .collect()
    }
    fn arc_row(&self, arc: Uuid) -> (String, Option<String>) {
        self.vault
            .read(DbFile::Workspace, |conn| {
                Ok(conn.query_row(
                    "SELECT title, color FROM tl_arcs WHERE arc_id = ?1",
                    [arc.as_bytes()],
                    |row| Ok((row.get(0)?, row.get(1)?)),
                )?)
            })
            .unwrap()
    }
    fn arc_count(&self) -> i64 {
        self.vault
            .read(DbFile::Workspace, |conn| {
                Ok(conn.query_row("SELECT count(*) FROM tl_arcs", [], |row| row.get(0))?)
            })
            .unwrap()
    }
    fn put_away(&self, id: Uuid) {
        self.vault
            .write(DbFile::Workspace, |tx| {
                archive(
                    tx,
                    &ArchiveOperation {
                        op_id: OpId::new(),
                        root_object_id: id,
                        reason: None,
                        now: NOW,
                    },
                    &[],
                )
            })
            .unwrap();
    }
}

fn change<'a>(
    arc_id: Option<Uuid>,
    title: &'a str,
    add: &'a [ArcTarget],
    remove: &'a [ArcTarget],
) -> ArcChange<'a> {
    ArcChange {
        arc_id,
        title,
        color: COLOR,
        add,
        remove,
    }
}

fn failed_field(result: Result<ArcSaved, AppError>) -> String {
    let error = result.unwrap_err();
    assert_eq!(error.code, "input.invalid");
    error.fields.unwrap()[0].field.clone()
}

// Nghiệm thu P-E19: gửi lại lượt tạo đã ghi vẫn trả đủ `added`; khác tên hoặc màu thì `conflict.state`.
#[test]
fn a_repeated_create_returns_the_same_arc_and_members() {
    let f = Fixture::new();
    let targets = f.chapter_targets(200);
    let op = OpId::new();
    let saved = f
        .save(op, change(None, "Chờ con nước lớn", &targets, &[]))
        .unwrap();
    assert_eq!(
        saved,
        ArcSaved {
            arc_id: op.0,
            added: targets.clone(),
            removed: vec![],
        }
    );
    assert_eq!(
        f.save(op, change(None, "Chờ con nước lớn", &targets, &[]))
            .unwrap(),
        saved
    );
    assert_eq!((f.arc_count(), member_count(&f.vault, op.0)), (1, 200));

    let renamed = f.save(op, change(None, "Khác", &targets, &[]));
    assert_eq!(renamed.unwrap_err().code, "conflict.state");
    let recolored = f.save(
        op,
        ArcChange {
            color: None,
            ..change(None, "Chờ con nước lớn", &targets, &[])
        },
    );
    assert_eq!(recolored.unwrap_err().code, "conflict.state");
    assert_eq!(
        f.arc_row(op.0),
        ("Chờ con nước lớn".into(), COLOR.map(Into::into))
    );
}

// Nghiệm thu P-E19: chỉ trả phần thật sự ghi, nên Hoàn tác không gỡ nhầm thành viên có từ trước.
#[test]
fn an_edit_reports_only_what_it_wrote_and_can_be_undone() {
    let f = Fixture::new();
    let targets = f.chapter_targets(4);
    let arc = f
        .save(OpId::new(), change(None, "Cũ", &targets[..2], &[]))
        .unwrap()
        .arc_id;

    let op = OpId::new();
    let add = [targets[1], targets[2], targets[2]];
    let remove = [targets[0], targets[3]];
    let saved = f.save(op, change(Some(arc), "Mới", &add, &remove)).unwrap();
    assert_eq!(
        (saved.added.as_slice(), saved.removed.as_slice()),
        (&targets[2..3], &targets[..1])
    );
    let again = f.save(op, change(Some(arc), "Mới", &add, &remove)).unwrap();
    assert_eq!(
        (again.added.as_slice(), again.removed.len()),
        (&targets[2..3], 0)
    );

    f.save(
        OpId::new(),
        change(Some(arc), "Cũ", &saved.removed, &saved.added),
    )
    .unwrap();
    assert_eq!(f.arc_row(arc).0, "Cũ");
    let members: Vec<bool> = read_timeline(&f.vault, f.timeline())
        .unwrap()
        .chapters
        .iter()
        .map(|chapter| chapter.arc_ids.contains(&arc))
        .collect();
    assert_eq!(members, [true, true, false, false]);
}

// Nghiệm thu P-E19: một đích lỗi thì không ghi gì, kể cả tên và phần gỡ.
#[test]
fn one_bad_target_writes_nothing() {
    let f = Fixture::new();
    let targets = f.chapter_targets(2);
    let bad = [targets[1], ArcTarget::Chapter(ChapterId::new())];
    assert_eq!(
        failed_field(f.save(OpId::new(), change(None, "Arc", &bad, &[]))),
        "chapter_id"
    );
    assert_eq!(f.arc_count(), 0);

    let arc = f
        .save(OpId::new(), change(None, "Cũ", &targets[..1], &[]))
        .unwrap()
        .arc_id;
    failed_field(f.save(OpId::new(), change(Some(arc), "Mới", &bad, &targets[..1])));
    assert_eq!(f.arc_row(arc).0, "Cũ");
    assert_eq!(member_count(&f.vault, arc), 1);
}

// Nghiệm thu P-E19: giới hạn tính cả hai danh sách; một đích không được ở cả hai.
#[test]
fn target_lists_are_bounded_and_disjoint() {
    let f = Fixture::new();
    let target = f.chapter_targets(1)[0];
    let missing = |count| vec![ArcTarget::Chapter(ChapterId::new()); count];
    let arc = f
        .save(OpId::new(), change(None, "Arc", &[], &[]))
        .unwrap()
        .arc_id;
    let full = f.save(
        OpId::new(),
        change(Some(arc), "Arc", &[target], &missing(2999)),
    );
    assert_eq!(full.unwrap().added, [target]);
    let over = f.save(
        OpId::new(),
        change(Some(arc), "Arc", &[target], &missing(3000)),
    );
    assert_eq!(failed_field(over), "add");
    let both = f.save(OpId::new(), change(Some(arc), "Arc", &[target], &[target]));
    assert_eq!(failed_field(both), "remove");
    assert_eq!(member_count(&f.vault, arc), 1);
}

// Nghiệm thu P-E19: không tạo hay đổi thành tên trống; Arc cũ vốn trống tên vẫn sửa thành viên được.
#[test]
fn blank_titles_are_refused_unless_the_arc_was_already_blank() {
    let f = Fixture::new();
    let target = f.chapter_targets(1);
    assert_eq!(
        failed_field(f.save(OpId::new(), change(None, " \t", &[], &[]))),
        "title"
    );
    let named = f
        .save(OpId::new(), change(None, "Arc", &[], &[]))
        .unwrap()
        .arc_id;
    assert_eq!(
        failed_field(f.save(OpId::new(), change(Some(named), " ", &[], &[]))),
        "title"
    );
    let blank = create_arc(&f.vault, f.context, OpId::new(), "", None, NOW).unwrap();
    assert_eq!(
        f.save(OpId::new(), change(Some(blank), "", &target, &[]))
            .unwrap()
            .added,
        target
    );
}

// Nghiệm thu P-E19: thành viên đã có thì bỏ qua trước khi kiểm đích, kể cả đích đang ở Lưu trữ.
#[test]
fn archived_members_stay_and_can_be_sent_again() {
    let f = Fixture::new();
    let scene = f.scene(f.timeline(), "Trả lại lá thư");
    let (kept, fresh) = (
        ArcTarget::Scene(scene),
        ArcTarget::Scene(f.scene(f.timeline(), "Khác")),
    );
    let arc = f
        .save(OpId::new(), change(None, "Arc", &[kept], &[]))
        .unwrap()
        .arc_id;
    f.put_away(scene);
    assert!(
        f.save(OpId::new(), change(Some(arc), "Mới", &[kept], &[]))
            .unwrap()
            .added
            .is_empty()
    );
    assert_eq!(member_count(&f.vault, arc), 1);
    let ArcTarget::Scene(id) = fresh else {
        unreachable!()
    };
    f.put_away(id);
    assert_eq!(
        failed_field(f.save(OpId::new(), change(Some(arc), "Mới", &[fresh], &[]))),
        "scene_id"
    );

    f.put_away(arc);
    let archived = f.save(OpId::new(), change(Some(arc), "Mới", &[], &[]));
    assert_eq!(archived.unwrap_err().code, "notfound.archived");
    let unknown = f.save(OpId::new(), change(Some(Uuid::new_v4()), "Mới", &[], &[]));
    assert_eq!(unknown.unwrap_err().code, "notfound.object");
}
