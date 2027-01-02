//! Nghiệm thu P-M87: hồ sơ đặt theo Quyển, danh sách tại Quyển và điểm nối vòng đời Quyển.

use std::{
    collections::BTreeSet,
    sync::{
        Arc,
        atomic::{AtomicUsize, Ordering},
    },
};

use rusqlite::{
    Connection,
    hooks::{AuthAction, AuthContext, Authorization},
    params,
};
use uuid::Uuid;

use super::{TestDirectory, set_wiki_level};
use crate::{
    common::{
        error::AppError,
        id::{LibraryId, OpId, StoryId, VolumeId},
    },
    foundation::{
        n1_vault::{
            archive::ArchiveOperation,
            storage::{DbFile, Vault},
        },
        n2_library::{
            LibStoryCreateReq, LibVolumeCreateReq, LibVolumeDeleteReq, LibVolumeUpdateReq,
            VaultArchiveReq, VaultRestoreReq, VolumeDeleteMode, VolumeLifecycleHook,
            lib_story_create, lib_volume_create, lib_volume_delete_with_hooks, lib_volume_update,
            undo_volume_delete, vault_archive, vault_restore,
        },
        n3_editor::Editor,
        n6_framework::configuration::{
            CfgModuleSetReq, ModuleChange, ModuleLevel, ScopeTarget, cfg_module_set,
        },
    },
    modules::m02_wiki::{
        WikiVolumeLifecycle,
        commands::{
            WikiProfileCreateReq, WikiProfileListItem, WikiProfileListReq, read_profile_list,
            wiki_profile_create, wiki_profile_list,
        },
        lifecycle::{merge_profiles, purge_profile, undo_merge},
        place_profile,
        profile::{archive_profile, get_profile, restore_profile},
        scope::reference_profile,
    },
};

const HOOKS: &[&dyn VolumeLifecycleHook] = &[&WikiVolumeLifecycle];
const NOW: i64 = 9;

struct Shelf {
    dir: TestDirectory,
    vault: Vault,
    story: StoryId,
    /// Quyển 1 và Quyển 2, đều chưa có Chương.
    volumes: [VolumeId; 2],
}

impl Shelf {
    fn new() -> Self {
        let dir = TestDirectory::new();
        let vault = dir.open();
        let story = new_story(&vault);
        let volumes = [new_volume(&vault, story), new_volume(&vault, story)];
        let shelf = Self {
            dir,
            vault,
            story,
            volumes,
        };
        set_wiki_level(
            &shelf.vault,
            ScopeTarget::Library(LibraryId(shelf.library())),
            ModuleLevel::Basic,
        );
        shelf
    }

    fn reopen(self) -> Self {
        let Self {
            dir,
            vault,
            story,
            volumes,
        } = self;
        drop(vault);
        let vault = dir.open();
        Self {
            dir,
            vault,
            story,
            volumes,
        }
    }

    fn library(&self) -> Uuid {
        self.read(|db| {
            db.query_row(
                "SELECT scope_id FROM scopes WHERE scope_kind = 'library'",
                [],
                |row| row.get(0).map(Uuid::from_bytes),
            )
        })
    }

    fn read<T>(&self, read: impl FnOnce(&Connection) -> rusqlite::Result<T>) -> T {
        self.vault
            .read(DbFile::Workspace, |db| Ok(read(db)?))
            .unwrap()
    }

    fn count(&self, sql: &str) -> i64 {
        self.read(|db| db.query_row(sql, [], |row| row.get(0)))
    }

    /// Số sự kiện và số hàng chỗ xếp, để chứng minh một lượt không ghi gì.
    fn marks(&self) -> (i64, i64, i64) {
        (
            self.count("SELECT count(*) FROM core_events"),
            self.count("SELECT count(*) FROM wiki_placements"),
            self.count("SELECT commit_seq FROM workspace_marks WHERE singleton = 1"),
        )
    }

