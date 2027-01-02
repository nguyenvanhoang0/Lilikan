//! Nghiệm thu P-M84: nhập gói vào kho có sẵn, Sao chép Truyện và nhật ký gộp hồ sơ.
use super::*;
use lilikan_core::contracts::profile_merge::{ProfileMergeHook, ReviewKind};
use lilikan_core::modules::m04_tl::TimelineReadProvider;

pub fn import(
    v: &Vault,
    path: &Path,
    decisions: &[(Uuid, ImportDecision)],
) -> Result<ImportResult, AppError> {
    let codecs = restore_codecs();
    let staged = stage_import_package(v, path, Uuid::new_v4(), &codecs)?;
    vault_import(
        v,
        staged,
        &codecs,
        &ImportRequest {
            decisions: decisions.iter().copied().collect(),
            allow_partial: false,
        },
    )
}

// Nghiệm thu P-M84: ca ở Mục tiêu, nhập sang máy khác. Nhập lại không đổi gì.
#[test]
fn imports_into_another_vault_and_repeats_quietly() {
    let f = Case::new();
    f.story_of_the_ferry();
    convert_again(&f);
    let path = f.package();
    let dir = new_dir();
    let v = empty_vault(&dir);
    import(&v, &path, &[]).unwrap();
    assert_eq!(relation_rows(&v), relation_rows(&f.v));
    import(&v, &path, &[]).unwrap();
    assert_eq!(relation_rows(&v), relation_rows(&f.v));
}

fn convert_again(f: &Case) {
    let kind = f.custom("ân nhân");
    f.edge(kind, 0, 2, vec![f.chapters(1, 2)]);
    remove_type(
        &f.v,
        &WikiReadProvider,
        OpId::new(),
        kind,
        RemovalMode::Convert {
            to: f.ty("liên minh"),
            reversed: vec![],
            kept: vec![],
        },
        5,
    )
    .unwrap();
}

// Nghiệm thu P-M84: ca 10 và ca 11.
#[test]
fn keeps_or_replaces_a_relation_and_its_type() {
    let f = Case::new();
    let [edge, other] = f.story_of_the_ferry();
    let kind = f.ty("sư phụ của");
    let path = f.package();
    let before = f.read(&f.v, edge);
    let mut local = before.clone();
    local.note = Some("sửa ở máy".into());
    local.spans = vec![f.chapters(1, 2), f.chapters(0, 0)];
    edit_relation(&f.v, &local).unwrap();
    replace_spans(&f.v, f.context.0, edge, &local.spans).unwrap();
    exec(
        &f.v,
        "UPDATE rel_types SET name='thầy của' WHERE type_id=?1",
        [kind.as_bytes()],
    );
    let untouched = f.read(&f.v, other);
    assert_eq!(import(&f.v, &path, &[]).unwrap_err().code, "conflict.state");
    let keep = ImportDecision::KeepLocal;
    let take = ImportDecision::TakeIncoming;
    import(&f.v, &path, &[(edge, keep), (kind, keep)]).unwrap();
    assert_eq!(f.read(&f.v, edge), local);
    assert_eq!(f.ty("thầy của"), kind);

    import(&f.v, &path, &[(edge, take), (kind, keep)]).unwrap();
    assert_eq!(f.read(&f.v, edge), before);
    assert_eq!(f.ty("thầy của"), kind);
    import(&f.v, &path, &[(kind, take)]).unwrap();
    assert_eq!(f.ty("sư phụ của"), kind);
    assert_eq!(f.read(&f.v, edge), before);
    assert_eq!(f.read(&f.v, other), untouched);
}

/// Hai máy cùng có Truyện, mỗi bên tự gieo loại mẫu: gói trước khi gieo làm gốc chung.
fn two_machines() -> (Case, Vault, Dir) {
    let f = Case::unseeded();
    let (v, dir) = restore(&f.package()).unwrap();
    seed_types(&f.v, f.story.0, 2).unwrap();
    seed_types(&v, f.story.0, 2).unwrap();
    (f, v, dir)
}

