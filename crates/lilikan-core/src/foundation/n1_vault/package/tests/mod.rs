use std::{
    fs,
    path::{Path, PathBuf},
};

use serde_json::{Value, json};
use sha2::{Digest, Sha256};
use uuid::Uuid;

use crate::{
    common::error::AppError,
    foundation::n1_vault::storage::{DbFile, Vault},
};
use fixture::{DRAFT, Fixture, STORY};

mod fixture;

use super::{
    CaptureRequest, CodecRegistry, HistoryPolicy, ModuleRecords, Observer as Observe, PackageCodec,
    PackageFileKind, PackageScope as Scope, PackageSelection, Phase, batches::write_batches,
    holds::active_holds, manifest::limits, with_content_cleanup, with_unheld_asset,
};

struct Capture<'a> {
    fixture: &'a Fixture,
    scope: Scope,
    job: Uuid,
    wiki: bool,
}

impl<'a> Capture<'a> {
    fn new(fixture: &'a Fixture, scope: Scope) -> Self {
        Self {
            fixture,
            scope,
            job: Uuid::new_v4(),
            wiki: false,
        }
    }

    fn stage(&self) -> PathBuf {
        self.fixture.destination.join(format!(".tmp-{}", self.job))
    }
}

#[derive(Debug)]
struct Opened {
    records: Vec<Value>,
    unsupported: Vec<String>,
}

fn capture(req: &Capture<'_>, observe: &mut Observe<'_>) -> Result<PathBuf, AppError> {
    let mut codecs = CodecRegistry::default();
    if req.wiki {
        codecs.register(&Wiki)?;
    }
    let result = super::capture(
        &req.fixture.vault,
        &CaptureRequest {
            job_id: req.job,
            destination: &req.fixture.destination,
            config_version: 1,
            policy_version: 1,
            scope: req.scope,
            history: HistoryPolicy::Full,
        },
        &codecs,
        observe,
    )?;
    Ok(result.directory)
}

fn open_package(path: &Path) -> Result<Opened, AppError> {
    let verified = super::open_package(path, &CodecRegistry::default())?;
    Ok(Opened {
        records: verified.records,
        unsupported: verified.unsupported_codecs,
    })
}

fn asset_held(vault: &Vault, hash: &str) -> bool {
    with_unheld_asset(vault, hash, || Ok(())).unwrap().is_none()
}

fn write_batch_fixture(directory: &Path, rows: Vec<Value>) -> Vec<usize> {
    let files = write_batches(
        directory,
        "records/core",
        None,
        PackageFileKind::Records,
        rows.into_iter().map(Ok),
        limits().unwrap(),
        (super::StagingIo(None), &mut |_| Ok(())),
    )
    .unwrap();
    files
        .into_iter()
        .map(|file| {
            let bytes = fs::read(directory.join(file.path)).unwrap();
            assert_eq!(bytes.len() as u64, file.bytes);
            assert_eq!(format!("{:x}", Sha256::digest(&bytes)), file.sha256);
            std::str::from_utf8(&bytes).unwrap().lines().count()
        })
        .collect()
}

struct Wiki;

impl PackageCodec for Wiki {
    fn name(&self) -> &str {
        "wiki"
    }

    fn capture(
        &self,
        conn: &rusqlite::Connection,
        selection: &PackageSelection,
    ) -> Result<ModuleRecords, AppError> {
        let mut statement = conn.prepare(
            "SELECT profile_id,owner_scope_id,title FROM wiki_profiles JOIN objects ON object_id=profile_id
             ORDER BY profile_id",
        )?;
        let mut records = Vec::new();
        for row in statement.query_map([], |row| {
            Ok((
                Uuid::from_bytes(row.get(0)?),
                Uuid::from_bytes(row.get(1)?),
                row.get::<_, String>(2)?,
            ))
        })? {
            let (id, scope, title) = row?;
            if selection.contains_scope(scope) || selection.contains_object(id) {
                records.push(json!({"kind":"wiki_profile","codec_version":1,"id":id,"owner_scope_id":scope,"title":title}));
            }
        }
        Ok(ModuleRecords {
            records,
            ..ModuleRecords::default()
        })
    }
}

fn load_manifest(path: &Path) -> Value {
    serde_json::from_slice(&fs::read(path.join("manifest.json")).unwrap()).unwrap()
}

fn files(path: &Path) -> Vec<String> {
    fn collect(base: &Path, directory: &Path, entries: &mut Vec<String>) {
        for entry in fs::read_dir(directory).unwrap() {
            let entry = entry.unwrap();
            let path = entry.path();
            if path.is_dir() {
                collect(base, &path, entries);
            } else {
                entries.push(
                    path.strip_prefix(base)
                        .unwrap()
                        .to_str()
                        .unwrap()
                        .replace('\\', "/"),
                );
            }
        }
    }
    let mut entries = Vec::new();
    collect(path, path, &mut entries);
    entries.sort();
    entries
}

