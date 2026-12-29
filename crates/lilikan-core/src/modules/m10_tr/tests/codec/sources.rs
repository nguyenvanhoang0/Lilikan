//! Chụp và phục hồi gói ngữ cảnh có nguồn thuộc mô-đun khác.
use super::*;
use crate::foundation::n1_vault::{
    object_registry::create_object,
    package::{ModuleRecords, PackageCodec, PackageSelection, RestoreCodec},
};
use rusqlite::{Connection, Transaction};

/// Đứng thay codec của mô-đun chủ. N1 đòi mỗi đối tượng trong gói có bản ghi, còn M10
/// không được gọi mô-đun khác. Khi nạp chỉ tạo dòng sổ đối tượng, như codec thật.
struct Owner(&'static str);

impl PackageCodec for Owner {
    fn name(&self) -> &str {
        self.0
    }
    fn capture(
        &self,
        db: &Connection,
        selection: &PackageSelection,
    ) -> Result<ModuleRecords, AppError> {
        let mut query =
            db.prepare("SELECT object_id, kind, owner_scope_id FROM objects WHERE owner_part=?1")?;
        let rows = query.query_map([self.0], |r| {
            Ok((
                Uuid::from_bytes(r.get(0)?),
                r.get::<_, String>(1)?,
                Uuid::from_bytes(r.get(2)?),
            ))
        })?;
        let mut out = ModuleRecords::default();
        for row in rows {
            let (id, kind, scope) = row?;
            if selection.contains_object(id) {
                out.records.push(json!({
                    "id": id, "kind": kind, "codec_version": 1, "owner_scope_id": scope
                }));
            }
        }
        Ok(out)
    }
}

impl RestoreCodec for Owner {
    fn name(&self) -> &str {
        self.0
    }
    fn validate(&self, _: &Value) -> Result<(), AppError> {
        Ok(())
    }
    fn load(&self, tx: &Transaction<'_>, records: &[Value]) -> Result<(), AppError> {
        let id = |value: &Value| serde_json::from_value::<Uuid>(value.clone()).unwrap();
        for record in records {
            let kind = record["kind"].as_str().unwrap();
            let scope = id(&record["owner_scope_id"]);
            create_object(tx, id(&record["id"]), kind, Some(scope), 1)?;
        }
        Ok(())
    }
    fn verify(&self, _: &Connection, _: &[Value]) -> Result<(), AppError> {
        Ok(())
    }
}

/// Phục hồi Truyện có gói ngữ cảnh lấy nguồn từ Wiki và Timeline.
pub(in super::super) fn restore_story(f: &Fixture, root: &Path) -> Vault {
    let owners = [Owner("m02_wiki"), Owner("m04_tl")];
    let mut writers = CodecRegistry::default();
    let mut readers = RestoreCodecRegistry::default();
    writers.register(&TrPackageCodec).unwrap();
    readers.register(&TrPackageCodec).unwrap();
    for owner in &owners {
        writers.register(owner).unwrap();
        readers.register(owner).unwrap();
    }
    let package = root.join("package");
    fs::create_dir_all(&package).unwrap();
    let scope = PackageScope::Story(f.story_id.0);
    let path = capture_without_m10(&f.vault, &package, scope, &writers).unwrap();
    restore_with(&path, root, &readers)
}