// Nghiệm thu P-M84: ca 12 và Bất biến 6.
#[test]
fn demotes_builtin_types_seeded_on_both_machines() {
    let (f, v, _dir) = two_machines();
    let incoming = f.ty("sư phụ của");
    let local = type_id(&v, f.story, "sư phụ của");
    assert_ne!(incoming, local);
    let edge = f.edge(incoming, 0, 1, vec![]);
    let path = f.package();
    import(&v, &path, &[]).unwrap();
    assert_eq!(f.read(&v, edge), f.read(&f.v, edge));
    let flags = |id: Uuid| {
        dump(
            &v,
            &format!(
                "SELECT builtin,builtin_code FROM rel_types WHERE type_id=x'{}'",
                id.simple()
            ),
        )
    };
    assert_eq!(flags(incoming), [[Sql::Integer(0), Sql::Null]]);
    assert_eq!(
        flags(local),
        [[Sql::Integer(1), Sql::Text("mentor".into())]]
    );
    let rows = relation_rows(&v);
    import(&v, &path, &[]).unwrap();
    assert_eq!(relation_rows(&v), rows);
}

fn package_of(f: &Case, v: &Vault) -> PathBuf {
    let scope = PackageScope::Story(f.story.0);
    capture(v, &f.dir, scope, &RelationPackageCodec).unwrap()
}

/// Các loại bị báo khác khi xem trước gói.
fn differing_types(v: &Vault, path: &Path) -> Vec<Uuid> {
    let readers = capture_codecs(&RelationPackageCodec);
    vault_import_preview(v, path, &readers, &restore_codecs())
        .unwrap()
        .items
        .into_iter()
        .filter(|item| item.kind == "rel_type")
        .map(|item| item.id)
        .collect()
}

/// Quan hệ đọc được vào cây gia đình của người thứ nhất.
fn family(f: &Case, v: &Vault) -> Vec<Uuid> {
    v.write(DbFile::Workspace, |tx| {
        let tree = family_tree(
            tx,
            &WikiReadProvider,
            &TimelineReadProvider,
            f.context.0,
            f.p[0],
            None,
        )?;
        Ok(tree.edges.into_iter().map(|e| e.relation_id).collect())
    })
    .unwrap()
}

const CODES: &str = "SELECT type_id,builtin_code FROM rel_types WHERE builtin=1 ORDER BY type_id";

/// Quyết định «Lấy bản gói» cho mọi loại đang có ở máy.
fn take_every_type(v: &Vault) -> Vec<(Uuid, ImportDecision)> {
    dump(v, "SELECT type_id FROM rel_types")
        .iter()
        .map(|row| match row.as_slice() {
            [Sql::Blob(id)] => (Uuid::from_slice(id).unwrap(), ImportDecision::TakeIncoming),
            _ => unreachable!(),
        })
        .collect()
}

// Nghiệm thu P-M84: ca 17, gói đi một vòng A, B, A mà hai máy tự gieo riêng.
#[test]
fn round_trip_reports_no_builtin_type_and_keeps_their_codes() {
    let (f, v, _dir) = two_machines();
    let edge = f.edge(f.ty("cha/mẹ của"), 0, 1, vec![]);
    let codes = dump(&f.v, CODES);
    assert_eq!(codes.len(), 34);
    assert_eq!(family(&f, &f.v), [edge]);
    import(&v, &f.package(), &[]).unwrap();
    let back = package_of(&f, &v);
    assert!(differing_types(&f.v, &back).is_empty());
    import(&f.v, &back, &[]).unwrap();
    let rows = relation_rows(&f.v);
    assert!(differing_types(&f.v, &back).is_empty());
    import(&f.v, &back, &take_every_type(&f.v)).unwrap();
    assert_eq!(relation_rows(&f.v), rows);
    assert_eq!(dump(&f.v, CODES), codes);
    assert_eq!(family(&f, &f.v), [edge]);
}

