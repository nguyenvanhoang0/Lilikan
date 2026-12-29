//! Nghiệm thu P-M88, phần Ý tưởng: hai máy cùng một kho gốc, nhập gói của máy kia.
use std::path::PathBuf;

use super::super::super::{archive_idea, create_tag, link_tag, place_idea_in_volume, read_idea};
use super::super::fixture;
use super::{backup, capture_codecs, create_use_in, exchange_idea, restore_codecs};
use crate::{
    common::{
        error::AppError,
        file_ops::TempDir,
        id::{ContextId, OpId, StoryId},
    },
    foundation::{
        n1_vault::{
            archive::ArchiveOperation,
            import::{
                ImportDecision::{self, KeepLocal, TakeIncoming},
                ImportRequest, stage_import_package, vault_import, vault_import_preview,
            },
            package::PackageScope,
            storage::{DbFile, Vault},
        },
        n2_library::{
            LibStoryCreateReq, LibVolumeCreateReq, lib_story_create, lib_volume_create,
            shared_refs::add_shared_ref,
        },
    },
};
use rusqlite::params;
use serde_json::Value;
use uuid::Uuid;

/// Hai bản sao của một kho đã đóng: `here` nhận gói, `there` xuất gói.
struct Machines {
    here: Vault,
    there: Vault,
    dirs: [TempDir; 3],
}

fn copy_dir(from: &std::path::Path, to: &std::path::Path) {
    std::fs::create_dir_all(to).unwrap();
    for entry in std::fs::read_dir(from).unwrap() {
        let entry = entry.unwrap();
        let target = to.join(entry.file_name());
        if entry.file_type().unwrap().is_dir() {
            copy_dir(&entry.path(), &target);
        } else {
            std::fs::copy(entry.path(), target).unwrap();
        }
    }
}

fn split(vault: Vault, dir: TempDir) -> Machines {
    let path = dir.0.join("workspace");
    drop(vault);
    let dirs = [TempDir::new(), TempDir::new()];
    let [here, there] = [0, 1].map(|i| {
        let target = dirs[i].0.join("vault");
        copy_dir(&path, &target);
        Vault::open(target).unwrap()
    });
    let [a, b] = dirs;
    Machines {
        here,
        there,
        dirs: [dir, a, b],
    }
}

impl Machines {
    fn package(&self, story: Uuid) -> PathBuf {
        backup(&self.there, &self.dirs[2].0, PackageScope::Story(story)).unwrap()
    }

    fn import(&self, path: &std::path::Path, choices: &[(Uuid, ImportDecision)]) -> Value {
        self.try_import(path, choices).unwrap()
    }

    fn try_import(
        &self,
        path: &std::path::Path,
        choices: &[(Uuid, ImportDecision)],
    ) -> Result<Value, AppError> {
        let codecs = restore_codecs();
        let staged = stage_import_package(&self.here, path, Uuid::new_v4(), &codecs)?;
        let request = ImportRequest {
            decisions: choices.iter().copied().collect(),
            ..ImportRequest::default()
        };
        Ok(vault_import(&self.here, staged, &codecs, &request)?
            .status
            .receipt
            .unwrap())
    }

    fn pending(&self, path: &std::path::Path) -> Vec<(Uuid, bool)> {
        vault_import_preview(&self.here, path, &capture_codecs(), &restore_codecs())
            .unwrap()
            .items
            .iter()
            .map(|item| (item.id, item.take_incoming_allowed))
            .collect()
    }

    fn take(&self, story: Uuid, idea: Uuid) -> PathBuf {
        let path = self.package(story);
        assert_eq!(self.pending(&path), [(idea, true)]);
        let report = self.import(&path, &[(idea, TakeIncoming)]);
        assert_eq!(report["unresolved_items"], serde_json::json!([]));
        // Ca 18: nhập lại cùng gói thì không còn gì phải chọn.
        assert_eq!(self.pending(&path), []);
        path
    }
}

fn sql(vault: &Vault, statement: &str, values: impl rusqlite::Params) {
    vault
        .write(DbFile::Workspace, |tx| {
            assert_eq!(tx.execute(statement, values)?, 1);
            Ok(())
        })
        .unwrap();
}

fn rename(vault: &Vault, idea: Uuid, title: &str, now: i64) {
    sql(
        vault,
        "UPDATE ideas SET title = ?2, updated_utc_ms = ?3 WHERE idea_id = ?1",
        params![idea.as_bytes(), title, now],
    );
}

