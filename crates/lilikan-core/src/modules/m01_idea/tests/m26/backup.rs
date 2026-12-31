use super::*;
use crate::{
    common::clock::SystemClock,
    foundation::n1_vault::{
        backup::{Backup, BackupPolicy, BackupRequest},
        object_registry::create_object,
        package::{
            CodecRegistry, ModuleRecords, PackageCodec, PackageScope, PackageSelection,
            RestoreCodec, RestoreCodecRegistry,
        },
        rebuild::{
            RestoreIdentity, RestoreRegistration, RestoreRegistry, RestoreVaultRequest,
            VerifiedWorkspace, vault_backup_restore,
        },
    },
};
use serde_json::Value;
use std::path::PathBuf;

// Chỉ mang vòng đời và Doc của ý trong kho thử. P-M32 kiểm codec thật.
struct Wire(Vec<Uuid>, Uuid);
impl PackageCodec for Wire {
    fn name(&self) -> &str {
        "m01_idea"
    }
    fn capture(&self, c: &Connection, _: &PackageSelection) -> Result<ModuleRecords, AppError> {
        let mut data = ModuleRecords::default();
        for id in &self.0 {
            let (code, doc) = c.query_row(
                "SELECT lifecycle_code, body_doc_id FROM ideas WHERE idea_id=?1",
                [id.as_bytes()],
                |r| Ok((r.get::<_, String>(0)?, Uuid::from_bytes(r.get(1)?))),
            )?;
            data.records.push(json!({
                "kind": "idea", "codec_version": 1, "id": id, "owner_scope_id": self.1,
                "doc_id": doc, "lifecycle_code": code
            }));
            data.document_ids.insert(doc);
        }
        Ok(data)
    }
}
impl RestoreCodec for Wire {
    fn name(&self) -> &str {
        "m01_idea"
    }
    fn validate(&self, _: &Value) -> Result<(), AppError> {
        Ok(())
    }
    fn load(&self, tx: &Transaction<'_>, rows: &[Value]) -> Result<(), AppError> {
        for row in rows {
            let id: Uuid = serde_json::from_value(row["id"].clone()).unwrap();
            let doc: Uuid = serde_json::from_value(row["doc_id"].clone()).unwrap();
            create_object(tx, id, "idea", Some(self.1), NOW)?;
            tx.execute(
                "INSERT INTO ideas(idea_id, title, body_doc_id, lifecycle_code, created_utc_ms,
                    updated_utc_ms) VALUES(?1,'A', ?2, ?3,100,100)",
                params![
                    id.as_bytes(),
                    doc.as_bytes(),
                    row["lifecycle_code"].as_str()
                ],
            )?;
        }
        Ok(())
    }
    fn verify(&self, _: &Connection, _: &[Value]) -> Result<(), AppError> {
        Ok(())
    }
}
struct Registry(PathBuf);
impl RestoreRegistry for Registry {
    fn lookup(&self, _: &RestoreIdentity) -> Result<Option<RestoreRegistration>, AppError> {
        Ok(None)
    }
    fn reserve(&self, i: &RestoreIdentity) -> Result<RestoreRegistration, AppError> {
        Ok(RestoreRegistration::Reserved(
            i.source_vault_id.unwrap_or_else(Uuid::new_v4),
        ))
    }
    fn publish(&self, w: VerifiedWorkspace<'_>) -> Result<(), AppError> {
        std::fs::rename(w.directory(), &self.0)?;
        Ok(())
    }
}

#[test]
fn local_only() {
    // Nghiệm thu P-M26 ca 9.
    let (d, v, s, i) = setup(2);
    let r = start(&v, s);
    rate(&v, r, i[0], "keep");
    let codec = Wire(i.clone(), s);
    let mut writers = CodecRegistry::default();
    writers.register(&codec).unwrap();
    let mut readers = RestoreCodecRegistry::default();
    readers.register(&codec).unwrap();
    let generation = Backup::new(&v, &SystemClock::default())
        .run(
            Uuid::new_v4(),
            &BackupRequest {
                destination: &d.0.join("package"),
                scope: PackageScope::Story(s),
                policy: BackupPolicy::Manual,
                policy_version: 1,
                config_version: 1,
                tz_offset_min: 0,
                shared_dependencies: None,
                journal_last_write: None,
            },
            &writers,
            &AtomicBool::new(false),
        )
        .unwrap();
    drop(v);
    let original = open(&d);
    let dest = d.0.join("dest");
    std::fs::create_dir(&dest).unwrap();
    let registry = Registry(d.0.join("restored"));
    vault_backup_restore(
        &RestoreVaultRequest {
            job_id: Uuid::new_v4(),
            package_directory: &generation.package_directory(),
            vault_folder: &dest,
            staging_root: &d.0.join("stage"),
        },
        &readers,
        &registry,
    )
    .unwrap();
    let restored = Vault::open(&registry.0).unwrap();
    assert_eq!(read_idea(&restored, i[0]).unwrap().lifecycle_code, "keep");
    assert!(open_review(&restored, s).unwrap().is_none());
    assert_eq!(position(&original, s), 1);
    assert_eq!(card(&original, r), Some(i[1]));
    assert_eq!(steps(&restored), 0);
}
