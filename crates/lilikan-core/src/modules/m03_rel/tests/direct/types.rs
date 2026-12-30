//! M3 · Các ca về loại mẫu, cờ và lượt gửi lại.

use super::*;

// Nghiệm thu P-M42 ca 16.
#[test]
fn seeds_once() {
    let f = Fixture::new();
    let check_flags = || {
        let c = f._dir.snapshot();
        let mut stmt = c
            .prepare(
                "SELECT builtin_code, important, max_count, max_side
            FROM rel_types WHERE builtin_code IN ('own','hold') ORDER BY builtin_code",
            )
            .unwrap();
        let actual = stmt
            .query_map([], |row| {
                Ok((
                    row.get::<_, String>(0)?,
                    row.get::<_, bool>(1)?,
                    row.get::<_, i64>(2)?,
                    row.get::<_, String>(3)?,
                ))
            })
            .unwrap()
            .collect::<rusqlite::Result<Vec<_>>>()
            .unwrap();
        assert_eq!(
            actual,
            ["hold", "own"].map(|code| (code.to_owned(), false, 1, "target".to_owned()))
        );
    };
    f.seed();
    check_flags();
    let before = f.snapshot();
    f.seed();
    check_flags();
    assert_eq!(before, f.snapshot());
    let c = f._dir.snapshot();
    let names = rows(
        &c,
        "SELECT name FROM rel_types WHERE builtin=1 ORDER BY name",
    );
    // TL 22/12: chưa có nhãn Kỹ năng và Chức vụ, mảng rỗng sẽ nhận mọi hồ sơ.
    assert!(
        rows(
            &c,
            "SELECT name FROM rel_types WHERE name IN ('là điều kiện của','giữ chức')"
        )
        .is_empty()
    );
    for (name, to) in [
        ("bảo hộ", "character"),
        ("sở hữu", "item"),
        ("đang giữ", "item"),
    ] {
        let (from_types, to_types): (String, String) = c
            .query_row(
                "SELECT from_types,to_types FROM rel_types WHERE name=?1",
                [name],
                |row| Ok((row.get(0)?, row.get(1)?)),
            )
            .unwrap();
        assert_eq!(
            serde_json::from_str::<Vec<String>>(&to_types).unwrap(),
            [to]
        );
        if name == "bảo hộ" {
            assert_eq!(
                serde_json::from_str::<Vec<String>>(&from_types).unwrap(),
                ["character"]
            );
        }
    }
    let mut expected = vec![
        "cha/mẹ của",
        "vợ chồng",
        "sư phụ của",
        "kết nghĩa",
        "chế tác",
        "sáng lập",
        "xuất thân từ",
        "nằm trong",
        "giáp",
        "đường đi tới",
        "đặt tại",
        "đang ở",
        "là một với",
        "bảo hộ",
        "chỉ huy trực tiếp",
        "cai quản",
        "khống chế ngầm",
        "thành viên của",
        "trung thành với",
        "sở hữu",
        "đang giữ",
        "liên minh",
        "đối đầu",
        "hứa / thề với",
        "yêu",
        "thích",
        "kính trọng",
        "ác cảm",
        "hận",
        "sợ",
        "nghi ngờ",
        "ganh tị",
        "bạn của",
        "anh chị em của",
    ];
    expected.sort();
    assert_eq!(
        names,
        expected
            .into_iter()
            .map(|n| vec![Value::Text(n.into())])
            .collect::<Vec<_>>()
    );
    for (side, names) in [
        (
            "target",
            vec![
                PARENT,
                MASTER,
                "chỉ huy trực tiếp",
                "cai quản",
                "sở hữu",
                "đang giữ",
            ],
        ),
        ("source", vec!["nằm trong", "đặt tại", "đang ở"]),
    ] {
        for name in names {
            assert_eq!(
                c.query_row(
                    "SELECT max_side FROM rel_types WHERE name=?1",
                    [name],
                    |r| r.get::<_, String>(0)
                )
                .unwrap(),
                side
            );
        }
    }
}

