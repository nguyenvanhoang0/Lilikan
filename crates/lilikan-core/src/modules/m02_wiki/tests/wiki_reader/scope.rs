use super::*;
use crate::foundation::n1_vault::provenance::list_provenance;
use crate::modules::m02_wiki::{
    profile::{edit_alias, get_profile},
    tests::sample_vault,
};
use rusqlite::{Connection, OptionalExtension};

const LIB: Uuid = Uuid::from_u128(1);
const H: Uuid = Uuid::from_u128(101);
const X: Uuid = Uuid::from_u128(102);
const Y: Uuid = Uuid::from_u128(103);
const B: Uuid = Uuid::from_u128(104);
const D: Uuid = Uuid::from_u128(105);

use crate::modules::m02_wiki::{
    copy::{CopyOutcome, CopyReport, Omissions, copy_profile},
    list_profiles,
    scope::{reference_profile, unreference_profile as remove},
};
fn add(v: &Vault, s: Uuid, h: Uuid) -> Result<(), AppError> {
    reference_profile(v, s, h, 5)
}

fn created(r: CopyReport) -> Omissions {
    let CopyOutcome::Created(report) = r.outcome else {
        panic!("expected a fresh copy")
    };
    report
}

fn ref_ids(r: &Omissions) -> Vec<Uuid> {
    r.omitted_refs.iter().map(|target| target.id).collect()
}

fn field_codes(r: &Omissions) -> Vec<&str> {
    let mut codes: Vec<_> = r.omitted_fields.iter().map(|f| f.code.as_str()).collect();
    codes.sort_unstable();
    codes
}

fn copy(v: &Vault, h: Uuid, s: Uuid) -> Result<CopyReport, AppError> {
    copy_profile(v, OpId(D), h, s, 6)
}

fn internal(c: &Connection) -> Result<ProfilePage, AppError> {
    list_profiles(c, page(None, None))
}

fn setup() -> (TestDirectory, Vault) {
    let (dir, v) = sample_vault();
    for (id, name) in [(H, "Hạnh chung"), (X, "X"), (Y, "Y")] {
        create(&v, LIB, id, name, &["character"]);
    }
    add_alias(&v, OpId::new(), H, "Hà", 3).unwrap();
    (dir, v)
}

fn visible(c: &Connection, name: &str, id: Uuid, expected: bool) {
    let found = WikiReadProvider.find_by_name(c, find(name)).unwrap();
    let list = WikiReadProvider.profiles_list(c, page(None, None)).unwrap();
    assert_eq!(
        (
            found.iter().any(|p| p.profile_id == id),
            list.items.iter().any(|p| p.id == id)
        ),
        (expected, expected)
    );
    assert!(list.items.iter().any(|p| p.id == HANH));
}

#[test]
fn shared_names() {
    // Nghiệm thu P-M27 ca 1.
    let (dir, v) = setup();
    add(&v, STORY, H).unwrap();
    add(&v, STORY, H).unwrap();
    let c = dir.workspace();
    visible(&c, "Hà", H, true);
    rename_profile(&v, OpId::new(), H, "Hạnh mới", 4).unwrap();
    visible(&c, "Hạnh mới", H, true);
    merge_profiles(&v, OpId::new(), H, X, 5).unwrap();
    merge_profiles(&v, OpId::new(), X, Y, 6).unwrap();
    visible(&c, "Hạnh mới", Y, true);
    visible(&c, "Y", Y, true);
}

#[test]
fn unlinked() {
    // Nghiệm thu P-M27 ca 2, hồi quy, xanh trên mã cũ.
    let (dir, _v) = setup();
    visible(&dir.workspace(), "Hà", H, false);
}

#[test]
fn invalid_source() {
    // Nghiệm thu P-M27 ca 7, hồi quy, xanh trên mã cũ.
    let (_dir, v) = setup();
    add_story(&v, B);
    assert_eq!(add(&v, B, HANH).unwrap_err().code, "input.invalid");
}

