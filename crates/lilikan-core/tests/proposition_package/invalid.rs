//! Gói có bản ghi sai.
use super::fixture::*;

/// Gói cố tình sai vẫn cần kê khai và hash đúng, nên chụp bằng codec giả rồi đọc bằng codec thật.
struct Wire(Vec<Value>);
impl PackageCodec for Wire {
    fn name(&self) -> &str {
        "m06_prop"
    }
    fn capture(&self, _: &Connection, _: &PackageSelection) -> Result<ModuleRecords, AppError> {
        Ok(ModuleRecords {
            records: self.0.clone(),
            ..Default::default()
        })
    }
}

pub fn forged(c: &Case, records: Vec<Value>) -> std::path::PathBuf {
    let wire = Wire(records);
    let mut codecs = CodecRegistry::default();
    codecs.register(&WikiPackageCodec).unwrap();
    codecs.register(&TimelineCodec).unwrap();
    codecs.register(&wire).unwrap();
    c.capture(PackageScope::Story(c.id.story.0), &codecs)
        .unwrap()
}

type Break = fn(&mut Value);

// Nghiệm thu P-M86: ca 10. `r` là «Ai đốt ghe», lượt thứ hai có Độc giả và ngụ ý «chìa khóa».
#[test]
fn malformed_records_are_rejected_before_any_write() {
    let c = Case::new();
    let target = c.twin();
    c.close(c.id.fire, 2);
    // «Chìa khóa» cũng phải khác thì mới được nạp lại cùng lô với mệnh đề ngụ ý nó.
    edit_question(&target.v, c.id.ctx, c.id.key, "Chìa khóa đâu?").unwrap();
    let mut records: Vec<Value> = open_package(&c.package(), &writers())
        .unwrap()
        .records
        .into_iter()
        .filter(|r| r["kind"] == "prop_proposition")
        .collect();
    records.sort_by_key(|r| r["id"] != json!(c.id.fire));
    let decisions = [(c.id.fire, TakeIncoming), (c.id.key, TakeIncoming)];
    let before = target.state();
    let cases: [(&str, Break); 24] = [
        ("missing column", |r| {
            drop(r.as_object_mut().unwrap().remove("question"))
        }),
        // Trường trống được vẫn phải có mặt.
        ("missing nullable column", |r| {
            drop(
                r["turns"][0]
                    .as_object_mut()
                    .unwrap()
                    .remove("implied_answer_id"),
            )
        }),
        ("missing list", |r| {
            drop(r.as_object_mut().unwrap().remove("pins"))
        }),
        ("unknown column", |r| r["turns"][0]["later"] = json!(1)),
        // P-K16 ca 8: chỉ thiếu trường mới là không có ghi chú.
        ("null note", |r| r["note"] = json!(null)),
        ("note is not text", |r| r["note"] = json!(7)),
        // P-G09 ca 9: câu đã nói theo cùng luật.
        ("null quote", |r| r["turns"][0]["quote"] = json!(null)),
        ("quote is not text", |r| r["turns"][0]["quote"] = json!(7)),
        ("newer codec", |r| r["codec_version"] = json!(2)),
        ("spoken answer not in proposition", |r| {
            r["turns"][0]["leans_answer_id"] = json!(Uuid::new_v4())
        }),
        ("spoken version not in proposition", |r| {
            r["turns"][0]["leans_version"] = json!(9)
        }),
        ("implied answer not in target", |r| {
            r["turns"][1]["implied_answer_id"] = json!(Uuid::new_v4())
        }),
        ("half an implication", |r| {
            r["turns"][1]["implied_answer_version"] = json!(null)
        }),
        ("reader with a profile", |r| {
            r["turns"][0]["people"][0]["is_reader"] = json!(true)
        }),
        ("nobody", |r| {
            r["turns"][0]["people"][0]["profile"] = json!(null)
        }),
        ("unknown turn kind", |r| {
            r["turns"][0]["turn_kind"] = json!("hum")
        }),
        ("unknown orphan code", |r| {
            r["turns"][0]["orphan_code"] = json!("lost")
        }),
        ("unknown reaction", |r| {
            r["turns"][0]["people"][0]["reaction_code"] = json!("shrug")
        }),
        ("repeated turn", |r| r["turns"][1] = r["turns"][0].clone()),
        ("closing of an open proposition", |r| {
            r["status"] = json!("open")
        }),
        // P-K03 ca 8: cờ «Nền» và hai ID loại trừ nhau, lượt ở «Nền» cần mệnh đề ở «Nền».
        ("start before the story and in a chapter", |r| {
            r["start_before_story"] = json!(true)
        }),
        ("start nowhere", |r| {
            r["start_chapter_id"] = json!(null);
            r["start_scene"] = json!(null)
        }),
        ("turn before the start", |r| {
            r["turns"][0]["chapter_id"] = json!(null);
            r["turns"][0]["scene"] = json!(null);
            r["turns"][0]["before_story"] = json!(true)
        }),
        ("lost turn before the story", |r| {
            r["start_chapter_id"] = json!(null);
            r["start_scene"] = json!(null);
            r["start_before_story"] = json!(true);
            r["turns"][0]["chapter_id"] = json!(null);
            r["turns"][0]["scene"] = json!(null);
            r["turns"][0]["before_story"] = json!(true);
            r["turns"][0]["orphan_code"] = json!("scene_moved")
        }),
    ];
    for (name, spoil) in cases {
        let mut records = records.clone();
        spoil(&mut records[0]);
        let package = forged(&c, records);
        let refused = [
            c.restore(&package).map(drop),
            target.import(&package, &decisions),
        ];
        for result in refused {
            assert_eq!(
                result.map_err(|e| e.code),
                Err("io.unreadable".into()),
                "{name}"
            );
        }
        assert_eq!(target.state(), before, "{name}");
    }
    // Cùng đường đi đó với bản ghi nguyên vẹn thì nhận.
    target.import(&forged(&c, records), &decisions).unwrap();
    assert_eq!(target.state(), c.state());
}
