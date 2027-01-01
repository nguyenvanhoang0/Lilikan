//! Nghiệm thu P-K24: định nghĩa trường đi theo phạm vi của gói, kể cả khi chưa hồ sơ nào dùng.
use super::*;

const MANY: &str = "tinh_trang";
const JOB: &str = "nghe";

fn define(
    tx: &Transaction<'_>,
    scope: Uuid,
    code: &str,
    name: &str,
    kind: &str,
    many: bool,
) -> Result<(), AppError> {
    tx.execute(
        "INSERT INTO wiki_attribute_defs (scope_id,attribute_code,name,value_kind,ref_kind,unit,
            time_varying,sort,created_utc_ms,many)
         VALUES (?1,?2,?3,?4,iif(?4='ref','wiki_profile',NULL),iif(?4='number','cm',NULL),1,3,5,?5)",
        params![scope.as_bytes(), code, name, kind, many],
    )?;
    Ok(())
}

fn choice(
    tx: &Transaction<'_>,
    scope: Uuid,
    code: &str,
    id: u128,
    name: &str,
) -> Result<(), AppError> {
    tx.execute(
        "INSERT INTO wiki_attribute_options (option_id,scope_id,attribute_code,name,sort,hidden)
         VALUES (?1,?2,?3,?4,?5,1)",
        params![
            Uuid::from_u128(id).as_bytes(),
            scope.as_bytes(),
            code,
            name,
            id as i64
        ],
    )?;
    Ok(())
}

/// Mọi cột của hai bảng định nghĩa.
fn dictionary(fixture: &Fixture) -> Vec<String> {
    fixture.read(|db| {
        db.prepare(
            "SELECT json_array(hex(scope_id),attribute_code,name,value_kind,ref_kind,unit,function_key,
                time_varying,hidden,builtin,sort,created_utc_ms,many) FROM wiki_attribute_defs
             UNION ALL
             SELECT json_array(hex(scope_id),attribute_code,hex(option_id),name,sort,hidden,builtin,builtin_code)
                FROM wiki_attribute_options ORDER BY 1",
        )?
        .query_map([], |row| row.get(0))?
        .collect()
    })
}

fn flag(fixture: &Fixture) -> (String, i64) {
    fixture.read(|db| {
        db.query_row(
            "SELECT name,many FROM wiki_attribute_defs WHERE attribute_code=?1",
            [MANY],
            |row| Ok((row.get(0)?, row.get(1)?)),
        )
    })
}

/// Hai kho của cùng một Truyện chưa có định nghĩa nào.
fn twins() -> (Fixture, Fixture, Uuid) {
    let source = Fixture::new();
    let story = source.story();
    let target = Fixture::restore(&source.capture(story, &WikiCodec), &WikiCodec).unwrap();
    (source, target, story)
}

// Nghiệm thu P-K24: ca 2, 4.
#[test]
fn unused_definitions_travel_with_their_scope() {
    let source = Fixture::new();
    let story = source.story();
    source.write(|tx| {
        define(tx, story, MANY, "Tình trạng", "text", true)?;
        define(tx, story, "chu", "Chủ của nó", "ref", false)?;
        define(tx, story, "chieu_cao", "Chiều cao", "number", false)?;
        define(tx, story, JOB, "Nghề", "option", false)?;
        choice(tx, story, JOB, 71, "Lái đò")?;
        choice(tx, story, JOB, 72, "Thợ rèn")?;
        // Trường đổi sang kiểu Chữ vẫn giữ lựa chọn cũ trong kho.
        define(tx, story, "que", "Quê", "text", false)?;
        choice(tx, story, "que", 73, "Bến Gió")
    });
    let expected = dictionary(&source);
    assert_eq!(expected.len(), 8);
    for scope in [PackageScope::Story(story), PackageScope::Library] {
        let path = source.capture_scope(scope, &WikiCodec);
        let restored = Fixture::restore(&path, &WikiCodec).unwrap();
        assert_eq!(dictionary(&restored), expected);
    }
    let other = Fixture::new();
    other
        .import(&source.capture(story, &WikiCodec), None)
        .unwrap();
    assert_eq!(dictionary(&other), expected);
}

