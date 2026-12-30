//! Nghiệm thu P-M49 trên kho thật: Arc ở Lưu trữ chung và Arc theo Quyển.
use super::*;
use crate::{
    foundation::n1_vault::archive::{ArchiveOperation, archive},
    modules::m04_tl::parts::Role,
};
use rusqlite::params;

impl Fixture {
    fn arc(&self, title: &str) -> Uuid {
        create_arc(
            &self.vault,
            self.context,
            OpId::new(),
            title,
            Some("#336699"),
            NOW,
        )
        .unwrap()
    }
    fn join(&self, arc: Uuid, target: ArcTarget) {
        add_arc_member(&self.vault, self.context, arc, OpId::new(), target).unwrap();
    }
    fn archive(&self, arc: Uuid, op: OpId) -> Result<(), AppError> {
        archive_arc(&self.vault, self.context, arc, op, NOW)
    }
    fn restore(&self, arc: Uuid, op: OpId) -> Result<(), AppError> {
        restore_arc(&self.vault, self.context, arc, op, NOW)
    }
    /// Đưa đối tượng của phần khác vào Lưu trữ thẳng qua N1.
    fn shelve(&self, id: Uuid) {
        self.run(|tx| {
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
            .unwrap();
        });
    }
    fn lifecycle(&self, id: Uuid) -> Option<String> {
        self.vault.read_object(id).unwrap().map(|o| o.lifecycle)
    }
    fn count(&self, sql: &str, id: Uuid) -> i64 {
        self.run(|tx| tx.query_row(sql, [id.as_bytes()], |r| r.get(0)).unwrap())
    }
    fn events(&self, kind: &str, id: Uuid) -> i64 {
        self.run(|tx| {
            tx.query_row(
                "SELECT count(*) FROM core_events WHERE event_kind = ?1 AND object_id = ?2",
                params![kind, id.as_bytes()],
                |r| r.get(0),
            )
            .unwrap()
        })
    }
    /// Arc theo Quyển, rút còn ID để so.
    fn by_volume(&self, volume: VolumeId) -> Vec<(Uuid, Vec<ArcTarget>)> {
        list_volume_arcs(&self.vault, self.context, volume)
            .unwrap()
            .into_iter()
            .map(|v| (v.arc.arc_id, v.members))
            .collect()
    }
    pub(super) fn planned_in(
        &self,
        key: TimelineKey,
        title: &str,
        volume: Option<VolumeId>,
    ) -> Uuid {
        create_scene(
            &self.vault,
            key,
            OpId::new(),
            fields(title),
            ScenePosition {
                volume_id: volume,
                before_scene_id: None,
            },
            NOW,
        )
        .unwrap()
    }
    fn write_part(&self, scene: Uuid, chapter: ChapterId, role: Role) {
        let doc = self.prose(chapter);
        let revision = self.save_text(doc, &["p"]);
        self.link(scene, doc, revision, "p", 0, role);
    }
    fn legacy_arc(&self, title: &str) -> Uuid {
        let id = Uuid::new_v4();
        self.run(|tx| {
            tx.execute(
                "INSERT INTO tl_arcs (context_id, arc_id, title) VALUES (?1, ?2, ?3)",
                params![self.context.to_bytes(), id.as_bytes(), title],
            )
            .unwrap();
        });
        id
    }
}

fn code<T: std::fmt::Debug>(result: Result<T, AppError>) -> String {
    result.unwrap_err().code
}

