//! Nghiệm thu P-M48: hồ sơ không nhãn đi qua sao lưu, phục hồi và nhập.
use super::*;
use crate::modules::m02_wiki::{
    profile::{NewProfile, create_profile, get_profile, set_profile_types},
    tests::set_wiki_level,
};

const BRIDGE: &str = "Cây cầu gãy";

impl Fixture {
    fn enable_wiki(&self, story: Uuid) {
        for target in [
            ScopeTarget::Library(LibraryId(self.library())),
            ScopeTarget::Story(StoryId(story)),
        ] {
            set_wiki_level(&self.vault, target, ModuleLevel::Basic);
        }
    }

    fn create(&self, scope_id: Uuid, title: &str, type_codes: &[&str]) -> Uuid {
        let request = NewProfile {
            op_id: OpId::new(),
            scope_id,
            title,
            type_codes,
        };
        create_profile(&self.vault, &request, 7).unwrap()
    }

    fn types(&self, id: Uuid) -> Vec<String> {
        get_profile(&self.vault, id).unwrap().type_codes
    }

    /// Kết quả theo hồ sơ của mọi lượt nhập, xếp theo thứ tự ghi.
    fn import_results(&self, id: Uuid) -> Vec<String> {
        self.read(|db| {
            db.prepare("SELECT result FROM op_item_results WHERE item_key=?1 ORDER BY rowid")?
                .query_map([format!("m02_wiki:{id}")], |row| row.get(0))?
                .collect()
        })
    }
}

/// Truyện có Hạnh (Nhân vật) và «Cây cầu gãy» không nhãn.
fn source_with_bridge() -> (Fixture, Uuid, Uuid, Uuid) {
    let source = Fixture::new();
    let story = source.story();
    source.enable_wiki(story);
    let hanh = source.create(story, "Hạnh", &["character"]);
    let bridge = source.create(story, BRIDGE, &[]);
    (source, story, hanh, bridge)
}

/// Bản ghi đủ trường mở rộng của codec 1.
fn extended(primary: Value, types: Value) -> Value {
    let mut record = field_record(Uuid::from_u128(16));
    record["attributes"] = json!([]);
    record["profile_type"] = primary;
    record["types"] = types;
    record
}

fn assert_unreadable(record: &Value) {
    let target = Fixture::new();
    let validated = PackageCodec::validate(&WikiCodec, record);
    assert_eq!(validated.unwrap_err().code, "io.unreadable", "{record}");
    let loaded = target.vault.write(DbFile::Workspace, |tx| {
        WikiCodec.load(tx, std::slice::from_ref(record))
    });
    assert_eq!(loaded.unwrap_err().code, "io.unreadable", "{record}");
    assert_eq!(target.count("SELECT count(*) FROM wiki_profiles"), 0);
}

// Nghiệm thu P-M48 ca 1: phục hồi đủ hai hồ sơ, không tự gắn nhãn.
#[test]
fn restores_story_with_an_unlabeled_profile() {
    let (source, story, hanh, bridge) = source_with_bridge();
    let target = Fixture::restore(&source.capture(story, &WikiCodec), &WikiCodec).unwrap();
    assert_eq!(target.count("SELECT count(*) FROM wiki_profiles"), 2);
    assert_eq!(target.types(hanh), ["character"]);
    assert_eq!(target.types(bridge), [""; 0]);
    for id in [hanh, bridge] {
        assert_eq!(
            get_profile(&target.vault, id).unwrap(),
            get_profile(&source.vault, id).unwrap()
        );
    }
}

