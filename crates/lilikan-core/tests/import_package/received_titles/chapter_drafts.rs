//! P-C46 phần 2: bản thảo ở nhà đã thành Chương ở máy kia thì được hỏi ngay ở lượt nhập đầu, và không lựa chọn
//! nào để lại một Chương không có bài.
use std::sync::{
    Arc,
    atomic::{AtomicBool, Ordering},
};

use lilikan_core::foundation::{
    n1_vault::{
        import::vault_import_with_cancel,
        package::{ModuleRecords, PackageCodec, PackageSelection, RestoreCodec},
    },
    n2_library::{LibDraftToChapterReq, VaultArchiveReq, lib_draft_to_chapter, vault_archive},
};
use lilikan_core::modules::m09_pub::PubPackageCodec;
use rusqlite::Transaction;

use super::*;

const COPY: &str = "copy";

/// Hai máy cùng có bản thảo; máy xách tay vừa tạo Chương từ nó.
struct Drafted {
    machines: TwoMachines,
    draft: DocTarget,
    chapter: Uuid,
}

fn to_chapter(f: &Fixture, draft: DocTarget) -> Uuid {
    let req = LibDraftToChapterReq {
        op_id: OpId::new(),
        context_id: draft.context_id,
        doc_id: draft.doc_id,
        volume_id: None,
        after_chapter_id: None,
    };
    lib_draft_to_chapter(&f.vault, req, 70)
        .unwrap()
        .chapter_id
        .0
}

impl Drafted {
    fn new(in_volume: bool, text: bool) -> Self {
        let mut draft = None;
        let machines = TwoMachines::prepared(1, |f, chapters| {
            let context_id = chapters[0].1.context_id;
            let volume_id = in_volume.then(|| {
                let story_id = f.read(|db| {
                    db.query_row("SELECT story_id FROM stories", [], |row| {
                        row.get(0).map(StoryId::from_bytes)
                    })
                });
                let op_id = OpId::new();
                lib_volume_create(&f.vault, LibVolumeCreateReq { op_id, story_id }, 30)
                    .unwrap()
                    .volume_id
            });
            let created = Editor::new(f.vault.clone())
                .ed_doc_create(EdDocCreateReq {
                    op_id: OpId::new(),
                    context_id,
                    volume_id,
                    title: "Nháp".into(),
                    doc_kind: DocKind::Prose,
                    language_tag: "vi".into(),
                })
                .unwrap();
            let target = DocTarget {
                context_id,
                doc_id: created.doc_id,
            };
            write(f, target, "Chữ của nháp");
            draft = Some(target);
        });
        let draft = draft.unwrap();
        let chapter = to_chapter(&machines.laptop, draft);
        if text {
            write(&machines.laptop, draft, "Viết thêm sau khi thành Chương");
        }
        Self {
            machines,
            draft,
            chapter,
        }
    }

    fn item(&self, package: &Path) -> ImportItem {
        let item = self.machines.only_item(package);
        assert_eq!(
            (item.id, item.kind.as_str(), item.title.as_deref()),
            (self.chapter, "chapter", Some("Nháp"))
        );
        item
    }

    /// Chương nào cũng có đúng một bài chính, và bài không nằm ở hai nơi.
    fn assert_whole(&self) {
        let home = &self.machines.home;
        assert_eq!(
            home.number(
                "SELECT count(*) FROM chapters c WHERE 1 <> (SELECT count(*) FROM chapter_docs d
                   WHERE d.chapter_id = c.chapter_id AND d.role_code = 'main')"
            ),
            0
        );
        assert_eq!(
            home.number(
                "SELECT count(*) FROM doc_placements JOIN chapter_docs USING (context_id, doc_id)"
            ),
            0
        );
        assert_eq!(
            home.number("SELECT count(*) FROM pragma_foreign_key_check"),
            0
        );
    }

    fn assert_became_chapter(&self, text: &str) {
        let home = &self.machines.home;
        self.assert_whole();
        let found: (Vec<u8>, String) = home.read(|db| {
            db.query_row(
                "SELECT c.chapter_id, c.title FROM chapter_docs d JOIN chapters c USING (chapter_id)
                 WHERE d.doc_id = ?1",
                [self.draft.doc_id.to_bytes()],
                |row| Ok((row.get(0)?, row.get(1)?)),
            )
        });
        assert_eq!(found, (self.chapter.as_bytes().to_vec(), "Nháp".into()));
        assert_eq!(words(home, self.draft), text);
        // Tên chỉ còn ở Chương, như khi tạo Chương ngay tại máy.
        assert_eq!(doc_row(home, self.draft.doc_id).0, "");
    }
}