#[test]
fn disabled() {
    // Nghiệm thu P-M27 ca 8.
    let (dir, v) = setup();
    add(&v, STORY, H).unwrap();
    cfg_module_set(
        &v,
        CfgModuleSetReq {
            op_id: OpId::new(),
            target: ScopeTarget::Story(StoryId(STORY)),
            change: ModuleChange::Feature {
                feature_key: "wiki.prof".into(),
                enabled: false.into(),
            },
        },
        4,
    )
    .unwrap();
    let a = add(&v, STORY, X);
    let b = copy(&v, H, STORY);
    let c = dir.workspace();
    assert_eq!(
        WikiReadProvider
            .profiles_list(&c, page(None, None))
            .err()
            .unwrap()
            .code,
        "contract.provider_off"
    );
    let list = internal(&c);
    for e in [a.err(), b.err(), remove(&v, STORY, H).err()] {
        let e = e.unwrap();
        assert_eq!(e.code, "module.off");
        assert_eq!(e.detail.as_deref(), Some("wiki.prof"));
    }
    assert!(list.unwrap().items.iter().any(|p| p.id == H));
}

fn refs(c: &Connection, p: Uuid, code: &str, ids: &[Uuid]) {
    let id = Uuid::new_v4();
    c.execute(
        "INSERT INTO wiki_attributes VALUES (?1,?2,'overview',?3,'[]',0,1)",
        params![id.as_bytes(), p.as_bytes(), code],
    )
    .unwrap();
    for (i, t) in ids.iter().enumerate() {
        c.execute(
            "INSERT INTO wiki_attribute_refs VALUES (?1,?2,?3,'wiki_profile')",
            params![id.as_bytes(), i as i64, t.as_bytes()],
        )
        .unwrap();
    }
}

#[test]
fn unlink_uses() {
    // Nghiệm thu P-M27 ca 6.
    let (dir, v) = setup();
    add_story(&v, B);
    add(&v, STORY, H).unwrap();
    merge_profiles(&v, OpId::new(), X, H, 4).unwrap();
    let c = dir.workspace();
    c.execute(
        "UPDATE text_anchors SET context_id=?1 WHERE anchor_id=?2",
        params![
            Uuid::from_u128(0x40).as_bytes(),
            Uuid::from_u128(0x17).as_bytes()
        ],
    )
    .unwrap();
    c.execute(
        "UPDATE wiki_text_links SET context_id = ?1, profile_id = ?2 WHERE anchor_id = ?3",
        params![
            Uuid::from_u128(0x40).as_bytes(),
            X.as_bytes(),
            Uuid::from_u128(0x17).as_bytes()
        ],
    )
    .unwrap();
    refs(&c, PLACE, "friend", &[H, H]);
    create(&v, B, D, "B", &[]);
    refs(&c, D, "friend", &[H]);
    archive_profile(
        &v,
        &ArchiveOperation {
            op_id: OpId::new(),
            root_object_id: PLACE,
            reason: None,
            now: 5,
        },
    )
    .unwrap();
    let e = remove(&v, STORY, H).unwrap_err();
    assert_eq!(e.code, "conflict.state");
    assert_eq!(e.detail.as_deref(), Some("text_link=1, attribute_ref=2"));
    let fields = e.fields.unwrap();
    assert_eq!(fields.len(), 2);
    for key in ["text_link", "attribute_ref"] {
        assert!(
            fields
                .iter()
                .any(|f| f.field == key && f.reason_key == "in_use")
        );
    }
    visible(&c, "Hà", H, true);
    c.execute(
        "UPDATE wiki_text_links SET confirm_code='rejected', profile_id=NULL WHERE profile_id=?1",
        [X.as_bytes()],
    )
    .unwrap();
    assert!(remove(&v, STORY, H).is_err());
    c.execute(
        "DELETE FROM wiki_attribute_refs WHERE attribute_id IN (SELECT attribute_id
         FROM wiki_attributes WHERE profile_id = ?1)",
        [PLACE.as_bytes()],
    )
    .unwrap();
    remove(&v, STORY, H).unwrap();
    visible(&c, "Hà", H, false);
}

fn define(c: &Connection, s: Uuid, code: &str, k: &str, r: Option<&str>) {
    c.execute(
        "INSERT INTO wiki_attribute_defs(scope_id, attribute_code, name, value_kind, ref_kind,
         created_utc_ms) VALUES(?1, ?2, ?2, ?3, ?4, 1)",
        params![s.as_bytes(), code, k, r],
    )
    .unwrap();
}

fn tag(c: &Connection, s: Uuid, name: &str) -> Uuid {
    let id = Uuid::new_v4();
    c.execute(
        "INSERT INTO wiki_tags(tag_id,scope_id,name) VALUES(?1,?2,?3)",
        params![id.as_bytes(), s.as_bytes(), name],
    )
    .unwrap();
    id
}

