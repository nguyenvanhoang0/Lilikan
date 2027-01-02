// Nghiệm thu P-G74: Chương đầu tiên của một Quyển trống đứng theo thứ tự Quyển.
use std::collections::HashMap;

use serde::Deserialize;

use super::{chapter_moves::set_archived, empty_items::chapters::save_chapter_content, *};
use crate::foundation::n3_editor::{DocKind, EdDocCreateReq, Editor};

/// Bảng ca chung với giao diện: `renumber.test.js`, `sample-empty-volume.test.js` đọc cùng tệp.
#[derive(Deserialize)]
struct Cases {
    cases: Vec<Case>,
}

#[derive(Deserialize)]
struct Case {
    name: String,
    volumes: usize,
    before: String,
    #[serde(default)]
    archived: String,
    target: usize,
    after: String,
}

fn cases() -> Vec<Case> {
    serde_json::from_str::<Cases>(include_str!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../app/tests/fixtures/p-g74/empty-volume-place.json"
    )))
    .unwrap()
    .cases
}

struct Shelf {
    test: TestVault,
    story_id: StoryId,
    volumes: Vec<VolumeId>,
    names: HashMap<ChapterId, String>,
}

impl Shelf {
    /// `a1` là Chương «a» của Quyển 1, không có số là Chương ngoài Quyển; viết theo thứ tự kể.
    fn new(volumes: usize, before: &str) -> Self {
        let test = TestVault::new();
        let story_id = story(test.vault());
        let volumes = (0..volumes)
            .map(|index| {
                let volume_id = volume(test.vault(), story_id);
                // Có tên thì lượt thêm Quyển sau không mở lại nó.
                let req = LibVolumeUpdateReq {
                    op_id: OpId::new(),
                    story_id,
                    volume_id,
                    title: Some(format!("Quyển {index}")),
                    cover: None,
                };
                lib_volume_update(test.vault(), req, 3).unwrap();
                volume_id
            })
            .collect();
        let mut shelf = Self {
            test,
            story_id,
            volumes,
            names: HashMap::new(),
        };
        for word in before.split_whitespace() {
            let (name, number) = word.split_at(1);
            let id = shelf.written(None);
            shelf.names.insert(id, name.into());
            if let Ok(number) = number.parse::<usize>() {
                let req = LibChapterMoveReq {
                    op_id: OpId::new(),
                    story_id,
                    context_id: None,
                    chapter_id: id,
                    volume_id: Some(shelf.volumes[number - 1]),
                    before_chapter_id: None,
                };
                lib_chapter_move(shelf.vault(), req, 4).unwrap();
            }
        }
        shelf
    }

    fn vault(&self) -> &Vault {
        self.test.vault()
    }

    fn create(&self, volume_id: Option<VolumeId>) -> LibChapterCreateRes {
        let req = LibChapterCreateReq {
            op_id: OpId::new(),
            story_id: self.story_id,
            context_id: None,
            volume_id,
        };
        lib_chapter_create(self.vault(), req, 5).unwrap()
    }

    /// Chương đã viết, để lượt tạo sau không mở lại nó.
    fn written(&self, volume_id: Option<VolumeId>) -> ChapterId {
        let created = self.create(volume_id);
        save_chapter_content(
            self.vault(),
            self.story_id,
            created.doc_id,
            json!({"type":"doc","content":[{"type":"paragraph","attrs":{"id":"p"},"content":[{"type":"text","text":"a"}]}]}),
        );
        created.chapter_id
    }

    fn promote(&self, volume_id: VolumeId) -> ChapterId {
        let context_id = lib_story_get(
            self.vault(),
            LibStoryGetReq {
                story_id: self.story_id,
            },
        )
        .unwrap()
        .context_id;
        let doc_id = Editor::new(self.vault().clone())
            .ed_doc_create(EdDocCreateReq {
                op_id: OpId::new(),
                context_id,
                volume_id: None,
                title: "Bản thảo".into(),
                doc_kind: DocKind::Prose,
                language_tag: "vi".into(),
            })
            .unwrap()
            .doc_id;
        let req = LibDraftToChapterReq {
            op_id: OpId::new(),
            context_id,
            doc_id,
            volume_id: Some(volume_id),
            after_chapter_id: None,
        };
        lib_draft_to_chapter(self.vault(), req, 5)
            .unwrap()
            .chapter_id
    }

