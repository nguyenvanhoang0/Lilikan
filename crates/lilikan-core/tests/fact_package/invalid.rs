//! Gói có bản ghi sai.
use super::fixture::*;

/// Gói cố tình sai vẫn cần kê khai và hash đúng, nên chụp bằng codec giả rồi đọc bằng codec thật.
struct Wire(Vec<Value>);
impl PackageCodec for Wire {
    fn name(&self) -> &str {
        "m07_moc"
    }
    fn capture(&self, _: &Connection, _: &PackageSelection) -> Result<ModuleRecords, AppError> {
        Ok(ModuleRecords {
            records: self.0.clone(),
            ..Default::default()
        })
    }
    fn capture_parent(&self, record: &Value) -> Option<(&'static str, &'static str)> {
        FactPackageCodec.capture_parent(record)
    }
}

fn forged(c: &Case, records: Vec<Value>) -> std::path::PathBuf {
    let wire = Wire(records);
    c.capture(
        PackageScope::Story(c.id.story.0),
        &writers_with(Some(&wire)),
    )
    .unwrap()
}

fn drop_field(r: &mut Value, field: &str) {
    r.as_object_mut().unwrap().remove(field).unwrap();
}

type Break = fn(&mut Value);

// Nghiệm thu P-M85: ca 13. `r` là «Bến Gió» của ông Sáu, hai biên ở cảnh.
#[test]
fn malformed_records_are_rejected_before_any_write() {
    let c = Case::new();
    let target = c.twin();
    c.from(c.id.sau, JOB, "\"đi biển\"", c.at(5));
    let mut records = c.records();
    records.sort_by_key(|r| r["value"] != json!("\"Bến Gió\""));
    assert_eq!(records[0]["end_mode"], "scene");
    let take = [(c.id.sau, TakeIncoming)];
    let before = target.all();
    let cases: [(&str, Break); 23] = [
        ("broken json", |r| r["value"] = json!("{\"t\":")),
        ("null value", |r| r["value"] = json!(null)),
        ("parsed value", |r| r["value"] = json!({"t": "text"})),
        ("missing value", |r| drop_field(r, "value")),
        ("missing removal time", |r| drop_field(r, "removed_utc_ms")),
        ("removal time is text", |r| r["removed_utc_ms"] = json!("9")),
        ("removal reason is a number", |r| {
            r["removed_reason_code"] = json!(9)
        }),
        ("missing creation time", |r| {
            r["created_utc_ms"] = json!(null)
        }),
        ("newer codec", |r| r["codec_version"] = json!(2)),
        ("unknown column", |r| r["line_id"] = json!(Uuid::new_v4())),
        ("other profile kind", |r| {
            r["profile_kind"] = json!("rel_relation")
        }),
        ("unknown basis", |r| r["basis_code"] = json!("guess")),
        ("scene without its id", |r| {
            r["start_scene_id"] = json!(null)
        }),
        ("chapter mode with a scene", |r| {
            r["start_mode"] = json!("chapter")
        }),
        ("chapter next to a scene", |r| {
            r["end_chapter_id"] = json!(Uuid::new_v4())
        }),
        ("start is ongoing", |r| {
            r["start_mode"] = json!("ongoing");
            r["start_scene_id"] = json!(null)
        }),
        ("world mode", |r| r["start_mode"] = json!("world")),
        ("unknown mode", |r| r["end_mode"] = json!("someday")),
        ("external without a scene", |r| {
            r["end_mode"] = json!("ongoing");
            r["end_scene_id"] = json!(null);
            r["end_external"] = json!("purged_stub")
        }),
        ("unknown external", |r| r["end_external"] = json!("lost")),
        ("null external", |r| r["end_external"] = json!(null)),
        // Cảnh, Chương không có trong gói mà không khai `external`.
        ("scene missing from the package", |r| {
            r["start_scene_id"] = json!(Uuid::new_v4())
        }),
        ("chapter missing from the package", |r| {
            r["start_mode"] = json!("chapter");
            r["start_scene_id"] = json!(null);
            r["start_chapter_id"] = json!(Uuid::new_v4())
        }),
    ];
    for (name, spoil) in cases {
        let mut records = records.clone();
        spoil(&mut records[0]);
        let package = forged(&c, records);
        for result in [
            c.restore(&package).map(drop),
            target.import(&package, &take),
        ] {
            let code = result.map_err(|e| e.code);
            assert_eq!(code, Err("io.unreadable".into()), "{name}");
        }
        assert_eq!(target.all(), before, "{name}");
    }
    // Cùng đường đi đó với bản ghi nguyên vẹn, có cả `profile_kind` đúng, thì nhận.
    records[0]["profile_kind"] = json!("wiki_profile");
    target.import(&forged(&c, records), &take).unwrap();
    assert_eq!(target.all(), c.all());
}

// Nghiệm thu P-M85: mục Hợp đồng, `profile_kind` không vào gói nên loại lạ phải báo lỗi.
#[test]
fn a_fact_of_another_kind_of_object_stops_the_backup() {
    let c = Case::new();
    assert!(c.records().iter().all(|r| r.get("profile_kind").is_none()));
    c.sql(
        "UPDATE moc_fact_states SET profile_id=?1, profile_kind='rel_relation' WHERE profile_id=?2",
        &[&bytes(c.id.mentor[0]), &bytes(c.id.hanh)],
    );
    let error = c.try_package().unwrap_err();
    assert_eq!(error.code, "io.unreadable");
    assert!(error.detail.unwrap().contains("profile_kind"));
}

// Nghiệm thu P-G71: 15e. Gói ghi trước phiếu này vắng trường lý do: nhận, và coi là không rõ.
#[test]
fn a_package_without_removal_reasons_is_read_as_unknown() {
    let c = Case::new();
    let mut records = c.records();
    let facts = records.iter_mut().filter(|r| r["kind"] == "moc_fact_state");
    for record in facts {
        drop_field(record, "removed_reason_code");
    }
    let restored = c.restore(&forged(&c, records)).unwrap();
    let count = |c: &Case, filter: &str| -> i64 {
        c.one(
            &format!(
                "SELECT count(*) FROM moc_fact_states WHERE removed_utc_ms IS NOT NULL {filter}"
            ),
            &[],
        )
    };
    assert_eq!(count(&c, "AND removed_reason_code='author'"), 1);
    assert_eq!(count(&restored, ""), 1);
    assert_eq!(count(&restored, "AND removed_reason_code IS NULL"), 1);
}
