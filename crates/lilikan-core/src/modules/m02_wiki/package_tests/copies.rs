//! Nghiệm thu P-M79 trên gói và giao dịch nhập thật.
use super::super::{
    lifecycle::{
        merge_profiles, merge_profiles_with_hooks, purge_profile, undo_merge, undo_merge_with_hooks,
    },
    profile::archive_profile,
    tests::set_wiki_level,
};
use super::*;
use crate::{
    common::breakpoint::{is_breakpoint, with_breakpoints},
    contracts::profile_merge::{MergePart, MergeSurvey, ProfileMerge, ProfileMergeHook},
    foundation::n1_vault::{
        archive::{ArchiveOperation, archive, restore},
        import::ImportLoadContext,
    },
};
use ImportDecision::{Copy, KeepLocal};
use std::{num::NonZeroUsize, sync::Mutex};

fn pair() -> (Fixture, Uuid) {
    let f = Fixture::new();
    let s = f.story();
    f.write(|tx| {
        profile(tx, s, H, "Hạnh")?;
        profile(tx, s, Y, "Ông Sáu")
    });
    (f, s)
}
fn rich() -> (Fixture, Uuid) {
    let (f, s) = pair();
    f.write(|tx| {
        names_and_tag(tx, s, H)?;
        ref_field(tx, s, Y)?;
        blood_group(tx, s, H, SOURCE_OPTION, "AB")
    });
    (f, s)
}
fn copy(f: &Fixture, s: Uuid) {
    f.import_job(&f.capture(s, &WikiCodec), Some((s, Copy)), Uuid::new_v4())
        .unwrap();
}
fn id(f: &Fixture, sql: &str, arg: Uuid) -> Uuid {
    f.read(|db| db.query_row(sql, [arg.as_bytes()], |r| r.get(0).map(Uuid::from_bytes)))
}
fn other(f: &Fixture, s: Uuid) -> Uuid {
    id(f, "SELECT story_id FROM stories WHERE story_id<>?1", s)
}
fn hanh(f: &Fixture, s: Uuid) -> Uuid {
    id(
        f,
        "SELECT profile_id FROM wiki_profiles JOIN objects ON object_id=profile_id WHERE owner_scope_id=?1 AND title='Hạnh'",
        s,
    )
}
fn check_pair(f: &Fixture, s: Uuid) {
    assert_eq!(hanh(f, s), H);
    assert_ne!(hanh(f, other(f, s)), H);
    assert_eq!(
        f.count(
            "SELECT count(*) FROM (SELECT owner_scope_id FROM objects
        WHERE kind='wiki_profile' GROUP BY owner_scope_id HAVING count(*)=2)"
        ),
        2
    );
}
fn reopen(f: Fixture) -> Fixture {
    let Fixture { vault, root } = f;
    drop(vault);
    Fixture {
        vault: Vault::open(root.0.join("workspace")).unwrap(),
        root,
    }
}
// Ca 1
#[test]
fn plain_profiles_belong_to_new_story() {
    let (f, s) = pair();
    copy(&f, s);
    check_pair(&reopen(f), s);
}
#[test]
fn editing_alias_after_reopen_leaves_original_unchanged() {
    let (f, s) = rich();
    copy(&f, s);
    let f = reopen(f);
    check_pair(&f, s);
    let h = hanh(&f, other(&f, s));
    f.write(|tx| {
        assert_eq!(
            tx.execute(
                "UPDATE wiki_names SET name_text='Khác' WHERE profile_id=?1 AND name_text='Hạt'",
                [h.as_bytes()]
            )?,
            1
        );
        Ok(())
    });
    assert_eq!(
        f.count("SELECT count(*) FROM wiki_names WHERE name_text='Hạt'"),
        1
    );
}
// Ca 2
#[test]
fn only_local_reference_changes() {
    let (f, s) = pair();
    let l = f.library();
    let lamp = Uuid::new_v4();
    f.write(|tx| {
        profile(tx, l, lamp, "Đèn bão")?;
        add_shared_ref(tx, s, lamp, "wiki_profile", 1)?;
        ref_field(tx, s, Y)?;
        tx.execute(
            "INSERT INTO wiki_attribute_refs VALUES (?1,1,?2,'wiki_profile')",
            params![FIELD.as_bytes(), lamp.as_bytes()],
        )?;
        Ok(())
    });
    copy(&f, s);
    let t = other(&f, s);
    assert_eq!(
        id(
            &f,
            "SELECT target_id FROM wiki_attributes JOIN wiki_attribute_refs USING(attribute_id) WHERE profile_id=?1 AND wiki_attribute_refs.position=1",
            hanh(&f, t)
        ),
        lamp
    );
    assert_eq!(
        f.count(
            "SELECT count(*) FROM wiki_attribute_refs r
        JOIN wiki_attributes a USING(attribute_id)
        JOIN objects p ON p.object_id=a.profile_id JOIN objects q ON q.object_id=r.target_id
        WHERE p.owner_scope_id=q.owner_scope_id"
        ),
        2
    );
    assert_eq!(f.count("SELECT count(*) FROM scope_shared_refs"), 2);
}
// Ca 3
#[test]
fn catalogs() {
    let (f, s) = rich();
    f.write(|tx| {
        tx.execute(
                "INSERT INTO wiki_type_catalog(scope_id,type_code,name) VALUES(?1,'linh_thu','Linh thú')",
                [s.as_bytes()])?;
        tx.execute(
                "INSERT INTO wiki_profile_types VALUES(?1,'linh_thu')",
                [H.as_bytes()])?;
        tx.execute(
                "INSERT INTO wiki_sections(profile_id,section_code,parent_section_code) VALUES(?1,'child','appearance')",
                [H.as_bytes()])?;
        Ok(())
    });
    copy(&f, s);
    let t = other(&f, s);
    let h = hanh(&f, t);
    let (_, _, o, label) = read_blood_group(&f, h);
    assert_ne!(o, SOURCE_OPTION);
    assert_eq!(label, "AB");
    assert_eq!(
        id(
            &f,
            "SELECT scope_id FROM wiki_type_catalog WHERE scope_id=?1 AND type_code='linh_thu'",
            t
        ),
        t
    );
    assert_eq!(
        id(
            &f,
            "SELECT scope_id FROM wiki_tags JOIN wiki_tag_links USING(tag_id) WHERE profile_id=?1",
            h
        ),
        t
    );
    assert_eq!(
        f.count("SELECT count(*) FROM wiki_sections WHERE parent_section_code='appearance'"),
        2
    );
}
// Ca 5
#[test]
fn empty_vault_receives_only_copy() {
    let (f, s) = rich();
    let g = Fixture::new();
    g.import_job(&f.capture(s, &WikiCodec), Some((s, Copy)), Uuid::new_v4())
        .unwrap();
    assert_eq!(g.count("SELECT count(*) FROM stories"), 1);
    assert_ne!(hanh(&g, other(&g, s)), H);
    assert_eq!(g.count("SELECT count(*) FROM wiki_names"), 3);
}
// Ca 6
#[test]
fn copying_only_profile_reuses_scope_data() {
    let (f, s) = rich();
    let p = f.capture(s, &WikiCodec);
    let mut codecs = RestoreCodecRegistry::default();
    codecs.register(&WikiCodec).unwrap();
    let staged = stage_import_package(&f.vault, &p, Uuid::new_v4(), &codecs).unwrap();
    vault_import(
        &f.vault,
        staged,
        &codecs,
        &ImportRequest {
            decisions: [(s, KeepLocal), (H, Copy)].into_iter().collect(),
            allow_partial: false,
        },
    )
    .unwrap();
    let h = id(
        &f,
        "SELECT profile_id FROM wiki_profiles WHERE profile_id<>?1 AND title='Hạnh'",
        H,
    );
    assert_eq!(read_blood_group(&f, h).2, SOURCE_OPTION);
    assert_eq!(f.count("SELECT count(*) FROM wiki_tags"), 1);
    assert_eq!(
        id(
            &f,
            "SELECT target_id FROM wiki_attributes JOIN wiki_attribute_refs USING(attribute_id) WHERE profile_id=?1",
            h
        ),
        Y
    );
    assert_eq!(f.count("SELECT count(*) FROM wiki_names"), 6);
}
fn snapshot(f: &Fixture, h: Uuid) -> Vec<Uuid> {
    f.read(|db| {
        db.prepare(
            "SELECT name_id FROM wiki_names WHERE profile_id=?1
             UNION ALL SELECT attribute_id FROM wiki_attributes WHERE profile_id=?1
             UNION ALL SELECT tag_id FROM wiki_tag_links WHERE profile_id=?1
             UNION ALL SELECT option_id FROM wiki_attribute_options JOIN objects
               ON scope_id=owner_scope_id WHERE object_id=?1 ORDER BY 1",
        )?
        .query_map([h.as_bytes()], |r| r.get(0).map(Uuid::from_bytes))?
        .collect()
    })
}
// Ca 7
#[test]
fn resume_keeps_committed_ids() {
    let (f, s) = rich();
    let p = f.capture(s, &WikiCodec);
    let job = Uuid::new_v4();
    let run = |g: &Fixture| g.import_job(&p, Some((s, Copy)), job);
    let g = Fixture::restore(&p, &WikiCodec).unwrap();
    let control = Fixture::restore(&p, &WikiCodec).unwrap();
    // N1 tính ID bản sao từ cả ID kho đích, gói, quyết định và job.
    let vault_id = g.read(|db| {
        db.query_row("SELECT vault_id FROM vault_info", [], |r| {
            r.get::<_, [u8; 16]>(0)
        })
    });
    control.write(|tx| {
        tx.execute("UPDATE vault_info SET vault_id=?1", [vault_id])?;
        Ok(())
    });
    let before = snapshot(&g, H);
    let point = "import.after_batch_commit";
    let (result, _) =
        with_breakpoints(&[(point, NonZeroUsize::new(2).unwrap())], || run(&g)).unwrap();
    let err = result.unwrap_err();
    assert!(is_breakpoint(&err, point), "{err:?}");
    assert_ne!(g.vault.job_status(job).unwrap().phase, JobPhase::Done);
    let ids = |db: &Fixture| snapshot(db, hanh(db, other(db, s)));
    let committed = ids(&g);
    assert_eq!(committed.len(), 7);
    assert_eq!(before, snapshot(&g, H));
    run(&g).unwrap();
    run(&control).unwrap();
    assert_eq!(committed, ids(&g));
    assert_eq!(committed, ids(&control));
    assert_eq!(before, snapshot(&g, H));
    check_pair(&g, s);
}
// Ca 8
#[test]
fn separate_jobs_create_disjoint_copies() {
    let (f, s) = rich();
    let p = f.capture(s, &WikiCodec);
    let before = snapshot(&f, H);
    let mut seen = std::collections::BTreeSet::from([H]);
    let mut children = before.clone();
    for _ in 0..2 {
        f.import_job(&p, Some((s, Copy)), Uuid::new_v4()).unwrap();
        assert_eq!(before, snapshot(&f, H));
        let profiles: Vec<Uuid> = f.read(|db| {
            db.prepare("SELECT profile_id FROM wiki_profiles WHERE title='Hạnh'")?
                .query_map([], |r| r.get(0).map(Uuid::from_bytes))?
                .collect()
        });
        let added = profiles
            .into_iter()
            .filter(|h| seen.insert(*h))
            .collect::<Vec<_>>();
        assert_eq!(added.len(), 1);
        let ids = snapshot(&f, added[0]);
        assert_eq!(ids.len(), 7);
        assert!(ids.iter().all(|id| !children.contains(id)));
        children.extend(ids);
    }
    assert_eq!(
        f.count("SELECT count(DISTINCT owner_scope_id) FROM objects WHERE kind='wiki_profile'"),
        3
    );
    assert_eq!(f.count("SELECT count(*) FROM wiki_names"), 9);
    assert_eq!(
        f.count("SELECT count(*) FROM wiki_attribute_options WHERE attribute_code='blood_group'"),
        3
    );
}
// Ca 9
#[test]
fn roundtrip() {
    let (f, s) = rich();
    copy(&f, s);
    check_pair(
        &Fixture::restore(
            &f.capture_scope(PackageScope::Library, &WikiCodec),
            &WikiCodec,
        )
        .unwrap(),
        s,
    );
}
// Ca 10
#[test]
fn reviews() {
    for purged in [false, true] {
        let (f, s, _) = source_with_ref(false, !purged, purged);
        let g = Fixture::restore(&f.capture(s, &WikiCodec), &WikiCodec).unwrap();
        let old = id(&g, "SELECT item_id FROM review_queue WHERE scope_id=?1", s);
        copy(&g, s);
        assert_eq!(
            id(&g, "SELECT item_id FROM review_queue WHERE scope_id=?1", s),
            old
        );
        assert_ne!(
            id(
                &g,
                "SELECT item_id FROM review_queue WHERE scope_id=?1",
                other(&g, s)
            ),
            old
        );
    }
}
// Ca 11
#[test]
fn body_cover() {
    let (f, s) = pair();
    let doc = f.body(s);
    let cover = f.cover(s);
    f.write(|tx| {
        tx.execute(
            "UPDATE wiki_profiles SET body_doc_id=?2,cover_asset_id=?3 WHERE profile_id=?1",
            params![H.as_bytes(), doc.doc_id.to_bytes(), cover.as_bytes()],
        )?;
        Ok(())
    });
    copy(&f, s);
    let h = hanh(&f, other(&f, s));
    assert_ne!(
        id(
            &f,
            "SELECT body_doc_id FROM wiki_profiles WHERE profile_id=?1",
            h
        ),
        doc.doc_id.0
    );
    assert_ne!(
        id(
            &f,
            "SELECT cover_asset_id FROM wiki_profiles WHERE profile_id=?1",
            h
        ),
        cover
    );
}
fn enable(f: &Fixture, s: Uuid) {
    for scope in [
        ScopeTarget::Library(LibraryId(f.library())),
        ScopeTarget::Story(StoryId(s)),
    ] {
        set_wiki_level(&f.vault, scope, ModuleLevel::Basic);
    }
}
fn op(root: Uuid, now: i64) -> ArchiveOperation<'static> {
    ArchiveOperation {
        op_id: OpId::new(),
        root_object_id: root,
        reason: None,
        now,
    }
}
// Ca 4
#[test]
fn merges() {
    for purged in [false, true] {
        let (f, s) = pair();
        enable(&f, s);
        let x = Uuid::new_v4();
        let l = f.library();
        f.write(|tx| {
            profile(tx, s, x, "X")?;
            ref_field(tx, s, x)?;
            let z = Uuid::new_v4();
            profile(tx, l, z, "Z")?;
            tx.execute(
                "INSERT INTO wiki_attribute_defs(scope_id,attribute_code,name,value_kind,ref_kind,created_utc_ms)
                 VALUES(?1,'contact','Liên hệ','ref','wiki_profile',1)",
                [l.as_bytes()])?;
            tx.execute(
                "INSERT INTO wiki_attributes VALUES (?1,?2,'appearance','contact','[]',0,7)",
                params![Uuid::new_v4().as_bytes(),z.as_bytes()])?;
            tx.execute(
                "INSERT INTO wiki_attribute_refs SELECT attribute_id,0,?1,'wiki_profile' FROM wiki_attributes
                 WHERE profile_id=?2",
                params![x.as_bytes(),z.as_bytes()])?;
            Ok(())
        });
        let old = merge_profiles(&f.vault, OpId::new(), x, Y, 8).unwrap();
        if purged {
            archive_profile(&f.vault, &op(Y, 9)).unwrap();
            purge_profile(&f.vault, &op(Y, 10)).unwrap();
        }
        copy(&f, s);
        let new = id(
            &f,
            "SELECT merge_id FROM wiki_merges WHERE merge_id<>?1",
            old,
        );
        let dest = id(
            &f,
            "SELECT to_profile_id FROM wiki_redirects WHERE merge_id=?1",
            new,
        );
        assert_eq!(dest == Y, purged);
        if !purged {
            let t = other(&f, s);
            enable(&f, t);
            let source = id(
                &f,
                "SELECT from_profile_id FROM wiki_redirects WHERE merge_id=?1",
                new,
            );
            undo_merge(&f.vault, new, 15).unwrap();
            assert_eq!(
                id(
                    &f,
                    "SELECT target_id FROM wiki_attribute_refs JOIN wiki_attributes USING(attribute_id) WHERE profile_id=?1",
                    hanh(&f, t)
                ),
                source
            );
            assert_eq!(f.count("SELECT count(*) FROM wiki_redirects"), 1);
            assert_eq!(f.count("SELECT count(*) FROM wiki_attribute_refs WHERE target_id IN (SELECT to_profile_id FROM wiki_redirects)"),2);
        }
    }
}
// Ca 12
#[test]
fn archived() {
    for whole in [false, true] {
        let (f, s) = rich();
        let root = if whole { s } else { H };
        let a = op(root, 31);
        f.write(|tx| archive(tx, &a, if whole { &[H, Y] } else { &[] }));
        copy(&f, s);
        let t = other(&f, s);
        let h = hanh(&f, t);
        let row = || f.vault.read_object(h).unwrap().unwrap();
        assert_eq!(row().lifecycle, "archived");
        assert_ne!(row().archive_op_id, Some(a.op_id.0));
        f.write(|tx| restore(tx, &op(if whole { t } else { h }, 32), |_, _| Ok(())));
        assert_eq!(row().lifecycle, "active");
        assert_eq!(snapshot(&f, h).len(), 7);
        assert_eq!(
            f.vault.read_object(H).unwrap().unwrap().archive_op_id,
            Some(a.op_id.0)
        );
    }
}
// Ca 13
#[test]
fn merge_times_survive_copy() {
    let (f, s) = pair();
    enable(&f, s);
    let x = Uuid::new_v4();
    f.write(|tx| profile(tx, s, x, "X"));
    for (p, time) in [(x, 11), (Y, 15)] {
        merge_profiles(&f.vault, OpId::new(), p, H, time).unwrap();
    }
    copy(&f, s);
    let h = hanh(&f, other(&f, s));
    let times: Vec<i64> = f.read(|db| {
        db.prepare("SELECT merged_utc_ms FROM wiki_merges WHERE kept_profile_id=?1 ORDER BY 1")?
            .query_map([h.as_bytes()], |r| r.get(0))?
            .collect()
    });
    assert_eq!(times, [11, 15]);
}
// Ca 7 không có hàng con để mã cũ cũng đi qua commit Wiki trước khi phát hiện sai chủ.
#[test]
fn resume_plain() {
    let (f, s) = pair();
    let p = f.capture(s, &WikiCodec);
    let job = Uuid::new_v4();
    let run = || f.import_job(&p, Some((s, Copy)), job);
    let point = "import.after_batch_commit";
    let (result, _) = with_breakpoints(&[(point, NonZeroUsize::new(2).unwrap())], run).unwrap();
    assert!(is_breakpoint(&result.unwrap_err(), point));
    assert_ne!(f.vault.job_status(job).unwrap().phase, JobPhase::Done);
    assert_eq!(f.count("SELECT count(*) FROM wiki_profiles"), 4);
    run().unwrap();
    check_pair(&f, s);
}

