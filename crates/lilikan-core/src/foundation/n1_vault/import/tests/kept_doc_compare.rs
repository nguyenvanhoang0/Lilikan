//! Nghiệm thu P-A62 ở N1: tập Doc giữ bản máy lúc so khớp lúc nạp, xem trước nhóm con
//! có nhiều con trên nhiều Doc, hồi quy codec cũ, và ca ngắt giữa lô vẫn giữ cùng tập Doc.
use std::{
    collections::{BTreeMap, BTreeSet},
    num::NonZeroUsize,
    sync::{Arc, Mutex, atomic::AtomicBool},
};

use rusqlite::{Connection, Transaction, params};
use serde_json::{Value, json};
use uuid::Uuid;

use super::*;
use crate::{
    common::{
        breakpoint::{is_breakpoint, with_breakpoints},
        id::{ContextId, StoryId},
    },
    foundation::{
        n1_vault::{
            import::{
                ImportCompareContext, ImportComparison, ImportDecision, ImportLoadContext,
                ImportRequest, stage_import_package, vault_import, vault_import_preview,
                vault_import_with_cancel,
            },
            object_registry::create_object,
            package::{
                CaptureRequest, CodecRegistry, HistoryPolicy, ModuleRecords, PackageCodec,
                PackageScope, PackageSelection, RestoreCodec, RestoreCodecRegistry,
                capture_package,
            },
            rebuild::{
                RestoreIdentity, RestoreRegistration, RestoreRegistry, RestoreVaultRequest,
                VerifiedWorkspace, vault_backup_restore,
            },
        },
        n2_library::{LibDraftMoveReq, lib_draft_move},
        n3_editor::{
            DocKind, DocTarget, EdDocCreateReq, EdDocOpenReq, EdDocSaveReq, Editor, SaveKind,
            anchor,
        },
        n4_versions::{VerCreateReq, ver_create},
    },
};

struct Dest(PathBuf, Uuid);
impl RestoreRegistry for Dest {
    fn lookup(&self, _: &RestoreIdentity) -> Result<Option<RestoreRegistration>, AppError> {
        Ok(None)
    }
    fn reserve(&self, _: &RestoreIdentity) -> Result<RestoreRegistration, AppError> {
        Ok(RestoreRegistration::Reserved(self.1))
    }
    fn publish(&self, w: VerifiedWorkspace<'_>) -> Result<(), AppError> {
        Ok(fs::rename(w.directory(), &self.0)?)
    }
}

fn context_of(vault: &Vault, scope_id: Uuid) -> ContextId {
    vault
        .read(DbFile::Workspace, |db| {
            Ok(ContextId::from_bytes(db.query_row(
                "SELECT context_id FROM contexts WHERE scope_id = ?1 LIMIT 1",
                [scope_id.as_bytes()],
                |r| r.get(0),
            )?))
        })
        .unwrap()
}

fn library_scope(vault: &Vault) -> Uuid {
    vault
        .read(DbFile::Workspace, |db| {
            Ok(Uuid::from_bytes(db.query_row(
                "SELECT scope_id FROM scopes WHERE scope_kind = 'library' LIMIT 1",
                [],
                |r| r.get(0),
            )?))
        })
        .unwrap()
}

fn doc_head_rev(vault: &Vault, target: DocTarget) -> Uuid {
    vault
        .read(DbFile::Workspace, |db| {
            Ok(Uuid::from_bytes(db.query_row(
                "SELECT working_revision_id FROM doc_heads WHERE context_id=?1 AND doc_id=?2",
                params![target.context_id.to_bytes(), target.doc_id.to_bytes()],
                |r| r.get(0),
            )?))
        })
        .unwrap()
}

fn write_doc(vault: &Vault, target: DocTarget, text: &str) -> Uuid {
    let editor = Editor::new(vault.clone());
    let token = editor.acquire_edit_rights(target, "probe").unwrap();
    let open = editor
        .ed_doc_open(EdDocOpenReq {
            continue_writing: false,
            target,
            pane_id: "probe".into(),
            workspace_key: None,
            is_main_pane: false,
        })
        .unwrap();
    let rev = editor
        .ed_doc_save(EdDocSaveReq {
            op_id: OpId::new(),
            target,
            pane_id: "probe".into(),
            edit_token: token,
            expected_rev: open.revision_id,
            save_kind: SaveKind::Manual,
            content: json!({
                "type": "doc",
                "content": [{
                    "type": "paragraph",
                    "attrs": { "id": "p1" },
                    "content": [{ "type": "text", "text": text }]
                }]
            }),
        })
        .unwrap()
        .revision_id;
    editor.release_edit_rights(token).unwrap();
    rev
}