fn rich() -> (TestDirectory, Vault) {
    let (dir, v) = setup();
    add_story(&v, B);
    add(&v, B, Y).unwrap();
    let c = dir.workspace();
    c.execute(
        "INSERT INTO wiki_sections(profile_id, section_code, position, collapsed) VALUES(?1,
         'overview', 0, 1)",
        [H.as_bytes()],
    )
    .unwrap();
    for (code, ids) in [
        ("friends", vec![X, Y, H]),
        ("missing", vec![X]),
        ("other", vec![Y]),
    ] {
        define(&c, LIB, code, "ref", Some("wiki_profile"));
        refs(&c, H, code, &ids);
    }
    define(&c, B, "other", "ref", Some("idea"));
    for code in ["role", "color"] {
        define(&c, LIB, code, "option", None);
        let option = Uuid::new_v4();
        c.execute(
            "INSERT INTO wiki_attribute_options(option_id,scope_id,attribute_code,name,sort,hidden,builtin) VALUES(?1,?2,?3,'O',1,0,0)",
            params![option.as_bytes(), LIB.as_bytes(), code],
        )
        .unwrap();
        c.execute(
            "INSERT INTO wiki_attributes VALUES(?1,?2,'overview',?3,?4,1,1)",
            params![
                Uuid::new_v4().as_bytes(),
                H.as_bytes(),
                code,
                json!(option).to_string()
            ],
        )
        .unwrap();
    }
    define(&c, B, "role", "text", None);
    define(&c, B, "color", "option", None);
    for (id, sort) in [(30, 1), (20, 1), (19, 2)] {
        c.execute(
            "INSERT INTO wiki_attribute_options(option_id,scope_id,attribute_code,name,sort,hidden,builtin) VALUES(?1,?2,'color','O',?3,0,0)",
            params![Uuid::from_u128(id + 1000).as_bytes(), B.as_bytes(), sort],
        )
        .unwrap();
    }
    let t = tag(&c, LIB, "Straße");
    c.execute(
        "INSERT INTO wiki_tag_links VALUES(?1,?2)",
        params![H.as_bytes(), t.as_bytes()],
    )
    .unwrap();
    (dir, v)
}

fn values(c: &Connection, code: &str) -> Vec<(i64, Uuid)> {
    c.prepare(
        "SELECT r.position, r.target_id FROM wiki_attributes a
         JOIN wiki_attribute_refs r USING(attribute_id) WHERE a.profile_id = ?1
         AND a.attribute_code = ?2 ORDER BY r.position",
    )
    .unwrap()
    .query_map(params![D.as_bytes(), code], |r| {
        Ok((r.get(0)?, Uuid::from_bytes(r.get(1)?)))
    })
    .unwrap()
    .collect::<Result<_, _>>()
    .unwrap()
}

#[test]
fn full_copy() {
    // Nghiệm thu P-M27 ca 3, 5, 9 cùng giao dịch.
    let (dir, v) = rich();
    let r = copy(&v, H, B).unwrap();
    assert_eq!(r.id, D);
    let p = get_profile(&v, D).unwrap();
    assert_eq!(p.scope_id, B);
    assert_eq!(p.title, "Hạnh chung");
    assert_eq!(p.type_codes, ["character"]);
    assert_eq!(p.aliases.len(), 1);
    assert_ne!(p.aliases[0].id, get_profile(&v, H).unwrap().aliases[0].id);
    let mut c = dir.workspace();
    assert_eq!(
        c.query_row(
            "SELECT value FROM wiki_attributes WHERE profile_id = ?1 AND attribute_code = 'color'",
            [D.as_bytes()],
            |r| r.get::<_, String>(0)
        )
        .unwrap(),
        json!(Uuid::from_u128(1020)).to_string()
    );
    assert_eq!(
        c.query_row(
            "SELECT collapsed FROM wiki_sections WHERE profile_id=?1",
            [D.as_bytes()],
            |r| r.get::<_, i64>(0)
        )
        .unwrap(),
        1
    );
    assert_eq!(values(&c, "friends"), [(0, Y), (1, D)]);
    let r = created(r);
    assert!(ref_ids(&r).contains(&X));
    assert!(field_codes(&r).contains(&"role"));
    assert_eq!(copy(&v, H, B).unwrap().id, D);
    let stamps = list_provenance(&c.transaction().unwrap(), D).unwrap();
    assert_eq!(stamps.len(), 1);
    assert_eq!(stamps[0].source_object_id, Some(H));
    assert_eq!(stamps[0].operation_id, Some(OpId(D)));
}