// Nghiệm thu P-M84: ca 18, máy kia đổi tên loại mẫu. Lấy tên theo gói, giữ mã của máy.
#[test]
fn taking_a_renamed_builtin_type_keeps_its_code() {
    let (f, v, _dir) = two_machines();
    let parent = f.ty("cha/mẹ của");
    let edge = f.edge(parent, 0, 1, vec![]);
    let codes = dump(&f.v, CODES);
    import(&v, &f.package(), &[]).unwrap();
    exec(
        &v,
        "UPDATE rel_types SET name='đấng sinh thành của' WHERE type_id=?1",
        [parent.as_bytes()],
    );
    let back = package_of(&f, &v);
    assert_eq!(differing_types(&f.v, &back), [parent]);
    import(&f.v, &back, &[(parent, ImportDecision::KeepLocal)]).unwrap();
    assert_eq!(f.ty("cha/mẹ của"), parent);
    let count = dump(&f.v, "SELECT 1 FROM rel_types").len();
    for _ in 0..2 {
        import(&f.v, &back, &take_every_type(&f.v)).unwrap();
        assert_eq!(f.ty("đấng sinh thành của"), parent);
        assert_eq!(dump(&f.v, CODES), codes);
        assert_eq!(dump(&f.v, "SELECT 1 FROM rel_types").len(), count);
        assert!(differing_types(&f.v, &back).is_empty());
        assert_eq!(family(&f, &f.v), [edge]);
    }
    // Chiều kia: loại đã hạ mã ở B không nhận lại mã khi lấy bản của A.
    let demoted = dump(&v, CODES);
    let again = f.package();
    exec(
        &v,
        "UPDATE rel_types SET name='khác' WHERE type_id=?1",
        [parent.as_bytes()],
    );
    import(&v, &again, &take_every_type(&v)).unwrap();
    assert_eq!(type_id(&v, f.story, "đấng sinh thành của"), parent);
    assert_eq!(dump(&v, CODES), demoted);
}

// Bất biến 6: phục hồi vào kho trống mà trùng mã loại mẫu là gói hỏng.
#[test]
fn refuses_a_backup_with_two_types_of_one_code() {
    let f = Case::new();
    let path = f
        .capture_with(
            PackageScope::Story(f.story.0),
            &Altered(|record: &mut Value| {
                if record["builtin_code"] == "sworn" {
                    record["builtin_code"] = json!("mentor");
                }
            }),
        )
        .unwrap();
    assert_eq!(restore(&path).err().unwrap().code, "io.unreadable");
}

fn copies(v: &Vault, sql: &str) -> BTreeMap<Vec<u8>, i64> {
    dump(v, sql)
        .into_iter()
        .map(|row| match row.as_slice() {
            [Sql::Blob(id), Sql::Integer(n)] => (id.clone(), *n),
            _ => unreachable!(),
        })
        .collect()
}

const PER_STORY: [&str; 4] = [
    "SELECT scope_id,count(*) FROM rel_types GROUP BY scope_id",
    "SELECT scope_id,count(*) FROM rel_relations JOIN contexts USING(context_id) GROUP BY scope_id",
    "SELECT scope_id,count(*) FROM rel_spans JOIN contexts USING(context_id) GROUP BY scope_id",
    "SELECT scope_id,count(*) FROM rel_type_changes JOIN contexts USING(context_id) GROUP BY scope_id",
];

pub fn story_copy(v: &Vault, source: StoryId) -> (StoryId, ContextId) {
    let id = v
        .read(DbFile::Workspace, |db| {
            Ok(db.query_row(
                "SELECT story_id FROM stories WHERE story_id<>?1",
                [source.0.as_bytes()],
                |row| row.get(0).map(Uuid::from_bytes),
            )?)
        })
        .unwrap();
    let context = lib_story_get(
        v,
        LibStoryGetReq {
            story_id: StoryId(id),
        },
    )
    .unwrap()
    .context_id;
    (StoryId(id), context)
}