    fn create_at(
        &self,
        op: OpId,
        scope: Uuid,
        title: &str,
        volume: Option<VolumeId>,
    ) -> Result<Uuid, AppError> {
        wiki_profile_create(
            &self.vault,
            WikiProfileCreateReq {
                op_id: op,
                scope_id: scope,
                title: title.into(),
                type_codes: Vec::new(),
                volume_id: volume,
            },
            NOW,
        )
        .map(|res| res.profile_id)
    }

    fn create(&self, title: &str, volume: Option<VolumeId>) -> Uuid {
        self.create_at(OpId::new(), self.story.0, title, volume)
            .unwrap()
    }

    fn shared(&self, title: &str) -> Uuid {
        let id = self
            .create_at(OpId::new(), self.library(), title, None)
            .unwrap();
        reference_profile(&self.vault, self.story.0, id, NOW).unwrap();
        id
    }

    fn place(&self, id: Uuid, volume: Option<VolumeId>) -> Result<Option<VolumeId>, AppError> {
        place_profile(&self.vault, OpId::new(), id, volume, NOW)
    }

    fn volume_of(&self, id: Uuid) -> Option<VolumeId> {
        self.list(None)
            .into_iter()
            .find(|item| item.id == id)
            .unwrap()
            .volume_id
    }

    /// Chỗ xếp thô, thấy cả hồ sơ mà danh sách không hiện.
    fn row(&self, id: Uuid) -> Option<Uuid> {
        self.read(|db| {
            db.prepare("SELECT volume_id FROM wiki_placements WHERE profile_id = ?1")?
                .query_map([id.as_bytes()], |row| row.get(0).map(Uuid::from_bytes))?
                .next()
                .transpose()
        })
    }

    fn request(&self, volume: Option<VolumeId>) -> WikiProfileListReq {
        WikiProfileListReq {
            scope_id: Some(self.story.0),
            volume_id: volume,
            types: None,
            after: None,
            limit: None,
        }
    }

    fn list(&self, volume: Option<VolumeId>) -> Vec<WikiProfileListItem> {
        wiki_profile_list(&self.vault, self.request(volume))
            .unwrap()
            .items
    }

    /// Tên và nguồn của từng dòng: Quyển, Truyện hay Dùng chung.
    fn sources(&self, volume: VolumeId) -> Vec<(String, &'static str)> {
        self.list(Some(volume))
            .into_iter()
            .map(|item| {
                let source = match (item.shared, item.volume_id) {
                    (true, None) => "shared",
                    (false, None) => "story",
                    (false, Some(id)) if id == volume => "volume",
                    _ => "wrong",
                };
                (item.title, source)
            })
            .collect()
    }

    fn delete(&self, volume: VolumeId, mode: VolumeDeleteMode) -> OpId {
        let op_id = OpId::new();
        lib_volume_delete_with_hooks(
            &self.vault,
            LibVolumeDeleteReq {
                op_id,
                story_id: self.story,
                volume_id: volume,
                context_id: None,
                mode: Some(mode),
                hide_turns: None,
            },
            NOW,
            HOOKS,
        )
        .unwrap();
        op_id
    }

    fn take_back(&self, volume: VolumeId) -> OpId {
        let op_id = OpId::new();
        let request = VaultRestoreReq {
            op_id,
            object_id: volume.0,
            outside_volume: false,
        };
        for _ in 0..2 {
            vault_restore(&self.vault, request, NOW, HOOKS, &[]).unwrap();
        }
        op_id
    }

    fn undo_delete(&self, op: OpId) {
        undo_volume_delete(&self.vault, OpId::new(), op, NOW, HOOKS).unwrap();
    }
}

fn new_story(vault: &Vault) -> StoryId {
    let story = lib_story_create(vault, LibStoryCreateReq { op_id: OpId::new() }, 1)
        .unwrap()
        .story_id;
    set_wiki_level(vault, ScopeTarget::Story(story), ModuleLevel::Basic);
    story
}