// Ca 1.
#[test]
fn archived_arc_leaves_timeline_and_returns_whole_after_reopening() {
    let mut f = Fixture::new();
    let key = f.timeline();
    let chapters = [(); 3].map(|()| f.chapter(None));
    let scene = f.scene(key, "Trả kiếm");
    let arc = f.arc("Lá thư cha để lại");
    let other = f.arc("Arc khác");
    for chapter in chapters {
        f.join(arc, ArcTarget::Chapter(chapter));
    }
    f.join(arc, ArcTarget::Scene(scene));
    f.join(other, ArcTarget::Chapter(chapters[0]));
    let object = f.vault.read_object(arc).unwrap().unwrap();
    assert_eq!(object.kind, "tl_arc");
    assert_eq!(object.owner_part, "m04_tl");
    assert_eq!(object.owner_scope_id, Some(f.story.0));
    assert_eq!(object.created_utc_ms, NOW);
    let before = f.view(key);

    f.archive(arc, OpId::new()).unwrap();
    let hidden = f.view(key);
    assert_eq!(
        hidden.arcs.iter().map(|a| a.arc_id).collect::<Vec<_>>(),
        [other]
    );
    assert_eq!(hidden.chapters.len(), 3);
    assert_eq!(hidden.chapters[0].arc_ids, [other]);
    assert!(hidden.chapters[1].arc_ids.is_empty());
    assert!(hidden.unallocated[0].arc_ids.is_empty());
    assert_eq!(member_count(&f.vault, arc), 4);
    assert_eq!(f.lifecycle(arc).as_deref(), Some("archived"));
    assert_eq!(f.events("object.archived", arc), 1);

    // Đóng hẳn kho cũ trước khi mở lại, như tắt rồi bật app.
    let elsewhere = TempDir::new();
    drop(std::mem::replace(
        &mut f.vault,
        Vault::open(&elsewhere.0).unwrap(),
    ));
    f.vault = Vault::open(&f._directory.0).unwrap();
    assert_eq!(f.view(key), hidden);
    f.restore(arc, OpId::new()).unwrap();
    assert_eq!(f.view(key), before);
    assert_eq!(f.lifecycle(arc).as_deref(), Some("active"));
    assert_eq!(f.events("object.restored", arc), 1);
    assert_eq!(f.events("object.archived", arc), 1);
}

// Ca 2.
#[test]
fn restoring_arc_does_not_restore_its_archived_chapter() {
    let f = Fixture::new();
    let key = f.timeline();
    let [first, second] = [(); 2].map(|()| f.chapter(None));
    let arc = f.arc("Arc");
    for chapter in [first, second] {
        f.join(arc, ArcTarget::Chapter(chapter));
    }
    f.archive(arc, OpId::new()).unwrap();
    f.shelve(second.0);
    f.restore(arc, OpId::new()).unwrap();
    let view = f.view(key);
    assert_eq!(view.arcs.len(), 1);
    assert_eq!(view.chapters.len(), 1);
    assert_eq!(view.chapters[0].arc_ids, [arc]);
    assert_eq!(f.lifecycle(second.0).as_deref(), Some("archived"));
    assert_eq!(member_count(&f.vault, arc), 2);
}

// Ca 3.
#[test]
fn archived_arc_rejects_every_edit() {
    let f = Fixture::new();
    let key = f.timeline();
    let member = ArcTarget::Chapter(f.chapter(None));
    let fresh = ArcTarget::Scene(f.scene(key, "Cảnh"));
    let arc = f.arc("Arc");
    f.join(arc, member);
    let before = f.view(key);
    f.archive(arc, OpId::new()).unwrap();
    let edits = |arc| {
        [
            add_arc_member(&f.vault, f.context, arc, OpId::new(), fresh),
            add_arc_member(&f.vault, f.context, arc, OpId::new(), member),
            remove_arc_member(&f.vault, f.context, arc, member),
            update_arc(&f.vault, f.context, arc, "Tên khác", Some("#336699")),
            update_arc(&f.vault, f.context, arc, "Arc", Some("#000000")),
        ]
        .map(code)
    };
    assert_eq!(edits(arc), ["notfound.archived"; 5]);
    assert_eq!(edits(Uuid::new_v4()), ["notfound.object"; 5]);
    f.restore(arc, OpId::new()).unwrap();
    assert_eq!(f.view(key), before);
}