// Nghiệm thu P-C46 phần 2, ca 1: hỏi ngay ở lượt đầu; nhận thì thành Chương, đủ chữ. Bản thảo trong Quyển và
// bản thảo chưa viết thêm đi cùng đường.
#[test]
fn c01_a_draft_turned_into_a_chapter_elsewhere_is_offered_at_once() {
    for (in_volume, text) in [(false, true), (true, true), (false, false), (true, false)] {
        let d = Drafted::new(in_volume, text);
        let package = d.machines.package();
        let item = d.item(&package);
        assert!(item.take_incoming_allowed, "{in_volume} {text} {item:?}");
        assert_eq!(item.local_utc_ms.is_some(), text);
        assert_eq!(d.machines.import(&package, &[(d.chapter, TAKE)]), [""; 0]);
        d.assert_became_chapter(if text {
            "Viết thêm sau khi thành Chương"
        } else {
            "Chữ của nháp"
        });
        d.machines.assert_nothing_new(&package);
    }
}

// Nghiệm thu P-C46 phần 2, ca 2: ở nhà cũng đã sửa. Giữ thì vẫn là bản thảo, không có Chương rỗng. Chữ còn khác
// nên lượt sau vẫn hỏi, như mọi Chương; đổi ý thì nhận được, chữ ở nhà còn thành mốc.
#[test]
fn c02_keeping_the_local_draft_leaves_no_empty_chapter() {
    for in_volume in [false, true] {
        let d = Drafted::new(in_volume, true);
        let m = &d.machines;
        let local = write(&m.home, d.draft, "Viết ở nhà");
        let package = m.package();
        assert!(d.item(&package).take_incoming_allowed);
        let before = state(&m.home);
        // Chưa chọn thì cũng không có Chương rỗng, và mục được kể lại.
        let left = m.import(&package, &[]);
        assert!(
            left.contains(&format!("chapter:{{\"chapter_id\":\"{}\"}}", d.chapter)),
            "{left:?}"
        );
        assert_eq!(state(&m.home), before);
        d.item(&package);

        assert_eq!(m.import(&package, &[(d.chapter, KEEP)]), [""; 0]);
        assert_eq!(state(&m.home), before);
        assert!(d.item(&package).take_incoming_allowed);

        assert_eq!(m.import(&package, &[(d.chapter, TAKE)]), [""; 0]);
        d.assert_became_chapter("Viết thêm sau khi thành Chương");
        let kept: i64 = m.home.read(|db| {
            db.query_row(
                "SELECT count(*) FROM doc_revisions WHERE revision_id = ?1",
                [local.as_bytes()],
                |row| row.get(0),
            )
        });
        assert_eq!(kept, 1);
        m.assert_nothing_new(&package);
    }
}

// Kề ca 1, 2: kho đã có dòng giữ chỗ của Chương, do một gói khác từng nhắc tới. Vẫn hỏi, và lựa chọn vẫn có hiệu lực.
#[test]
fn a_placeholder_of_the_chapter_does_not_swallow_the_choice() {
    for decision in [KEEP, TAKE] {
        let d = Drafted::new(true, true);
        let m = &d.machines;
        sql(
            &m.home,
            &format!(
                "INSERT INTO objects (object_id, kind, owner_part, presence, created_utc_ms, updated_utc_ms)
                 SELECT x'{}', kind, owner_part, 'outside_package', 1, 1 FROM objects
                 WHERE kind = 'chapter' LIMIT 1",
                d.chapter.simple()
            ),
        );
        let package = m.package();
        assert!(d.item(&package).take_incoming_allowed);
        let before = state(&m.home);
        assert_eq!(m.import(&package, &[(d.chapter, decision)]), [""; 0]);
        if decision == TAKE {
            d.assert_became_chapter("Viết thêm sau khi thành Chương");
            m.assert_nothing_new(&package);
        } else {
            assert_eq!(state(&m.home), before);
        }
    }
}