fn create_doc(vault: &Vault, context_id: ContextId, text: &str) -> (DocTarget, Uuid) {
    let editor = Editor::new(vault.clone());
    let doc_id = editor
        .ed_doc_create(EdDocCreateReq {
            op_id: OpId::new(),
            context_id,
            volume_id: None,
            title: "Doc kiểm".into(),
            doc_kind: DocKind::Prose,
            language_tag: "vi".into(),
        })
        .unwrap()
        .doc_id;
    let target = DocTarget { doc_id, context_id };
    let rev = write_doc(vault, target, text);
    (target, rev)
}

fn capture_scope(
    vault: &Vault,
    dest: &Path,
    scope: PackageScope,
    codec: &dyn PackageCodec,
) -> PathBuf {
    let mut codecs = CodecRegistry::default();
    codecs.register(codec).unwrap();
    fs::create_dir_all(dest).unwrap();
    capture_package(
        vault,
        &CaptureRequest {
            destination: dest,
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

fn restore_vault(src: &Path, root: &Path, vault_id: Uuid, codec: &dyn RestoreCodec) -> Vault {
    let folder = root.join(Uuid::new_v4().to_string());
    fs::create_dir(&folder).unwrap();
    let mut readers = RestoreCodecRegistry::default();
    readers.register(codec).unwrap();
    let dest = Dest(folder.join("workspace"), vault_id);
    vault_backup_restore(
        &RestoreVaultRequest {
            job_id: Uuid::new_v4(),
            package_directory: src,
            vault_folder: &folder,
            staging_root: &root.join(Uuid::new_v4().to_string()),
        },
        &readers,
        &dest,
    )
    .unwrap();
    Vault::open(&dest.0).unwrap()
}

fn read_vault_id(vault: &Vault) -> Uuid {
    vault
        .read(DbFile::Workspace, |db| {
            Ok(Uuid::from_bytes(db.query_row(
                "SELECT vault_id FROM vault_info WHERE singleton = 1",
                [],
                |r| r.get(0),
            )?))
        })
        .unwrap()
}

#[derive(Default)]
struct ProbeState {
    records: Vec<Value>,
    watch_docs: Vec<Uuid>,
    module_answers: Vec<BTreeMap<Uuid, bool>>,
    child_answers: Vec<BTreeMap<Uuid, bool>>,
    load_answers: Vec<BTreeMap<Uuid, bool>>,
    module_sets: Vec<BTreeSet<Uuid>>,
    child_sets: Vec<BTreeSet<Uuid>>,
    load_sets: Vec<BTreeSet<Uuid>>,
    module_returns: Option<ImportComparison>,
}

#[derive(Clone, Default)]
struct ProbeCodec(Arc<Mutex<ProbeState>>);

impl PackageCodec for ProbeCodec {
    fn name(&self) -> &str {
        "m04_tl"
    }
    fn reference_targets(&self, row: &Value) -> &'static [(&'static str, &'static str)] {
        if row["kind"] == "probe_child" {
            &[("anchor_id", "text_anchor"), ("doc_id", "doc")]
        } else {
            &[]
        }
    }
    fn anchor_bindings(
        &self,
        row: &Value,
    ) -> &'static [(&'static str, &'static str, &'static str, &'static str)] {
        if row["kind"] == "probe_child" {
            &[("", "anchor_id", "binding_no", "doc_id")]
        } else {
            &[]
        }
    }
    fn capture(&self, _: &Connection, _: &PackageSelection) -> Result<ModuleRecords, AppError> {
        Ok(ModuleRecords {
            records: self.0.lock().unwrap().records.clone(),
            ..Default::default()
        })
    }
}

impl RestoreCodec for ProbeCodec {
    fn supports_incoming(
        &self,
        _: &Connection,
        _: &Value,
        _: &[Value],
    ) -> Result<crate::foundation::n1_vault::package::IncomingSupport, AppError> {
        Ok(crate::foundation::n1_vault::package::IncomingSupport::Allowed)
    }
    fn name(&self) -> &str {
        "m04_tl"
    }
    fn reference_targets(&self, row: &Value) -> &'static [(&'static str, &'static str)] {
        PackageCodec::reference_targets(self, row)
    }
    fn anchor_bindings(
        &self,
        row: &Value,
    ) -> &'static [(&'static str, &'static str, &'static str, &'static str)] {
        PackageCodec::anchor_bindings(self, row)
    }
    fn import_parent(&self, row: &Value) -> Option<(&'static str, &'static str)> {
        (row["kind"] == "probe_child").then_some(("scope_id", "story"))
    }
    fn validate(&self, _: &Value) -> Result<(), AppError> {
        Ok(())
    }
    fn matches_existing(&self, _: &Connection, row: &Value) -> Result<ImportComparison, AppError> {
        let state = self.0.lock().unwrap();
        if row["kind"] == "tl_scene"
            && let Some(cmp) = state.module_returns
        {
            return Ok(cmp);
        }
        Ok(if row["same"] == true {
            ImportComparison::Same
        } else {
            ImportComparison::Different
        })
    }
    fn matches_existing_import(
        &self,
        _: &Connection,
        row: &Value,
        context: &ImportCompareContext,
    ) -> Result<ImportComparison, AppError> {
        let mut state = self.0.lock().unwrap();
        let observed: BTreeMap<Uuid, bool> = state
            .watch_docs
            .iter()
            .map(|&doc| (doc, context.keeps_local_doc(doc)))
            .collect();
        let set = context.kept_docs.clone();
        if row["kind"] == "tl_scene" {
            state.module_answers.push(observed);
            state.module_sets.push(set);
            if let Some(cmp) = state.module_returns {
                return Ok(cmp);
            }
            return Ok(ImportComparison::Different);
        }
        state.child_answers.push(observed);
        state.child_sets.push(set);
        if row["same"] == true {
            return Ok(ImportComparison::Same);
        }
        let doc = row["doc_id"].as_str().and_then(|s| Uuid::parse_str(s).ok());
        if row["real_edit"] != true && doc.is_some_and(|d| context.keeps_local_doc(d)) {
            Ok(ImportComparison::Same)
        } else {
            Ok(ImportComparison::Different)
        }
    }
    fn load(&self, tx: &Transaction<'_>, rows: &[Value]) -> Result<(), AppError> {
        for row in rows {
            if row["kind"] == "tl_scene"
                && let (Some(id), Some(owner)) = (
                    row["id"].as_str().and_then(|s| Uuid::parse_str(s).ok()),
                    row["owner_scope_id"]
                        .as_str()
                        .and_then(|s| Uuid::parse_str(s).ok()),
                )
            {
                tx.execute(
                    "INSERT OR IGNORE INTO objects
                        (object_id, kind, owner_part, owner_scope_id, created_utc_ms, updated_utc_ms)
                     VALUES (?1, 'tl_scene', 'm04_tl', ?2, 1, 1)",
                    params![id.as_bytes(), owner.as_bytes()],
                )?;
            }
        }
        Ok(())
    }
    fn load_import(
        &self,
        _: &Transaction<'_>,
        _: &[Value],
        context: &ImportLoadContext,
    ) -> Result<(), AppError> {
        let mut state = self.0.lock().unwrap();
        let observed: BTreeMap<Uuid, bool> = state
            .watch_docs
            .iter()
            .map(|&doc| (doc, context.keeps_local_doc(doc)))
            .collect();
        state.load_answers.push(observed);
        state.load_sets.push((*context.kept_docs).clone());
        Ok(())
    }
    fn load_import_with_replacements(
        &self,
        tx: &Transaction<'_>,
        rows: &[Value],
        replacements: &BTreeSet<Uuid>,
        context: &ImportLoadContext,
    ) -> Result<(), AppError> {
        for id in replacements {
            tx.execute(
                "UPDATE objects SET updated_utc_ms = updated_utc_ms + 1 WHERE object_id = ?1",
                [id.as_bytes()],
            )?;
        }
        self.load_import(tx, rows, context)
    }
    fn verify(&self, _: &Connection, _: &[Value]) -> Result<(), AppError> {
        Ok(())
    }
}