fn only(v: &Vault, context: ContextId, type_id: Uuid) -> Relation {
    let id = v
        .read(DbFile::Workspace, |db| {
            Ok(db.query_row(
                "SELECT relation_id FROM rel_relations WHERE context_id=?1 AND type_id=?2",
                params![context.to_bytes(), type_id.as_bytes()],
                |row| row.get(0).map(Uuid::from_bytes),
            )?)
        })
        .unwrap();
    get_relation(v, context.0, id).unwrap()
}

// Nghiệm thu P-M84: ca 13. ID khoảng đổi cả khi kho đích chưa có Truyện gốc.
#[test]
fn copies_a_story_with_new_ids_everywhere() {
    for fresh in [false, true] {
        let f = Case::new();
        let (edge, from, to) = convert(&f);
        let path = f.package();
        let dir = new_dir();
        let empty;
        let v = if fresh {
            empty = empty_vault(&dir);
            &empty
        } else {
            &f.v
        };
        let before = relation_rows(&f.v);
        let source = f.read(&f.v, edge);
        import(v, &path, &[(f.story.0, ImportDecision::Copy)]).unwrap();
        let (story, context) = story_copy(v, f.story);
        for sql in PER_STORY {
            let count = copies(v, sql);
            let origin = copies(&f.v, sql)[f.story.0.as_bytes().as_slice()];
            assert_eq!(count[story.0.as_bytes().as_slice()], origin, "{sql}");
        }
        let spans = |v: &Vault, context: ContextId| {
            copies(
                v,
                &format!(
                    "SELECT span_id,1 FROM rel_spans WHERE context_id=x'{}'",
                    context.0.simple()
                ),
            )
        };
        let copied = spans(v, context);
        assert!(!copied.is_empty());
        assert!(
            spans(&f.v, f.context)
                .keys()
                .all(|id| !copied.contains_key(id))
        );
        let new_to = type_id(v, story, "hứa / thề với");
        let new_from = type_id(v, story, "nợ ơn");
        assert!(new_to != to && new_from != from);
        let relation = only(v, context, new_to);
        assert!(relation.id != edge && relation.source != source.source);
        restore_type(v, OpId::new(), new_from, 9).unwrap();
        let back = get_relation(v, context.0, relation.id).unwrap();
        assert_eq!(back.type_id, new_from);
        assert_eq!(
            (back.source, back.target),
            (relation.target, relation.source)
        );
        if !fresh {
            let keep = |rows: Vec<Vec<Vec<Sql>>>| -> Vec<Vec<Sql>> {
                rows.into_iter()
                    .flatten()
                    .filter(|row| before.iter().flatten().any(|old| old == row))
                    .collect()
            };
            assert_eq!(
                keep(relation_rows(v)).len(),
                before.iter().flatten().count()
            );
        }
    }
}

// Nghiệm thu P-G83: 12, vế Sao chép Truyện.
#[test]
fn a_copied_story_keeps_the_end_reason() {
    let f = Case::new();
    let died = Span {
        end_reason: Some("death".into()),
        ..f.chapters(0, 1)
    };
    f.edge(f.ty("vợ chồng"), 0, 1, vec![died, f.chapters(1, 2)]);
    let path = f.package();
    import(&f.v, &path, &[(f.story.0, ImportDecision::Copy)]).unwrap();
    let (story, context) = story_copy(&f.v, f.story);
    let copied = only(&f.v, context, type_id(&f.v, story, "vợ chồng"));
    let reasons: Vec<_> = copied
        .spans
        .iter()
        .map(|span| span.end_reason.as_deref())
        .collect();
    assert_eq!(reasons, [Some("death"), None]);
}