// Nghiệm thu P-M48 ca 2: hồ sơ Thư viện, gói Thư viện và gói Truyện có tham chiếu Dùng chung.
#[test]
fn restores_unlabeled_library_profile_in_both_scopes() {
    let source = Fixture::new();
    let story = source.story();
    source.enable_wiki(story);
    let bridge = source.create(source.library(), BRIDGE, &[]);
    source.write(|tx| add_shared_ref(tx, story, bridge, "wiki_profile", 1));
    for scope in [PackageScope::Library, PackageScope::Story(story)] {
        let path = source.capture_scope(scope, &WikiCodec);
        let target = Fixture::restore(&path, &WikiCodec).unwrap();
        assert_eq!(target.types(bridge), [""; 0]);
        assert_eq!(
            get_profile(&target.vault, bridge).unwrap(),
            get_profile(&source.vault, bridge).unwrap()
        );
    }
}

// Nghiệm thu P-M48 ca 3: bỏ hết nhãn không làm mất mục.
#[test]
fn restores_sections_after_every_label_is_removed() {
    let (source, story, hanh, _) = source_with_bridge();
    source.write(|tx| {
        tx.execute(
            "INSERT INTO wiki_sections (profile_id,section_code) VALUES (?1,'appearance')",
            [hanh.as_bytes()],
        )?;
        Ok(())
    });
    set_profile_types(&source.vault, OpId::new(), hanh, &[], 8).unwrap();
    let target = Fixture::restore(&source.capture(story, &WikiCodec), &WikiCodec).unwrap();
    assert_eq!(target.types(hanh), [""; 0]);
    let sections: Vec<String> = target.read(|db| {
        db.prepare("SELECT section_code FROM wiki_sections WHERE profile_id=?1")?
            .query_map([hanh.as_bytes()], |row| row.get(0))?
            .collect()
    });
    assert_eq!(sections, ["appearance"]);
}

// Nghiệm thu P-M48 ca 4: nhập vào kho chưa có, rồi nhập lại không báo khác.
#[test]
fn imports_an_unlabeled_profile_and_replays_without_conflict() {
    let (source, story, _, bridge) = source_with_bridge();
    let path = source.capture(story, &WikiCodec);
    let target = Fixture::new();
    target.import(&path, None).unwrap();
    assert_eq!(target.types(bridge), [""; 0]);
    let replay = target.import(&path, None).unwrap();
    assert!(!replay.to_string().contains("conflict"), "{replay}");
    assert_eq!(target.import_results(bridge), ["take_incoming", "reuse"]);
    assert_eq!(target.types(bridge), [""; 0]);
}

// Nghiệm thu P-M48 ca 5: kho đã gắn Địa điểm thì gói không nhãn không gỡ nhãn của kho.
#[test]
fn importing_an_unlabeled_profile_keeps_the_local_label() {
    let (source, story, _, bridge) = source_with_bridge();
    let path = source.capture(story, &WikiCodec);
    let target = Fixture::new();
    target.import(&path, None).unwrap();
    target.enable_wiki(story);
    set_profile_types(&target.vault, OpId::new(), bridge, &["place"], 8).unwrap();
    for (decision, result) in [
        (None, "conflict.state"),
        (Some(ImportDecision::KeepLocal), "keep_local"),
    ] {
        let decision = decision.map(|choice| (bridge, choice));
        target
            .import_with(&path, decision, Uuid::new_v4(), true)
            .unwrap();
        assert_eq!(target.import_results(bridge).last().unwrap(), result);
        assert_eq!(target.types(bridge), ["place"]);
    }
}

// Nghiệm thu P-M48 ca 6: hồi quy, mã cũ đã từ chối cả ba bản ghi mâu thuẫn.
#[test]
fn rejects_primary_label_that_disagrees_with_the_label_list() {
    let mut missing = extended(Value::Null, json!([]));
    missing.as_object_mut().unwrap().remove("profile_type");
    for record in [
        extended(Value::Null, json!(["character"])),
        extended(json!("character"), json!([])),
        extended(Value::Null, Value::Null),
        missing,
    ] {
        assert_unreadable(&record);
    }
}

