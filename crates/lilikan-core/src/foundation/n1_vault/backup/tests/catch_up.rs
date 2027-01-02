use crate::common::error::AppError;
use crate::foundation::n1_vault::package::{ModuleRecords, PackageCodec, PackageSelection};

use super::*;
use crate::foundation::n1_vault::backup::GenerationJournal;
use crate::foundation::n2_library::{
    LibChapterCreateReq, LibStoryCreateReq, lib_chapter_create, lib_story_create,
};
use std::time::Instant;

fn story(f: &Fixture, title: &str, chapters: usize) -> PackageScope {
    let story_id = lib_story_create(&f.vault, LibStoryCreateReq { op_id: OpId::new() }, 1)
        .unwrap()
        .story_id;
    let scope = PackageScope::Story(story_id.0);
    rename(f, scope, title);
    for i in 0..chapters {
        let chapter = lib_chapter_create(
            &f.vault,
            LibChapterCreateReq {
                op_id: OpId::new(),
                story_id,
                context_id: None,
                volume_id: None,
            },
            3,
        )
        .unwrap();
        f.vault
            .write(DbFile::Workspace, |tx| {
                tx.execute(
                    "UPDATE chapters SET title=?1 WHERE chapter_id=?2",
                    params![format!("Chapter {i}"), chapter.chapter_id.0.as_bytes()],
                )?;
                Ok(())
            })
            .unwrap();
    }
    scope
}

pub(super) fn rename(f: &Fixture, scope: PackageScope, title: &str) {
    let PackageScope::Story(id) = scope else {
        unreachable!()
    };
    f.vault
        .write(DbFile::Workspace, |tx| {
            tx.execute(
                "UPDATE stories SET title=?1 WHERE story_id=?2",
                params![title, id.as_bytes()],
            )?;
            Ok(())
        })
        .unwrap();
}

fn auto(f: &Fixture, scope: PackageScope) -> BackupRequest<'_> {
    BackupRequest {
        policy: BackupPolicy::CatchUp,
        ..manual(&f.destination, scope)
    }
}

fn worker(f: &Fixture, scope: PackageScope) -> (BackupGeneration, usize) {
    let mut count = 0;
    let result = Backup::new(&f.vault, f.clock.as_ref())
        .run_observed(
            Uuid::new_v4(),
            &auto(f, scope),
            &CodecRegistry::default(),
            &AtomicBool::new(false),
            &mut |point| {
                if matches!(point, Boundary::Capture(Phase::BeforeSnapshot)) {
                    count += 1;
                }
                Ok(())
            },
            |p| fs2::available_space(p),
        )
        .unwrap();
    (result, count)
}

fn reopen(mut f: Fixture) -> Fixture {
    drop(f.vault);
    f.vault = vault_open_with_clock(
        VaultOpenReq {
            op_id: OpId::new(),
            workspace_directory: f.workspace.to_str().unwrap().into(),
            vault_folder: Some(f.destination.to_str().unwrap().into()),
        },
        f.clock.clone(),
    )
    .unwrap()
    .0;
    f
}

// Nghiệm thu P-A53: đo cùng luồng mở và chạy tuần tự trên hai phiên bản.
#[test]
#[ignore = "20 stories x 100 chapters"]
fn measure_catch_up() {
    let f = Fixture::new();
    let scopes: Vec<_> = (0..20)
        .map(|i| story(&f, &format!("Story {i}"), 100))
        .collect();
    let before: Vec<_> = scopes
        .iter()
        .map(|&s| publish(&f, &auto(&f, s)).id)
        .collect();
    rename(&f, scopes[0], "Changed");
    let start = Instant::now();
    let f = reopen(f);
    let backup = Backup::new(&f.vault, f.clock.as_ref());
    let resumed = backup.after_resume(|| Ok(start.elapsed()), || {}).unwrap();
    let mut captures = 0;
    let mut published = 0;
    for &s in &scopes {
        let (generation, n) = worker(&f, s);
        captures += n;
        published += usize::from(!before.contains(&generation.id));
    }
    eprintln!(
        "resume={resumed:?} drained={:?} examined={} captured={captures} published={published}",
        start.elapsed(),
        scopes.len()
    );
}