/// (ID, đích, trạng thái, đã gỡ) của từng lượt dùng.
fn uses(vault: &Vault, idea: Uuid) -> Vec<(Uuid, Uuid, String, bool)> {
    vault
        .read(DbFile::Workspace, |db| {
            let mut query = db.prepare(
                "SELECT use_id, target_id, use_code, detached_utc_ms IS NOT NULL
                 FROM idea_uses WHERE idea_id = ?1 ORDER BY use_id",
            )?;
            let rows = query.query_map([idea.as_bytes()], |row| {
                Ok((
                    Uuid::from_bytes(row.get(0)?),
                    Uuid::from_bytes(row.get(1)?),
                    row.get(2)?,
                    row.get(3)?,
                ))
            })?;
            Ok(rows.collect::<Result<Vec<_>, _>>()?)
        })
        .unwrap()
}

fn volume_of(vault: &Vault, idea: Uuid) -> Option<Uuid> {
    vault
        .read(DbFile::Workspace, |db| {
            use rusqlite::OptionalExtension;
            Ok(db
                .query_row(
                    "SELECT volume_id FROM idea_placements WHERE idea_id = ?1",
                    [idea.as_bytes()],
                    |row| row.get(0).map(Uuid::from_bytes),
                )
                .optional()?)
        })
        .unwrap()
}

fn tag_rows(vault: &Vault) -> Vec<(Uuid, String, Option<String>)> {
    vault
        .read(DbFile::Workspace, |db| {
            let mut query =
                db.prepare("SELECT tag_id, name, color FROM idea_tags ORDER BY name")?;
            let rows = query.query_map([], |row| {
                Ok((Uuid::from_bytes(row.get(0)?), row.get(1)?, row.get(2)?))
            })?;
            Ok(rows.collect::<Result<Vec<_>, _>>()?)
        })
        .unwrap()
}

fn main_context(vault: &Vault, story: StoryId) -> ContextId {
    vault
        .read(DbFile::Workspace, |db| {
            Ok(super::super::super::root_context(db, story.0)?.unwrap())
        })
        .unwrap()
}

fn one_idea() -> (Machines, StoryId, Uuid) {
    let (dir, vault, _, story) = fixture();
    let idea = exchange_idea(&vault, story.0, Some("Lá thư trong mái chèo"), "Nội dung");
    (split(vault, dir), story, idea)
}

// Ca 1, 2: Lấy, Giữ và chưa chọn. Mở lại kho vẫn vậy.
#[test]
fn takes_or_keeps_the_changed_idea() {
    let (m, story, idea) = one_idea();
    rename(&m.there, idea, "Lá thư của mẹ", 9);
    rename(&m.here, idea, "Lá thư cũ", 8);
    let path = m.package(story.0);
    assert_eq!(m.pending(&path), [(idea, true)]);
    let error = m.try_import(&path, &[]).unwrap_err();
    assert_eq!(error.code, "conflict.state");
    let title = |vault: &Vault| read_idea(vault, idea).unwrap().title;
    assert_eq!(title(&m.here), "Lá thư cũ");
    let kept = m.import(&path, &[(idea, KeepLocal)]);
    assert_eq!(kept["unresolved_items"], serde_json::json!([]));
    assert_eq!(title(&m.here), "Lá thư cũ");
    m.take(story.0, idea);
    let Machines { here, dirs, .. } = m;
    let place = dirs[1].0.join("vault");
    drop(here);
    assert_eq!(title(&Vault::open(place).unwrap()), "Lá thư của mẹ");
    drop(dirs);
}

// Ca 10: tên, thẻ, vòng đời, chỗ xếp theo gói. Lưu trữ vẫn của máy.
#[test]
fn replaces_every_field_but_the_archive_state() {
    let (dir, vault, _, story) = fixture();
    let idea = exchange_idea(&vault, story.0, Some("Ý"), "Nội dung");
    let volumes = [0, 1].map(|_| {
        lib_volume_create(
            &vault,
            LibVolumeCreateReq {
                op_id: OpId::new(),
                story_id: story,
            },
            4,
        )
        .unwrap()
        .volume_id
    });
    let old = create_tag(&vault, OpId::new(), story.0, "Cũ").unwrap();
    link_tag(&vault, OpId::new(), idea, old.id, true, 5).unwrap();
    let context = main_context(&vault, story);
    place_idea_in_volume(&vault, OpId::new(), idea, context, volumes[0], 5).unwrap();
    let m = split(vault, dir);
    let new = create_tag(&m.there, OpId::new(), story.0, "Mới").unwrap();
    link_tag(&m.there, OpId::new(), idea, old.id, false, 6).unwrap();
    link_tag(&m.there, OpId::new(), idea, new.id, true, 6).unwrap();
    place_idea_in_volume(&m.there, OpId::new(), idea, context, volumes[1], 6).unwrap();
    rename(&m.there, idea, "Ý mới", 9);
    sql(
        &m.there,
        "UPDATE ideas SET lifecycle_code = 'keep' WHERE idea_id = ?1",
        [idea.as_bytes()],
    );
    archive_idea(
        &m.here,
        &ArchiveOperation {
            op_id: OpId::new(),
            root_object_id: idea,
            reason: None,
            now: 7,
        },
    )
    .unwrap();
    m.take(story.0, idea);
    let (title, code, state): (String, String, String) = m
        .here
        .read(DbFile::Workspace, |db| {
            Ok(db.query_row(
                "SELECT i.title, i.lifecycle_code, o.lifecycle FROM ideas i
                 JOIN objects o ON o.object_id = i.idea_id WHERE i.idea_id = ?1",
                [idea.as_bytes()],
                |row| Ok((row.get(0)?, row.get(1)?, row.get(2)?)),
            )?)
        })
        .unwrap();
    assert_eq!(
        (title.as_str(), code.as_str(), state.as_str()),
        ("Ý mới", "keep", "archived")
    );
    assert_eq!(volume_of(&m.here, idea), Some(volumes[1].0));
    assert_eq!(tag_rows(&m.here).len(), 2);
}