// Kề ca 2, P-G28 ca 7: chưa viết thêm gì mà đã giữ bản thảo thì nhập lại cùng gói không hỏi nữa.
#[test]
fn keeping_an_unchanged_draft_is_not_asked_again() {
    for in_volume in [false, true] {
        let d = Drafted::new(in_volume, false);
        let m = &d.machines;
        let package = m.package();
        let before = state(&m.home);
        assert!(!m.import(&package, &[]).is_empty());
        d.item(&package);
        assert_eq!(m.import(&package, &[(d.chapter, KEEP)]), [""; 0]);
        assert_eq!(state(&m.home), before);
        m.assert_nothing_new(&package);
    }
}

// Kề ca 2: Sao chép thì bản thảo ở nhà còn nguyên, Chương của máy kia vào thành Chương riêng.
#[test]
fn copying_the_chapter_keeps_the_local_draft() {
    let d = Drafted::new(true, true);
    let m = &d.machines;
    write(&m.home, d.draft, "Viết ở nhà");
    let package = m.package();
    assert_eq!(m.import(&package, &[(d.chapter, COPY)]), [""; 0]);
    d.assert_whole();
    assert_eq!(words(&m.home, d.draft), "Viết ở nhà");
    assert_eq!(doc_row(&m.home, d.draft.doc_id).0, "Nháp");
    assert_eq!(m.home.number("SELECT count(*) FROM chapters"), 2);
}

// Nghiệm thu P-C46 phần 2, ca 3: bản thảo ở nhà đang ở Lưu trữ thì mục khóa như mọi mục Lưu trữ, không có Chương
// rỗng dù chọn gì.
#[test]
fn c03_an_archived_draft_stays_archived() {
    for decision in [None, Some(KEEP), Some(TAKE)] {
        let d = Drafted::new(false, true);
        let m = &d.machines;
        vault_archive(
            &m.home.vault,
            &Editor::new(m.home.vault.clone()),
            VaultArchiveReq {
                op_id: OpId::new(),
                object_id: d.draft.doc_id.0,
                undo_of_op_id: None,
                hide_turns: None,
            },
            80,
            &[],
            &[],
        )
        .unwrap();
        let package = m.package();
        let item = d.item(&package);
        assert_eq!(
            item.take_incoming_blocked.as_deref(),
            Some("field_conflict")
        );
        let before = state(&m.home);
        let decisions: Vec<_> = decision
            .map(|choice| (d.chapter, choice))
            .into_iter()
            .collect();
        let left = m.import(&package, &decisions);
        assert_eq!(
            left.is_empty(),
            decision == Some(KEEP),
            "{decision:?} {left:?}"
        );
        assert_eq!(state(&m.home), before, "{decision:?}");
        d.assert_whole();
        let archived = m
            .home
            .number("SELECT count(*) FROM objects WHERE lifecycle = 'archived'");
        assert_eq!(archived, 1, "{decision:?}");
    }
}

// Kề ca 3 (P-A68 Bất biến 5): Chương vào Lưu trữ ở máy kia. Kho vẫn giữ bản thảo đang dùng, lượt nhập không gãy vì
// lượt Lưu trữ đi cùng Chương bị giữ lại.
#[test]
fn a_chapter_archived_elsewhere_does_not_archive_the_local_draft() {
    for decision in [None, Some(KEEP), Some(TAKE)] {
        let d = Drafted::new(true, true);
        let m = &d.machines;
        vault_archive(
            &m.laptop.vault,
            &Editor::new(m.laptop.vault.clone()),
            VaultArchiveReq {
                op_id: OpId::new(),
                object_id: d.chapter,
                undo_of_op_id: None,
                hide_turns: None,
            },
            80,
            &[],
            &[],
        )
        .unwrap();
        let package = m.package();
        let item = d.item(&package);
        let before = state(&m.home);
        let decisions: Vec<_> = decision
            .map(|choice| (d.chapter, choice))
            .into_iter()
            .collect();
        m.import(&package, &decisions);
        d.assert_whole();
        if decision != Some(TAKE) || !item.take_incoming_allowed {
            assert_eq!(state(&m.home), before, "{decision:?}");
        }
        let archived_draft: i64 = m.home.read(|db| {
            db.query_row(
                "SELECT count(*) FROM objects WHERE object_id = ?1 AND lifecycle <> 'active'",
                [d.draft.doc_id.to_bytes()],
                |row| row.get(0),
            )
        });
        assert_eq!(archived_draft, 0, "{decision:?}");
    }
}