#[derive(Clone, Default)]
struct LegacyCodec(Arc<Mutex<usize>>);
impl RestoreCodec for LegacyCodec {
    fn name(&self) -> &str {
        "legacy_probe"
    }
    fn validate(&self, _: &Value) -> Result<(), AppError> {
        Ok(())
    }
    fn matches_existing(&self, _: &Connection, _: &Value) -> Result<ImportComparison, AppError> {
        *self.0.lock().unwrap() += 1;
        Ok(ImportComparison::LegacyDifference)
    }
    fn load(&self, _: &Transaction<'_>, _: &[Value]) -> Result<(), AppError> {
        Ok(())
    }
    fn verify(&self, _: &Connection, _: &[Value]) -> Result<(), AppError> {
        Ok(())
    }
}

// Nghiệm thu P-A62 điều kiện duyệt 1 + TL mục 5: cùng một fixture N1 có đủ 4 loại Doc
// (giữ thật, đầu dùng lại qua phiên bản, Doc trong Chương Sao chép chọn Giữ, Doc đã dời P-A52),
// đối chiếu tại compare_modules, compare_child_groups, load_import và sau khi ngắt/chạy lại.
#[test]
fn compare_context_matches_load_context_in_one_fixture() {
    let source = Fixture::new();
    source.initialize_vault_id();
    let story = lib_story_create(source.vault(), LibStoryCreateReq { op_id: OpId::new() }, 1)
        .unwrap()
        .story_id;
    let story_ctx = context_of(source.vault(), story.0);
    let lib = library_scope(source.vault());
    let lib_ctx = context_of(source.vault(), lib);

    let (doc_kept, _) = create_doc(source.vault(), story_ctx, "Gốc giữ");
    let (doc_reused, _) = create_doc(source.vault(), story_ctx, "Bản một");
    let chapter = lib_chapter_create(
        source.vault(),
        LibChapterCreateReq {
            op_id: OpId::new(),
            story_id: story,
            context_id: None,
            volume_id: None,
        },
        2,
    )
    .unwrap();
    let doc_in_copied_chapter = DocTarget {
        doc_id: chapter.doc_id,
        context_id: story_ctx,
    };
    write_doc(source.vault(), doc_in_copied_chapter, "Gốc chương");
    let (doc_moved, _) = create_doc(source.vault(), lib_ctx, "Nháp sẽ dời");

    let indep_id = Uuid::new_v4();
    let child_id = Uuid::new_v4();
    source
        .vault()
        .write(DbFile::Workspace, |tx| {
            create_object(tx, indep_id, "tl_scene", Some(story.0), 1)?;
            Ok(())
        })
        .unwrap();

    let probe = ProbeCodec::default();
    let watch = vec![
        doc_kept.doc_id.0,
        doc_reused.doc_id.0,
        doc_in_copied_chapter.doc_id.0,
        doc_moved.doc_id.0,
    ];
    {
        let mut st = probe.0.lock().unwrap();
        st.watch_docs = watch.clone();
        st.module_returns = Some(ImportComparison::Different);
        st.records = vec![
            json!({
                "kind": "tl_scene",
                "codec_version": 1,
                "id": indep_id,
                "scope_id": story.0,
                "scope_kind": "story",
                "owner_scope_id": story.0,
            }),
            json!({
                "kind": "probe_child",
                "codec_version": 1,
                "id": child_id,
                "scope_id": story.0,
                "scope_kind": "story",
                "same": true,
                "anchor_id": Value::Null,
                "binding_no": Value::Null,
                "doc_id": Value::Null,
            }),
        ];
    }

    let base_pkg = capture_scope(
        source.vault(),
        &source.root.join("base"),
        PackageScope::Library,
        &probe,
    );
    let vault_id = read_vault_id(source.vault());
    let target = restore_vault(&base_pkg, &source.root, vault_id, &probe);

    // Ở nguồn: tạo phiên bản mới cho doc_reused và sửa thành "Bản hai".
    ver_create(
        source.vault(),
        VerCreateReq {
            op_id: OpId::new(),
            context_id: story_ctx,
            doc_id: doc_reused.doc_id,
            expected_rev: doc_head_rev(source.vault(), doc_reused),
            source_revision_id: None,
            label: None,
        },
        10,
    )
    .unwrap();
    write_doc(source.vault(), doc_reused, "Bản hai");
    let pkg = capture_scope(
        source.vault(),
        &source.root.join("pkg"),
        PackageScope::Library,
        &probe,
    );

    // Ở đích: sửa doc_kept, sửa doc_reused giống nội dung nguồn (dùng lại qua phiên bản),
    // sửa doc_in_copied_chapter, và dời doc_moved sang Truyện (P-A52).
    write_doc(&target, doc_kept, "Máy giữ");
    write_doc(&target, doc_reused, "Bản khác");
    write_doc(&target, doc_in_copied_chapter, "Máy chương");
    let target_editor = Editor::new(target.clone());
    lib_draft_move(
        &target_editor,
        LibDraftMoveReq {
            op_id: OpId::new(),
            doc_id: doc_moved.doc_id,
            from_context_id: lib_ctx,
            story_id: StoryId(story.0),
            volume_id: None,
        },
        20,
        &[],
    )
    .unwrap();

    // Nhập trước pkg với TakeIncoming cho doc_reused để đầu đích mang save_kind='import'
    // trong accepted_heads (kích hoạt reused_heads với across_versions=true ở lượt sau).
    let mut readers = RestoreCodecRegistry::default();
    readers.register(&probe).unwrap();
    let seed_req = ImportRequest {
        decisions: [
            (doc_kept.doc_id.0, ImportDecision::KeepLocal),
            (doc_reused.doc_id.0, ImportDecision::TakeIncoming),
            (doc_in_copied_chapter.doc_id.0, ImportDecision::KeepLocal),
            (doc_moved.doc_id.0, ImportDecision::KeepLocal),
            (indep_id, ImportDecision::TakeIncoming),
        ]
        .into_iter()
        .collect(),
        allow_partial: false,
    };
    let seed_staged = stage_import_package(&target, &pkg, Uuid::new_v4(), &readers).unwrap();
    vault_import(&target, seed_staged, &readers, &seed_req).unwrap();
    {
        let mut st = probe.0.lock().unwrap();
        st.module_answers.clear();
        st.child_answers.clear();
        st.load_answers.clear();
        st.module_sets.clear();
        st.child_sets.clear();
        st.load_sets.clear();
    }

    let expected: BTreeMap<Uuid, bool> = [
        (doc_kept.doc_id.0, true),
        (doc_reused.doc_id.0, false),
        (doc_in_copied_chapter.doc_id.0, false),
        (doc_moved.doc_id.0, true),
    ]
    .into_iter()
    .collect();
    let expected_set: BTreeSet<Uuid> = [doc_kept.doc_id.0, doc_moved.doc_id.0]
        .into_iter()
        .collect();

    let req = ImportRequest {
        decisions: [
            (doc_kept.doc_id.0, ImportDecision::KeepLocal),
            (doc_reused.doc_id.0, ImportDecision::KeepLocal),
            (chapter.chapter_id.0, ImportDecision::Copy),
            (doc_in_copied_chapter.doc_id.0, ImportDecision::KeepLocal),
            (doc_moved.doc_id.0, ImportDecision::KeepLocal),
            (indep_id, ImportDecision::TakeIncoming),
        ]
        .into_iter()
        .collect(),
        allow_partial: false,
    };

    // Ngắt sau lô lõi bền, kiểm biên nhận bền trước khi chạy lại cùng job_id (TL mục 5).
    let job = Uuid::new_v4();
    let staged = stage_import_package(&target, &pkg, job, &readers).unwrap();
    let point = "import.after_batch_commit";
    let hit = NonZeroUsize::new(1).unwrap();
    let (res, _) = with_breakpoints(&[(point, hit)], || {
        vault_import_with_cancel(&target, staged, &readers, &req, &AtomicBool::new(false))
    })
    .unwrap();
    assert!(is_breakpoint(&res.unwrap_err(), point));
    let durable_count: i64 = target
        .read(DbFile::Workspace, |db| {
            Ok(db.query_row(
                "SELECT count(*) FROM op_item_results WHERE job_id = ?1",
                [job.as_bytes()],
                |r| r.get(0),
            )?)
        })
        .unwrap();
    assert!(
        durable_count > 0,
        "expected durable core batch receipts before resume, got {durable_count}"
    );

    let resumed = stage_import_package(&target, &pkg, job, &readers).unwrap();
    vault_import(&target, resumed, &readers, &req).unwrap();

    let (first_mod, first_child, first_load, first_mod_set, first_child_set, first_load_set) = {
        let st = probe.0.lock().unwrap();
        assert_eq!(st.module_answers, vec![expected.clone(), expected.clone()]);
        assert_eq!(st.child_answers, vec![expected.clone(), expected.clone()]);
        assert_eq!(st.load_answers, vec![expected.clone()]);
        assert_eq!(
            st.module_sets,
            vec![expected_set.clone(), expected_set.clone()]
        );
        assert_eq!(
            st.child_sets,
            vec![expected_set.clone(), expected_set.clone()]
        );
        assert_eq!(st.load_sets, vec![expected_set.clone()]);
        (
            st.module_answers[1].clone(),
            st.child_answers[1].clone(),
            st.load_answers[0].clone(),
            st.module_sets[1].clone(),
            st.child_sets[1].clone(),
            st.load_sets[0].clone(),
        )
    };

    // Chạy đối chứng không ngắt trên bản đích giống hệt.
    let target2 = restore_vault(&base_pkg, &source.root, vault_id, &probe);
    write_doc(&target2, doc_kept, "Máy giữ");
    write_doc(&target2, doc_reused, "Bản khác");
    write_doc(&target2, doc_in_copied_chapter, "Máy chương");
    let target2_editor = Editor::new(target2.clone());
    lib_draft_move(
        &target2_editor,
        LibDraftMoveReq {
            op_id: OpId::new(),
            doc_id: doc_moved.doc_id,
            from_context_id: lib_ctx,
            story_id: StoryId(story.0),
            volume_id: None,
        },
        20,
        &[],
    )
    .unwrap();
    let seed_staged2 = stage_import_package(&target2, &pkg, Uuid::new_v4(), &readers).unwrap();
    vault_import(&target2, seed_staged2, &readers, &seed_req).unwrap();
    {
        let mut st = probe.0.lock().unwrap();
        st.module_answers.clear();
        st.child_answers.clear();
        st.load_answers.clear();
        st.module_sets.clear();
        st.child_sets.clear();
        st.load_sets.clear();
    }
    let staged2 = stage_import_package(&target2, &pkg, Uuid::new_v4(), &readers).unwrap();
    vault_import(&target2, staged2, &readers, &req).unwrap();
    let st = probe.0.lock().unwrap();
    assert_eq!(st.module_answers, vec![first_mod]);
    assert_eq!(st.child_answers, vec![first_child]);
    assert_eq!(st.load_answers, vec![first_load]);
    assert_eq!(st.module_sets, vec![first_mod_set]);
    assert_eq!(st.child_sets, vec![first_child_set]);
    assert_eq!(st.load_sets, vec![first_load_set]);
}