// Đặt tên ngay, vì lệnh Thêm Quyển mở lại Quyển trống chưa có tên thay vì tạo Quyển mới.
fn new_volume(vault: &Vault, story: StoryId) -> VolumeId {
    let volume_id = lib_volume_create(
        vault,
        LibVolumeCreateReq {
            op_id: OpId::new(),
            story_id: story,
        },
        NOW,
    )
    .unwrap()
    .volume_id;
    let request = LibVolumeUpdateReq {
        op_id: OpId::new(),
        story_id: story,
        volume_id,
        title: Some("Quyển".into()),
        cover: None,
    };
    lib_volume_update(vault, request, NOW).unwrap();
    volume_id
}

fn lifecycle(id: Uuid) -> ArchiveOperation<'static> {
    ArchiveOperation {
        op_id: OpId::new(),
        root_object_id: id,
        reason: None,
        now: NOW,
    }
}

fn check_invalid<T>(result: Result<T, AppError>, field: &str) {
    let error = result.err().unwrap();
    assert_eq!(error.code, "input.invalid");
    assert_eq!(error.fields.unwrap()[0].field, field);
}

fn code<T>(result: Result<T, AppError>) -> String {
    result.err().unwrap().code
}

#[test]
fn a_profile_lives_in_its_volume_until_the_volume_goes() {
    // Nghiệm thu P-M87 ca 1, 7: mở lại kho giữa các bước.
    let shelf = Shelf::new();
    let [one, two] = shelf.volumes;
    let market = shelf.create("Chợ Nổi", Some(two));
    shelf.create("Hạnh", None);
    shelf.shared("Gió chướng");
    let at_two = [
        ("Chợ Nổi".to_owned(), "volume"),
        ("Gió chướng".to_owned(), "shared"),
        ("Hạnh".to_owned(), "story"),
    ];

    let shelf = shelf.reopen();
    assert_eq!(shelf.sources(two), at_two);
    assert_eq!(shelf.sources(one), at_two[1..]);
    assert_eq!(shelf.list(None).len(), 3);
    assert_eq!(get_profile(&shelf.vault, market).unwrap().scope_id, {
        shelf.story.0
    });

    let deletion = shelf.delete(two, VolumeDeleteMode::MoveToStory);
    let shelf = shelf.reopen();
    assert_eq!(
        shelf.sources(one),
        [
            ("Chợ Nổi".to_owned(), "story"),
            at_two[1].clone(),
            at_two[2].clone()
        ]
    );
    shelf.undo_delete(deletion);
    let shelf = shelf.reopen();
    assert_eq!(shelf.sources(two), at_two);
}

#[test]
fn creation_replays_only_for_the_same_volume() {
    // Nghiệm thu P-M87 ca 2.
    let shelf = Shelf::new();
    let [one, two] = shelf.volumes;
    let op = OpId::new();
    let create = |volume| shelf.create_at(op, shelf.story.0, "Chợ Nổi", volume);
    let id = create(Some(two)).unwrap();
    let before = shelf.marks();
    assert_eq!(create(Some(two)).unwrap(), id);
    for other in [Some(one), None] {
        assert_eq!(code(create(other)), "conflict.state");
    }
    let plain = shelf.create("Hạnh", None);
    assert_eq!(
        code(shelf.create_at(OpId(plain), shelf.story.0, "Hạnh", Some(one))),
        "conflict.state"
    );
    assert_eq!(shelf.volume_of(id), Some(two));
    assert_eq!(shelf.volume_of(plain), None);
    assert_eq!(shelf.marks().1, before.1);
    // Một lượt tạo ở Quyển phát đúng một sự kiện.
    assert_eq!(
        shelf.read(|db| db.query_row(
            "SELECT count(*) FROM core_events
             WHERE object_id = ?1 AND event_kind = 'wiki.profile_changed'",
            [id.as_bytes()],
            |row| row.get::<_, i64>(0)
        )),
        1
    );
}