#[test]
fn independent() {
    // Nghiệm thu P-M27 ca 4.
    let (_dir, v) = rich();
    let before = get_profile(&v, H).unwrap();
    copy(&v, H, B).unwrap();
    let p = get_profile(&v, D).unwrap();
    assert!(!p.aliases.is_empty());
    edit_alias(&v, OpId::new(), D, p.aliases[0].id, "new", 7).unwrap();
    assert_eq!(get_profile(&v, H).unwrap(), before);
    assert_eq!(get_profile(&v, D).unwrap().aliases[0].text, "new");
}

#[test]
fn partial() {
    // Nghiệm thu P-M27 ca 5.
    let (dir, v) = rich();
    let r = copy(&v, H, B).unwrap();
    let c = dir.workspace();
    let r = created(r);
    assert!(ref_ids(&r).contains(&X));
    assert_eq!(values(&c, "friends"), [(0, Y), (1, D)]);
    assert!(values(&c, "missing").is_empty());
    assert_eq!(
        c.query_row(
            "SELECT value FROM wiki_attributes WHERE profile_id = ?1 AND attribute_code = 'missing'",
            [D.as_bytes()],
            |r| r.get::<_, String>(0)
        )
        .unwrap(),
        "[]"
    );
}

#[test]
fn incompatible() {
    // Nghiệm thu P-M27 ca 9.
    let (dir, v) = rich();
    let r = created(copy(&v, H, B).unwrap());
    assert_eq!(field_codes(&r), ["other", "role"]);
    assert_eq!(
        dir.workspace()
            .query_row(
                "SELECT count(*) FROM wiki_attributes WHERE profile_id = ?1
         AND attribute_code IN ('other', 'role')",
                [D.as_bytes()],
                |r| r.get::<_, i64>(0)
            )
            .unwrap(),
        0
    );
}

#[test]
fn self_ref() {
    // Nghiệm thu P-M27 ca 10.
    let (dir, v) = rich();
    copy(&v, H, B).unwrap();
    assert_eq!(values(&dir.workspace(), "friends"), [(0, Y), (1, D)]);
}

fn tags(duplicate: bool) {
    let (dir, v) = rich();
    let c = dir.workspace();
    if duplicate {
        tag(&c, B, "strasse");
    }
    let t = tag(&c, B, "STRASSE");
    copy(&v, H, B).unwrap();
    assert_eq!(
        c.query_row(
            "SELECT tag_id FROM wiki_tag_links WHERE profile_id=?1",
            [D.as_bytes()],
            |r| r.get::<_, [u8; 16]>(0)
        )
        .optional()
        .unwrap(),
        Some(*t.as_bytes())
    );
}

#[test]
fn folded() {
    // Nghiệm thu P-M27 ca 11.
    tags(false);
}

#[test]
fn byte_order() {
    // Nghiệm thu P-M27 ca 12.
    tags(true);
}

#[test]
fn rollback() {
    // Nghiệm thu P-M27 ca 3, lỗi ngay khi ghi dấu.
    let (dir, v) = rich();
    let c = dir.workspace();
    c.execute_batch(
        "CREATE TRIGGER fail_stamp BEFORE INSERT ON provenance
         WHEN EXISTS (SELECT 1 FROM wiki_attributes WHERE profile_id = NEW.dest_object_id)
         AND EXISTS (SELECT 1 FROM wiki_tag_links WHERE profile_id = NEW.dest_object_id)
         BEGIN SELECT RAISE(ABORT, 'stamp'); END;",
    )
    .unwrap();
    assert!(copy(&v, H, B).is_err());
    assert_eq!(
        c.query_row(
            "SELECT count(*) FROM objects WHERE object_id=?1",
            [D.as_bytes()],
            |r| r.get::<_, i64>(0)
        )
        .unwrap(),
        0
    );
    assert_eq!(
        c.query_row(
            "SELECT count(*) FROM wiki_tags WHERE scope_id=?1",
            [B.as_bytes()],
            |r| r.get::<_, i64>(0)
        )
        .unwrap(),
        0
    );
    c.execute_batch("DROP TRIGGER fail_stamp").unwrap();
    assert_eq!(copy(&v, H, B).unwrap().id, D);
}