// Nghiệm thu P-A62 điều kiện duyệt 3 + TL mục 3: xem trước nhóm con có 2 con khác ở 2 Doc khác nhau
// và 1 con vốn đã giống ở Doc thứ 3 (cũng có đầu khác). Gợi ý đúng [doc1, doc2]; thêm chỉnh sửa thật
// ở một con thì gợi ý trống. Không ghi đổi Workspace.
#[test]
fn preview_child_group_settled_by_keeping_two_docs_and_real_edit() {
    let source = Fixture::new();
    source.initialize_vault_id();
    let story = lib_story_create(source.vault(), LibStoryCreateReq { op_id: OpId::new() }, 1)
        .unwrap()
        .story_id;
    let ctx = context_of(source.vault(), story.0);
    let (doc1, rev1) = create_doc(source.vault(), ctx, "Một");
    let (doc2, rev2) = create_doc(source.vault(), ctx, "Hai");
    let (doc3, rev3) = create_doc(source.vault(), ctx, "Ba");
    let make_anchor = |doc, rev| {
        source
            .vault()
            .write(DbFile::Workspace, |tx| {
                anchor::create(
                    tx,
                    doc,
                    "scene_prose",
                    "m04_tl",
                    &anchor::AnchorRange {
                        revision_id: rev,
                        start: anchor::Boundary {
                            paragraph_id: "p1".into(),
                            offset: 0,
                        },
                        end: anchor::Boundary {
                            paragraph_id: "p1".into(),
                            offset: 2,
                        },
                    },
                    1,
                )
            })
            .unwrap()
    };
    let a1 = make_anchor(doc1, rev1);
    let a2 = make_anchor(doc2, rev2);
    let a3 = make_anchor(doc3, rev3);

    let child_row = |doc: Uuid, anc: Uuid, same: bool, real_edit: bool| {
        json!({
            "kind": "probe_child",
            "codec_version": 1,
            "id": Uuid::new_v4(),
            "scope_id": story.0,
            "scope_kind": "story",
            "anchor_id": anc,
            "binding_no": 1,
            "doc_id": doc,
            "same": same,
            "real_edit": real_edit,
        })
    };

    let probe = ProbeCodec::default();
    probe.0.lock().unwrap().records = vec![
        child_row(doc1.doc_id.0, a1, false, false),
        child_row(doc2.doc_id.0, a2, false, false),
        child_row(doc3.doc_id.0, a3, true, false),
    ];
    let pkg = capture_scope(
        source.vault(),
        &source.root.join("pkg"),
        PackageScope::Story(story.0),
        &probe,
    );
    let target = restore_vault(&pkg, &source.root, Uuid::new_v4(), &probe);
    write_doc(&target, doc1, "Một sửa");
    write_doc(&target, doc2, "Hai sửa");
    write_doc(&target, doc3, "Ba sửa");

    let mut writers = CodecRegistry::default();
    writers.register(&probe).unwrap();
    let mut readers = RestoreCodecRegistry::default();
    readers.register(&probe).unwrap();

    let seq_before = target
        .read_transaction(DbFile::Workspace, workspace_commit_seq)
        .unwrap();
    let preview = vault_import_preview(&target, &pkg, &writers, &readers).unwrap();
    let seq_after = target
        .read_transaction(DbFile::Workspace, workspace_commit_seq)
        .unwrap();
    assert_eq!(seq_before, seq_after);
    let entry = preview.matches.iter().find(|m| m.id == story.0).unwrap();
    assert_eq!(
        entry.conflict.as_ref().map(|e| e.code.as_str()),
        Some("conflict.state")
    );
    let mut expected = vec![doc1.doc_id.0, doc2.doc_id.0];
    expected.sort();
    assert_eq!(entry.settled_by_keeping, expected);
    // Nghiệm thu P-A64 ca 12.
    assert_eq!(
        preview
            .items
            .iter()
            .find(|i| i.id == story.0)
            .unwrap()
            .settled_by_keeping,
        expected
    );

    // Biến thể có chỉnh sửa thật ở một con: gợi ý trống dù giữ mọi Doc.
    probe.0.lock().unwrap().records[1]["real_edit"] = json!(true);
    let pkg_real = capture_scope(
        source.vault(),
        &source.root.join("pkg-real"),
        PackageScope::Story(story.0),
        &probe,
    );
    let preview_real = vault_import_preview(&target, &pkg_real, &writers, &readers).unwrap();
    let entry_real = preview_real
        .matches
        .iter()
        .find(|m| m.id == story.0)
        .unwrap();
    assert_eq!(
        entry_real.conflict.as_ref().map(|e| e.code.as_str()),
        Some("conflict.state")
    );
    assert!(entry_real.settled_by_keeping.is_empty());
}

// Bất biến 6: codec không ghi đè matches_existing_import vẫn gọi matches_existing như cũ.
#[test]
fn legacy_codec_without_override_keeps_existing_result() {
    let fixture = Fixture::new();
    let calls = Arc::new(Mutex::new(0usize));
    let codec = LegacyCodec(Arc::clone(&calls));
    let ctx = ImportCompareContext::new(BTreeSet::from([Uuid::new_v4()]));
    let got = fixture
        .vault()
        .read(DbFile::Workspace, |db| {
            codec.matches_existing_import(db, &json!({}), &ctx)
        })
        .unwrap();
    assert_eq!(got, ImportComparison::LegacyDifference);
    assert_eq!(*calls.lock().unwrap(), 1);
}