// Ca kề 4. Khi chỉ chép nguồn đã gộp, hồ sơ giữ lại không có trong lô nạp.
#[test]
fn copied_merge_source_redirects_to_original_destination() {
    let (f, s) = pair();
    enable(&f, s);
    let old = merge_profiles(&f.vault, OpId::new(), H, Y, 8).unwrap();
    let path = f.capture(s, &WikiCodec);
    f.import(&path, Some(Copy)).unwrap();
    let new = id(
        &f,
        "SELECT merge_id FROM wiki_merges WHERE merge_id<>?1",
        old,
    );
    assert_eq!(
        id(
            &f,
            "SELECT to_profile_id FROM wiki_redirects WHERE merge_id=?1",
            new
        ),
        Y
    );
    assert_ne!(
        id(
            &f,
            "SELECT from_profile_id FROM wiki_redirects WHERE merge_id=?1",
            new
        ),
        H
    );
    assert_eq!(f.count("SELECT count(*) FROM wiki_redirects"), 2);
}

// R1, ca 4 × 6. Nguồn gộp chưa chép chỉ có một đích và một nhật ký gốc.
#[test]
fn review_kept_only() {
    let (f, s) = pair();
    enable(&f, s);
    let original = merge_profiles(&f.vault, OpId::new(), Y, H, 8).unwrap();
    let path = f.capture(s, &WikiCodec);
    f.import_job(&path, Some((H, Copy)), Uuid::new_v4())
        .unwrap();
    let f = reopen(f);
    assert_eq!(f.count("SELECT count(*) FROM wiki_profiles"), 3);
    assert_eq!(f.count("SELECT count(*) FROM wiki_redirects"), 1);
    assert_eq!(f.count("SELECT count(*) FROM wiki_merges"), 1);
    assert_eq!(
        id(
            &f,
            "SELECT to_profile_id FROM wiki_redirects WHERE from_profile_id=?1",
            Y
        ),
        H
    );
    assert_eq!(
        id(
            &f,
            "SELECT merge_id FROM wiki_redirects JOIN wiki_merges USING(merge_id)
                WHERE from_profile_id=?1 AND merged_profile_id=from_profile_id
                  AND kept_profile_id=to_profile_id AND undone_utc_ms IS NULL",
            Y
        ),
        original
    );
    assert_eq!(
        id(
            &f,
            "SELECT owner_scope_id FROM objects JOIN wiki_profiles ON object_id=profile_id
                WHERE profile_id<>?1 AND title='Hạnh'",
            H
        ),
        s
    );
}