fn status(f: &Fixture, s: PackageScope) -> super::super::BackupStatus {
    Backup::new(&f.vault, f.clock.as_ref())
        .status(&auto(f, s), &CodecRegistry::default())
        .unwrap()
}

fn recent(f: &Fixture, a: PackageScope) {
    let PackageScope::Story(id) = a else {
        unreachable!()
    };
    f.vault
        .write(DbFile::Workspace, |tx| {
            tx.execute("DELETE FROM core_events", [])?;
            tx.execute(
                "INSERT INTO core_events(event_kind,scope_id,committed_utc_ms)
                     VALUES('structure.created',?1,1)",
                [id.as_bytes()],
            )?;
            Ok(())
        })
        .unwrap();
}

fn scheduled(f: &Fixture) -> Vec<PackageScope> {
    let b = Backup::new(&f.vault, f.clock.as_ref());
    let mut scopes = Vec::new();
    b.after_resume(
        || Ok(()),
        || {
            scopes = b.automatic_scopes().unwrap();
        },
    )
    .unwrap();
    scopes
}

// Nghiệm thu P-A53 ca 1: sáu lượt chỉ thay đổi A.
#[test]
fn preserves_five_generations() {
    let mut f = Fixture::new();
    let scopes = ["A", "B", "C"].map(|s| story(&f, s, 0));
    for day in 0..5 {
        for s in scopes {
            rename(&f, s, &format!("Day {day}"));
            publish(&f, &auto(&f, s));
        }
    }
    let old = scopes.map(|s| status(&f, s).generations);
    for i in 0..6 {
        rename(&f, scopes[0], &format!("Changed {i}"));
        f = reopen(f);
        for s in scopes {
            publish(&f, &auto(&f, s));
        }
    }
    for (i, s) in scopes.into_iter().enumerate() {
        let actual = status(&f, s);
        assert_eq!(actual.state, BackupState::UpToDate);
        assert_eq!(old[i].len(), 5);
        assert_eq!(actual.generations == old[i], i != 0);
    }
}

struct Timeline;
impl PackageCodec for Timeline {
    fn name(&self) -> &str {
        "m04_tl"
    }
    fn capture(
        &self,
        c: &rusqlite::Connection,
        selection: &PackageSelection,
    ) -> Result<ModuleRecords, AppError> {
        let mut result = ModuleRecords::default();
        let mut q = c.prepare(
            "SELECT scene_id,owner_scope_id,title FROM tl_scenes
                     JOIN objects ON object_id=scene_id",
        )?;
        let mut rows = q.query([])?;
        while let Some(r) = rows.next()? {
            let scope = Uuid::from_bytes(r.get(1)?);
            if selection.contains_scope(scope) {
                result.records.push(serde_json::json!({
                    "kind":"tl_scene","codec_version":1,
                    "id":Uuid::from_bytes(r.get(0)?),
                    "owner_scope_id":scope,"title":r.get::<_,String>(2)?
                }));
            }
        }
        Ok(result)
    }
}

