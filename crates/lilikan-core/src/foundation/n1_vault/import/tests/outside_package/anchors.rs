//! Nghiệm thu P-A56 qua codec giả và kho thật.
use super::super::resume::{items, reopen};
use super::*;
use crate::common::id::{ContextId, DocId, StoryId};
use crate::foundation::n4_versions::{read_working_revision, write_revision};
use std::sync::{
    Arc,
    atomic::{AtomicBool, AtomicUsize, Ordering},
};

fn chapter(p: &Packages) -> (Uuid, Uuid, Uuid) {
    let v = p.source.vault();
    let c = lib_chapter_create(
        v,
        LibChapterCreateReq {
            op_id: OpId::new(),
            story_id: StoryId(p.b),
            context_id: None,
            volume_id: None,
        },
        25,
    )
    .unwrap()
    .chapter_id
    .0;
    v.read_transaction(DbFile::Workspace, |tx| {
        Ok(tx.query_row(
            "SELECT doc_id,context_id FROM chapter_docs WHERE chapter_id=?",
            [c.as_bytes()],
            |r| Ok((c, Uuid::from_bytes(r.get(0)?), Uuid::from_bytes(r.get(1)?))),
        )?)
    })
    .unwrap()
}
fn counts(t: &Fixture) -> Vec<(String, i64)> {
    t.vault()
        .read_transaction(DbFile::Workspace, |tx| {
            let mut q =
                tx.prepare("SELECT name FROM sqlite_master WHERE type='table' ORDER BY name")?;
            let mut out = vec![];
            for name in q.query_map([], |r| r.get::<_, String>(0))? {
                let n = name?;
                let count =
                    tx.query_row(&format!("SELECT count(*) FROM \"{n}\""), [], |r| r.get(0))?;
                out.push((n, count));
            }
            Ok(out)
        })
        .unwrap()
}
// Nghiệm thu P-A56 ca 1–5. Bộ trống và bộ đúng là hồi quy, xanh trên mã cũ.
#[test]
fn source_bindings() {
    let p = Packages::new(OWNER);
    let (first, d, _) = chapter(&p);
    // N2 dùng lại Chương cuối nếu còn trống.
    p.source
        .vault()
        .write(DbFile::Workspace, |tx| {
            tx.execute(
                "UPDATE chapters SET title='First' WHERE chapter_id=?",
                [first.as_bytes()],
            )?;
            Ok(())
        })
        .unwrap();
    let (_, other, _) = chapter(&p);
    assert_ne!(d, other);
    let a = Uuid::new_v4();
    p.source
        .vault()
        .write(DbFile::Workspace, |tx| {
            tx.execute(
                "INSERT INTO text_anchors SELECT ?1,doc_id,context_id,1,'test','m02_wiki',30
             FROM doc_heads WHERE doc_id=?2",
                params![a.as_bytes(), d.as_bytes()],
            )?;
            tx.execute(
                "INSERT INTO anchor_revisions SELECT ?1,1,doc_id,working_revision_id,
             'p',0,'p',0,NULL,'exact',30 FROM doc_heads WHERE doc_id=?2",
                params![a.as_bytes(), d.as_bytes()],
            )?;
            Ok(())
        })
        .unwrap();
    let good = json!({"anchor_id":a,"binding_no":1,"doc_id":d});
    let bad = json!({"anchor_id":a,"binding_no":99,"doc_id":d});
    let partial = json!({"anchor_id":a,"doc_id":d});
    let mut missed = vec![];
    for (case, parts, valid) in [
        ("missing binding", json!([bad]), false),
        (
            "wrong doc",
            json!([{"anchor_id":a,"binding_no":1,"doc_id":other}]),
            false,
        ),
        ("bad second", json!([good, bad]), false),
        ("partial second", json!([good, partial]), false),
        ("wrong revision doc", json!([good]), false),
        ("empty", json!([{}]), true),
        ("valid", json!([good]), true),
        ("legacy", json!([bad]), true),
    ] {
        let mut row = profile(Z, p.b);
        row["parts"] = parts;
        let path = p.capture(PackageScope::Story(p.b), vec![row]);
        // Codec ghi chưa khai bộ. Đổi riêng Doc và revision của lần gắn,
        // giữ cả hai ID hợp lệ để phép kiểm revision độc lập vẫn qua.
        if case == "wrong revision doc" {
            let file = "records/references/000001.jsonl";
            let rev = p
                .source
                .vault()
                .read_transaction(DbFile::Workspace, |tx| {
                    Ok(tx.query_row(
                        "SELECT working_revision_id FROM doc_heads WHERE doc_id=?",
                        [other.as_bytes()],
                        |r| Ok(Uuid::from_bytes(r.get(0)?)),
                    )?)
                })
                .unwrap();
            let mut bytes = vec![];
            let mut changed = false;
            for line in fs::read_to_string(path.join(file)).unwrap().lines() {
                let mut record: Value = serde_json::from_str(line).unwrap();
                if record["kind"] == "anchor_revision" {
                    record["doc_id"] = json!(other);
                    record["revision_id"] = json!(rev);
                    changed = true;
                }
                serde_json::to_writer(&mut bytes, &record).unwrap();
                bytes.push(b'\n');
            }
            assert!(changed);
            rewrite(&path, file, "records", &bytes);
        }
        let zip = super::super::zip_cases::archive_package(&p.source, &path);
        let codec = Fake {
            check_bindings: case != "legacy",
            ..Default::default()
        };
        let mut writers = CodecRegistry::default();
        writers.register(&codec).unwrap();
        for route in 0..4 {
            let t = target();
            let before = counts(&t);
            let result = match route {
                0 | 1 => vault_import_preview(
                    t.vault(),
                    if route == 0 { &path } else { &zip },
                    &writers,
                    &readers(&codec),
                )
                .map(drop),
                2 => import(t.vault(), &path, &codec).map(drop),
                _ => restore(&t, &path, &codec).map(drop),
            };
            if !valid {
                if result.as_ref().err().map(|e| e.code.as_ref()) != Some("io.unreadable")
                    || counts(&t) != before
                    || t.root.join("restored").exists()
                {
                    missed.push((case, route, result));
                }
            } else {
                result.unwrap();
            }
        }
    }
    assert!(missed.is_empty(), "{missed:?}");
}

