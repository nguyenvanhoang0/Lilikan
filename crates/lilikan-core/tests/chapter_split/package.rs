//! Ca 15: sao lưu rồi phục hồi, và nhập gói sang kho khác, sau khi chia.
use super::{fixture::*, undo::full_book};
use lilikan_core::{
    foundation::n1_vault::{
        import::{ImportRequest, stage_import_package, vault_import},
        package::{
            CaptureRequest, CodecRegistry, HistoryPolicy, PackageScope, RestoreCodecRegistry,
            capture_package,
        },
        rebuild::{
            RestoreIdentity, RestoreRegistration, RestoreRegistry, RestoreVaultRequest,
            VerifiedWorkspace, vault_backup_restore,
        },
    },
    modules::{m01_idea::IdeaPackageCodec, m02_wiki::WikiPackageCodec, m04_tl::TimelineCodec},
};
use std::{fs, path::PathBuf};

struct Destination(PathBuf, Uuid);

impl RestoreRegistry for Destination {
    fn lookup(&self, _: &RestoreIdentity) -> Result<Option<RestoreRegistration>, AppError> {
        Ok(None)
    }
    fn reserve(&self, identity: &RestoreIdentity) -> Result<RestoreRegistration, AppError> {
        let id = identity.source_vault_id.unwrap_or(self.1);
        Ok(RestoreRegistration::Reserved(id))
    }
    fn publish(&self, workspace: VerifiedWorkspace<'_>) -> Result<(), AppError> {
        Ok(fs::rename(workspace.directory(), &self.0)?)
    }
}

fn readers() -> RestoreCodecRegistry<'static> {
    let mut codecs = RestoreCodecRegistry::default();
    codecs.register(&IdeaPackageCodec).unwrap();
    codecs.register(&WikiPackageCodec).unwrap();
    codecs.register(&TimelineCodec).unwrap();
    codecs
}

fn capture(book: &Book, scope: PackageScope) -> PathBuf {
    let mut codecs = CodecRegistry::default();
    codecs.register(&IdeaPackageCodec).unwrap();
    codecs.register(&WikiPackageCodec).unwrap();
    codecs.register(&TimelineCodec).unwrap();
    capture_package(
        &book.vault,
        &CaptureRequest {
            destination: book.workspace_root(),
            job_id: Uuid::new_v4(),
            scope,
            history: HistoryPolicy::Full,
            policy_version: 1,
            config_version: 1,
        },
        &codecs,
        || false,
    )
    .unwrap()
    .directory
}

/// Chữ và số neo đang dùng của từng Chương theo thứ tự kể, cùng nhãn của mốc trước lúc chia.
fn shape(vault: &Vault) -> Vec<(String, i64, i64, i64)> {
    vault
        .read(DbFile::Workspace, |db| {
            let rows = db
                .prepare(
                    "SELECT c.chapter_id, d.doc_id, p.context_id, h.working_revision_id,
                            (SELECT count(*) FROM wiki_text_links l JOIN text_anchors a USING (anchor_id)
                             JOIN anchor_revisions b ON b.anchor_id = a.anchor_id
                                  AND b.binding_no = a.current_binding_no
                             WHERE a.doc_id = d.doc_id AND b.attachment_code <> 'lost'),
                            (SELECT count(*) FROM tl_scene_parts s
                             JOIN text_anchors a ON a.anchor_id = s.prose_anchor_id
                             WHERE a.doc_id = d.doc_id),
                            (SELECT count(*) FROM doc_pins n JOIN doc_revisions r USING (revision_id)
                             JOIN chapters after ON after.chapter_id = n.reason_ref
                             WHERE r.doc_id = d.doc_id AND n.reason_code = 'before_split')
                     FROM chapter_placements p JOIN chapters c USING (chapter_id)
                     JOIN chapter_docs d USING (context_id, chapter_id)
                     JOIN doc_heads h USING (context_id, doc_id) ORDER BY p.sort_key",
                )?
                .query_map([], |row| {
                    Ok((
                        ContextId::from_bytes(row.get(2)?),
                        DocId::from_bytes(row.get(1)?),
                        Uuid::from_bytes(row.get(3)?),
                        (row.get(4)?, row.get(5)?, row.get(6)?),
                    ))
                })?
                .collect::<Result<Vec<_>, _>>()?;
            rows.into_iter()
                .map(|(context, doc, revision, (links, scenes, labels))| {
                    let content = lilikan_core::foundation::n4_versions::revision_content(
                        db, context, doc, revision,
                    )?;
                    Ok((text_of(&content), links, scenes, labels))
                })
                .collect()
        })
        .unwrap()
}

#[test]
fn both_halves_survive_backup_and_import() {
    let book = full_book();
    book.scene(((5, 0), (7, 32)));
    book.split(6, 7);
    let expected = shape(&book.vault);
    assert_eq!(expected.len(), 4);
    assert_eq!(expected[1].1 + expected[2].1, 40);
    assert_eq!((expected[1].3, expected[2].3), (1, 0));

    let root = book.workspace_root();
    let folder = root.join("restored");
    fs::create_dir(&folder).unwrap();
    vault_backup_restore(
        &RestoreVaultRequest {
            job_id: Uuid::new_v4(),
            package_directory: &capture(&book, PackageScope::Library),
            vault_folder: &folder,
            staging_root: &root.join("staging"),
        },
        &readers(),
        &Destination(root.join("second"), Uuid::new_v4()),
    )
    .unwrap();
    let restored = Vault::open(root.join("second")).unwrap();
    assert_eq!(shape(&restored), expected);

    let other = Book::new();
    other.tx(|tx| {
        // Kho nhận chỉ cần Thư viện: bỏ Truyện mẫu khỏi phép so bằng cách đọc riêng Truyện nhập.
        tx.execute("UPDATE stories SET title = 'Khác'", [])?;
        Ok(())
    });
    let before = shape(&other.vault).len();
    let package = capture(&book, PackageScope::Story(book.story.0));
    let staged = stage_import_package(&other.vault, &package, Uuid::new_v4(), &readers()).unwrap();
    let request = ImportRequest {
        decisions: Default::default(),
        allow_partial: false,
    };
    vault_import(&other.vault, staged, &readers(), &request).unwrap();
    other.assert_intact();
    let imported = shape(&other.vault);
    assert_eq!(imported.len(), before + 4);
    for chapter in expected {
        assert!(imported.contains(&chapter), "{chapter:?}");
    }
}