// Kề ca 2, 3: hai máy cùng tạo Chương từ một bản thảo. Bài đã có chỗ ở Chương khác nên mục khóa, không thêm
// Chương rỗng, và lượt nhập không gãy.
#[test]
fn a_draft_turned_into_a_chapter_on_both_machines_stays_in_the_local_one() {
    for text in [false, true] {
        let d = Drafted::new(true, text);
        let m = &d.machines;
        let local = to_chapter(&m.home, d.draft);
        let package = m.package();
        let item = d.item(&package);
        assert_eq!(item.take_incoming_blocked.as_deref(), Some("doc_moved"));
        let before = state(&m.home);
        for decisions in [vec![], vec![(d.chapter, TAKE)], vec![(d.chapter, KEEP)]] {
            let left = m.import(&package, &decisions);
            assert_eq!(
                left.is_empty(),
                decisions == [(d.chapter, KEEP)],
                "{left:?}"
            );
            assert_eq!(state(&m.home), before);
        }
        d.assert_whole();
        assert_eq!(chapter_title(&m.home, local), "Nháp");
        if !text {
            m.assert_nothing_new(&package);
        }
    }
}

// Kề ca 2: bản dịch mà máy kia gắn vào Chương chưa nhận thì đi theo Chương, không thành một bản thảo lạ ở nhà.
#[test]
fn the_translation_of_a_withheld_chapter_waits_with_it() {
    let d = Drafted::new(false, true);
    let m = &d.machines;
    let translation = add_translation(&m.laptop, &[(d.chapter, d.draft)]);
    let package = m.package();
    d.item(&package);
    let before = state(&m.home);
    assert!(!m.import(&package, &[]).is_empty());
    assert_eq!(m.import(&package, &[(d.chapter, KEEP)]), [""; 0]);
    assert_eq!(state(&m.home), before);
    assert_eq!(m.import(&package, &[(d.chapter, TAKE)]), [""; 0]);
    d.assert_became_chapter("Viết thêm sau khi thành Chương");
    assert_eq!(words(&m.home, translation), words(&m.laptop, translation));
}

// Nghiệm thu P-C46 phần 2, ca 4: ngắt sau lô đầu rồi chạy tiếp, hay nhập lại cùng gói bằng lượt mới, thì vẫn một
// Chương và mục đã nhận không bị hỏi lại.
#[test]
fn c04_an_interrupted_import_finishes_with_one_chapter() {
    for resumed in [true, false] {
        let d = Drafted::new(true, true);
        let m = &d.machines;
        let package = m.package();
        let none = RestoreCodecRegistry::default();
        let request = ImportRequest {
            decisions: [(d.chapter, ImportDecision::TakeIncoming)].into(),
            allow_partial: false,
        };
        let cancel = Arc::new(AtomicBool::new(false));
        let flag = Arc::clone(&cancel);
        // Lô đầu vừa bền thì hủy, nên lô cuối không chạy.
        let observer: Arc<dyn Fn(&Vault) + Send + Sync> = Arc::new(move |vault: &Vault| {
            let written: bool = vault
                .read(DbFile::Workspace, |db| {
                    Ok(
                        db.query_row("SELECT EXISTS(SELECT 1 FROM op_item_results)", [], |row| {
                            row.get(0)
                        })?,
                    )
                })
                .unwrap();
            flag.store(written, Ordering::SeqCst);
        });
        m.home.vault.observe_workspace_commits(&observer);
        let job = Uuid::new_v4();
        let staged = stage_import_package(&m.home.vault, &package, job, &none).unwrap();
        let error =
            vault_import_with_cancel(&m.home.vault, staged, &none, &request, &cancel).unwrap_err();
        assert_eq!(error.code, "op.cancelled");
        drop(observer);
        assert_eq!(m.home.number("SELECT count(*) FROM import_receipts"), 0);

        if resumed {
            let staged = stage_import_package(&m.home.vault, &package, job, &none).unwrap();
            vault_import(&m.home.vault, staged, &none, &request).unwrap();
        } else {
            let again = m.preview(&package);
            assert!(again.items.is_empty(), "{:?}", again.items);
            assert_eq!(m.import(&package, &[]), [""; 0]);
        }
        d.assert_became_chapter("Viết thêm sau khi thành Chương");
        assert_eq!(m.home.number("SELECT count(*) FROM chapters"), 2);
        m.assert_nothing_new(&package);
    }
}