#[test]
fn creating_in_an_unusable_volume_leaves_nothing() {
    // Nghiệm thu P-M87 ca 3.
    let shelf = Shelf::new();
    let archived = shelf.volumes[0];
    shelf.create("Mồi", Some(archived));
    shelf.delete(archived, VolumeDeleteMode::Archive);
    let deleted = new_volume(&shelf.vault, shelf.story);
    shelf.delete(deleted, VolumeDeleteMode::MoveToStory);
    let foreign = new_volume(&shelf.vault, new_story(&shelf.vault));
    let objects = "SELECT count(*) FROM objects WHERE kind = 'wiki_profile'";
    let before = (shelf.marks(), shelf.count(objects));
    for volume in [archived, deleted, foreign, VolumeId(Uuid::new_v4())] {
        check_invalid(
            shelf.create_at(OpId::new(), shelf.story.0, "Chợ Nổi", Some(volume)),
            "volume_id",
        );
    }
    check_invalid(
        shelf.create_at(
            OpId::new(),
            shelf.library(),
            "Đèn bão",
            Some(shelf.volumes[1]),
        ),
        "volume_id",
    );
    assert_eq!((shelf.marks(), shelf.count(objects)), before);
}

#[test]
fn moving_removing_and_repeating_a_placement() {
    // Nghiệm thu P-M87 ca 4.
    let shelf = Shelf::new();
    let [one, two] = shelf.volumes;
    let id = shelf.create("Chợ Nổi", Some(one));
    assert_eq!(shelf.place(id, Some(two)).unwrap(), Some(one));
    assert_eq!(shelf.volume_of(id), Some(two));
    let before = shelf.marks();
    assert_eq!(shelf.place(id, Some(two)).unwrap(), Some(two));
    assert_eq!((shelf.marks().0, shelf.marks().1), (before.0, before.1));
    assert_eq!(shelf.place(id, None).unwrap(), Some(two));
    assert_eq!(shelf.volume_of(id), None);
    let events = shelf.marks().0;
    assert_eq!(events, before.0 + 1);
    assert_eq!(shelf.place(id, None).unwrap(), None);
    assert_eq!(shelf.marks().0, events);
}

#[test]
fn placement_stays_inside_the_story() {
    // Nghiệm thu P-M87 ca 5.
    let shelf = Shelf::new();
    let [one, two] = shelf.volumes;
    let id = shelf.create("Chợ Nổi", Some(two));
    let lamp = shelf.shared("Đèn bão");
    shelf.create("Mồi", Some(one));
    shelf.delete(one, VolumeDeleteMode::Archive);
    let foreign = new_volume(&shelf.vault, new_story(&shelf.vault));
    let before = shelf.marks();
    for volume in [one, foreign] {
        check_invalid(shelf.place(id, Some(volume)), "volume_id");
    }
    for volume in [Some(two), None] {
        check_invalid(shelf.place(lamp, volume), "volume_id");
    }
    assert_eq!(shelf.marks(), before);
    assert_eq!(shelf.volume_of(id), Some(two));
}

#[test]
fn an_archived_profile_keeps_its_place() {
    // Nghiệm thu P-M87 ca 6.
    let shelf = Shelf::new();
    let [one, two] = shelf.volumes;
    let id = shelf.create("Chợ Nổi", Some(two));
    archive_profile(&shelf.vault, &lifecycle(id)).unwrap();
    for volume in [Some(one), None] {
        assert_eq!(code(shelf.place(id, volume)), "notfound.archived");
    }
    assert_eq!(shelf.row(id), Some(two.0));
    restore_profile(&shelf.vault, &lifecycle(id)).unwrap();
    assert_eq!(shelf.volume_of(id), Some(two));
}

