//! Bỏ một lượt nhập: đúng các mục của lượt vào Lưu trữ, không xóa gì, gửi lại thì không đổi gì.

use super::*;
use crate::foundation::n2_library::{
    LibChapterMoveReq, VaultRestoreReq, lib_chapter_move, vault_restore,
};

// Nghiệm thu P-G35, ca 4d: bỏ lượt nhập đưa đúng các mục của lượt vào Lưu trữ, kể cả sau khi mở lại.
#[test]
fn discards_exactly_what_the_import_made() {
    let mut case = Case::new();
    let path = case.file("Bỏ.md", VOLUMES);
    let request = case.request(&[path], new_story());
    let receipt = case.run(&request).unwrap();
    let story_id = story_of(&receipt);
    let own = lib_chapter_create(
        case.vault(),
        LibChapterCreateReq {
            op_id: OpId::new(),
            story_id,
            context_id: None,
            volume_id: None,
        },
        NOW,
    )
    .unwrap();
    case.vault.reopen();
    let op_id = OpId::new();
    case.discard(request.op_id, op_id).unwrap();
    case.discard(request.op_id, op_id).unwrap();
    let left: Vec<_> = case
        .chapters(story_id)
        .iter()
        .map(|c| c.chapter_id)
        .collect();
    assert_eq!(left, [own.chapter_id]);
    assert_eq!(case.lifecycles("volume"), ["archived", "archived"]);
    assert_eq!(
        case.lifecycles("doc"),
        ["active", "active", "active", "active", "archived"]
    );
    let again = case.discard(request.op_id, OpId::new()).unwrap_err();
    assert_eq!(again.code, "notfound.archived");
    let unknown = case.discard(OpId::new(), OpId::new()).unwrap_err();
    assert_eq!(unknown.code, "notfound.object");

    // Khôi phục từng Quyển bằng đường sẵn có.
    for volume in receipt["volume_ids"].as_array().unwrap() {
        let req = VaultRestoreReq {
            op_id: OpId::new(),
            object_id: serde_json::from_value(volume.clone()).unwrap(),
            outside_volume: false,
        };
        vault_restore(case.vault(), req, NOW + 2, &[], &[]).unwrap();
    }
    assert_eq!(case.chapters(story_id).len(), 4);
}

// Nghiệm thu P-G35, ca 4d: đã sửa chữ, hay thêm Chương vào Quyển của lượt, thì không bỏ được.
#[test]
fn refuses_to_discard_touched_items() {
    let case = Case::new();
    let path = case.file("Giữ.md", &book(1..=3));
    let story_id = story(case.vault());
    let into = FileImportDestination::NewVolume {
        story_id,
        title: None,
    };
    let request = case.request(std::slice::from_ref(&path), into);
    let receipt = case.run(&request).unwrap();
    let volume_id: VolumeId = serde_json::from_value(receipt["volume_ids"][0].clone()).unwrap();
    let extra = LibChapterCreateReq {
        op_id: OpId::new(),
        story_id,
        context_id: None,
        volume_id: Some(volume_id),
    };
    lib_chapter_create(case.vault(), extra, NOW).unwrap();
    assert_eq!(
        case.discard(request.op_id, OpId::new()).unwrap_err().code,
        "conflict.state"
    );

    let request = case.request(&[path], FileImportDestination::StoryEnd { story_id });
    case.run(&request).unwrap();
    let last = case.chapters(story_id).pop().unwrap();
    case.edit(last.doc_id.unwrap());
    assert_eq!(
        case.discard(request.op_id, OpId::new()).unwrap_err().code,
        "conflict.state"
    );
    let chapters = case.lifecycles("chapter");
    assert!(chapters.iter().all(|state| state == "active"));
}

impl Case {
    fn import(&self, name: &str, text: &str, destination: FileImportDestination) -> (OpId, Value) {
        let path = self.file(name, text);
        let request = self.request(&[path], destination);
        (request.op_id, self.run(&request).unwrap())
    }

    fn restore(&self, object_id: Uuid) {
        let req = VaultRestoreReq {
            op_id: OpId::new(),
            object_id,
            outside_volume: false,
        };
        vault_restore(self.vault(), req, NOW + 2, &[], &[]).unwrap();
    }

    /// Bỏ lượt hai lần cùng mã: lần hai thành công và không đổi gì (MHT-06).
    fn discard_twice(&self, import_id: OpId) {
        let op_id = OpId::new();
        self.discard(import_id, op_id).unwrap();
        let (rows, volumes) = (self.rows(), self.lifecycles("volume"));
        self.discard(import_id, op_id).unwrap();
        assert_eq!((self.rows(), self.lifecycles("volume")), (rows, volumes));
    }
}