/// Bản ghi mô-đun gắn vào Chương, với khóa ngoại thật.
struct Placed {
    id: Uuid,
    chapter: Uuid,
}

impl PackageCodec for Placed {
    fn name(&self) -> &str {
        "test_placed"
    }
    fn capture(&self, _: &Connection, _: &PackageSelection) -> Result<ModuleRecords, AppError> {
        Ok(ModuleRecords {
            records: vec![json!({
                "kind": "test_placed", "codec_version": 1, "id": self.id, "chapter_id": self.chapter,
            })],
            ..Default::default()
        })
    }
    fn reference_targets(&self, _: &Value) -> &'static [(&'static str, &'static str)] {
        &[("chapter_id", "chapter")]
    }
}

impl RestoreCodec for Placed {
    fn name(&self) -> &str {
        PackageCodec::name(self)
    }
    fn reference_targets(&self, _: &Value) -> &'static [(&'static str, &'static str)] {
        &[("chapter_id", "chapter")]
    }
    fn validate(&self, _: &Value) -> Result<(), AppError> {
        Ok(())
    }
    fn load(&self, tx: &Transaction<'_>, records: &[Value]) -> Result<(), AppError> {
        for record in records {
            let chapter: Uuid = record["chapter_id"].as_str().unwrap().parse().unwrap();
            tx.execute("INSERT INTO test_placed VALUES (?1)", [chapter.as_bytes()])?;
        }
        Ok(())
    }
    fn verify(&self, _: &Connection, _: &[Value]) -> Result<(), AppError> {
        Ok(())
    }
}

// Kề ca 2, Bất biến 1: gói còn có bản ghi mô-đun gắn vào Chương đó. Không đem Chương vào thì từ chối trước lô đầu
// và nêu Chương, như P-A89; Nhận hay Sao chép thì bản ghi theo đúng Chương.
#[test]
fn records_placed_in_a_withheld_chapter_are_refused_before_any_write() {
    for decision in [None, Some(KEEP), Some(TAKE), Some(COPY)] {
        let d = Drafted::new(false, true);
        let m = &d.machines;
        sql(
            &m.home,
            "CREATE TABLE test_placed (chapter_id BLOB REFERENCES chapters (chapter_id))",
        );
        let placed = Placed {
            id: Uuid::new_v4(),
            chapter: d.chapter,
        };
        let mut writers = CodecRegistry::default();
        writers.register(&placed).unwrap();
        let mut readers = RestoreCodecRegistry::default();
        readers.register(&placed).unwrap();
        let package = m.laptop.package(m.story, &writers);
        let before = state(&m.home);
        let decisions: Vec<_> = decision
            .map(|choice| (d.chapter, choice))
            .into_iter()
            .collect();
        let result = m
            .home
            .import_with_owner(&package, &readers, &decisions, false);
        if matches!(decision, None | Some(KEEP)) {
            let error = result.unwrap_err();
            let field = &error.fields.as_ref().unwrap()[0];
            assert_eq!(
                (
                    error.code.as_ref(),
                    field.field.as_str(),
                    field.reason_key.as_str()
                ),
                (
                    "conflict.state",
                    format!("chapter:{}", d.chapter).as_str(),
                    "missing_record"
                )
            );
            assert_eq!(state(&m.home), before, "{decision:?}");
            assert_eq!(m.home.number("SELECT count(*) FROM op_item_results"), 0);
        } else {
            result.unwrap();
            d.assert_whole();
            let same: bool = m.home.read(|db| {
                db.query_row(
                    "SELECT chapter_id = ?1 FROM test_placed",
                    [d.chapter.as_bytes()],
                    |row| row.get(0),
                )
            });
            assert_eq!(same, decision == Some(TAKE));
        }
    }
}