#[derive(Clone, Copy, Debug)]
enum Choice {
    Direct,
    Chapter,
    Story,
    Override,
    Equal,
    New,
    Take,
    Copy,
}
fn outcome_case(choice: Choice, resume: bool) {
    use Choice::*;
    use ImportDecision::*;
    let source = target();
    let b = story(source.vault());
    let p = Packages {
        source,
        a: b,
        b,
        owner: OWNER.into(),
    };
    let (c, d, x) = chapter(&p);
    let mut t = target();
    let codec = Fake::default();
    let head = |f: &Fixture, id| {
        f.vault()
            .read_transaction(DbFile::Workspace, |tx| {
                read_working_revision(tx, ContextId(x), DocId(id))
            })
            .unwrap()
    };
    let incoming = head(&p.source, d);
    if !matches!(choice, New) {
        let path = p.capture(PackageScope::Story(b), vec![]);
        import(t.vault(), &path, &codec).unwrap();
        if !matches!(choice, Equal) {
            let old = head(&t, d);
            let blob =
                ContentBlob::from_content(json!({"type":"doc","attrs":{"label":"Local"}})).unwrap();
            t.vault()
                .write(DbFile::Workspace, |tx| {
                    write_revision(tx, &old, Uuid::new_v4(), &blob, "manual", 50)
                })
                .unwrap();
            assert_ne!(head(&t, d).content_key, incoming.content_key);
        }
    }
    let local = (!matches!(choice, New)).then(|| head(&t, d).revision_id);
    seed(
        p.source.vault(),
        Z,
        KIND,
        OWNER,
        Some(b),
        "active",
        "present",
    );
    let mut row = profile(Z, b);
    row["subject"] = json!(d);
    let path = p.capture(PackageScope::Story(b), vec![row]);
    let decisions = match choice {
        Direct => vec![(d, KeepLocal)],
        Chapter | New => vec![(c, KeepLocal)],
        Story => vec![(b, KeepLocal)],
        Override => vec![(c, KeepLocal), (d, TakeIncoming)],
        Equal => vec![],
        Take => vec![(d, TakeIncoming)],
        Choice::Copy => vec![(d, ImportDecision::Copy)],
    };
    let req = ImportRequest {
        decisions: decisions.into_iter().collect(),
        allow_partial: matches!(choice, Story),
    };
    let registry = readers(&codec);
    let job = Uuid::new_v4();
    let stage = |t: &Fixture| stage_import_package(t.vault(), &path, job, &registry).unwrap();
    let mut prior = vec![];
    if resume {
        let staged = stage(&t);
        let cancel = Arc::new(AtomicBool::new(false));
        let flag = cancel.clone();
        t.vault()
            .write(DbFile::Workspace, |tx| {
                tx.execute_batch("CREATE TEMP TABLE cancel_test(value INTEGER)")?;
                let commits = AtomicUsize::new(0);
                tx.commit_hook(Some(move || {
                    // Cài hook, xếp việc, mở lượt chạy rồi mới commit lõi.
                    if commits.fetch_add(1, Ordering::SeqCst) == 3 {
                        flag.store(true, Ordering::SeqCst);
                    }
                    false
                }))?;
                Ok(())
            })
            .unwrap();
        let e = vault_import_with_cancel(t.vault(), staged, &registry, &req, &cancel).unwrap_err();
        assert_eq!(e.code, "op.cancelled");
        reopen(&mut t);
        prior = items(&t, job);
        let expected = if matches!(choice, Equal) {
            "reuse"
        } else {
            "keep_local"
        };
        let count:i64=t.vault().read_transaction(DbFile::Workspace,|tx|Ok(tx.query_row(
            "SELECT count(*) FROM op_item_results WHERE job_id=?1 AND target_kind='doc_head'
             AND target_id=?2 AND result=?3",params![job.as_bytes(),d.as_bytes(),expected],|r|r.get(0))?)).unwrap();
        assert_eq!(count, 1);
        assert!(codec.loaded.lock().unwrap().is_empty());
    }
    vault_import(t.vault(), stage(&t), &registry, &req).unwrap();
    let after = items(&t, job);
    for item in prior {
        assert!(after.contains(&item));
    }
    assert_eq!(*codec.loaded.lock().unwrap(), vec![Z]);
    let answers = codec.answers.lock().unwrap();
    assert_eq!(answers.len(), 1);
    let (id, kept) = answers[0];
    assert_eq!(id != d, matches!(choice, Choice::Copy));
    let result = head(&t, id);
    if matches!(choice, Direct | Chapter | Story) {
        assert_eq!(Some(result.revision_id), local);
    } else {
        assert_eq!(result.content_key, incoming.content_key);
    }
    assert_eq!(
        kept,
        matches!(choice, Direct | Chapter),
        "{choice:?} resume={resume}"
    );
}
// Nghiệm thu P-A56 ca 6.
#[test]
fn direct_keep() {
    outcome_case(Choice::Direct, false)
}
// Nghiệm thu P-A56 ca 7.
#[test]
fn chapter_keep() {
    outcome_case(Choice::Chapter, false)
}
// Nghiệm thu P-A56 ca 8 và các biên ưu tiên.
#[test]
fn other_choices() {
    for ch in [
        Choice::Equal,
        Choice::Take,
        Choice::Copy,
        Choice::Override,
        Choice::New,
        Choice::Story,
    ] {
        outcome_case(ch, false)
    }
}
// Nghiệm thu P-A56 ca 9.
#[test]
fn resumed_direct_keep() {
    outcome_case(Choice::Direct, true)
}
// Nghiệm thu P-A56 ca 9 qua Chương.
#[test]
fn resumed_chapter_keep() {
    outcome_case(Choice::Chapter, true)
}

// Nghiệm thu P-A56 ca 9, đầu dùng lại không biến thành giữ sau ngắt.
#[test]
fn resumed_reuse() {
    outcome_case(Choice::Equal, true)
}