// Ca 4.
#[test]
fn replaying_archive_and_restore_writes_nothing() {
    const OPS: &str = "SELECT count(*) FROM archive_ops WHERE root_object_id = ?1";
    let f = Fixture::new();
    let key = f.timeline();
    let create = OpId::new();
    let arc = create_arc(&f.vault, f.context, create, "Arc", None, NOW).unwrap();
    let again = || create_arc(&f.vault, f.context, create, "Arc", None, NOW + 1).unwrap();
    assert_eq!(again(), arc);
    assert_eq!(
        f.vault.read_object(arc).unwrap().unwrap().created_utc_ms,
        NOW
    );
    let (put, back) = (OpId::new(), OpId::new());
    f.archive(arc, put).unwrap();
    f.archive(arc, put).unwrap();
    assert_eq!(f.count(OPS, arc), 1);
    // Lượt tạo gửi lại không kéo Arc ra khỏi Lưu trữ.
    assert_eq!(again(), arc);
    assert!(f.view(key).arcs.is_empty());
    assert_eq!(code(f.archive(arc, OpId::new())), "notfound.archived");
    f.restore(arc, back).unwrap();
    f.restore(arc, back).unwrap();
    f.archive(arc, put).unwrap();
    assert_eq!(f.count(OPS, arc), 2);
    assert_eq!(f.view(key).arcs.len(), 1);
    assert_eq!(code(f.restore(arc, OpId::new())), "conflict.state");
    for missing in [
        f.archive(Uuid::new_v4(), OpId::new()),
        f.restore(Uuid::new_v4(), OpId::new()),
    ] {
        assert_eq!(code(missing), "notfound.object");
    }
}

// Ca 5.
#[test]
fn disabled_feature_is_reported_before_archive_state() {
    let f = Fixture::new();
    let key = f.timeline();
    let volume = f.volume();
    let chapter = ArcTarget::Chapter(f.chapter(Some(volume)));
    let [shelved, live] = ["Cất", "Dùng"].map(|title| f.arc(title));
    for arc in [shelved, live] {
        f.join(arc, chapter);
    }
    f.archive(shelved, OpId::new()).unwrap();
    set_feature(&f.vault, ScopeTarget::Story(f.story), false);
    for result in [
        f.archive(shelved, OpId::new()),
        f.archive(live, OpId::new()),
        f.restore(shelved, OpId::new()),
        update_arc(&f.vault, f.context, shelved, "Khác", None),
    ] {
        assert_eq!(code(result), "module.off");
    }
    assert_eq!(f.view(key).arcs.len(), 1);
    assert_eq!(f.by_volume(volume), [(live, vec![chapter])]);
}

// Ca 6, 7 và phần cảnh cắt bỏ.
#[test]
fn volume_arcs_carry_only_members_of_that_volume() {
    let f = Fixture::new();
    let key = f.timeline();
    let [one, two] = [(); 2].map(|()| f.volume());
    let [first, second, third] = [one, two, two].map(|v| f.chapter(Some(v)));
    let shared = f.arc("Hai Quyển");
    for chapter in [third, first, second] {
        f.join(shared, ArcTarget::Chapter(chapter));
    }
    let scene = f.planned_in(key, "Viết ở Quyển 2", Some(one));
    let cut = f.planned_in(key, "Cắt bỏ", Some(two));
    f.write_part(scene, second, Role::Prose);
    let written = f.arc("Một cảnh");
    let empty = f.arc("Rỗng");
    for id in [scene, cut] {
        f.join(written, ArcTarget::Scene(id));
    }
    f.run(|tx| {
        tx.execute(
            "UPDATE tl_scenes SET planning_code = CASE scene_id WHEN ?1 THEN 'cut' ELSE 'written' END",
            [cut.as_bytes()],
        )
        .unwrap();
    });
    assert_eq!(
        f.by_volume(one),
        [(shared, vec![ArcTarget::Chapter(first)])]
    );
    let mut chapters = [second, third];
    chapters.sort_by_key(|id| id.0);
    let mut expected = vec![
        (shared, chapters.map(ArcTarget::Chapter).to_vec()),
        (written, vec![ArcTarget::Scene(scene)]),
    ];
    expected.sort_by_key(|(arc, _)| *arc);
    assert_eq!(f.by_volume(two), expected);
    assert_eq!(f.view(key).arcs.len(), 3);
    let listed = list_volume_arcs(&f.vault, f.context, one).unwrap();
    assert_eq!(listed[0].arc.title, "Hai Quyển");
    assert_eq!(listed[0].arc.color.as_deref(), Some("#336699"));
    f.archive(shared, OpId::new()).unwrap();
    assert!(f.by_volume(one).is_empty());
    assert_eq!(f.lifecycle(empty).as_deref(), Some("active"));
}