// Nghiệm thu P-K24: ca 5, 5b.
#[test]
fn import_only_widens_an_existing_definition() {
    for (theirs, ours, left) in [(true, false, 1), (false, true, 1), (false, false, 0)] {
        let (source, target, story) = twins();
        source.write(|tx| define(tx, story, MANY, "Sức khỏe", "text", theirs));
        target.write(|tx| define(tx, story, MANY, "Tình trạng", "text", ours));
        let path = source.capture(story, &WikiCodec);
        target.import(&path, None).unwrap();
        assert_eq!(flag(&target), ("Tình trạng".to_owned(), left));
    }
}

// Nghiệm thu P-K24: ca 5c, phần không ai dùng trường đó. Ca có bản ghi dùng ở tests/fact_package.
#[test]
fn an_unused_definition_of_another_kind_leaves_ours_alone() {
    let (source, target, story) = twins();
    source.write(|tx| {
        define(tx, story, JOB, "Nghề", "option", false)?;
        choice(tx, story, JOB, 71, "Lái đò")
    });
    target.write(|tx| define(tx, story, JOB, "Nghề cũ", "text", false));
    let before = dictionary(&target);
    let path = source.capture(story, &WikiCodec);
    assert!(preview(&target, &path).conflicts.is_empty());
    target.import(&path, None).unwrap();
    assert_eq!(dictionary(&target), before);
}

// Nghiệm thu P-K24: ca 5d, 7. Lựa chọn cùng tên về lựa chọn ở máy, đã đổi tên ở máy thì giữ
// nguyên, và hai lựa chọn trùng tên ở máy không chặn một trường chưa hồ sơ nào dùng.
#[test]
fn choices_of_an_unused_definition_settle_without_duplicates() {
    let (source, target, story) = twins();
    source.write(|tx| {
        define(tx, story, JOB, "Nghề", "option", false)?;
        choice(tx, story, JOB, 71, "Lái đò")?;
        choice(tx, story, JOB, 72, "Thợ rèn")?;
        choice(tx, story, JOB, 73, "Thợ mộc")
    });
    target.write(|tx| {
        define(tx, story, JOB, "Nghề", "option", false)?;
        choice(tx, story, JOB, 81, "Lái đò")?;
        choice(tx, story, JOB, 72, "Thợ lò rèn")?;
        choice(tx, story, JOB, 83, "Thợ mộc")?;
        choice(tx, story, JOB, 84, "Thợ mộc")
    });
    let path = source.capture(story, &WikiCodec);
    let names = || {
        target.read(|db| {
            db.prepare("SELECT option_id,name FROM wiki_attribute_options ORDER BY option_id")?
                .query_map([], |row| {
                    Ok((Uuid::from_bytes(row.get(0)?).as_u128(), row.get(1)?))
                })?
                .collect::<Result<Vec<(u128, String)>, _>>()
        })
    };
    let expected = [
        (72, "Thợ lò rèn"),
        (73, "Thợ mộc"),
        (81, "Lái đò"),
        (83, "Thợ mộc"),
        (84, "Thợ mộc"),
    ]
    .map(|(id, name)| (id, name.to_owned()));
    for _ in 0..2 {
        target.import(&path, None).unwrap();
        assert_eq!(names(), expected);
    }
}

// Nghiệm thu P-K24: ca 7. Gói không có gì mới thì lượt nhập không tính là đã đổi kho.
#[test]
fn importing_the_same_package_again_changes_nothing() {
    let source = Fixture::new();
    let story = source.story();
    source.write(|tx| {
        profile(tx, story, H, "Hạnh")?;
        define(tx, story, MANY, "Tình trạng", "text", true)?;
        blood_group(tx, story, H, SOURCE_OPTION, "O")
    });
    let path = source.capture(story, &WikiCodec);
    let (before, events) = (
        dictionary(&source),
        "SELECT count(*) FROM core_events WHERE event_kind='import.completed'",
    );
    source.import(&path, None).unwrap();
    assert_eq!(dictionary(&source), before);
    assert_eq!(source.count(events), 0);
}