#[test]
fn pages_at_a_volume_cover_every_source_once() {
    // Nghiệm thu P-M87 ca 8: hồ sơ của Quyển khác bị bỏ trước khi cắt trang.
    let shelf = Shelf::new();
    let [one, two] = shelf.volumes;
    let mut expected = BTreeSet::new();
    for index in 0..933 {
        let title = format!("Hồ sơ {index:03}");
        let id = match index % 4 {
            0 => shelf.create(&title, Some(two)),
            1 => shelf.create(&title, None),
            2 => shelf.shared(&title),
            _ => {
                shelf.create(&title, Some(one));
                continue;
            }
        };
        expected.insert(id);
    }
    assert_eq!(expected.len(), 700);
    let mut request = shelf.request(Some(two));
    request.limit = Some(500);
    let first = wiki_profile_list(&shelf.vault, request).unwrap();
    assert_eq!(first.items.len(), 500);
    let mut request = shelf.request(Some(two));
    request.limit = Some(500);
    request.after = first.next;
    let second = wiki_profile_list(&shelf.vault, request).unwrap();
    assert_eq!((second.items.len(), second.next), (200, None));
    let seen: BTreeSet<_> = first
        .items
        .iter()
        .chain(&second.items)
        .map(|item| item.id)
        .collect();
    assert_eq!(seen, expected);
}

#[test]
fn volume_list_filters_and_rejects_bad_volumes() {
    // Nghiệm thu P-M87 ca 9.
    let shelf = Shelf::new();
    let [one, two] = shelf.volumes;
    let typed = |title: &str, volume| {
        wiki_profile_create(
            &shelf.vault,
            WikiProfileCreateReq {
                op_id: OpId::new(),
                scope_id: shelf.story.0,
                title: title.into(),
                type_codes: vec!["place".into()],
                volume_id: volume,
            },
            NOW,
        )
        .unwrap()
    };
    typed("Chợ Nổi", Some(two));
    typed("Bến đò", Some(one));
    shelf.create("Hạnh", Some(two));
    set_wiki_level(
        &shelf.vault,
        ScopeTarget::Story(shelf.story),
        ModuleLevel::Off,
    );
    let mut request = shelf.request(Some(two));
    request.types = Some(vec!["place".into()]);
    let page = wiki_profile_list(&shelf.vault, request).unwrap();
    assert_eq!(page.items.len(), 1);
    assert_eq!(page.items[0].title, "Chợ Nổi");

    let mut request = shelf.request(Some(two));
    request.scope_id = None;
    check_invalid(wiki_profile_list(&shelf.vault, request), "scope_id");
    let mut request = shelf.request(Some(two));
    request.scope_id = Some(shelf.library());
    check_invalid(wiki_profile_list(&shelf.vault, request), "volume_id");
    let foreign = new_volume(&shelf.vault, new_story(&shelf.vault));
    shelf.delete(one, VolumeDeleteMode::Archive);
    for volume in [foreign, one] {
        check_invalid(
            wiki_profile_list(&shelf.vault, shelf.request(Some(volume))),
            "volume_id",
        );
    }
}

#[test]
fn undoing_a_deletion_leaves_a_moved_profile_alone() {
    // Nghiệm thu P-M87 ca 10, và ca kề: dời rồi gỡ về Truyện vẫn là thay đổi mới hơn lượt xóa.
    let shelf = Shelf::new();
    let [one, two] = shelf.volumes;
    let moved = shelf.create("Chợ Nổi", Some(two));
    let detached = shelf.create("Bến đò", Some(two));
    let stays = shelf.create("Hạnh", Some(two));
    let archived = shelf.create("Ông Sáu", Some(two));
    archive_profile(&shelf.vault, &lifecycle(archived)).unwrap();
    let deletion = shelf.delete(two, VolumeDeleteMode::MoveToStory);
    assert_eq!(shelf.count("SELECT count(*) FROM wiki_placements"), 0);
    shelf.place(moved, Some(one)).unwrap();
    shelf.place(detached, Some(one)).unwrap();
    shelf.place(detached, None).unwrap();
    shelf.undo_delete(deletion);
    assert_eq!(shelf.volume_of(moved), Some(one));
    assert_eq!(shelf.volume_of(detached), None);
    assert_eq!(shelf.volume_of(stays), Some(two));
    assert_eq!(shelf.row(archived), Some(two.0));
}