// Ca 11: hai máy cùng tạo thẻ «Lá thư» với hai ID, cho ý mới và ý đã có.
#[test]
fn reuses_the_local_tag_with_the_same_name() {
    let (m, story, idea) = one_idea();
    let theirs = create_tag(&m.there, OpId::new(), story.0, "Lá thư").unwrap();
    let ours = create_tag(&m.here, OpId::new(), story.0, "Lá thư").unwrap();
    sql(
        &m.here,
        "UPDATE idea_tags SET color = '#aa0000' WHERE tag_id = ?1",
        [ours.id.as_bytes()],
    );
    let fresh = exchange_idea(&m.there, story.0, Some("Ý mới"), "Mới");
    for id in [idea, fresh] {
        link_tag(&m.there, OpId::new(), id, theirs.id, true, 9).unwrap();
    }
    m.take(story.0, idea);
    assert_eq!(
        tag_rows(&m.here),
        [(ours.id, "Lá thư".to_owned(), Some("#aa0000".to_owned()))]
    );
    for id in [idea, fresh] {
        assert_eq!(read_idea(&m.here, id).unwrap().tags[0].id, ours.id);
    }
}

// Ca 12: thẻ cùng ID, máy đã đổi tên.
#[test]
fn keeps_the_local_name_of_a_shared_tag() {
    let (dir, vault, _, story) = fixture();
    let idea = exchange_idea(&vault, story.0, Some("Ý"), "Nội dung");
    let tag = create_tag(&vault, OpId::new(), story.0, "Thư").unwrap();
    let m = split(vault, dir);
    link_tag(&m.there, OpId::new(), idea, tag.id, true, 9).unwrap();
    sql(
        &m.here,
        "UPDATE idea_tags SET name = 'Thư tay' WHERE tag_id = ?1",
        [tag.id.as_bytes()],
    );
    m.take(story.0, idea);
    assert_eq!(tag_rows(&m.here), [(tag.id, "Thư tay".to_owned(), None)]);
    assert_eq!(read_idea(&m.here, idea).unwrap().tags[0].id, tag.id);
}

// Ca 13: lượt chỉ có ở máy ở lại, lượt gói đã gỡ thì thành đã gỡ.
#[test]
fn keeps_local_uses_and_applies_detached_ones() {
    let (dir, vault, _, story) = fixture();
    let idea = exchange_idea(&vault, story.0, Some("Ý"), "Nội dung");
    let shared = create_use_in(&vault, idea, story.0, story.0, "story");
    let m = split(vault, dir);
    sql(
        &m.there,
        "UPDATE idea_uses SET detached_utc_ms = 9 WHERE use_id = ?1",
        [shared.as_bytes()],
    );
    let doc = read_doc(&m.here, idea);
    let local = create_use_in(&m.here, idea, story.0, doc, "doc");
    m.take(story.0, idea);
    let mut expected = [
        (shared, story.0, "planned".to_owned(), true),
        (local, doc, "planned".to_owned(), false),
    ];
    expected.sort();
    assert_eq!(uses(&m.here, idea), expected);
}

fn read_doc(vault: &Vault, idea: Uuid) -> Uuid {
    vault
        .read(DbFile::Workspace, |db| {
            Ok(db.query_row(
                "SELECT body_doc_id FROM ideas WHERE idea_id = ?1",
                [idea.as_bytes()],
                |row| row.get(0).map(Uuid::from_bytes),
            )?)
        })
        .unwrap()
}