fn generations(fixture: &Fixture) -> Vec<String> {
    fs::read_dir(&fixture.destination)
        .unwrap()
        .map(|entry| entry.unwrap().file_name().into_string().unwrap())
        .filter(|name| !name.starts_with(".tmp-"))
        .collect()
}

fn success(path: &Path, fixture: &Fixture) {
    let manifest = load_manifest(path);
    assert_eq!(manifest["snapshot_commit_seq"], 41);
    let assets: Vec<_> = manifest["files"]
        .as_array()
        .unwrap()
        .iter()
        .filter(|entry| entry["kind"] == "asset")
        .collect();
    assert_eq!(assets.len(), 3);
    for asset in assets {
        let hash = asset["sha256"].as_str().unwrap();
        assert!(fixture.hashes.iter().any(|expected| expected == hash));
        let bytes = fs::read(path.join(asset["path"].as_str().unwrap())).unwrap();
        assert_eq!(format!("{:x}", Sha256::digest(&bytes)), hash);
        assert_eq!(asset["bytes"], bytes.len());
    }
    assert_eq!(active_holds(&fixture.vault), 0);
    assert_eq!(generations(fixture), ["40"]);
}

mod asset_metadata_cases;
mod capture_cases;
mod format_cases;
mod scope_cases;

mod review {
    mod a54;
    use rusqlite::{OptionalExtension, params};

    use super::*;
    use crate::{
        common::id::OpId,
        foundation::{
            n1_vault::{
                archive::{ArchiveOperation, restore},
                assets::AssetInput,
                object_registry::create_object,
                opening::{VaultOpenReq, vault_open_with_clock},
                package::capture_package,
            },
            n2_library::{
                LibChapterCreateReq, LibChapterCreateRes, LibStoryCreateReq, LibStoryGetReq,
                LibVolumeCreateReq, LibVolumeDeleteReq, VolumeDeleteMode, lib_chapter_create,
                lib_story_create, lib_story_get, lib_volume_create, lib_volume_delete,
            },
            n3_editor::{DocTarget, EdDocOpenReq, EdDocSaveReq, Editor, SaveKind},
            n4_versions::prune_history,
        },
    };

    fn open_request(fixture: &Fixture, name: &str, folder: Option<&Path>) -> VaultOpenReq {
        VaultOpenReq {
            op_id: OpId::new(),
            workspace_directory: fixture.root.join(name).to_str().unwrap().to_owned(),
            vault_folder: folder.map(|path| path.to_str().unwrap().to_owned()),
        }
    }

    fn open_vault(fixture: &Fixture, name: &str) -> (Vault, Uuid) {
        let folder = fixture.root.join(format!("{name}-files"));
        fs::create_dir(&folder).unwrap();
        let (vault, opened) = vault_open_with_clock(
            open_request(fixture, name, Some(&folder)),
            fixture.clock.clone(),
        )
        .unwrap();
        (vault, opened.vault_id.unwrap())
    }

    fn story_with_chapter(vault: &Vault) -> (LibChapterCreateRes, LibVolumeDeleteReq, DocTarget) {
        let story_id = lib_story_create(vault, LibStoryCreateReq { op_id: OpId::new() }, 1)
            .unwrap()
            .story_id;
        let volume_id = lib_volume_create(
            vault,
            LibVolumeCreateReq {
                op_id: OpId::new(),
                story_id,
            },
            2,
        )
        .unwrap()
        .volume_id;
        let chapter = lib_chapter_create(
            vault,
            LibChapterCreateReq {
                op_id: OpId::new(),
                story_id,
                context_id: None,
                volume_id: Some(volume_id),
            },
            3,
        )
        .unwrap();
        let context_id = lib_story_get(vault, LibStoryGetReq { story_id })
            .unwrap()
            .context_id;
        let target = DocTarget {
            doc_id: chapter.doc_id,
            context_id,
        };
        let archive = LibVolumeDeleteReq {
            op_id: OpId::new(),
            story_id,
            volume_id,
            context_id: Some(context_id),
            mode: Some(VolumeDeleteMode::Archive),
            hide_turns: None,
        };
        (chapter, archive, target)
    }