// Nghiệm thu P-M84: ca 14 và ca 16.
#[test]
fn undoes_a_profile_merge_after_restore_and_after_copy() {
    let f = Case::new();
    let kind = f.ty("kính trọng");
    let edges = [
        f.edge(kind, 0, 2, vec![f.chapters(0, 1), f.chapters(1, 2)]),
        f.edge(kind, 1, 2, vec![f.chapters(0, 1), f.chapters(1, 2)]),
    ];
    let original = edges.map(|edge| f.read(&f.v, edge));
    let merge = merge_profiles_with_hooks(
        &f.v,
        OpId::new(),
        f.p[0],
        f.p[1],
        5,
        &[&RelationMerge(&WikiReadProvider)],
    )
    .unwrap()
    .merge_id;
    assert_eq!(list_relations(&f.v, f.context.0, f.p[1]).unwrap().len(), 1);
    let path = f.package();
    let undo = |v: &Vault, id| {
        undo_merge_with_hooks(v, id, 9, &[&RelationMerge(&WikiReadProvider)]).unwrap();
    };
    let (v, _dir) = restore(&path).unwrap();
    undo(&v, merge);
    assert_eq!(edges.map(|edge| f.read(&v, edge)), original);
    assert_eq!(list_relations(&v, f.context.0, f.p[0]).unwrap().len(), 1);

    let before = relation_rows(&f.v);
    import(&f.v, &path, &[(f.story.0, ImportDecision::Copy)]).unwrap();
    let (_, context) = story_copy(&f.v, f.story);
    let copied =
        f.v.read(DbFile::Workspace, |db| {
            Ok(db.query_row(
                "SELECT merge_id FROM wiki_merges WHERE merge_id<>?1",
                [merge.as_bytes()],
                |row| row.get(0).map(Uuid::from_bytes),
            )?)
        })
        .unwrap();
    undo(&f.v, copied);
    let ends = dump(
        &f.v,
        &format!(
            "SELECT p.title,lifecycle FROM rel_relations r JOIN wiki_profiles p ON
             profile_id=source_id JOIN objects ON object_id=relation_id
             WHERE context_id=x'{}' ORDER BY p.title",
            context.0.simple()
        ),
    );
    assert_eq!(
        ends,
        ["Hạnh", "Lão Lục"].map(|title| vec![Sql::Text(title.into()), Sql::Text("active".into())])
    );
    let after = relation_rows(&f.v);
    for (old, new) in before.iter().zip(&after) {
        assert!(old.iter().all(|row| new.contains(row)));
    }
}

/// Quan hệ có khoảng ở cảnh nằm giữa các khoảng khác, để kiểm cả thứ tự.
fn scene_edge(f: &Case) -> (Uuid, Uuid) {
    let scene = f.scene();
    let spans = vec![
        span(Bound::Scene(scene), Bound::Ongoing),
        f.chapters(0, 1),
        span(Bound::Unknown, Bound::Scene(scene)),
        span(Bound::World(1.5), Bound::Unknown),
    ];
    (f.edge(f.ty("kính trọng"), 0, 1, spans), scene)
}

const LINKS: &str = "SELECT 1 FROM op_item_results WHERE item_key='rel_spans'";

// Nghiệm thu P-M84: ca 3 qua đường nhập, M3 nạp trước M4. Nhập lần hai không đổi gì.
#[test]
fn imports_spans_at_scenes_in_order_and_repeats_quietly() {
    let f = Case::new();
    let (edge, _) = scene_edge(&f);
    let path = f.package();
    let dir = new_dir();
    let v = empty_vault(&dir);
    for _ in 0..2 {
        import(&v, &path, &[]).unwrap();
        assert_eq!(f.read(&v, edge), f.read(&f.v, edge));
        assert_eq!(relation_rows(&v), relation_rows(&f.v));
        assert_eq!(dump(&v, LINKS).len(), 1);
    }
}