// Ca 14: hai máy cùng gắn một đích với hai ID.
#[test]
fn merges_two_attached_uses_of_the_same_target() {
    let (m, story, idea) = one_idea();
    let theirs = create_use_in(&m.there, idea, story.0, story.0, "story");
    sql(
        &m.there,
        "UPDATE idea_uses SET use_code = 'used' WHERE use_id = ?1",
        [theirs.as_bytes()],
    );
    let ours = create_use_in(&m.here, idea, story.0, story.0, "story");
    m.take(story.0, idea);
    assert_eq!(
        uses(&m.here, idea),
        [(ours, story.0, "used".to_owned(), false)]
    );
}

// Ca kề 14: máy đã gỡ lượt trong gói rồi gắn lại bằng ID khác.
#[test]
fn reattached_local_use_stands_for_the_package_use() {
    let (dir, vault, _, story) = fixture();
    let idea = exchange_idea(&vault, story.0, Some("Ý"), "Nội dung");
    let first = create_use_in(&vault, idea, story.0, story.0, "story");
    let m = split(vault, dir);
    sql(
        &m.there,
        "UPDATE idea_uses SET use_code = 'used' WHERE use_id = ?1",
        [first.as_bytes()],
    );
    sql(
        &m.here,
        "UPDATE idea_uses SET detached_utc_ms = 8 WHERE use_id = ?1",
        [first.as_bytes()],
    );
    let again = create_use_in(&m.here, idea, story.0, story.0, "story");
    m.take(story.0, idea);
    let attached: Vec<_> = uses(&m.here, idea)
        .into_iter()
        .filter(|(_, _, _, detached)| !detached)
        .collect();
    assert_eq!(attached, [(again, story.0, "used".to_owned(), false)]);
}

// Ca 15: ý Thư viện dùng ở hai Truyện, gói chỉ mang một Truyện.
#[test]
fn leaves_uses_of_another_story_alone() {
    let (dir, vault, library, story) = fixture();
    let other = lib_story_create(&vault, LibStoryCreateReq { op_id: OpId::new() }, 3)
        .unwrap()
        .story_id;
    let idea = exchange_idea(&vault, library, Some("Ý chung"), "Nội dung");
    vault
        .write(DbFile::Workspace, |tx| {
            add_shared_ref(tx, story.0, idea, "idea", 3)?;
            add_shared_ref(tx, other.0, idea, "idea", 3)
        })
        .unwrap();
    create_use_in(&vault, idea, story.0, story.0, "story");
    create_use_in(&vault, idea, other.0, other.0, "story");
    let before = uses(&vault, idea);
    let m = split(vault, dir);
    assert_eq!(m.pending(&m.package(story.0)), []);
    rename(&m.there, idea, "Ý chung, bản gói", 9);
    let path = m.package(story.0);
    m.import(&path, &[(idea, KeepLocal)]);
    assert_eq!(uses(&m.here, idea), before);
    m.take(story.0, idea);
    assert_eq!(uses(&m.here, idea), before);
    assert_eq!(read_idea(&m.here, idea).unwrap().title, "Ý chung, bản gói");
}

// Ca 16: Quyển không vào máy thì ý vẫn vào, không xếp Quyển. Truyện được chọn Giữ.
// N1 vẫn nạp Quyển mới dù Truyện chọn Giữ, nên Quyển vắng mặt là Quyển máy đã xóa vĩnh viễn.
#[test]
fn drops_the_placement_into_a_volume_left_out() {
    for purged in [true, false] {
        let (dir, vault, _, story) = fixture();
        let volume = lib_volume_create(
            &vault,
            LibVolumeCreateReq {
                op_id: OpId::new(),
                story_id: story,
            },
            4,
        )
        .unwrap()
        .volume_id;
        let m = split(vault, dir);
        let idea = exchange_idea(&m.there, story.0, Some("Ý mới"), "Mới");
        let context = main_context(&m.there, story);
        place_idea_in_volume(&m.there, OpId::new(), idea, context, volume, 5).unwrap();
        for (vault, title) in [(&m.here, "Bản máy"), (&m.there, "Bản gói")] {
            sql(
                vault,
                "UPDATE stories SET title = ?2 WHERE story_id = ?1",
                params![story.0.as_bytes(), title],
            );
        }
        if purged {
            sql(
                &m.here,
                "DELETE FROM volumes WHERE volume_id = ?1",
                [volume.0.as_bytes()],
            );
            sql(
                &m.here,
                "UPDATE objects SET lifecycle = 'purged_stub' WHERE object_id = ?1",
                [volume.0.as_bytes()],
            );
        }
        let path = m.package(story.0);
        m.import(&path, &[(story.0, KeepLocal)]);
        assert_eq!(read_idea(&m.here, idea).unwrap().title, "Ý mới");
        assert_eq!(volume_of(&m.here, idea), (!purged).then_some(volume.0));
    }
}
