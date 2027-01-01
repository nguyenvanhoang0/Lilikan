//! Nghiệm thu P-A68 ca 13: tham chiếu treo lọt qua bộ đọc vẫn bị chặn ở mọi lô.
//! Hồi quy, xanh trên mã cũ. Canh việc nới phép kiểm khóa ngoại để nhập mục Lưu trữ.
use rusqlite::{Connection, Transaction};

use super::*;
use crate::foundation::n1_vault::package::{
    ModuleRecords, PackageCodec, PackageSelection, RestoreCodec,
};

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Batch {
    Core,
    Module,
}

/// Bản ghi đúng hình dạng nên bộ đọc nhận. Codec tự ghi đối tượng trỏ lượt Lưu trữ không có.
struct Dangling {
    batch: Batch,
    id: Uuid,
}

impl Dangling {
    fn write(&self, db: &Connection) -> Result<(), AppError> {
        db.execute(
            "INSERT INTO objects(object_id, kind, owner_part, lifecycle, archive_op_id,
             created_utc_ms, updated_utc_ms) VALUES (?1, 'tl_arc', 'm04_tl', 'archived', ?2, 1, 1)",
            [self.id, Uuid::new_v4()].map(Uuid::into_bytes),
        )?;
        Ok(())
    }
}

impl PackageCodec for Dangling {
    fn name(&self) -> &str {
        "test_dangling"
    }
    fn capture(&self, _: &Connection, _: &PackageSelection) -> Result<ModuleRecords, AppError> {
        Ok(ModuleRecords {
            records: vec![json!({ "kind": "test_dangling", "codec_version": 1, "id": self.id })],
            ..Default::default()
        })
    }
}

impl RestoreCodec for Dangling {
    fn name(&self) -> &str {
        PackageCodec::name(self)
    }
    fn validate(&self, _: &Value) -> Result<(), AppError> {
        Ok(())
    }
    // Phép kiểm xung đột chạy trong giao dịch của lô đầu.
    fn check_conflicts(
        &self,
        db: &Connection,
        _: &[Value],
    ) -> Result<Vec<ImportConflict>, AppError> {
        if self.batch == Batch::Core {
            self.write(db)?;
        }
        Ok(vec![])
    }
    fn load(&self, tx: &Transaction<'_>, _: &[Value]) -> Result<(), AppError> {
        if self.batch == Batch::Module {
            self.write(tx)?;
        }
        Ok(())
    }
    fn verify(&self, _: &Connection, _: &[Value]) -> Result<(), AppError> {
        Ok(())
    }
}

fn business(target: &Fixture) -> Vec<i64> {
    ["objects", "archive_ops", "archive_op_items", "stories"]
        .map(|table| {
            target
                .vault()
                .read(DbFile::Workspace, |db| {
                    Ok(db.query_row(&format!("SELECT count(*) FROM {table}"), [], |r| r.get(0))?)
                })
                .unwrap()
        })
        .into()
}

#[test]
fn dangling_archive_reference_is_rejected_in_every_batch() {
    let source = Fixture::new();
    let story = lib_story_create(source.vault(), LibStoryCreateReq { op_id: OpId::new() }, 1)
        .unwrap()
        .story_id
        .0;
    for batch in [Batch::Core, Batch::Module] {
        let codec = Dangling {
            batch,
            id: Uuid::new_v4(),
        };
        let mut writers = CodecRegistry::default();
        writers.register(&codec).unwrap();
        let path = resume::capture(&source, story, &writers);
        let mut readers = RestoreCodecRegistry::default();
        readers.register(&codec).unwrap();

        // Kho đã có Truyện: lô đầu chỉ dùng lại, nên số hàng không được đổi ở cả hai lô.
        let target = Fixture::new();
        target.initialize_vault_id();
        let plain = resume::capture(&source, story, &CodecRegistry::default());
        let none = RestoreCodecRegistry::default();
        let staged = stage_import_package(target.vault(), &plain, Uuid::new_v4(), &none).unwrap();
        vault_import(target.vault(), staged, &none, &ImportRequest::default()).unwrap();
        let before = business(&target);

        let staged = stage_import_package(target.vault(), &path, Uuid::new_v4(), &readers).unwrap();
        let error =
            vault_import(target.vault(), staged, &readers, &ImportRequest::default()).unwrap_err();
        assert_eq!(error.code, "io.unreadable", "{batch:?}: {error:?}");
        assert!(
            format!("{error:?}").contains("from objects to archive_ops"),
            "{batch:?}: {error:?}"
        );
        assert_eq!(business(&target), before, "{batch:?}");
    }
}