    fn request(fixture: &Fixture, scope: Scope) -> CaptureRequest<'_> {
        CaptureRequest {
            destination: &fixture.destination,
            job_id: Uuid::new_v4(),
            scope,
            history: HistoryPolicy::Full,
            config_version: 1,
            policy_version: 1,
        }
    }

    fn save(
        editor: &Editor,
        target: DocTarget,
        edit_token: Uuid,
        head: Uuid,
        text: &str,
        save_kind: SaveKind,
    ) -> Uuid {
        editor
            .ed_doc_save(EdDocSaveReq {
                op_id: OpId::new(),
                target,
                edit_token,
                expected_rev: head,
                save_kind,
                pane_id: "review".to_owned(),
                content: json!({"type":"doc","content":[{"type":"paragraph","attrs":{"id":"review"},
                "content":[{"type":"text","text":text}]}]}),
            })
            .unwrap()
            .revision_id
    }

    fn autosaves(vault: &Vault, target: DocTarget) -> (Uuid, Uuid) {
        let editor = Editor::new(vault.clone());
        let edit_token = editor.acquire_edit_rights(target, "review").unwrap();
        let initial = editor
            .ed_doc_open(EdDocOpenReq {
                continue_writing: false,
                target,
                pane_id: "review".to_owned(),
                is_main_pane: true,
                workspace_key: None,
            })
            .unwrap()
            .revision_id;
        let first = save(
            &editor,
            target,
            edit_token,
            initial,
            "Lần 1",
            SaveKind::Auto,
        );
        let second = save(&editor, target, edit_token, first, "Lần 2", SaveKind::Auto);
        assert_ne!(first, second);
        (first, second)
    }

    // Nghiệm thu P-A15 B1: giữ danh tính kho độc lập với ID gói.
    #[test]
    fn review_full_library_keeps_vault_identity() {
        let fixture = Fixture::new();
        let (source, vault_id) = open_vault(&fixture, "source");
        story_with_chapter(&source);
        let (other, other_id) = open_vault(&fixture, "other");
        assert_ne!(vault_id, other_id);
        let package = capture_package(
            &source,
            &request(&fixture, Scope::Library),
            &CodecRegistry::default(),
            || false,
        )
        .unwrap();
        let manifest = load_manifest(&package.directory);
        assert_eq!(manifest["vault_id"], vault_id.to_string());
        assert_ne!(manifest["package_id"], manifest["vault_id"]);
        let restored = super::super::open_package(&package.directory, &CodecRegistry::default())
            .unwrap()
            .manifest
            .vault_id
            .unwrap();
        other
            .write(DbFile::Workspace, |tx| {
                tx.execute(
                    "UPDATE vault_info SET vault_id=?1 WHERE singleton=1",
                    [restored.as_bytes()],
                )?;
                Ok(())
            })
            .unwrap();
        assert_eq!(
            other
                .read(DbFile::Workspace, |conn| {
                    Ok(conn.query_row(
                        "SELECT vault_id FROM vault_info WHERE singleton=1",
                        [],
                        |row| row.get(0).map(Uuid::from_bytes),
                    )?)
                })
                .unwrap(),
            vault_id
        );
        drop(other);
    }

    // Nghiệm thu P-A15 B2: Lưu trữ Quyển giữ nguyên cả nhóm thao tác.
    #[test]
    fn review_exports_archive_operation_and_group() {
        let fixture = Fixture::new();
        let (vault, _) = open_vault(&fixture, "archive-source");
        let (chapter, archive, _) = story_with_chapter(&vault);
        let read = || {
            let output = capture_package(
                &vault,
                &request(&fixture, Scope::Library),
                &CodecRegistry::default(),
                || false,
            )
            .unwrap();
            super::super::open_package(&output.directory, &CodecRegistry::default())
                .unwrap()
                .records
        };
        let before = read();
        assert!(lib_volume_delete(&vault, archive, 4).unwrap().archived);
        assert_eq!(
            vault
                .read_object(archive.volume_id.0)
                .unwrap()
                .unwrap()
                .archive_op_id,
            Some(archive.op_id.0)
        );
        let after = read();
        assert_ne!(after, before, "Archival data must survive in the package");
        for id in [archive.volume_id.0, chapter.chapter_id.0] {
            assert!(after.iter().any(|row| row["kind"] == "object"
                && row["object_id"] == id.to_string()
                && row["lifecycle"] == "archived"
                && row["archive_op_id"] == archive.op_id.0.to_string()));
        }
        assert!(after.iter().any(|row| row["kind"] == "archive_op"
            && row["op_id"] == archive.op_id.0.to_string()
            && row["root_object_id"] == archive.volume_id.0.to_string()));
        assert!(after.iter().any(|row| row["kind"] == "archive_op_item"
            && row["object_id"] == chapter.chapter_id.0.to_string()
            && row["item_role"] == "child"));
        let restored = restore_projected_group(&fixture, &after, archive);
        assert_eq!(restored.first(), Some(&archive.volume_id.0));
        assert!(restored.contains(&chapter.chapter_id.0));
    }

    #[test]
    fn story_package_preserves_its_archive_group_until_restored() {
        let fixture = Fixture::new();
        let (vault, _) = open_vault(&fixture, "story-archive-source");
        let (chapter, archive, _) = story_with_chapter(&vault);
        let (_, other_archive, _) = story_with_chapter(&vault);
        assert!(
            lib_volume_delete(&vault, other_archive, 4)
                .unwrap()
                .archived
        );

        let read = || {
            let codecs = CodecRegistry::default();
            let request = request(&fixture, Scope::Story(archive.story_id.0));
            let output = capture_package(&vault, &request, &codecs, || false).unwrap();
            super::super::open_package(&output.directory, &codecs)
                .unwrap()
                .records
        };
        let active_volumes = || {
            lib_story_get(
                &vault,
                LibStoryGetReq {
                    story_id: archive.story_id,
                },
            )
            .unwrap()
            .volumes
            .len()
        };
        let archive_rows = |records: &[Value]| {
            records
                .iter()
                .filter(|row| {
                    matches!(
                        row["kind"].as_str(),
                        Some("object" | "archive_op" | "archive_op_item")
                    )
                })
                .count()
        };
        let before = read();
        let volume_id = archive.volume_id.0.to_string();
        let chapter_id = chapter.chapter_id.0.to_string();
        let op_id = archive.op_id.0.to_string();
        assert_eq!(active_volumes(), 1);
        assert_eq!(archive_rows(&before), 0);
        assert!(
            before
                .iter()
                .any(|row| row["kind"] == "volume" && row["id"] == volume_id)
        );
        assert!(
            before
                .iter()
                .any(|row| row["kind"] == "chapter" && row["id"] == chapter_id)
        );

        assert!(lib_volume_delete(&vault, archive, 5).unwrap().archived);
        assert_eq!(active_volumes(), 0);
        let archived = read();
        assert_eq!(
            archive_rows(&archived),
            5,
            "Expected exactly the selected story's archive group"
        );
        assert!(archived.iter().any(|row| row["kind"] == "archive_op"
            && row["op_id"] == op_id
            && row["root_object_id"] == volume_id));
        for (id, role) in [(&volume_id, "root"), (&chapter_id, "child")] {
            assert!(archived.iter().any(|row| row["kind"] == "object"
                && row["object_id"].as_str() == Some(id.as_str())
                && row["lifecycle"] == "archived"
                && row["archive_op_id"] == op_id));
            assert!(archived.iter().any(|row| row["kind"] == "archive_op_item"
                && row["object_id"].as_str() == Some(id.as_str())
                && row["op_id"] == op_id
                && row["item_role"] == role));
        }

        vault
            .write(DbFile::Workspace, |tx| {
                restore(
                    tx,
                    &ArchiveOperation {
                        op_id: OpId::new(),
                        root_object_id: archive.volume_id.0,
                        reason: None,
                        now: 6,
                    },
                    |_, _| Ok(()),
                )
            })
            .unwrap();
        assert_eq!(active_volumes(), 1);
        assert_eq!(read(), before);
    }

    fn parse_id(row: &Value, field: &str) -> [u8; 16] {
        *Uuid::parse_str(row[field].as_str().unwrap())
            .unwrap()
            .as_bytes()
    }

    fn optional_id(row: &Value, field: &str) -> Option<[u8; 16]> {
        row[field].as_str().map(|_| parse_id(row, field))
    }

    fn restore_projected_group(
        fixture: &Fixture,
        records: &[Value],
        archive: LibVolumeDeleteReq,
    ) -> Vec<Uuid> {
        // A17 nạp dữ liệu vào SQLite trống trước lần mở kho thông thường.
        let target =
            Vault::open_with_clock(fixture.root.join("archive-target"), fixture.clock.clone())
                .unwrap();
        target.write(DbFile::Workspace, |tx| {
            // Nạp phần lược đồ cần cho ca khôi phục nhóm, qua FK thật của SQLite.
            for row in records.iter().filter(|row| row["kind"] == "scope") {
                let id = parse_id(row, "scope_id");
                let kind = row["scope_kind"].as_str().unwrap();
                let created = row["created_utc_ms"].as_i64().unwrap();
                tx.execute(
                    "INSERT INTO objects (object_id, kind, owner_part, created_utc_ms, updated_utc_ms)
                     VALUES (?1,?2,'n2',?3,?3)",
                    params![id,kind,created],
                )?;
                tx.execute("INSERT INTO scopes VALUES (?1,?2,?3)", params![id,kind,created])?;
            }
            for row in records.iter().filter(|row| row["kind"] == "object") {
                tx.execute(
                    "INSERT INTO objects (object_id,kind,owner_part,owner_scope_id,lifecycle,archive_op_id,
                                          presence,created_utc_ms,updated_utc_ms)
                     VALUES (?1,?2,?3,?4,?5,?6,?7,?8,?9)",
                    params![parse_id(row,"object_id"), row["object_kind"].as_str(), row["owner_part"].as_str(),
                            optional_id(row,"owner_scope_id"), row["lifecycle"].as_str(),
                            optional_id(row,"archive_op_id"), row["presence"].as_str(),
                            row["created_utc_ms"].as_i64(), row["updated_utc_ms"].as_i64()],
                )?;
            }
            for row in records.iter().filter(|row| row["kind"] == "archive_op") {
                tx.execute(
                    "INSERT INTO archive_ops VALUES (?1,?2,?3,?4,?5,?6,?7)",
                    params![parse_id(row,"op_id"), row["op_kind"].as_str(), parse_id(row,"root_object_id"),
                            optional_id(row,"undo_of_op_id"), row["reason"].as_str(),
                            row["requested_utc_ms"].as_i64(), row["done_utc_ms"].as_i64()],
                )?;
            }
            for row in records.iter().filter(|row| row["kind"] == "archive_op_item") {
                tx.execute(
                    "INSERT INTO archive_op_items VALUES (?1,?2,?3,?4)",
                    params![parse_id(row,"op_id"), parse_id(row,"object_id"),
                            row["item_role"].as_str(), row["prev_lifecycle"].as_str()],
                )?;
            }
            Ok(())
        }).unwrap();
        let mut restored = Vec::new();
        target
            .write(DbFile::Workspace, |tx| {
                restore(
                    tx,
                    &ArchiveOperation {
                        op_id: OpId::new(),
                        root_object_id: archive.volume_id.0,
                        reason: None,
                        now: 5,
                    },
                    |_, objects| {
                        restored.extend(objects.iter().map(|object| object.object_id));
                        Ok(())
                    },
                )
            })
            .unwrap();
        for &id in &restored {
            let object = target.read_object(id).unwrap().unwrap();
            assert_eq!(object.lifecycle, "active");
            assert_eq!(object.archive_op_id, None);
        }
        restored
    }

    fn attach_image_to_revision(vault: &Vault, story: Uuid, revision: Uuid) -> (String, Uuid) {
        let bytes = b"review image";
        let staged = vault
            .stage_asset(
                bytes.as_slice(),
                AssetInput {
                    byte_size: bytes.len() as u64,
                    mime_type: "image/png",
                    sha256: None,
                },
                |_, _| Ok(()),
            )
            .unwrap();
        let id = Uuid::new_v4();
        let key = vault.write(DbFile::Workspace, |tx| {
            let image = vault.publish_asset(tx, staged)?;
            create_object(tx, id, "asset", Some(story), 3)?;
            tx.execute(
                "INSERT INTO asset_items (asset_id,owner_scope_id,display_name,created_utc_ms)
                 VALUES (?1,?2,'Ảnh',3)",
                params![id.as_bytes(),story.as_bytes()],
            )?;
            tx.execute(
                "INSERT INTO asset_versions (asset_id,ver,sha256,created_utc_ms) VALUES (?1,1,?2,3)",
                params![id.as_bytes(),image.sha256],
            )?;
            let key: String = tx.query_row(
                "SELECT content_key FROM doc_revisions WHERE revision_id=?1",
                [revision.as_bytes()], |row| row.get(0),
            )?;
            tx.execute("INSERT INTO content_assets VALUES (?1,?2)", params![key,id.as_bytes()])?;
            Ok(key)
        }).unwrap();
        (key, id)
    }

    fn blob_state(vault: &Vault, key: &str) -> (bool, bool) {
        vault
            .read(DbFile::Workspace, |conn| {
                Ok(conn.query_row(
                    "SELECT EXISTS(SELECT 1 FROM content_blobs WHERE content_key=?1),
                    EXISTS(SELECT 1 FROM content_assets WHERE content_key=?1)",
                    [key],
                    |row| Ok((row.get(0)?, row.get(1)?)),
                )?)
            })
            .unwrap()
    }

    // Nghiệm thu P-A15 B3: dọn revision thật ở biên lô, giữ blob và liên kết ảnh tới byte cuối.
    #[test]
    fn review_real_prune_must_preserve_captured_content() {
        let fixture = Fixture::new();
        let (vault, _) = open_vault(&fixture, "prune-source");
        let (_, archive, target) = story_with_chapter(&vault);
        let (first, _) = autosaves(&vault, target);
        let (key, asset_id) = attach_image_to_revision(&vault, archive.story_id.0, first);
        let now = vault
            .read(DbFile::Workspace, |conn| {
                Ok(
                    conn.query_row("SELECT MAX(saved_utc_ms) FROM doc_revisions", [], |row| {
                        row.get::<_, i64>(0)
                    })?,
                )
            })
            .unwrap()
            + 48 * 60 * 60 * 1000;
        let request = request(&fixture, Scope::Story(archive.story_id.0));
        let stage = fixture.destination.join(format!(".tmp-{}", request.job_id));
        let mut pruned = None;
        let output = capture_package(&vault, &request, &CodecRegistry::default(), || {
            if stage.join("records/core/000001.jsonl").exists() && pruned.is_none() {
                assert!(!stage.join("content").exists());
                let cleanup = prune_history(&vault, now).unwrap();
                assert_eq!((cleanup.revisions_deleted, cleanup.blobs_deleted), (1, 0));
                assert_eq!(blob_state(&vault, &key), (true, true));
                pruned = Some(cleanup);
            }
            false
        });
        let cleanup = pruned.expect("Pruning must run between metadata and content writes");
        assert!(output.is_ok(), "{cleanup:?}: {:?}", output.err());
        let read = super::super::open_package(&stage, &CodecRegistry::default()).unwrap();
        assert!(
            read.records
                .iter()
                .any(|row| row["kind"] == "doc_revision" && row["id"] == first.to_string())
        );
        assert!(read.content.contains_key(&key));
        assert!(read.records.iter().any(|row| row["kind"] == "content_asset"
            && row["content_key"] == key
            && row["asset_id"] == asset_id.to_string()));
        assert_eq!(active_holds(&vault), 0);
        let after = prune_history(&vault, now).unwrap();
        assert_eq!((after.revisions_deleted, after.blobs_deleted), (0, 1));
        assert_eq!(blob_state(&vault, &key), (false, false));
    }

    fn library_root(vault: &Vault) -> Option<(Uuid, Uuid)> {
        vault
            .read(DbFile::Workspace, |conn| {
                let pair = conn.query_row(
                "SELECT s.scope_id,c.context_id FROM scopes s JOIN contexts c USING(scope_id)
                 WHERE s.scope_kind='library' AND c.context_kind='library'",
                [],
                |row| Ok((Uuid::from_bytes(row.get(0)?), Uuid::from_bytes(row.get(1)?))),
            ).optional()?;
                let counts: (i64, i64) = conn.query_row(
                    "SELECT (SELECT count(*) FROM scopes WHERE scope_kind='library'),
                        (SELECT count(*) FROM contexts WHERE context_kind='library')",
                    [],
                    |row| Ok((row.get(0)?, row.get(1)?)),
                )?;
                assert_eq!(counts, if pair.is_some() { (1, 1) } else { (0, 0) });
                Ok(pair)
            })
            .unwrap()
    }

    // Nghiệm thu P-A15 B5: gói kho mới có hai ID gốc bền qua lần mở lại.
    #[test]
    fn review_fresh_library_includes_its_root_and_context() {
        let fixture = Fixture::new();
        let name = "empty-source";
        let (vault, vault_id) = open_vault(&fixture, name);
        let (library, context) = library_root(&vault).unwrap();
        let output = capture_package(
            &vault,
            &request(&fixture, Scope::Library),
            &CodecRegistry::default(),
            || false,
        )
        .unwrap();
        let read =
            super::super::open_package(&output.directory, &CodecRegistry::default()).unwrap();
        assert!(
            read.records
                .iter()
                .any(|row| row["kind"] == "library" && row["id"] == library.to_string())
        );
        assert!(read.records.iter().any(|row| row["kind"] == "context"
            && row["context_kind"] == "library"
            && row["id"] == context.to_string()
            && row["scope_id"] == library.to_string()));
        assert_eq!(read.manifest.vault_id, Some(vault_id));
        assert!(!read.records.iter().any(|row| row["kind"] == "story"));
        drop(vault);
        let (reopened, opened) =
            vault_open_with_clock(open_request(&fixture, name, None), fixture.clock.clone())
                .unwrap();
        assert_eq!(opened.vault_id, Some(vault_id));
        assert_eq!(library_root(&reopened), Some((library, context)));
    }

    // Nghiệm thu P-A15 B5: kho cũ được bổ sung gốc khi mở ghi hợp lệ.
    #[test]
    fn review_legacy_library_initializes_only_on_valid_writable_open() {
        let fixture = Fixture::new();
        for (name, read_only) in [("legacy-write", false), ("legacy-read", true)] {
            let folder = fixture.root.join(format!("{name}-files"));
            fs::create_dir(&folder).unwrap();
            let vault =
                Vault::open_with_clock(fixture.root.join(name), fixture.clock.clone()).unwrap();
            let id = Uuid::new_v4();
            vault.write(DbFile::Workspace, |tx| {
                let version: i32 = tx.pragma_query_value(None, "user_version", |row| row.get(0))?;
                tx.execute(
                    "INSERT INTO vault_info (singleton,vault_id,format_version,vault_folder,opened_read_only,
                                            created_utc_ms,created_app_version) VALUES (1,?1,?2,?3,?4,1,'fixture')",
                    params![id.as_bytes(),version,folder.to_str(),read_only],
                )?;
                Ok(())
            }).unwrap();
            assert_eq!(library_root(&vault), None);
            if !read_only {
                let invalid = open_request(&fixture, name, Some(&fixture.destination));
                assert_eq!(
                    vault_open_with_clock(invalid, fixture.clock.clone())
                        .err()
                        .unwrap()
                        .code,
                    "conflict.state"
                );
                assert_eq!(library_root(&vault), None);
            }
            drop(vault);

            let (reopened, opened) =
                vault_open_with_clock(open_request(&fixture, name, None), fixture.clock.clone())
                    .unwrap();
            assert_eq!(opened.vault_id, Some(id));
            assert_eq!(opened.status.read_only, read_only);
            assert_eq!(library_root(&reopened).is_none(), read_only);
        }
    }

    // Nghiệm thu P-A15 B5: lỗi ghi ngữ cảnh hoàn tác cả định danh kho lẫn phạm vi N2.
    #[test]
    fn review_library_bootstrap_rolls_back_if_context_creation_fails() {
        let fixture = Fixture::new();
        let name = "bootstrap-failure";
        let folder = fixture.root.join("bootstrap-files");
        fs::create_dir(&folder).unwrap();
        let vault = Vault::open_with_clock(fixture.root.join(name), fixture.clock.clone()).unwrap();
        vault.write(DbFile::Workspace, |tx| {
            tx.execute_batch(
                "CREATE TRIGGER reject_library_context BEFORE INSERT ON contexts
                 WHEN NEW.context_kind='library' BEGIN SELECT RAISE(ABORT, 'Injected context failure'); END;",
            )?;
            Ok(())
        }).unwrap();
        let request = || open_request(&fixture, name, Some(&folder));
        let error = vault_open_with_clock(request(), fixture.clock.clone())
            .err()
            .unwrap();
        assert_eq!(error.code, "db.integrity");
        let counts: (i64, i64, i64, i64) = vault
            .read(DbFile::Workspace, |conn| {
                Ok(conn.query_row(
                    "SELECT (SELECT count(*) FROM vault_info), (SELECT count(*) FROM objects),
                        (SELECT count(*) FROM scopes), (SELECT count(*) FROM contexts)",
                    [],
                    |row| Ok((row.get(0)?, row.get(1)?, row.get(2)?, row.get(3)?)),
                )?)
            })
            .unwrap();
        assert_eq!(counts, (0, 0, 0, 0));
        vault
            .write(DbFile::Workspace, |tx| {
                tx.execute_batch("DROP TRIGGER reject_library_context")?;
                Ok(())
            })
            .unwrap();
        let (opened_vault, opened) =
            vault_open_with_clock(request(), fixture.clock.clone()).unwrap();
        assert!(opened.vault_id.is_some() && library_root(&opened_vault).is_some());
    }

    // Nghiệm thu P-A15 B6: tự động bỏ autosave không có căn cứ giữ.
    #[test]
    fn review_automatic_history_excludes_unprotected_autosave() {
        let fixture = Fixture::new();
        let (vault, _) = open_vault(&fixture, "history-source");
        let (_, archive, target) = story_with_chapter(&vault);
        let (first, tip) = autosaves(&vault, target);
        let mut automatic = request(&fixture, Scope::Story(archive.story_id.0));
        automatic.history = HistoryPolicy::Automatic;
        let output =
            capture_package(&vault, &automatic, &CodecRegistry::default(), || false).unwrap();
        let read =
            super::super::open_package(&output.directory, &CodecRegistry::default()).unwrap();
        let revisions: Vec<_> = read
            .records
            .iter()
            .filter(|row| row["kind"] == "doc_revision")
            .map(|row| row["id"].as_str().unwrap())
            .collect();
        assert!(revisions.contains(&tip.to_string().as_str()));
        assert!(
            !revisions.contains(&first.to_string().as_str()),
            "Technical autosave leaked into automatic history"
        );
        assert_eq!(read.manifest.history_level, "automatic");
        let full = capture_package(
            &vault,
            &request(&fixture, automatic.scope),
            &CodecRegistry::default(),
            || false,
        )
        .unwrap();
        let full = super::super::open_package(&full.directory, &CodecRegistry::default()).unwrap();
        assert_eq!(full.manifest.history_level, "full");
        assert!(
            full.records
                .iter()
                .any(|row| row["kind"] == "doc_revision" && row["id"] == first.to_string())
        );
        // Mốc tự lưu được ghim và mốc cuối phiên vẫn đi theo khi đã có đầu mới.
        vault
            .write(DbFile::Workspace, |tx| {
                tx.execute(
                    "INSERT INTO doc_pins (revision_id,reason_code,reason_part,pinned_utc_ms)
                 VALUES (?1,'author_pin','n4',3)",
                    [first.as_bytes()],
                )?;
                Ok(())
            })
            .unwrap();
        let editor = Editor::new(vault.clone());
        let token = editor.acquire_edit_rights(target, "review").unwrap();
        assert_eq!(
            save(&editor, target, token, tip, "Lần 2", SaveKind::SessionEnd),
            tip
        );
        let newest = save(&editor, target, token, tip, "Lần 3", SaveKind::Auto);
        automatic.job_id = Uuid::new_v4();
        let kept =
            capture_package(&vault, &automatic, &CodecRegistry::default(), || false).unwrap();
        let kept = super::super::open_package(&kept.directory, &CodecRegistry::default()).unwrap();
        for id in [first, tip, newest] {
            assert!(
                kept.records
                    .iter()
                    .any(|row| row["kind"] == "doc_revision" && row["id"] == id.to_string())
            );
        }
        assert!(kept.records.iter().any(|row| row["kind"] == "doc_checkpoint" && row["revision_id"] == tip.to_string()));
    }

    // Nghiệm thu P-A15 B3: lượt giữ chặn kiểm xóa trước snapshot và nhả qua mọi lối thoát.
    #[test]
    fn review_package_hold_guards_selected_blobs_until_copy() {
        let fixture = Fixture::new();
        let key = fixture
            .vault
            .read(DbFile::Workspace, |conn| {
                Ok(
                    conn.query_row("SELECT content_key FROM doc_revisions LIMIT 1", [], |row| {
                        row.get::<_, String>(0)
                    })?,
                )
            })
            .unwrap();
        for outcome in [None, Some("io.unreadable"), Some("op.cancelled")] {
            let req = Capture::new(&fixture, Scope::Story(STORY));
            let (mut pending, mut copying) = (false, false);
            let result = capture(&req, &mut |phase| {
                if matches!(phase, Phase::BeforeSnapshot) {
                    with_content_cleanup(&fixture.vault, |can_delete| {
                        assert!(!can_delete(&key) && !can_delete("other"));
                        pending = true;
                        Ok(())
                    })?;
                }
                if let Phase::AfterBatch(path) = phase {
                    with_content_cleanup(&fixture.vault, |can_delete| {
                        assert!(!can_delete(&key) && can_delete("other"));
                        copying |= path.parent().unwrap().ends_with("content");
                        Ok(())
                    })?;
                    if let Some(code) = outcome {
                        return Err(AppError::new(code));
                    }
                }
                Ok(())
            });
            assert!(pending);
            assert_eq!(
                result.err().as_ref().map(|error| error.code.as_str()),
                outcome
            );
            if outcome.is_none() {
                assert!(copying);
            }
            assert_eq!(active_holds(&fixture.vault), 0);
            with_content_cleanup(&fixture.vault, |can_delete| {
                assert!(can_delete(&key));
                Ok(())
            })
            .unwrap();
        }
    }

    // Nghiệm thu P-A15 mốc Workspace: không lấy đầu của một phần thay cho dấu sự kiện của ảnh chụp.
    #[test]
    fn review_stale_scope_head_cannot_label_newer_rows() {
        let fixture = Fixture::new();
        fixture
            .vault
            .write(DbFile::Workspace, |tx| {
                tx.execute(
                    "INSERT INTO scope_heads (scope_id,commit_seq) VALUES (?1,41)",
                    params![STORY.as_bytes()],
                )?;
                Ok(())
            })
            .unwrap();
        Fixture::advance(&fixture.vault);
        let output = capture_package(
            &fixture.vault,
            &request(&fixture, Scope::Story(STORY)),
            &CodecRegistry::default(),
            || false,
        )
        .unwrap();
        let read =
            super::super::open_package(&output.directory, &CodecRegistry::default()).unwrap();
        assert!(
            read.records.iter().any(|row| row["kind"] == "doc_revision"
                && row["id"] == Uuid::from_u128(4199).to_string())
        );
        assert_eq!(read.manifest.snapshot_commit_seq, 42);
    }
}
