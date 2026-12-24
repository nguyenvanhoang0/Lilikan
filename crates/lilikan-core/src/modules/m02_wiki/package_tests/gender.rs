use crate::modules::m02_wiki::{Gender, profile_gender};
fn read(f: &Fixture) -> Option<Gender> {
    f.vault
        .read(DbFile::Workspace, |c| Ok(profile_gender(c, H)))
        .unwrap()
}
use super::*;
use crate::modules::m02_wiki::catalog::initialize_scope;

fn prepare(kind: &str, legacy: bool) -> (Fixture, Fixture, PathBuf) {
    let src = Fixture::new();
    let story = src.story();
    let dst = Fixture::restore(&src.capture(story, &Wire(vec![])), &WikiCodec).unwrap();
    if kind == "builtin" {
        initialize_scope(&dst.vault, story, 3).unwrap();
        if !legacy {
            dst.write(|tx|{tx.execute("UPDATE wiki_attribute_options SET name='Con gái' WHERE attribute_code='gender' AND name='Nữ'",[])?;Ok(())});
        }
    } else {
        dst.write(|tx|{tx.execute("INSERT INTO wiki_attribute_defs(scope_id,attribute_code,name,value_kind,created_utc_ms) VALUES(?,'gender','Riêng',?,1)",params![story.as_bytes(),kind])?;Ok(())});
    }
    src.write(|tx| profile(tx, story, H, "Hạnh"));
    src.cover(story);
    let mut record = field_record(story);
    let a = &mut record["attributes"][0];
    a["attribute_code"] = json!("gender");
    a["option"]["name"] = json!("Nữ");
    if !legacy {
        a["definition"]["builtin"] = json!(1);
        a["option"]["builtin"] = json!(1);
        a["option"]["builtin_code"] = json!("female");
    }
    let path = src.capture(story, &Wire(vec![record]));
    (src, dst, path)
}

#[test]
fn gender_import() {
    // Nghiệm thu P-M60 ca 9.
    let (_src, dst, path) = prepare("builtin", false);
    for _ in 0..2 {
        dst.import(&path, None).unwrap();
        assert_eq!(
            dst.count("SELECT count(*) FROM wiki_attribute_options WHERE attribute_code='gender'"),
            3
        );
        assert_eq!(read(&dst), Some(Gender::Female));
    }
}

#[test]
fn gender_import_author() {
    // Nghiệm thu P-M60 ca 10.
    let (_src, dst, path) = prepare("option", false);
    dst.import(&path, None).unwrap();
    assert_eq!(dst.count("SELECT count(*) FROM wiki_attribute_options WHERE name='Nữ' AND builtin=0 AND builtin_code IS NULL"),1);
    assert_eq!(read(&dst), None);
    assert_eq!(dst.count("SELECT count(*) FROM wiki_attribute_defs WHERE attribute_code='gender' AND builtin=0 AND name='Riêng'"),1);
}

#[test]
fn gender_legacy() {
    // Nghiệm thu P-M60 ca 7, hồi quy, xanh trên mã cũ.
    let (_src, dst, path) = prepare("text", true);
    assert_eq!(dst.import(&path, None).unwrap_err().code, "conflict.state");
    let (_src, dst, path) = prepare("option", true);
    dst.import(&path, None).unwrap();
    assert_eq!(
        dst.count("SELECT count(*) FROM wiki_attribute_options WHERE name='Nữ'"),
        1
    );
}

#[test]
fn gender_restore() {
    // Nghiệm thu P-M60 ca 5.
    let src = Fixture::new();
    let s = src.story();
    initialize_scope(&src.vault, s, 1).unwrap();
    src.write(|tx|{
 profile(tx,s,H,"Hạnh")?;
 let id=tx.query_row("SELECT option_id FROM wiki_attribute_options WHERE name='Nữ'",[],|r|r.get::<_,[u8;16]>(0))?;
 tx.execute("UPDATE wiki_attribute_options SET name='Con gái' WHERE option_id=?",[id])?;
 tx.execute("INSERT INTO wiki_attributes(attribute_id,profile_id,section_code,attribute_code,value,position,updated_utc_ms) VALUES(?1,?2,'overview','gender',?3,0,5)",params![FIELD.as_bytes(),H.as_bytes(),json!(Uuid::from_bytes(id)).to_string()])?;
 Ok(())});
    let dst = Fixture::restore(&src.capture(s, &WikiCodec), &WikiCodec).unwrap();
    assert_eq!(dst.count("SELECT count(*) FROM wiki_attribute_options WHERE name='Con gái' AND builtin_code='female'"),1);
    assert_eq!(read(&dst), Some(Gender::Female));
}

#[test]
fn gender_legacy_reuses_seeded_option() {
    // Nghiệm thu P-M60 ca 7, hồi quy xanh trên mã cũ.
    let (_src, dst, path) = prepare("builtin", true);
    let existing = dst.read(|db| {
        db.query_row(
        "SELECT option_id FROM wiki_attribute_options WHERE attribute_code='gender' AND name='Nữ'",
        [],|r|r.get(0).map(Uuid::from_bytes))
    });
    dst.import(&path, None).unwrap();
    let value: String = dst.read(|db| {
        db.query_row(
            "SELECT value FROM wiki_attributes WHERE profile_id=? AND attribute_code='gender'",
            [H.as_bytes()],
            |r| r.get(0),
        )
    });
    assert_eq!(serde_json::from_str::<Uuid>(&value).unwrap(), existing);
    assert_eq!(
        dst.count("SELECT count(*) FROM wiki_attribute_options WHERE attribute_code='gender'"),
        3
    );
}