/// Nhãn «Sẵn sàng» gắn nơi đăng: nhãn ở phần nền và dòng của M9 dùng chung ID.
fn ready_for_a_target(f: &Fixture, story: StoryId, chapter: Uuid, doc: DocTarget) {
    let target = Uuid::new_v4();
    f.vault
        .write(DbFile::Workspace, |tx| {
            confirm_progress(
                tx,
                &ConfirmProgress {
                    progress_id: None,
                    context_id: doc.context_id,
                    chapter_id: ChapterId(chapter),
                    language_tag: "vi",
                    stage_code: "ready",
                    doc_id: Some(doc.doc_id),
                    revision_id: Some(tx.query_row(
                        "SELECT working_revision_id FROM doc_heads WHERE doc_id = ?1",
                        [doc.doc_id.to_bytes()],
                        |row| row.get(0).map(Uuid::from_bytes),
                    )?),
                    now: 90,
                },
            )?;
            tx.execute(
                "INSERT INTO objects (object_id, kind, owner_part, owner_scope_id, created_utc_ms, updated_utc_ms)
                 VALUES (?1, 'pub_target', 'm09_pub', ?2, 1, 1)",
                params![target.as_bytes(), story.to_bytes()],
            )?;
            tx.execute(
                "INSERT INTO pub_targets (target_id, story_id, name, is_default, created_utc_ms)
                 VALUES (?1, ?2, 'Web', 1, 1)",
                params![target.as_bytes(), story.to_bytes()],
            )?;
            tx.execute(
                "INSERT INTO pub_readiness SELECT progress_id, ?1 FROM work_progress WHERE stage_code = 'ready'",
                [target.as_bytes()],
            )?;
            Ok(())
        })
        .unwrap();
}

// Kề ca trên với codec M9 thật: dòng «Sẵn sàng» của nơi đăng dùng chung ID với nhãn của Chương nên cũng thuộc Chương.
#[test]
fn a_ready_mark_of_a_withheld_chapter_is_refused_before_any_write() {
    for decision in [None, Some(KEEP)] {
        let d = Drafted::new(true, true);
        let m = &d.machines;
        ready_for_a_target(&m.laptop, m.story, d.chapter, d.draft);
        let codec = PubPackageCodec;
        let mut writers = CodecRegistry::default();
        writers.register(&codec).unwrap();
        let mut readers = RestoreCodecRegistry::default();
        readers.register(&codec).unwrap();
        let package = m.laptop.package(m.story, &writers);
        let before = state(&m.home);
        let decisions: Vec<_> = decision
            .map(|choice| (d.chapter, choice))
            .into_iter()
            .collect();
        let error = m
            .home
            .import_with_owner(&package, &readers, &decisions, false)
            .unwrap_err();
        assert_eq!(error.code, "conflict.state", "{error:?}");
        assert_eq!(
            error.fields.unwrap()[0].field,
            format!("chapter:{}", d.chapter)
        );
        assert_eq!(state(&m.home), before, "{decision:?}");
        assert_eq!(m.home.number("SELECT count(*) FROM op_item_results"), 0);
    }
}

// P-G46 ca 7: chưa chọn thì cả Chương bị giữ lại là một mục trong biên nhận, không kể từng bản ghi. Kho chưa có
// Chương nên không có tên ở máy; màn dùng tên lúc xem trước.
#[test]
fn an_undecided_draft_is_one_leftover_chapter() {
    for (text, archived) in [(true, false), (false, false), (true, true)] {
        let d = Drafted::new(true, text);
        if archived {
            vault_archive(
                &d.machines.laptop.vault,
                &Editor::new(d.machines.laptop.vault.clone()),
                VaultArchiveReq {
                    op_id: OpId::new(),
                    object_id: d.chapter,
                    undo_of_op_id: None,
                    hide_turns: None,
                },
                80,
                &[],
                &[],
            )
            .unwrap();
        }
        let package = d.machines.package();
        let import = |decisions: &[(Uuid, &str)]| {
            let status = d
                .machines
                .home
                .import(&package, &CodecRegistry::default(), decisions, false)
                .unwrap()
                .status;
            status.receipt.unwrap()["leftover_items"].clone()
        };
        assert_eq!(
            import(&[]),
            json!([{
                "kind": "chapter", "id": d.chapter, "title": null, "chapter_no": null,
                "story_title": null, "reason": "conflict.state",
            }]),
            "{text} {archived}"
        );
        assert_eq!(import(&[(d.chapter, KEEP)]), json!([]));
    }
}