// Ca kề ca 6 (Bất biến 1, 2): null kèm mảng rỗng, và nhãn chính không phải mã nhỏ nhất.
#[test]
fn accepts_matching_primary_label_and_label_list() {
    for (primary, types) in [
        (Value::Null, json!([])),
        (json!("location"), json!(["character", "location"])),
    ] {
        PackageCodec::validate(&WikiCodec, &extended(primary, types)).unwrap();
    }
}

// Nghiệm thu P-M48 ca 11: hồi quy, bản ghi D03 không có `types` thì không nhận null.
#[test]
fn rejects_null_label_in_a_d03_record() {
    let mut record = base(Uuid::from_u128(16), H, "Hạnh");
    record["profile_type"] = Value::Null;
    assert_unreadable(&record);
    assert_eq!(
        PackageCodec::validate(&LegacyWikiCodec, &record)
            .unwrap_err()
            .code,
        "io.unreadable"
    );
}

// Nghiệm thu P-M48 ca 8: hồi quy, tệp bản ghi của hồ sơ hai nhãn giữ từng byte như trước phiếu.
#[test]
fn labeled_profile_package_keeps_its_bytes() {
    let source = Fixture::new();
    let story = source.story();
    source.write(|tx| {
        profile(tx, story, H, "Hạnh")?;
        tx.execute(
            "INSERT INTO wiki_profile_types VALUES (?1,'location')",
            [H.as_bytes()],
        )?;
        Ok(())
    });
    let path = source.capture(story, &WikiCodec);
    let manifest: PackageManifest =
        serde_json::from_slice(&fs::read(path.join("manifest.json")).unwrap()).unwrap();
    let file = manifest
        .files
        .iter()
        .find(|entry| entry.codec.as_deref() == Some("m02_wiki"))
        .unwrap();
    let raw = fs::read_to_string(path.join(&file.path)).unwrap();
    // Chuỗi chụp từ mã trước phiếu; chỉ ID Truyện đổi theo lượt chạy.
    let expected = concat!(
        r#"{"attributes":[],"body_doc_id":null,"codec_version":1,"cover_asset_id":null,"#,
        r#""created_utc_ms":1,"id":"00000000-0000-0000-0000-000000000015","kind":"wiki_profile","#,
        r#""names":[],"owner_scope_id":"STORY","owner_scope_kind":"story","#,
        r#""profile_type":"character","redirects":[],"sections":[],"summary":null,"tags":[],"#,
        r#""title":"Hạnh","types":["character","location"],"updated_utc_ms":7}"#,
        "\n"
    );
    assert_eq!(raw, expected.replace("STORY", &story.to_string()));
}

// Nghiệm thu P-M48 ca 9: hồ sơ chỉ có tên.
#[test]
fn restores_an_unlabeled_profile_without_any_content() {
    let source = Fixture::new();
    let story = source.story();
    source.write(|tx| {
        create_object(tx, Y, "wiki_profile", Some(story), 1)?;
        tx.execute(
            "INSERT INTO wiki_profiles (profile_id,title,created_utc_ms,updated_utc_ms)
             VALUES (?1,?2,1,7)",
            params![Y.as_bytes(), BRIDGE],
        )?;
        Ok(())
    });
    let target = Fixture::restore(&source.capture(story, &WikiCodec), &WikiCodec).unwrap();
    let empty = "SELECT count(*) FROM wiki_profiles p WHERE title='Cây cầu gãy'
        AND summary IS NULL AND body_doc_id IS NULL AND cover_asset_id IS NULL
        AND NOT EXISTS (SELECT 1 FROM wiki_sections s WHERE s.profile_id=p.profile_id)
        AND NOT EXISTS (SELECT 1 FROM wiki_attributes a WHERE a.profile_id=p.profile_id)
        AND NOT EXISTS (SELECT 1 FROM wiki_profile_types t WHERE t.profile_id=p.profile_id)";
    assert_eq!(target.count(empty), 1);
}