#[test]
fn merging_keeps_both_placements() {
    // Nghiệm thu P-M87 ca 14, và chuyển hướng: ID đã gộp dời hồ sơ giữ lại.
    let shelf = Shelf::new();
    let [one, two] = shelf.volumes;
    let source = shelf.create("Chợ Nổi", Some(two));
    let kept = shelf.create("Chợ nổi Cái Răng", None);
    let merge = merge_profiles(&shelf.vault, OpId::new(), source, kept, NOW).unwrap();
    assert_eq!(shelf.volume_of(kept), None);
    assert_eq!(shelf.list(Some(two)).len(), 1);
    assert_eq!(shelf.place(source, Some(one)).unwrap(), None);
    assert_eq!(shelf.volume_of(kept), Some(one));
    assert_eq!(shelf.place(source, None).unwrap(), Some(one));
    undo_merge(&shelf.vault, merge, NOW + 1).unwrap();
    assert_eq!(shelf.volume_of(source), Some(two));
    assert_eq!(shelf.volume_of(kept), None);
}

#[test]
fn purging_a_profile_clears_its_placement() {
    // Nghiệm thu P-M87 ca 19: hồi quy, phép xóa đã dọn bảng này từ trước.
    let shelf = Shelf::new();
    let id = shelf.create("Chợ Nổi", Some(shelf.volumes[1]));
    archive_profile(&shelf.vault, &lifecycle(id)).unwrap();
    purge_profile(&shelf.vault, &lifecycle(id)).unwrap();
    assert_eq!(shelf.count("SELECT count(*) FROM wiki_placements"), 0);
}

#[test]
fn a_volume_with_wiki_off_only_lets_profiles_leave() {
    // Nghiệm thu P-M87 ca 21, và ca kề: cả Truyện tắt thì không gỡ được.
    let shelf = Shelf::new();
    let [one, two] = shelf.volumes;
    let inside = shelf.create("Chợ Nổi", Some(two));
    let outside = shelf.create("Hạnh", Some(one));
    let switch = |target, on: bool| {
        cfg_module_set(
            &shelf.vault,
            CfgModuleSetReq {
                op_id: OpId::new(),
                target,
                change: ModuleChange::Feature {
                    feature_key: "wiki.prof".into(),
                    enabled: on.into(),
                },
            },
            NOW,
        )
        .unwrap();
    };
    switch(ScopeTarget::Volume(two), false);
    let before = shelf.marks();
    assert_eq!(code(shelf.place(outside, Some(two))), "module.off");
    assert_eq!(
        code(shelf.create_at(OpId::new(), shelf.story.0, "Bến đò", Some(two))),
        "module.off"
    );
    assert_eq!(shelf.marks(), before);
    assert_eq!(shelf.sources(two).len(), 1);
    assert_eq!(shelf.place(inside, None).unwrap(), Some(two));
    switch(ScopeTarget::Story(shelf.story), false);
    assert_eq!(code(shelf.place(outside, None)), "module.off");
    assert_eq!(shelf.volume_of(outside), Some(one));
}

#[test]
fn list_reads_do_not_grow_with_volumes_or_profiles() {
    // Nghiệm thu P-M87: số câu SQL của danh sách tại Quyển không theo số hồ sơ, số Quyển.
    let shelf = Shelf::new();
    let two = shelf.volumes[1];
    let statements = || {
        let conn = shelf.dir.workspace();
        let count = Arc::new(AtomicUsize::new(0));
        let seen = Arc::clone(&count);
        conn.authorizer(Some(move |context: AuthContext<'_>| {
            if matches!(context.action, AuthAction::Select) {
                seen.fetch_add(1, Ordering::Relaxed);
            }
            Authorization::Allow
        }))
        .unwrap();
        read_profile_list(&conn, shelf.request(Some(two))).unwrap();
        count.load(Ordering::Relaxed)
    };
    shelf.create("Chợ Nổi", Some(two));
    let small = statements();
    for index in 0..40 {
        let volume = new_volume(&shelf.vault, shelf.story);
        shelf.create(&format!("Hồ sơ {index}"), Some(volume));
        shelf.create(&format!("Bến {index}"), Some(two));
    }
    assert_eq!(statements(), small);
}