    fn import(&self, volume_id: VolumeId) -> ChapterId {
        let path = self.test.1.join("Một chương.txt");
        std::fs::write(&path, "Nước lớn.\n").unwrap();
        let destination = FileImportDestination::Volume {
            story_id: self.story_id,
            volume_id,
        };
        let req = FileImportPreviewReq {
            paths: vec![path.to_str().unwrap().into()],
            split: None,
            drop_blank_paragraphs: None,
            skip_volumes: false,
            destination: Some(destination.clone()),
        };
        let shown = vault_file_import_preview(self.vault(), &req).unwrap();
        let req = VaultFileImportReq {
            op_id: OpId::new(),
            files: shown.files,
            split: shown.split,
            drop_blank_paragraphs: shown.drop_blank_paragraphs,
            skip_volumes: false,
            edits: Vec::new(),
            order: Vec::new(),
            volume_titles: Vec::new(),
            destination,
        };
        let cancel = std::sync::atomic::AtomicBool::new(false);
        let status = vault_file_import(self.vault(), &req, &cancel, 5).unwrap();
        serde_json::from_value(status.receipt.unwrap()["first_chapter_id"].clone()).unwrap()
    }

    fn id(&self, name: &str) -> ChapterId {
        *self
            .names
            .iter()
            .find(|(_, known)| *known == name)
            .unwrap()
            .0
    }

    fn shown(&self) -> String {
        chapters(self.vault(), self.story_id, None)
            .iter()
            .map(|chapter| {
                let name = self.names.get(&chapter.chapter_id);
                let volume = self
                    .volumes
                    .iter()
                    .position(|id| Some(*id) == chapter.volume_id)
                    .map_or(String::new(), |index| (index + 1).to_string());
                format!("{}{volume}", name.map_or("new", String::as_str))
            })
            .collect::<Vec<_>>()
            .join(" ")
    }

    /// Khóa của mọi Chương trong mạch, kể cả Chương đang ở Lưu trữ.
    fn keys(&self) -> HashMap<ChapterId, String> {
        self.vault()
            .read(DbFile::Workspace, |db| {
                Ok(db
                    .prepare("SELECT chapter_id, sort_key FROM chapter_placements")?
                    .query_map([], |row| {
                        Ok((row.get(0).map(ChapterId::from_bytes)?, row.get(1)?))
                    })?
                    .collect::<Result<_, _>>()?)
            })
            .unwrap()
    }
}

/// Chạy mọi ca chung bằng một lối tạo, trả các ca sai. Khóa của Chương đã có không được đổi.
fn mismatches(add: impl Fn(&Shelf, VolumeId, &Case) -> ChapterId) -> Vec<String> {
    cases()
        .iter()
        .filter_map(|case| {
            let shelf = Shelf::new(case.volumes, &case.before);
            assert_eq!(shelf.shown(), case.before, "{}", case.name);
            for name in case.archived.split_whitespace() {
                set_archived(shelf.vault(), shelf.story_id, shelf.id(name), false);
            }
            let before = shelf.keys();
            let created = add(&shelf, shelf.volumes[case.target - 1], case);
            let mut after = shelf.keys();
            let key = after.remove(&created).unwrap();
            assert_eq!(after, before, "{}", case.name);
            assert!(!before.values().any(|known| *known == key));
            let shown = shelf.shown();
            (shown != case.after).then(|| format!("{}: {shown} != {}", case.name, case.after))
        })
        .collect()
}

// Ca 1 đến 5, 8.
#[test]
fn a_new_chapter_in_an_empty_volume_follows_the_volume_order() {
    let wrong = mismatches(|shelf, volume_id, _| shelf.create(Some(volume_id)).chapter_id);
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
}

// Số của Chương mới và số Chương bị đổi số khớp chỗ vừa đặt.
#[test]
fn the_answer_counts_the_renumbered_chapters() {
    mismatches(|shelf, volume_id, case| {
        let created = shelf.create(Some(volume_id));
        let words: Vec<_> = case.after.split_whitespace().collect();
        let index = words
            .iter()
            .position(|word| word.starts_with("new"))
            .unwrap();
        assert_eq!(
            (created.chapter_no, created.renumbered_count),
            (Some(index as i64 + 1), (words.len() - index - 1) as i64),
            "{}",
            case.name
        );
        created.chapter_id
    });
}