#[test]
fn story_copy() {
    // Nghiệm thu P-M27, chốt nguồn 21/12.
    let (_dir, v) = setup();
    add_story(&v, B);
    assert_eq!(copy(&v, PLACE, STORY).unwrap_err().code, "input.invalid");
    assert_eq!(copy(&v, PLACE, B).unwrap().id, D);
}

#[test]
fn missing_catalog_and_source_duplicates() {
    // Nghiệm thu P-M27 ca 3 và 12, gói có hai thẻ nguồn cùng khóa.
    let (dir, v) = rich();
    let c = dir.workspace();
    let tag_id = tag(&c, LIB, "STRASSE");
    c.execute(
        "INSERT INTO wiki_tag_links VALUES (?1, ?2)",
        params![H.as_bytes(), tag_id.as_bytes()],
    )
    .unwrap();
    c.execute(
        "INSERT INTO wiki_type_catalog(scope_id,type_code,name) VALUES(?1,'custom','Custom')",
        [LIB.as_bytes()],
    )
    .unwrap();
    c.execute(
        "INSERT INTO wiki_profile_types VALUES(?1,'custom')",
        [H.as_bytes()],
    )
    .unwrap();
    c.execute(
        "INSERT INTO wiki_section_catalog(scope_id,section_code,name,applies_to)
        VALUES(?1,'extra','Extra','[]')",
        [LIB.as_bytes()],
    )
    .unwrap();
    c.execute(
        "INSERT INTO wiki_sections(profile_id,section_code,position,hidden,parent_section_code)
        VALUES(?1,'extra',1,1,'overview')",
        [H.as_bytes()],
    )
    .unwrap();
    c.execute(
        "DELETE FROM wiki_attribute_options WHERE scope_id=?1",
        [B.as_bytes()],
    )
    .unwrap();
    copy(&v, H, B).unwrap();
    let counts:(i64,i64,i64,i64)=c.query_row(
        "SELECT (SELECT count(*) FROM wiki_type_catalog WHERE scope_id=?1 AND type_code='custom'),
         (SELECT count(*) FROM wiki_section_catalog WHERE scope_id=?1 AND section_code='extra'),
         (SELECT count(*) FROM wiki_sections WHERE profile_id=?2 AND hidden AND parent_section_code='overview'),
         (SELECT count(*) FROM wiki_attribute_options WHERE scope_id=?1 AND name='O')",
         params![B.as_bytes(),D.as_bytes()],|r|Ok((r.get(0)?,r.get(1)?,r.get(2)?,r.get(3)?))).unwrap();
    assert_eq!(counts, (1, 1, 1, 1));
    let tags: Vec<String> = c
        .prepare(
            "SELECT name FROM wiki_tags JOIN wiki_tag_links USING(tag_id)
        WHERE profile_id=?1 AND scope_id=?2",
        )
        .unwrap()
        .query_map(params![D.as_bytes(), B.as_bytes()], |r| r.get(0))
        .unwrap()
        .collect::<Result<_, _>>()
        .unwrap();
    assert_eq!(tags, ["STRASSE"]);
}
mod review;
mod sharing;

fn gender_copy(custom: bool) {
    use crate::modules::m02_wiki::{catalog::initialize_scope, definition::*};
    let (d, v) = setup();
    add_story(&v, B);
    for scope in [LIB, B] {
        initialize_scope(&v, scope, 5).unwrap();
    }
    let dst = list_selectable_options(&v, B, "gender").unwrap()[1].id;
    rename_option(&v, dst, "Con gái").unwrap();
    let src = if custom {
        add_option(&v, LIB, "gender", "Con gái", 4).unwrap()
    } else {
        list_selectable_options(&v, LIB, "gender").unwrap()[1].id
    };
    let c = d.workspace();
    let id = copy_with_gender(&v, &c, src);
    let selected = selected_gender(&c, id);
    assert_eq!(selected == dst, !custom);
    use crate::modules::m02_wiki::{Gender, profile_gender};
    assert_eq!(profile_gender(&c, id), (!custom).then_some(Gender::Female));
}

#[test]
fn gender_copy_renamed() {
    // Nghiệm thu P-M60 ca 6.
    gender_copy(false);
}
#[test]
fn gender_copy_custom() {
    // Nghiệm thu P-M60 ca 13.
    gender_copy(true);
}