// Nghiệm thu P-M84: ca 10 với khoảng ở cảnh.
#[test]
fn replaces_a_relation_that_has_spans_at_scenes() {
    let f = Case::new();
    let (edge, scene) = scene_edge(&f);
    let path = f.package();
    let before = f.read(&f.v, edge);
    let mut local = before.clone();
    local.spans = vec![span(Bound::Scene(scene), Bound::Unknown), f.chapters(1, 2)];
    replace_spans(&f.v, f.context.0, edge, &local.spans).unwrap();
    import(&f.v, &path, &[(edge, ImportDecision::KeepLocal)]).unwrap();
    assert_eq!(f.read(&f.v, edge), local);
    assert!(dump(&f.v, LINKS).is_empty());
    import(&f.v, &path, &[(edge, ImportDecision::TakeIncoming)]).unwrap();
    assert_eq!(f.read(&f.v, edge), before);
}

fn assert_copied_spans(f: &Case, v: &Vault, edge: Uuid, scene: Uuid) {
    let source = f.read(&f.v, edge);
    let (story, context) = story_copy(v, f.story);
    let copy = only(v, context, type_id(v, story, "kính trọng"));
    let rows = dump(
        v,
        &format!(
            "SELECT scene_id FROM tl_scenes WHERE scene_id<>x'{}'",
            scene.simple()
        ),
    );
    let [Sql::Blob(id)] = rows.last().unwrap().as_slice() else {
        unreachable!()
    };
    let copied = Uuid::from_slice(id).unwrap();
    let at = |bound: &Bound, scene: Uuid| matches!(bound, Bound::Scene(id) if *id == scene);
    assert_eq!(copy.spans.len(), source.spans.len());
    for (new, old) in copy.spans.iter().zip(&source.spans) {
        assert_ne!(new.id, old.id);
        let bounds = |span: &Span, scene| match &span.period {
            Period::Between { start, end } => [at(start, scene), at(end, scene)],
            Period::BeforeStory => panic!("Unexpected period"),
        };
        assert_eq!(bounds(new, copied), bounds(old, scene));
    }
}

// Nghiệm thu P-M84: ca 13 với khoảng ở cảnh, vào chính kho nguồn và vào kho trống.
#[test]
fn copies_spans_that_point_at_the_copied_scene() {
    let f = Case::new();
    let (edge, scene) = scene_edge(&f);
    let path = f.package();
    let before = f.read(&f.v, edge);
    let copy = [(f.story.0, ImportDecision::Copy)];
    let dir = new_dir();
    let v = empty_vault(&dir);
    for v in [&v, &f.v] {
        import(v, &path, &copy).unwrap();
        assert_copied_spans(&f, v, edge, scene);
    }
    assert_eq!(f.read(&f.v, edge), before);
}

/// Nhập, dừng ở lô M4 khi lô M3 đã chốt, gọi `stopped`, rồi chạy tiếp cùng mã việc.
fn resume(v: &Vault, path: &Path, copy: Option<Uuid>, stopped: impl FnOnce()) {
    let codecs = restore_codecs();
    let job = Uuid::new_v4();
    let run = || {
        let staged = stage_import_package(v, path, job, &codecs)?;
        let decisions = copy.map(|id| (id, ImportDecision::Copy));
        vault_import(
            v,
            staged,
            &codecs,
            &ImportRequest {
                decisions: decisions.into_iter().collect(),
                allow_partial: false,
            },
        )
    };
    exec(
        v,
        "CREATE TRIGGER stop_scenes BEFORE INSERT ON tl_scenes BEGIN SELECT RAISE(ABORT,'stop'); END",
        [],
    );
    let error = run().unwrap_err();
    assert!(error.detail.unwrap().contains("stop"));
    exec(v, "DROP TRIGGER stop_scenes", []);
    // Hai khoảng không mốc cảnh đã vào cùng lô M3.
    assert_eq!(dump(v, "SELECT 1 FROM rel_spans").len(), 2);
    stopped();
    run().unwrap();
    assert_eq!(dump(v, LINKS).len(), 1);
}

// Quyết định TL ở #1199: ngắt sau lô M3 rồi chạy tiếp, nhập thường và Sao chép.
#[test]
fn resumes_after_the_relation_batch() {
    let f = Case::new();
    let (edge, scene) = scene_edge(&f);
    let path = f.package();
    let dir = new_dir();
    let v = empty_vault(&dir);
    resume(&v, &path, None, || {});
    assert_eq!(relation_rows(&v), relation_rows(&f.v));

    let dir = new_dir();
    let v = empty_vault(&dir);
    resume(&v, &path, Some(f.story.0), || {});
    assert_copied_spans(&f, &v, edge, scene);
}