// Ca 10: xét mọi phần, kể cả phần không đứng đầu và neo đã mất chỗ.
#[test]
fn scene_with_parts_in_two_volumes_belongs_to_both() {
    let f = Fixture::new();
    let key = f.timeline();
    let volumes = [(); 3].map(|()| f.volume());
    let scene = f.planned_in(key, "Hai phần", Some(volumes[2]));
    let arc = f.arc("Arc");
    f.join(arc, ArcTarget::Scene(scene));
    let expected = [(arc, vec![ArcTarget::Scene(scene)])];
    assert_eq!(f.by_volume(volumes[2]), expected);
    let docs = [0, 1].map(|i| {
        let chapter = f.chapter(Some(volumes[i]));
        f.write_part(scene, chapter, Role::Prose);
        f.prose(chapter)
    });
    f.save_text(docs[1], &["q"]);
    for volume in &volumes[..2] {
        assert_eq!(f.by_volume(*volume), expected);
    }
    assert!(f.by_volume(volumes[2]).is_empty());
}

// Ca 11.
#[test]
fn arc_with_only_archived_members_leaves_its_volume() {
    let f = Fixture::new();
    let key = f.timeline();
    let volume = f.volume();
    let chapter = f.chapter(Some(volume));
    let hidden = f.planned_in(key, "Cảnh cất", Some(volume));
    // Cảnh đã viết trong Chương cất đi không quay về chỗ dự kiến.
    let written = f.planned_in(key, "Viết trong Chương cất", Some(volume));
    f.write_part(written, chapter, Role::Prose);
    let arc = f.arc("Arc");
    for target in [
        ArcTarget::Chapter(chapter),
        ArcTarget::Scene(hidden),
        ArcTarget::Scene(written),
    ] {
        f.join(arc, target);
    }
    assert_eq!(f.by_volume(volume)[0].1.len(), 3);
    f.shelve(chapter.0);
    f.shelve(hidden);
    assert!(f.by_volume(volume).is_empty());
    assert_eq!(f.view(key).arcs.len(), 1);
}

// Ca 12.
#[test]
fn outline_only_part_keeps_planned_volume() {
    let f = Fixture::new();
    let key = f.timeline();
    let [one, two] = [(); 2].map(|()| f.volume());
    let chapter = f.chapter(Some(two));
    let scene = f.planned_in(key, "Dàn ý", Some(one));
    f.write_part(scene, chapter, Role::Outline);
    let arc = f.arc("Arc");
    f.join(arc, ArcTarget::Scene(scene));
    assert_eq!(f.by_volume(one), [(arc, vec![ArcTarget::Scene(scene)])]);
    assert!(f.by_volume(two).is_empty());
}

// Ca 13.
#[test]
fn volume_must_be_active_in_the_same_story() {
    let f = Fixture::new();
    let (other, _) = create_story(&f.vault);
    let foreign = create_volume(&f.vault, other);
    let shelved = f.volume();
    f.shelve(shelved.0);
    for (volume, expected) in [
        (foreign, "notfound.object"),
        (VolumeId(Uuid::new_v4()), "notfound.object"),
        (shelved, "notfound.archived"),
    ] {
        assert_eq!(
            code(list_volume_arcs(&f.vault, f.context, volume)),
            expected
        );
    }
}

// Ca 14.
#[test]
fn arc_from_before_the_registry_behaves_like_any_other() {
    let f = Fixture::new();
    let key = f.timeline();
    let volume = f.volume();
    let chapter = ArcTarget::Chapter(f.chapter(Some(volume)));
    let arc = f.legacy_arc("Arc cũ");
    f.join(arc, chapter);
    update_arc(&f.vault, f.context, arc, "Đổi tên", None).unwrap();
    let before = f.view(key);
    assert_eq!(before.arcs[0].title, "Đổi tên");
    assert_eq!(before.chapters[0].arc_ids, [arc]);
    assert_eq!(f.by_volume(volume), [(arc, vec![chapter])]);
    assert_eq!(code(f.restore(arc, OpId::new())), "conflict.state");
    assert_eq!(f.lifecycle(arc), None);
    f.archive(arc, OpId::new()).unwrap();
    assert_eq!(f.lifecycle(arc).as_deref(), Some("archived"));
    assert!(f.view(key).arcs.is_empty());
    assert_eq!(
        code(update_arc(&f.vault, f.context, arc, "Khác", None)),
        "notfound.archived"
    );
    f.restore(arc, OpId::new()).unwrap();
    assert_eq!(f.view(key), before);
}