fn copy_with_gender(v: &Vault, c: &Connection, src: Uuid) -> Uuid {
    c.execute("INSERT INTO wiki_attributes(attribute_id,profile_id,section_code,attribute_code,value,position,updated_utc_ms) VALUES(?1,?2,'overview','gender',?3,0,5)",params![Uuid::new_v4().as_bytes(),H.as_bytes(),serde_json::json!(src).to_string()]).unwrap();
    copy(v, H, B).unwrap().id
}

fn selected_gender(c: &Connection, id: Uuid) -> Uuid {
    let value: String = c
        .query_row(
            "SELECT value FROM wiki_attributes WHERE profile_id=? AND attribute_code='gender'",
            [id.as_bytes()],
            |r| r.get(0),
        )
        .unwrap();
    serde_json::from_str(&value).unwrap()
}

fn check_duplicate_gender(sort: i64, custom: bool) {
    use crate::modules::m02_wiki::{
        Gender, catalog::initialize_scope, definition::*, profile_gender,
    };
    let (d, v) = setup();
    add_story(&v, B);
    initialize_scope(&v, LIB, 5).unwrap();
    let female = list_selectable_options(&v, LIB, "gender").unwrap()[1].id;
    // Kho cũ có thể có tên trùng, P-M81 đã chặn tạo mới qua lệnh.
    let extra = Uuid::new_v4();
    let c = d.workspace();
    c.execute(
        "INSERT INTO wiki_attribute_options(option_id,scope_id,attribute_code,name,sort)
        VALUES (?,?,'gender','Nữ',?)",
        params![extra.as_bytes(), LIB.as_bytes(), sort],
    )
    .unwrap();
    let id = copy_with_gender(&v, &c, if custom { extra } else { female });
    let selected = selected_gender(&c, id);
    let check = || {
        let lookup = |key: Option<&str>| {
            c.query_row(
                "SELECT option_id FROM wiki_attribute_options
                WHERE scope_id=?1 AND attribute_code='gender' AND name='Nữ' AND builtin_code IS ?2",
                params![B.as_bytes(), key],
                |r| r.get(0).map(Uuid::from_bytes),
            )
            .unwrap()
        };
        assert_eq!(profile_gender(&c, id), (!custom).then_some(Gender::Female));
        let coded = lookup(Some("female"));
        let uncoded = lookup(None);
        assert_ne!(coded, uncoded);
        assert_eq!(selected, if custom { uncoded } else { coded });
        assert_eq!(selected_gender(&c, id), selected);
        assert_eq!(list_selectable_options(&v, B, "gender").unwrap().len(), 4);
    };
    check();
    initialize_scope(&v, B, 7).unwrap();
    check();
}

#[test]
fn gender_copy_custom_first() {
    // Nghiệm thu P-M60 B1, lựa chọn trùng tên đứng trước Nữ mặc định.
    check_duplicate_gender(0, false);
}
#[test]
fn gender_copy_builtin_first() {
    // Nghiệm thu P-M60 B1, đảo thứ tự, hồi quy xanh trên mã cũ.
    check_duplicate_gender(2, false);
}
#[test]
fn gender_copy_selects_uncoded_duplicate() {
    // Nghiệm thu P-M60 B1, chọn hàng tự thêm ở cả hai thứ tự.
    for sort in [0, 2] {
        check_duplicate_gender(sort, true);
    }
}
#[test]
fn gender_copy_to_author_field() {
    // Nghiệm thu P-M60 bất biến 6, hồi quy xanh trên mã cũ.
    use crate::modules::m02_wiki::{catalog::initialize_scope, definition::*, profile_gender};
    let (d, v) = setup();
    add_story(&v, B);
    initialize_scope(&v, LIB, 5).unwrap();
    let c = d.workspace();
    define(&c, B, "gender", "option", None);
    let dst = add_option(&v, B, "gender", "Nữ", 0).unwrap();
    let src = list_selectable_options(&v, LIB, "gender").unwrap()[1].id;
    let id = copy_with_gender(&v, &c, src);
    assert_eq!(selected_gender(&c, id), dst);
    assert_eq!(profile_gender(&c, id), None);
    assert!(
        !c.prepare(
            "SELECT 1 FROM wiki_attribute_options WHERE scope_id=? AND builtin_code IS NOT NULL"
        )
        .unwrap()
        .exists([B.as_bytes()])
        .unwrap()
    );
}