// Nghiệm thu P-M42 ca 17.
#[test]
fn requires_count_side() {
    let f = Fixture::new();
    let make = || {
        let mut r = request(f.scope, Some(5));
        r.max_count = Some(2);
        r
    };
    f.reject("input.invalid", || {
        create_relation_type(&f.vault, make(), 1)
    });
    let mut r = make();
    r.max_side = Some("target".into());
    r.inverse_name = Some("Inverse".into());
    r.variants = Some(vec!["v".into()]);
    create_relation_type(&f.vault, r, 1).unwrap();
    assert_eq!(
        rows(
            &f._dir.snapshot(),
            "SELECT max_count,max_side,inverse_name,variants FROM rel_types WHERE builtin=0"
        ),
        [[
            Value::Integer(2),
            Value::Text("target".into()),
            Value::Text("Inverse".into()),
            Value::Text("[\"v\"]".into())
        ]]
    );
}

// Nghiệm thu P-M42 ca 18.
#[test]
fn reads_when_disabled() {
    let f = ready();
    let r = f.edge(MASTER, 0, 1, vec![]);
    f.add(&r).unwrap();
    f.vault
        .write(DbFile::Workspace, |tx| {
            tx.execute(
                "UPDATE feature_overrides SET enabled=0 WHERE feature_key='wiki.rel'",
                [],
            )?;
            Ok(())
        })
        .unwrap();
    assert_eq!(
        f.reject("module.off", || f.add(&f.edge(MASTER, 1, 2, vec![])))
            .detail
            .as_deref(),
        Some("wiki.rel")
    );
    assert_eq!(get_relation(&f.vault, f.context, r.id).unwrap(), r);
}

// Nghiệm thu P-M42 ca 19.
#[test]
fn replays_once() {
    let f = ready();
    let mut r = f.edge(MASTER, 0, 1, vec![f.span(1, 2)]);
    assert_eq!(f.add(&r).unwrap(), r.id);
    let before = f.snapshot();
    assert_eq!(f.add(&r).unwrap(), r.id);
    assert_eq!(before, f.snapshot());
    let mut changed = r.clone();
    changed.type_id = f.ty("đặt tại");
    f.reject("conflict.state", || f.add(&changed));
    changed = r.clone();
    changed.source = f.wiki.0[4];
    f.reject("conflict.state", || f.add(&changed));
    r.spans.clear();
    f.reject("conflict.state", || f.add(&r));
}

// Nghiệm thu P-M42 ca 20.
#[test]
fn keeps_renamed_and_custom() {
    let f = ready();
    f.vault
        .write(DbFile::Workspace, |tx| {
            tx.execute(
                "UPDATE rel_types SET name='Renamed' WHERE name=?1",
                [MASTER],
            )?;
            Ok(())
        })
        .unwrap();
    f.add(&f.edge("Renamed", 0, 1, vec![])).unwrap();
    assert!(
        rows(
            &f._dir.snapshot(),
            "SELECT name FROM rel_types WHERE name='sư phụ của'"
        )
        .is_empty()
    );
    let g = Fixture::new();
    g.vault
        .write(DbFile::Workspace, |tx| {
            let id = Uuid::new_v4();
            create_object(tx, id, "rel_type", Some(g.scope), 1)?;
            tx.execute(
                "INSERT INTO rel_types(type_id, scope_id, family_no, name, from_types,
            to_types, created_utc_ms) VALUES(?1, ?2, 7, 'kính trọng', '[]', '[]', 1)",
                params![id.as_bytes(), g.scope.as_bytes()],
            )?;
            Ok(())
        })
        .unwrap();
    g.seed();
    assert_eq!(
        rows(
            &g._dir.snapshot(),
            "SELECT builtin FROM rel_types WHERE name='kính trọng'"
        ),
        [[Value::Integer(0)]]
    );
    assert_eq!(
        rows(
            &f._dir.snapshot(),
            "SELECT builtin FROM rel_types WHERE name='Renamed'"
        ),
        [[Value::Integer(1)]]
    );
    assert!(
        rows(
            &g._dir.snapshot(),
            "SELECT name FROM rel_types WHERE builtin=1"
        )
        .len()
            > 1
    );
}