// Nghiệm thu P-A53 ca 2: codec thử đọc cảnh thật, không có sự kiện B.
#[test]
fn eventless_scene() {
    let f = Fixture::new();
    let b = story(&f, "B", 0);
    let a = story(&f, "A", 0);
    let PackageScope::Story(id) = b else {
        unreachable!()
    };
    let scene = Uuid::new_v4();
    f.vault.write(DbFile::Workspace,|tx|{
 tx.execute("INSERT INTO objects(object_id,kind,owner_part,owner_scope_id,created_utc_ms,updated_utc_ms)
                     VALUES(?1,'tl_scene','m04_tl',?2,1,1)",params![scene.as_bytes(),id.as_bytes()])?;
 tx.execute("INSERT INTO tl_scenes(context_id,scene_id,title,created_utc_ms)
                     SELECT context_id,?1,'Before',1 FROM contexts WHERE scope_id=?2",params![scene.as_bytes(),id.as_bytes()])?;
 Ok(())
 }).unwrap();
    let mut codecs = CodecRegistry::default();
    codecs.register(&Timeline).unwrap();
    let run = |s| {
        Backup::new(&f.vault, f.clock.as_ref())
            .run(
                Uuid::new_v4(),
                &auto(&f, s),
                &codecs,
                &AtomicBool::new(false),
            )
            .unwrap()
    };
    let first = run(b);
    recent(&f, a);
    f.vault
        .write(DbFile::Workspace, |tx| {
            assert_eq!(tx.execute("UPDATE tl_scenes SET title='After'", [])?, 1);
            Ok(())
        })
        .unwrap();
    let list = scheduled(&f);
    assert_eq!(list, [a, b]);
    let next = run(list[1]);
    assert_ne!(next.id, first.id);
    assert!(
        open_package(&next.package_directory(), &codecs)
            .unwrap()
            .records
            .iter()
            .any(|r| r["title"] == "After")
    );
}

pub(super) fn save(editor: &Editor, target: DocTarget, text: &str) -> Uuid {
    let initial = editor.ed_doc_open(open_doc(target)).unwrap();
    let token = editor.acquire_edit_rights(target, "primary").unwrap();
    let content = serde_json::json!({
        "type": "doc",
        "content": [{
            "type": "paragraph", "attrs": {"id": "paragraph-1"},
            "content": [{"type": "text", "text": text}]
        }]
    });
    editor
        .ed_doc_save(EdDocSaveReq {
            op_id: OpId::new(),
            target,
            pane_id: "primary".into(),
            edit_token: token,
            expected_rev: initial.revision_id,
            save_kind: SaveKind::SessionEnd,
            content,
        })
        .unwrap()
        .revision_id
}

pub(super) fn draft(f: &Fixture) -> (Editor, DocTarget, PackageScope) {
    let (editor, target) = independent_doc(&f.vault);
    f.vault
        .write(DbFile::Workspace, |tx| {
            tx.execute(
                "UPDATE docs SET title='' WHERE doc_id=?1",
                [target.doc_id.0.as_bytes()],
            )?;
            Ok(())
        })
        .unwrap();
    (editor, target, PackageScope::LibraryItem(target.doc_id.0))
}

// Nghiệm thu P-A53 ca 4: lần đầu có chữ.
#[test]
fn first_backup() {
    let f = Fixture::new();
    let a = story(&f, "A", 0);
    let b = story(&f, "B", 1);
    let (ed, t, d) = draft(&f);
    save(&ed, t, "First");
    recent(&f, a);
    let list = scheduled(&f);
    assert_eq!(list.first(), Some(&a));
    for s in [b, d] {
        assert!(list.contains(&s));
        assert!(publish(&f, &auto(&f, s)).directory.exists());
    }
}

// Nghiệm thu P-A53 ca 5: xét cả lịch sử còn giữ.
#[test]
fn omits_only_strictly_empty() {
    let f = Fixture::new();
    let a = story(&f, "A", 0);
    let (ed, t, d) = draft(&f);
    save(&ed, t, "Text");
    save(&ed, t, "  ");
    let (empty, blank, _) = draft(&f);
    save(&empty, blank, "  ");
    story(&f, "", 0);
    recent(&f, a);
    assert_eq!(scheduled(&f), [a, d]);
}

// Nghiệm thu P-A53 ca 3: hồi quy, xanh trên mã cũ, cùng mốc nhưng đổi dấu Wiki.
#[test]
fn changed_dependency() {
    let f = Fixture::new();
    let b = story(&f, "B", 0);
    let mut req = auto(&f, b);
    req.shared_dependencies = Some(&|_| Ok(Some("7".into())));
    let first = publish(&f, &req);
    req.shared_dependencies = Some(&|_| Ok(Some("8".into())));
    let second = publish(&f, &req);
    assert_eq!(first.commit_seq, second.commit_seq);
    assert_ne!(first.id, second.id);
}

// Nghiệm thu P-A53 ca 7: sau mở lại không chụp, không nâng mốc gói.
#[test]
fn remembers_equal_snapshot() {
    let f = Fixture::new();
    let s = story(&f, "B", 0);
    set_mark(&f.vault, 41);
    let first = publish(&f, &auto(&f, s));
    set_mark(&f.vault, 42);
    let second = worker(&f, s);
    assert_eq!(second.1, 1);
    let f = reopen(f);
    let actual = status(&f, s);
    let covered = actual.coverage.unwrap();
    let (again, n) = worker(&f, s);
    assert_eq!(n, 0);
    assert_eq!(actual.state, BackupState::UpToDate);
    assert_eq!(covered.commit_seq, 42);
    assert_eq!(covered.generation_id, first.id);
    assert_eq!(again, first);
    assert_eq!(second.0, first);
    assert_eq!(
        open_package(&first.package_directory(), &CodecRegistry::default())
            .unwrap()
            .manifest
            .snapshot_commit_seq,
        41
    );
    set_mark(&f.vault, 43);
    assert_eq!(status(&f, s).state, BackupState::Pending);
    assert_eq!(worker(&f, s).1, 1);
}

fn assert_same_package(a: &BackupGeneration, b: &BackupGeneration) {
    let normalized = |g: &BackupGeneration| {
        let mut manifest = open_package(&g.package_directory(), &CodecRegistry::default())
            .unwrap()
            .manifest;
        manifest.package_id = Uuid::nil();
        manifest.snapshot_commit_seq = 0;
        manifest.created_utc_ms = 0;
        manifest
    };
    assert_eq!(normalized(a), normalized(b));
}

// Nghiệm thu P-A53 ca 8: đối chứng gói ở đích thứ hai và lịch sử còn giữ.
#[test]
fn undo_and_revision() {
    let f = Fixture::new();
    let (ed, t, s) = draft(&f);
    let mut req = auto(&f, s);
    req.policy = BackupPolicy::SessionEnd;
    save(&ed, t, "Original");
    let first = publish(&f, &req);
    for title in ["Temp", ""] {
        f.vault
            .write(DbFile::Workspace, |tx| {
                tx.execute(
                    "UPDATE docs SET title=?1 WHERE doc_id=?2",
                    params![title, t.doc_id.0.as_bytes()],
                )?;
                Ok(())
            })
            .unwrap();
    }
    let other = f._directory.0.join("other");
    fs::create_dir(&other).unwrap();
    let copy = publish(
        &f,
        &BackupRequest {
            destination: &other,
            ..auto(&f, s)
        },
    );
    assert_same_package(&first, &copy);
    let same = publish(&f, &req);
    save(&ed, t, "Revision");
    let tip = save(&ed, t, "Original");
    let changed = publish(&f, &req);
    let package = open_package(&changed.package_directory(), &CodecRegistry::default()).unwrap();
    assert!(
        package
            .records
            .iter()
            .any(|r| r["kind"] == "doc_revision" && r["id"] == tip.to_string())
    );
    assert_ne!(changed.id, same.id);
    assert_eq!(first.id, same.id);
}

// Nghiệm thu P-A53 ca 9: hồi quy, xanh trên mã cũ.
#[test]
fn explicit_backups() {
    let f = Fixture::new();
    for policy in [BackupPolicy::Manual, BackupPolicy::FullLibrary] {
        let req = BackupRequest {
            policy,
            ..manual(&f.destination, PackageScope::Library)
        };
        assert_ne!(publish(&f, &req).id, publish(&f, &req).id);
    }
}

// Nghiệm thu P-A53 ca 10: thế hệ hỏng nằm trên một bản giống hệt.
#[test]
fn damaged_current() {
    let f = Fixture::new();
    let s = story(&f, "A", 0);
    let req = manual(&f.destination, s);
    let old = publish(&f, &req);
    let bad = publish(&f, &req);
    assert_same_package(&old, &bad);
    fs::write(bad.package_directory().join("manifest.json"), b"bad").unwrap();
    let next = publish(&f, &auto(&f, s));
    assert_ne!(next.id, old.id);
    assert_ne!(next.id, bad.id);
}

// Nghiệm thu P-A53 ca 6: hủy trong khi so và ngắt trước đổi dấu.
#[test]
fn interrupted_comparison() {
    interrupt(false);
}

#[test]
fn interrupted_marker() {
    interrupt(true);
}

fn interrupt(before: bool) {
    let f = Fixture::new();
    let s = story(&f, "B", 0);
    let req = auto(&f, s);
    let first = publish(&f, &req);
    set_mark(&f.vault, 50);
    publish(&f, &req);
    let marker = backup_root(&f.vault, &req).join("coverage.json");
    let saved = fs::read(&marker).ok();
    let generations = status(&f, s).generations;
    set_mark(&f.vault, 51);
    let cancel = AtomicBool::new(false);
    let mut hit = false;
    let err = Backup::new(&f.vault, f.clock.as_ref())
        .run_observed(
            Uuid::new_v4(),
            &req,
            &CodecRegistry::default(),
            &cancel,
            &mut |p| {
                if matches!(
                    (before, p),
                    (false, Boundary::Comparing) | (true, Boundary::BeforeCoverage)
                ) {
                    hit = true;
                    if before {
                        return Err(AppError::new("op.cancelled"));
                    }
                    cancel.store(true, std::sync::atomic::Ordering::Relaxed);
                }
                Ok(())
            },
            |p| fs2::available_space(p),
        )
        .unwrap_err();
    assert!(hit);
    assert_eq!(err.code, "op.cancelled");
    let f = reopen(f);
    assert_eq!(fs::read(&marker).ok(), saved);
    let old = status(&f, s);
    assert_eq!(old.coverage.unwrap().commit_seq, 50);
    assert_eq!(old.generations, generations);
    assert_eq!(old.state, BackupState::Pending);
    assert_eq!(worker(&f, s), (first, 1));
    assert!(saved.is_some());
}

#[test]
fn journal_only() {
    let f = Fixture::new();
    let s = PackageScope::Library;
    let id = support::source(&f.vault, s).unwrap().vault_id;
    f.vault
        .write(DbFile::Journal, |tx| {
            tx.execute(
                "INSERT INTO journal_info VALUES (1,?1,1,90)
                     ON CONFLICT(singleton) DO UPDATE SET created_utc_ms=90",
                [id.as_bytes()],
            )?;
            Ok(())
        })
        .unwrap();
    let first = publish(&f, &auto(&f, s));
    assert!(matches!(first.journal, GenerationJournal::Present { .. }));
    f.vault
        .write(DbFile::Journal, |tx| {
            tx.execute("UPDATE journal_info SET created_utc_ms=91", [])?;
            Ok(())
        })
        .unwrap();
    set_mark(&f.vault, first.commit_seq + 1);
    assert_eq!(worker(&f, s), (first, 1));
}

// Nghiệm thu P-A53 ca 7: mất, hỏng, tráo dấu đều buộc xét lại.
#[test]
fn untrusted_marker() {
    let f = Fixture::new();
    let s = story(&f, "B", 0);
    let other = story(&f, "A", 0);
    let req = auto(&f, s);
    let first = publish(&f, &req);
    publish(&f, &auto(&f, other));
    set_mark(&f.vault, 50);
    publish(&f, &req);
    publish(&f, &auto(&f, other));
    let path = backup_root(&f.vault, &req).join("coverage.json");
    let foreign = backup_root(&f.vault, &auto(&f, other)).join("coverage.json");
    for case in 0..3 {
        match case {
            0 => {
                if path.exists() {
                    fs::remove_file(&path).unwrap();
                }
            }
            1 => fs::write(&path, b"broken").unwrap(),
            _ => {
                fs::copy(&foreign, &path).unwrap();
            }
        }
        assert_eq!(status(&f, s).state, BackupState::Pending);
        assert_eq!(worker(&f, s), (first.clone(), 1));
    }
}

mod restored;
mod story_defaults;