// Nghiệm thu P-A75 ca 11. Mỗi điểm nối ghi hai hồ sơ và một ID ngoài gói vào nhật ký.
struct Hook(&'static str, Mutex<Vec<Value>>);
impl ProfileMergeHook for Hook {
    fn part(&self) -> &'static str {
        self.0
    }
    fn survey(
        &self,
        _: &Transaction<'_>,
        _: Uuid,
        _: Uuid,
        _: &mut MergeSurvey,
    ) -> Result<(), AppError> {
        Ok(())
    }
    fn holdings(&self, _: &Transaction<'_>, _: Uuid) -> Result<Vec<&'static str>, AppError> {
        Ok(Vec::new())
    }
    fn merge(&self, _: &Transaction<'_>, op: &ProfileMerge) -> Result<MergePart, AppError> {
        Ok(MergePart {
            log: json!([op.source, op.destination, Uuid::nil()]),
            duplicates: Vec::new(),
            needs_review: Vec::new(),
        })
    }
    fn undo(&self, _: &Transaction<'_>, _: &ProfileMerge, log: &Value) -> Result<(), AppError> {
        self.1.lock().unwrap().push(log.clone());
        Ok(())
    }
}
struct PartCodec {
    name: &'static str,
    remaps: bool,
}
impl RestoreCodec for PartCodec {
    fn name(&self) -> &str {
        self.name
    }
    fn validate(&self, _: &Value) -> Result<(), AppError> {
        Ok(())
    }
    fn load(&self, _: &Transaction<'_>, _: &[Value]) -> Result<(), AppError> {
        Ok(())
    }
    fn verify(&self, _: &Connection, _: &[Value]) -> Result<(), AppError> {
        Ok(())
    }
    fn remap_merge_part(
        &self,
        log: &Value,
        ids: &dyn Fn(Uuid) -> Option<Uuid>,
    ) -> Result<Option<Value>, AppError> {
        let log: Vec<Uuid> = serde_json::from_value(log.clone()).unwrap();
        Ok(self.remaps.then(|| {
            json!(
                log.into_iter()
                    .map(|id| ids(id).unwrap_or(id))
                    .collect::<Vec<_>>()
            )
        }))
    }
}
#[test]
fn a75_merge_parts_follow_their_codec() {
    let (f, s) = pair();
    enable(&f, s);
    let hooks = ["mapped", "silent", "missing"].map(|part| Hook(part, Mutex::default()));
    let hooks: Vec<&dyn ProfileMergeHook> = hooks.iter().map(|h| h as _).collect();
    let old = merge_profiles_with_hooks(&f.vault, OpId::new(), Y, H, 8, &hooks)
        .unwrap()
        .merge_id;
    let log = |merge: Uuid| -> Value {
        f.read(|db| {
            db.query_row(
                "SELECT moved_links FROM wiki_merges WHERE merge_id=?1",
                [merge.as_bytes()],
                |r| r.get::<_, String>(0),
            )
        })
        .parse()
        .unwrap()
    };
    let before = log(old);
    let mapped = PartCodec {
        name: "mapped",
        remaps: true,
    };
    let silent = PartCodec {
        name: "silent",
        remaps: false,
    };
    let mut codecs = RestoreCodecRegistry::default();
    codecs.register(&WikiCodec).unwrap();
    codecs.register(&mapped).unwrap();
    codecs.register(&silent).unwrap();
    let staged =
        stage_import_package(&f.vault, &f.capture(s, &WikiCodec), Uuid::new_v4(), &codecs).unwrap();
    let request = ImportRequest {
        decisions: [(s, Copy)].into(),
        allow_partial: false,
    };
    vault_import(&f.vault, staged, &codecs, &request).unwrap();
    let t = other(&f, s);
    enable(&f, t);
    let new = id(
        &f,
        "SELECT merge_id FROM wiki_merges WHERE merge_id<>?1",
        old,
    );
    let source = id(
        &f,
        "SELECT from_profile_id FROM wiki_redirects WHERE merge_id=?1",
        new,
    );
    let expected = json!([source, hanh(&f, t), Uuid::nil()]);
    let copied = log(new);
    assert_eq!(copied["parts"], json!({ "mapped": expected }));
    assert_eq!(copied["order"], json!(["mapped"]));
    assert_eq!(log(old), before);
    // Hai phần đã bỏ không để lại dấu trong thứ tự, nên hoàn tác không đòi điểm nối của chúng.
    let undo = Hook("mapped", Mutex::default());
    undo_merge_with_hooks(&f.vault, new, 15, &[&undo]).unwrap();
    assert_eq!(*undo.1.lock().unwrap(), [expected]);
    let context = ImportLoadContext::default();
    assert_eq!(
        context.remap_merge_part("mapped", &json!([H])).unwrap(),
        None
    );
}
// Nghiệm thu P-F17: tag gắn bằng ca dùng đi qua sao lưu, phục hồi và sao chép Truyện.
#[test]
fn tags_set_by_the_author_survive_restore_and_story_copy() {
    use super::super::{
        commands::{WikiProfileGetReq, WikiTagListReq, wiki_profile_get, wiki_tag_list},
        tags::set_profile_tag,
    };
    let (f, s) = pair();
    set_wiki_level(&f.vault, ScopeTarget::Story(StoryId(s)), ModuleLevel::Basic);
    for (profile, name) in [(H, "Bến Gió"), (Y, "bến gió"), (Y, "Lái đò")] {
        set_profile_tag(&f.vault, OpId::new(), profile, name, true, 9).unwrap();
    }
    let check = |f: &Fixture, scope_id: Uuid| {
        let sau = id(
            f,
            "SELECT profile_id FROM wiki_profiles JOIN objects ON object_id=profile_id
             WHERE owner_scope_id=?1 AND title='Ông Sáu'",
            scope_id,
        );
        let tags = |profile_id| {
            wiki_profile_get(&f.vault, WikiProfileGetReq { profile_id })
                .unwrap()
                .tags
                .into_iter()
                .map(|tag| tag.name)
                .collect::<Vec<_>>()
        };
        assert_eq!(tags(hanh(f, scope_id)), ["Bến Gió"]);
        assert_eq!(tags(sau), ["Bến Gió", "Lái đò"]);
        let used = wiki_tag_list(&f.vault, WikiTagListReq { scope_id }).unwrap();
        assert_eq!(used.tags, ["Bến Gió", "Lái đò"]);
    };
    check(
        &Fixture::restore(&f.capture(s, &WikiCodec), &WikiCodec).unwrap(),
        s,
    );
    copy(&f, s);
    check(&f, s);
    check(&f, other(&f, s));
}
