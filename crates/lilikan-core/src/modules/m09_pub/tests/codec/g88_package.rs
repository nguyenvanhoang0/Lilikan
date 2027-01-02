use super::{
    super::{
        g22::{DEC_1, record},
        g88::{add_first, as_kind, number, records},
    },
    *,
};

fn story_of_target(vault: &Vault, name: &str) -> ContextId {
    vault
        .read(DbFile::Workspace, |db| {
            let sql =
                "SELECT c.context_id FROM contexts c JOIN pub_targets t ON t.story_id = c.scope_id
                       WHERE t.name = ?1 AND c.context_kind = 'main'";
            Ok(db.query_row(sql, [name], |row| row.get(0).map(ContextId::from_bytes))?)
        })
        .unwrap()
}

fn rows(f: &Fixture) -> Vec<Value> {
    let out = TempDir::new();
    let package = export(f, &out);
    read_batch(
        &package,
        &manifest_batch_path(&package, "records/modules/m09_pub/"),
    )
    .into_iter()
    .filter(|row| row["kind"] == "pub_record")
    .collect()
}

// Nghiệm thu P-G88 ca 7: số đi theo lần đăng khi phục hồi, nhập gói (hai lần) và sao chép Truyện, kể cả dãy riêng.
#[test]
fn recorded_numbers_travel_with_the_package() {
    let (f, t, ch, _) = sample();
    let extra = f.chapter().0;
    as_kind(&f, "side", "own_seq", &[extra]);
    let none = f.chapter().0;
    as_kind(&f, "note", "none", &[none]);
    for (day, chapter) in (0..).zip([ch, extra, none]) {
        record(
            &f,
            f.scope(chapter, t, "vi"),
            None,
            DEC_1 + day,
            DEC_1 + day,
        );
    }
    // Số lúc ghi khác số đang có, nên nơi nhận không thể tính lại mà đúng.
    add_first(&f, ch);
    let out = TempDir::new();
    let p = export(&f, &out);
    let restored = restore_with_pub(&p, &out.0);
    let dir = TempDir::new();
    let imported = Vault::open(&dir.0).unwrap();
    for _ in 0..2 {
        import_with_pub(&imported, &p, &ImportRequest::default()).unwrap();
    }
    rename_target(&f.vault, t, "local").unwrap();
    let copy = ImportRequest {
        decisions: [(f.story_id.0, ImportDecision::Copy)].into(),
        ..Default::default()
    };
    import_with_pub(&f.vault, &p, &copy).unwrap();
    for vault in [&restored, &imported, &f.vault] {
        let seen: Vec<_> = records(vault, story_of_target(vault, "T1"))
            .iter()
            .map(number)
            .collect();
        assert_eq!(
            json!(seen),
            json!([
                ["main", 1, null],
                ["side", 1, "Ngoại truyện"],
                [null, null, null]
            ])
        );
    }
}

// Nghiệm thu P-G88 ca 7: lần đăng chưa có số giữ nguyên dạng gói cũ, và gói cũ nhập vào thì trống như ca 4.
#[test]
fn a_record_without_a_number_keeps_the_old_package_shape() {
    let (f, t, ch, _) = sample();
    f.append_publication(f.scope(ch, t, "vi"), 1, None, "publish", 7, None);
    let old = rows(&f).remove(0);
    assert!(old.get("recorded_series").is_none() && old.get("recorded_chapter_no").is_none());
    record(&f, f.scope(ch, t, "vi"), None, DEC_1, DEC_1);
    let new = rows(&f);
    let new = new.iter().find(|row| row["id"] != old["id"]).unwrap();
    assert_eq!(new["recorded_series"], json!("main"));
    assert_eq!(new["recorded_chapter_no"], json!(1));

    let (f, t, ch, r) = sample();
    load(&f, &[publication(&f, t, ch, r)]).unwrap();
    let seen = records(&f.vault, f.context_id);
    assert_eq!(number(&seen[0]), json!([null, null, null]));
}

// Nghiệm thu P-G88 ca 7: số chữ, số âm, dãy không phải chữ, hay chỉ có một nửa đều bị từ chối, không ghi gì.
#[test]
fn refuses_malformed_numbers() {
    let refuse = |series: Value, number: Value| {
        let (f, t, ch, r) = sample();
        let mut row = publication(&f, t, ch, r);
        row["recorded_series"] = series;
        row["recorded_chapter_no"] = number;
        let validated = RestoreCodec::validate(&PubPackageCodec, &row);
        assert_eq!(validated.unwrap_err().code, "io.unreadable");
        assert_eq!(load(&f, &[row]).unwrap_err().code, "io.unreadable");
        assert_eq!(count(&f.vault, "SELECT count(*) FROM pub_records"), 0);
    };
    refuse(json!("main"), json!("12"));
    refuse(json!("main"), json!(-1));
    refuse(json!(1), json!(12));
    refuse(json!("main"), Value::Null);
    refuse(Value::Null, json!(12));
}