// Tác giả sửa khoảng trong lúc việc nhập bị ngắt: phần đã sửa còn nguyên, khoảng ở cảnh vẫn vào.
#[test]
fn keeps_spans_edited_while_the_import_was_stopped() {
    let f = Case::new();
    let (edge, _) = scene_edge(&f);
    let source = f.read(&f.v, edge).spans;
    let path = f.package();
    let dir = new_dir();
    let v = empty_vault(&dir);
    let mut edited = source[1].clone();
    edited.note = Some("sửa lúc dừng".into());
    let added = f.chapters(2, 2);
    resume(&v, &path, None, || {
        replace_spans(&v, f.context.0, edge, &[edited.clone(), added.clone()]).unwrap();
    });
    assert_eq!(
        f.read(&v, edge).spans,
        [source[0].clone(), edited, source[2].clone(), added]
    );
}

// Quyết định TL ở #1199: gói sửa tay trỏ cảnh không có trong gói thì kho không đổi.
#[test]
fn refuses_a_span_at_a_scene_missing_from_the_package() {
    let f = Case::new();
    let (edge, _) = scene_edge(&f);
    let path = f
        .capture_with(
            PackageScope::Story(f.story.0),
            &Altered(move |record: &mut Value| {
                if record["id"] == json!(edge) {
                    record["spans"][0]["start_scene_id"] = json!(Uuid::from_u128(7));
                }
            }),
        )
        .unwrap();
    assert_eq!(restore(&path).err().unwrap().code, "io.unreadable");
    let dir = new_dir();
    let empty = empty_vault(&dir);
    for v in [&empty, &f.v] {
        let marks = || {
            let mut rows = relation_rows(v);
            for table in ["workspace_marks", "op_jobs", "op_item_results", "objects"] {
                rows.push(dump(v, &format!("SELECT * FROM {table}")));
            }
            rows
        };
        let before = marks();
        assert_eq!(import(v, &path, &[]).unwrap_err().code, "io.unreadable");
        assert_eq!(marks(), before);
    }
}

// Nghiệm thu P-M84: gộp hồ sơ có quan hệ trùng, danh sách cần xem lại còn đúng loại (P-K12).
// Phần cấp bậc chờ codec ở P-M96. Hồi quy của hai codec đi cùng nhau.
#[test]
fn keeps_the_review_list_of_a_merge() {
    let f = Case::new();
    let mentor = f.ty("sư phụ của");
    f.edge(f.ty("kính trọng"), 0, 2, vec![]);
    f.edge(f.ty("kính trọng"), 1, 2, vec![]);
    f.edge(mentor, 2, 1, vec![]);
    // Sau khi gộp, hai quan hệ sư phụ thành một vòng.
    f.edge(mentor, 0, 2, vec![]);
    let op = OpId::new();
    let merge = |v: &Vault| {
        let hooks: &[&dyn ProfileMergeHook] = &[&RelationMerge(&WikiReadProvider)];
        merge_profiles_with_hooks(v, op, f.p[0], f.p[1], 5, hooks)
            .unwrap()
            .needs_review
    };
    let review = merge(&f.v);
    assert!(!review.is_empty());
    assert!(review.iter().all(|item| item.kind == ReviewKind::Relation));
    let path = f.package();
    let (restored, _dir) = restore(&path).unwrap();
    let dir = new_dir();
    let imported = empty_vault(&dir);
    import(&imported, &path, &[]).unwrap();
    for v in [&restored, &imported] {
        assert_eq!(relation_rows(v), relation_rows(&f.v));
        // Gọi lại cùng mã việc thì đọc kết quả từ nhật ký.
        assert_eq!(merge(v), review);
    }
}