// Nghiệm thu P-K24: ca 6. Danh mục giữ loại và số phiên bản; gói vắng trường mới nhập như trước.
#[test]
fn packages_without_the_new_field_still_import() {
    let (source, target, story) = twins();
    source.write(|tx| {
        define(tx, story, JOB, "Nghề", "option", false)?;
        choice(tx, story, JOB, 71, "Lái đò")
    });
    let package = open_package(&source.capture(story, &WikiCodec), &registered_codec()).unwrap();
    let mut catalog = package
        .records
        .into_iter()
        .find(|row| row["kind"] == "wiki_catalog")
        .unwrap();
    assert_eq!(catalog["codec_version"], 1);
    assert_eq!(catalog["attribute_defs"][0]["attribute_code"], JOB);
    catalog.as_object_mut().unwrap().remove("attribute_defs");
    target
        .import(&source.capture(story, &Wire(vec![catalog])), None)
        .unwrap();
    assert!(dictionary(&target).is_empty());
}

// Nghiệm thu P-K24: ca 8.
#[test]
fn a_shared_profile_brings_the_definitions_of_the_library() {
    let source = Fixture::new();
    let story = source.story();
    let library = source.library();
    source.write(|tx| {
        profile(tx, library, H, "Hạnh")?;
        add_shared_ref(tx, story, H, "wiki_profile", 1)?;
        define(tx, library, MANY, "Tình trạng", "text", true)
    });
    let path = source.capture(story, &WikiCodec);
    let restored = Fixture::restore(&path, &WikiCodec).unwrap();
    assert_eq!(dictionary(&restored), dictionary(&source));
    let other = Fixture::new();
    other.story();
    other.import(&path, None).unwrap();
    let owner: Uuid = other.read(|db| {
        db.query_row("SELECT scope_id FROM wiki_attribute_defs", [], |row| {
            row.get(0).map(Uuid::from_bytes)
        })
    });
    assert_eq!(owner, other.library());
}

// Nghiệm thu P-K24: Hợp đồng. Dòng định nghĩa sai bị từ chối như trường của hồ sơ.
#[test]
fn malformed_definitions_are_rejected() {
    let (source, _, story) = twins();
    source.write(|tx| {
        define(tx, story, JOB, "Nghề", "option", false)?;
        choice(tx, story, JOB, 71, "Lái đò")
    });
    let package = open_package(&source.capture(story, &WikiCodec), &registered_codec()).unwrap();
    let catalog = package
        .records
        .into_iter()
        .find(|row| row["kind"] == "wiki_catalog")
        .unwrap();
    PackageCodec::validate(&WikiCodec, &catalog).unwrap();
    for (path, value) in [
        ("/attribute_defs/0/value_kind", json!("lạ")),
        ("/attribute_defs/0/ref_kind", json!("wiki_profile")),
        ("/attribute_defs/0/many", json!(1)),
        (
            "/attribute_defs/0/options/1",
            catalog["attribute_defs"][0]["options"][0].clone(),
        ),
        ("/attribute_defs/1", catalog["attribute_defs"][0].clone()),
    ] {
        let mut broken = catalog.clone();
        if let Some(leaf) = broken.pointer_mut(path) {
            *leaf = value;
        } else {
            let (list, _) = path.rsplit_once('/').unwrap();
            broken
                .pointer_mut(list)
                .and_then(Value::as_array_mut)
                .unwrap()
                .push(value);
        }
        let error = PackageCodec::validate(&WikiCodec, &broken).unwrap_err();
        assert_eq!(error.code, "io.unreadable", "{path}");
    }
}