#[test]
fn a_foreign_profile_stops_the_volume_operation() {
    // Hàng hỏng không được lặng lẽ kéo hồ sơ của Truyện khác vào lượt xóa.
    let shelf = Shelf::new();
    let two = shelf.volumes[1];
    let other = new_story(&shelf.vault);
    let foreign = shelf
        .create_at(OpId::new(), other.0, "Người lạ", None)
        .unwrap();
    shelf
        .dir
        .workspace()
        .execute(
            "INSERT INTO wiki_placements (context_id, profile_id, volume_id)
             SELECT context_id, ?1, ?2 FROM contexts WHERE scope_id = ?3",
            params![foreign.as_bytes(), two.to_bytes(), shelf.story.to_bytes()],
        )
        .unwrap();
    let request = LibVolumeDeleteReq {
        op_id: OpId::new(),
        story_id: shelf.story,
        volume_id: two,
        context_id: None,
        mode: Some(VolumeDeleteMode::MoveToStory),
        hide_turns: None,
    };
    assert_eq!(
        code(lib_volume_delete_with_hooks(
            &shelf.vault,
            request,
            NOW,
            HOOKS
        )),
        "db.integrity"
    );
    assert_eq!(shelf.count("SELECT count(*) FROM wiki_placements"), 1);
}

// Nghiệm thu P-G33 ca 1, 2, 2b, 7: lấy lại Quyển thì hồ sơ về, trừ hồ sơ tác giả đã tự đặt chỗ.
#[test]
fn restoring_a_volume_returns_only_untouched_profiles() {
    let shelf = Shelf::new();
    let [one, two] = shelf.volumes;
    let [market, wharf, moved, back] =
        ["Chợ Nổi", "Bến đò", "Lão Lục", "Hạnh"].map(|title| shelf.create(title, Some(two)));
    shelf.delete(two, VolumeDeleteMode::Archive);
    archive_profile(&shelf.vault, &lifecycle(wharf)).unwrap();
    shelf.place(moved, Some(one)).unwrap();
    shelf.place(back, Some(one)).unwrap();
    shelf.place(back, None).unwrap();
    set_wiki_level(
        &shelf.vault,
        ScopeTarget::Story(shelf.story),
        ModuleLevel::Off,
    );
    let shelf = shelf.reopen();
    shelf.take_back(two);
    assert_eq!(
        [market, wharf, moved, back].map(|id| shelf.row(id)),
        [Some(two.0), Some(two.0), Some(one.0), None]
    );
}

// Nghiệm thu P-G33 ca 4, 4b: hồ sơ dời đi không chặn hoàn tác, mỗi lượt trả đúng tập của nó.
#[test]
fn each_round_returns_its_own_profiles() {
    let shelf = Shelf::new();
    let [one, two] = shelf.volumes;
    let stays = shelf.create("Chợ Nổi", Some(two));
    let leaves = shelf.create("Bến đò", Some(two));
    let rows = |shelf: &Shelf| [stays, leaves].map(|id| shelf.row(id));
    shelf.delete(two, VolumeDeleteMode::Archive);
    let restored = shelf.take_back(two);
    assert_eq!(rows(&shelf), [Some(two.0); 2]);
    shelf.place(leaves, Some(one)).unwrap();
    let request = VaultArchiveReq {
        op_id: OpId::new(),
        object_id: two.0,
        undo_of_op_id: Some(restored),
        hide_turns: None,
    };
    let editor = Editor::new(shelf.vault.clone());
    vault_archive(&shelf.vault, &editor, request, NOW, HOOKS, &[]).unwrap();
    assert_eq!(rows(&shelf), [None, Some(one.0)]);
    shelf.take_back(two);
    assert_eq!(rows(&shelf), [Some(two.0), Some(one.0)]);
    shelf.place(leaves, Some(two)).unwrap();
    shelf.delete(two, VolumeDeleteMode::Archive);
    shelf.take_back(two);
    assert_eq!(rows(&shelf), [Some(two.0); 2]);
}