fn volume_ids(receipt: &Value) -> Vec<VolumeId> {
    serde_json::from_value(receipt["volume_ids"].clone()).unwrap()
}

// Báo cáo vòng 1 của #1797: tên truyện là đề mục cấp 1 nên thành một Quyển không có Chương. Quyển đó
// cũng vào Lưu trữ, dù đứng đầu, giữa hay cuối, và khôi phục được.
#[test]
fn archives_the_volumes_without_chapters() {
    let rain = "# Quyển 1: Mưa\n\n## Chương 1: Một\n\nA.\n\n## Chương 2: Hai\n\nB.\n\n";
    let sun = "# Quyển 2: Nắng\n\n## Chương 3: Ba\n\nC.\n\n";
    let bare = "# Mùa gió chướng\n\n";
    for (at, parts) in [[bare, rain, sun], [rain, bare, sun], [rain, sun, bare]]
        .iter()
        .enumerate()
    {
        let case = Case::new();
        let (import_id, receipt) = case.import("Mùa.md", &parts.concat(), new_story());
        let volumes = volume_ids(&receipt);
        assert_eq!(volumes.len(), 3);
        case.discard_twice(import_id);
        assert_eq!(case.lifecycles("volume"), ["archived"; 3], "{at}");
        assert!(case.chapters(story_of(&receipt)).is_empty());

        case.restore(volumes[at].0);
        let story_id = story_of(&receipt);
        let found = lib_story_get(case.vault(), LibStoryGetReq { story_id }).unwrap();
        let titles: Vec<_> = found.volumes.iter().map(|volume| &volume.title).collect();
        assert_eq!(titles, ["Mùa gió chướng"], "{at}");
    }
}

// Cùng lỗi, lối khác: tác giả dời Chương duy nhất ra khỏi Quyển của lượt rồi mới bỏ lượt nhập.
#[test]
fn archives_a_volume_the_author_emptied() {
    let case = Case::new();
    let (import_id, receipt) = case.import("Dời.md", VOLUMES, new_story());
    let story_id = story_of(&receipt);
    let last = case.chapters(story_id).pop().unwrap();
    assert_eq!(last.volume_id, Some(volume_ids(&receipt)[1]));
    let req = LibChapterMoveReq {
        op_id: OpId::new(),
        story_id,
        context_id: None,
        chapter_id: last.chapter_id,
        volume_id: None,
        before_chapter_id: None,
    };
    lib_chapter_move(case.vault(), req, NOW).unwrap();
    case.discard_twice(import_id);
    assert_eq!(case.lifecycles("volume"), ["archived"; 2]);
    assert_eq!(case.lifecycles("chapter"), ["archived"; 3]);
}

// Báo cáo vòng 1 của #1797: bản thảo đang mở để viết thì từ chối cả lượt, dù nằm ở cấp Truyện hay
// trong Quyển của lượt. Doc ngoài lượt đang mở thì không cản.
#[test]
fn refuses_to_discard_a_draft_being_written() {
    let inside = "# Quyển 1: Mưa\n\nLời đề từ.\n\n## Chương 1: Một\n\nA.\n";
    for (text, in_volume) in [(VOLUMES, false), (inside, true)] {
        let case = Case::new();
        let (import_id, _) = case.import("Mở.md", text, new_story());
        let (target, volume) = case
            .vault()
            .read(DbFile::Workspace, |conn| {
                Ok(conn.query_row(
                    "SELECT context_id, doc_id, volume_id FROM doc_placements",
                    [],
                    |row| {
                        let target = DocTarget {
                            context_id: crate::common::id::ContextId::from_bytes(row.get(0)?),
                            doc_id: DocId::from_bytes(row.get(1)?),
                        };
                        Ok((target, row.get::<_, Option<[u8; 16]>>(2)?))
                    },
                )?)
            })
            .unwrap();
        assert_eq!(volume.is_some(), in_volume);
        let editor = Editor::new(case.vault().clone());
        let token = editor.acquire_edit_rights(target, "main").unwrap();
        let discard = |op_id| {
            let req = VaultFileImportDiscardReq { op_id, import_id };
            vault_file_import_discard(&editor, req, NOW + 1, &[], &[])
        };
        let before = case.rows();
        let op_id = OpId::new();
        assert_eq!(discard(op_id).unwrap_err().code, "conflict.edit_rights");
        assert_eq!(case.rows(), before);
        assert!(
            case.lifecycles("volume")
                .iter()
                .all(|state| state == "active")
        );

        editor.release_edit_rights(token).unwrap();
        discard(op_id).unwrap();
        assert!(
            case.lifecycles("volume")
                .iter()
                .all(|state| state == "archived")
        );
    }
}
