//! Nghiệm thu P-M84: nhập gói vào kho có sẵn, Sao chép Truyện và nhật ký gộp hồ sơ.
use super::*;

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

fn story_copy(v: &Vault, source: StoryId) -> (StoryId, ContextId) {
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