// Ca 6: tạo Chương từ bản thảo theo cùng luật.
#[test]
fn a_draft_promoted_into_an_empty_volume_follows_the_volume_order() {
    let wrong = mismatches(|shelf, volume_id, _| shelf.promote(volume_id));
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
}

// Ca 9: nhập bản thảo từ tệp theo cùng luật.
#[test]
fn a_file_imported_into_an_empty_volume_follows_the_volume_order() {
    let wrong = mismatches(|shelf, volume_id, _| shelf.import(volume_id));
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
}

// Ca 8: Chương cũ ra khỏi Lưu trữ thì về đúng chỗ, không trùng khóa với Chương mới.
#[test]
fn an_archived_chapter_returns_around_the_new_one() {
    let shelf = Shelf::new(3, "a1 b3");
    set_archived(shelf.vault(), shelf.story_id, shelf.id("a"), false);
    shelf.create(Some(shelf.volumes[0]));
    set_archived(shelf.vault(), shelf.story_id, shelf.id("a"), true);
    assert_eq!(shelf.shown(), "a1 new1 b3");
}

// Ca 10: gửi lại cùng mã lượt vẫn một Chương; Chương kế đứng sau Chương vừa tạo.
#[test]
fn a_repeated_request_keeps_one_chapter_and_the_next_one_follows() {
    let mut shelf = Shelf::new(2, "a2 b2");
    let req = LibChapterCreateReq {
        op_id: OpId::new(),
        story_id: shelf.story_id,
        context_id: None,
        volume_id: Some(shelf.volumes[0]),
    };
    let created = lib_chapter_create(shelf.vault(), req, 5).unwrap();
    assert_eq!((created.chapter_no, created.renumbered_count), (Some(1), 2));
    shelf.test.reopen();
    assert_eq!(lib_chapter_create(shelf.vault(), req, 6).unwrap(), created);
    assert_eq!(shelf.shown(), "new1 a2 b2");
    // Chương đầu còn trống thì lượt tạo nữa mở lại nó.
    assert!(shelf.create(req.volume_id).reused);

    shelf.names.insert(created.chapter_id, "f".into());
    save_chapter_content(
        shelf.vault(),
        shelf.story_id,
        created.doc_id,
        json!({"type":"doc","content":[{"type":"paragraph","attrs":{"id":"p"},"content":[{"type":"text","text":"a"}]}]}),
    );
    let next = shelf.create(req.volume_id);
    assert_eq!((next.chapter_no, next.renumbered_count), (Some(2), 2));
    assert_eq!(shelf.shown(), "f1 new1 a2 b2");
}

// Miền MHT-05: Truyện 1.000 Chương, 10 Quyển, Quyển giữa còn trống.
#[test]
fn places_a_chapter_among_1000_chapters_in_10_volumes() {
    let shelf = Shelf::new(10, "a1");
    shelf
        .vault()
        .write(DbFile::Workspace, |tx| {
            for number in 1..1_000_usize {
                let volume = number / 100;
                let volume = if volume == 4 { 5 } else { volume };
                let id = Uuid::new_v4();
                crate::foundation::n1_vault::object_registry::create_object(
                    tx,
                    id,
                    "chapter",
                    Some(shelf.story_id.0),
                    1,
                )?;
                tx.execute(
                    "INSERT INTO chapters (chapter_id, story_id, title, created_utc_ms)
                     VALUES (?1, ?2, 'Tên', 1)",
                    params![id.as_bytes(), shelf.story_id.to_bytes()],
                )?;
                tx.execute(
                    "INSERT INTO chapter_placements (context_id, chapter_id, story_id, volume_id, sort_key)
                     SELECT context_id, ?1, story_id, ?3, ?4 FROM chapter_placements
                     WHERE chapter_id = ?2",
                    params![
                        id.as_bytes(),
                        shelf.id("a").to_bytes(),
                        shelf.volumes[volume].to_bytes(),
                        format!("z{number:04}")
                    ],
                )?;
            }
            Ok(())
        })
        .unwrap();
    let created = shelf.create(Some(shelf.volumes[4]));
    assert_eq!(
        (created.chapter_no, created.renumbered_count),
        (Some(401), 600)
    );
}
