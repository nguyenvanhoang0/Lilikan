//! Nghiệm thu P-M88, phần hồ sơ Wiki: hai máy cùng một gốc, nhập gói của máy kia.
use super::super::{
    lifecycle::{merge_profiles, purge_profile},
    profile::archive_profile,
    tests::set_wiki_level,
};
use super::*;
use crate::{
    common::breakpoint::{is_breakpoint, with_breakpoints},
    foundation::n1_vault::{archive::ArchiveOperation, import::ImportItem},
};
use ImportDecision::{Copy, KeepLocal, TakeIncoming};
use std::num::NonZeroUsize;

mod bodies;
mod references;
mod reimport;

const TITLE: Uuid = Uuid::from_u128(51);
const JOB: Uuid = Uuid::from_u128(52);
const HOME: Uuid = Uuid::from_u128(53);
pub(super) const BATCH: &str = "import.after_batch_commit";

/// `here` nhận gói, `there` xuất gói. Cả hai có Hạnh và Lão Lục trong cùng Truyện.
struct Machines {
    here: Fixture,
    there: Fixture,
    story: Uuid,
}

fn machines(build: impl FnOnce(&Transaction<'_>, Uuid) -> Result<(), AppError>) -> Machines {
    let there = Fixture::new();
    let story = there.story();
    there.write(|tx| {
        profile(tx, story, H, "Hạnh")?;
        profile(tx, story, Y, "Lão Lục")?;
        build(tx, story)
    });
    let here = Fixture::restore(&there.capture(story, &WikiCodec), &WikiCodec).unwrap();
    for (vault, scope) in [(&here, story), (&there, story)] {
        let library = ScopeTarget::Library(LibraryId(vault.library()));
        for scope in [library, ScopeTarget::Story(StoryId(scope))] {
            set_wiki_level(&vault.vault, scope, ModuleLevel::Basic);
        }
    }
    Machines { here, there, story }
}

fn rich(tx: &Transaction<'_>, story: Uuid) -> Result<(), AppError> {
    names_and_tag(tx, story, H)?;
    ref_field(tx, story, Y)?;
    define(tx, story, "title")?;
    define(tx, story, "job")?;
    text(tx, TITLE, "title", "Cô giáo", 1)?;
    text(tx, JOB, "job", "Dạy học", 2)
}

fn define(tx: &Transaction<'_>, scope: Uuid, code: &str) -> Result<(), AppError> {
    tx.execute(
        "INSERT INTO wiki_attribute_defs (scope_id,attribute_code,name,value_kind,created_utc_ms)
         VALUES (?1,?2,?2,'text',1)",
        params![scope.as_bytes(), code],
    )?;
    Ok(())
}

fn text(
    tx: &Transaction<'_>,
    id: Uuid,
    code: &str,
    value: &str,
    position: i64,
) -> Result<(), AppError> {
    tx.execute(
        "INSERT INTO wiki_attributes VALUES (?1,?2,'appearance',?3,?4,?5,7)",
        params![
            id.as_bytes(),
            H.as_bytes(),
            code,
            json!(value).to_string(),
            position
        ],
    )?;
    Ok(())
}

fn sql(f: &Fixture, statement: &str, values: impl rusqlite::Params) {
    f.write(|tx| {
        assert_eq!(tx.execute(statement, values)?, 1, "{statement}");
        Ok(())
    });
}

fn summary(f: &Fixture, id: Uuid, text: &str, now: i64) {
    sql(
        f,
        "UPDATE wiki_profiles SET summary=?2, updated_utc_ms=?3 WHERE profile_id=?1",
        params![id.as_bytes(), text, now],
    );
}

/// Mọi hàng của các bảng nêu tên, theo thứ tự ổn định.
fn dump_tables(f: &Fixture, tables: &[String]) -> Vec<String> {
    f.read(|db| {
        let mut out = Vec::new();
        for table in tables {
            let mut query = db.prepare(&format!("SELECT * FROM {table}"))?;
            let columns = query.column_count();
            let mut rows = query
                .query_map([], |row| {
                    let cells = (0..columns)
                        .map(|i| Ok(format!("{:?}", row.get_ref(i)?)))
                        .collect::<rusqlite::Result<Vec<_>>>()?;
                    Ok(format!("{table}: {}", cells.join(" | ")))
                })?
                .collect::<rusqlite::Result<Vec<_>>>()?;
            rows.sort();
            out.extend(rows);
        }
        Ok(out)
    })
}

/// Toàn kho trừ sổ việc của chính lượt nhập.
pub(super) fn whole(f: &Fixture) -> Vec<String> {
    let tables = f.read(|db| {
        db.prepare(
            "SELECT name FROM sqlite_schema WHERE type='table' AND name NOT LIKE 'sqlite_%'
             AND name NOT IN ('op_jobs','op_attempts','op_item_results') ORDER BY name",
        )?
        .query_map([], |row| row.get(0))?
        .collect::<rusqlite::Result<Vec<String>>>()
    });
    dump_tables(f, &tables)
}

fn wiki(f: &Fixture) -> Vec<String> {
    let tables = [
        "wiki_profiles",
        "wiki_profile_types",
        "wiki_names",
        "wiki_sections",
        "wiki_attributes",
        "wiki_attribute_refs",
        "wiki_tag_links",
        "wiki_merges",
        "wiki_redirects",
    ];
    dump_tables(f, &tables.map(str::to_owned))
}

impl Machines {
    fn package(&self) -> PathBuf {
        self.there.capture(self.story, &WikiCodec)
    }

    fn import(&self, path: &Path, choices: &[(Uuid, ImportDecision)]) -> Result<Value, AppError> {
        self.import_job(path, choices, Uuid::new_v4())
    }

    fn import_job(
        &self,
        path: &Path,
        choices: &[(Uuid, ImportDecision)],
        job: Uuid,
    ) -> Result<Value, AppError> {
        choose(&self.here, path, choices, job)
    }

    fn pending(&self, path: &Path) -> Vec<(Uuid, bool)> {
        let mut items = preview(&self.here, path)
            .items
            .iter()
            .map(|item| (item.id, item.take_incoming_allowed))
            .collect::<Vec<_>>();
        items.sort();
        items
    }

    fn item(&self, path: &Path, id: Uuid) -> ImportItem {
        preview(&self.here, path)
            .items
            .into_iter()
            .find(|item| item.id == id)
            .unwrap()
    }

    /// Lấy Hạnh. Ca 18: nhập lại cùng gói thì không còn gì phải chọn.
    fn take(&self) -> PathBuf {
        let path = self.package();
        assert_eq!(self.pending(&path), [(H, true)]);
        let report = self.import(&path, &[(H, TakeIncoming)]).unwrap();
        assert_eq!(report["unresolved_items"], json!([]));
        assert_eq!(self.pending(&path), []);
        path
    }

    /// Mục không lấy được: xem trước nêu mã, nhập thẳng dừng khi kho chưa đổi.
    fn refuses(&self, id: Uuid, reason: &str, detail: &str) {
        let path = self.package();
        let item = self.item(&path, id);
        assert!(!item.take_incoming_allowed);
        assert_eq!(item.take_incoming_blocked.as_deref(), Some(reason));
        let choices = self
            .pending(&path)
            .into_iter()
            .map(|(other, _)| (other, if other == id { TakeIncoming } else { KeepLocal }))
            .collect::<Vec<_>>();
        let before = whole(&self.here);
        let error = self.import(&path, &choices).unwrap_err();
        assert_eq!(error.code, "conflict.state");
        let text = error.detail.unwrap_or_default();
        assert!(text.contains(detail), "{text}");
        assert_eq!(before, whole(&self.here));
    }
}

pub(super) fn choose(
    f: &Fixture,
    path: &Path,
    choices: &[(Uuid, ImportDecision)],
    job: Uuid,
) -> Result<Value, AppError> {
    let mut codecs = RestoreCodecRegistry::default();
    codecs.register(&WikiCodec)?;
    let staged = stage_import_package(&f.vault, path, job, &codecs)?;
    let request = ImportRequest {
        decisions: choices.iter().copied().collect(),
        allow_partial: false,
    };
    Ok(vault_import(&f.vault, staged, &codecs, &request)?
        .status
        .receipt
        .unwrap())
}

fn operation(root: Uuid, now: i64) -> ArchiveOperation<'static> {
    ArchiveOperation {
        op_id: OpId::new(),
        root_object_id: root,
        reason: None,
        now,
    }
}

// Ca 1, 2, 18.
#[test]
fn takes_or_keeps_the_changed_profile() {
    for choice in [None, Some(KeepLocal), Some(TakeIncoming)] {
        let m = machines(|_, _| Ok(()));
        summary(&m.here, H, "Bản ở máy", 8);
        summary(&m.there, H, "Bản trong gói", 9);
        if choice == Some(TakeIncoming) {
            m.take();
            assert_eq!(wiki(&m.here), wiki(&m.there));
            continue;
        }
        let path = m.package();
        assert_eq!(m.pending(&path), [(H, true)]);
        let before = wiki(&m.here);
        let result = m.import(
            &path,
            &choice.map(|c| (H, c)).into_iter().collect::<Vec<_>>(),
        );
        if choice.is_none() {
            assert_eq!(result.unwrap_err().code, "conflict.state");
        } else {
            assert_eq!(result.unwrap()["unresolved_items"], json!([]));
        }
        assert_eq!(before, wiki(&m.here));
    }
}

// Ca 3, 18. Hàng cùng ID được sửa, hàng gói không có thì bỏ.
#[test]
fn replaces_children_in_place() {
    let m = machines(rich);
    sql(
        &m.here,
        "DELETE FROM wiki_names WHERE name_text='Hồng' AND profile_id=?1",
        [H.as_bytes()],
    );
    sql(
        &m.here,
        "INSERT INTO wiki_names VALUES (randomblob(16),?1,'vi','Tên chỉ ở máy','alias','confirmed')",
        [H.as_bytes()],
    );
    m.there.write(|tx| {
        tx.execute("DELETE FROM wiki_names WHERE name_text='Hạt'", [])?;
        tx.execute(
            "UPDATE wiki_names SET name_text='Hồng Hạnh' WHERE name_text='Hồng'",
            [],
        )?;
        tx.execute(
            "INSERT INTO wiki_sections (profile_id,section_code,parent_section_code,position)
             VALUES (?1,'child','appearance',1)",
            [H.as_bytes()],
        )?;
        tx.execute(
            "UPDATE wiki_sections SET collapsed=1, position=3 WHERE section_code='appearance'",
            [],
        )?;
        tx.execute(
            "UPDATE wiki_attributes SET value='\"Bán hàng\"', position=0, updated_utc_ms=9
             WHERE attribute_id=?1",
            [JOB.as_bytes()],
        )?;
        tx.execute(
            "DELETE FROM wiki_attributes WHERE attribute_id=?1",
            [TITLE.as_bytes()],
        )?;
        tx.execute(
            "UPDATE wiki_attributes SET position=1 WHERE attribute_id=?1",
            [FIELD.as_bytes()],
        )?;
        tx.execute(
            "DELETE FROM wiki_profile_types WHERE profile_id=?1",
            [H.as_bytes()],
        )?;
        tx.execute(
            "INSERT INTO wiki_profile_types VALUES (?1,'creature'),(?1,'item')",
            [H.as_bytes()],
        )?;
        Ok(())
    });
    m.take();
    assert_eq!(wiki(&m.here), wiki(&m.there));
    // Định nghĩa trường dùng chung không mất theo trường bị bỏ.
    assert_eq!(
        m.here
            .count("SELECT count(*) FROM wiki_attribute_defs WHERE attribute_code='title'"),
        1
    );
}

// Ca 4, 18.
#[test]
fn reuses_the_local_option_with_the_same_label() {
    let m = machines(|_, _| Ok(()));
    let story = m.story;
    m.here
        .write(|tx| blood_group(tx, story, H, LOCAL_OPTION, "AB"));
    m.there
        .write(|tx| blood_group(tx, story, H, SOURCE_OPTION, "AB"));
    m.take();
    assert_eq!(read_blood_group(&m.here, H).2, LOCAL_OPTION);
    assert_eq!(
        m.here.count("SELECT count(*) FROM wiki_attribute_options"),
        1
    );
}

// Bất biến 1. Thẻ, loại dùng chung ở máy giữ tên và ID ở máy.
#[test]
fn keeps_shared_tags_and_types_of_this_machine() {
    let m = machines(|tx, story| {
        names_and_tag(tx, story, H)?;
        tx.execute(
            "INSERT INTO wiki_type_catalog (scope_id,type_code,name) VALUES (?1,'linh_thu','Linh thú')",
            [story.as_bytes()],
        )?;
        tx.execute(
            "INSERT INTO wiki_profile_types VALUES (?1,'linh_thu')",
            [H.as_bytes()],
        )?;
        Ok(())
    });
    let tag = |f: &Fixture, name: &str, link: bool| {
        let id = Uuid::new_v4();
        f.write(|tx| {
            tx.execute(
                "INSERT INTO wiki_tags (tag_id,scope_id,name) VALUES (?1,?2,?3)",
                params![id.as_bytes(), m.story.as_bytes(), name],
            )?;
            if link {
                tx.execute(
                    "INSERT INTO wiki_tag_links VALUES (?1,?2)",
                    params![H.as_bytes(), id.as_bytes()],
                )?;
            }
            Ok(())
        });
        id
    };
    let local = tag(&m.here, "Phụ", false);
    tag(&m.there, "Phụ", true);
    sql(
        &m.here,
        "UPDATE wiki_tags SET name='Vai chính' WHERE name='Chính'",
        [],
    );
    sql(
        &m.here,
        "UPDATE wiki_type_catalog SET name='Thú lạ' WHERE type_code='linh_thu'",
        [],
    );
    summary(&m.there, H, "Bản trong gói", 9);
    m.take();
    let names: Vec<String> = m.here.read(|db| {
        db.prepare("SELECT name FROM wiki_tags JOIN wiki_tag_links USING(tag_id) ORDER BY name")?
            .query_map([], |row| row.get(0))?
            .collect()
    });
    assert_eq!(names, ["Phụ", "Vai chính"]);
    assert_eq!(m.here.count("SELECT count(*) FROM wiki_tags"), 2);
    let linked: Uuid = m.here.read(|db| {
        db.query_row(
            "SELECT tag_id FROM wiki_tags WHERE name='Phụ'",
            [],
            |row| row.get(0).map(Uuid::from_bytes),
        )
    });
    assert_eq!(linked, local);
    assert_eq!(
        m.here
            .count("SELECT count(*) FROM wiki_type_catalog WHERE name='Thú lạ'"),
        1
    );
}

// Ca 5, hồi quy: N1 chặn ở phép kiểm kiểu trường trước mọi ghi.
#[test]
fn field_kind_still_blocks_before_writing() {
    let m = machines(|_, _| Ok(()));
    m.there.write(|tx| {
        define(tx, m.story, "age")?;
        text(tx, TITLE, "age", "ba mươi", 0)
    });
    sql(
        &m.here,
        "INSERT INTO wiki_attribute_defs (scope_id,attribute_code,name,value_kind,created_utc_ms)
         VALUES (?1,'age','Tuổi','number',1)",
        [m.story.as_bytes()],
    );
    let path = m.package();
    assert_eq!(m.pending(&path), [(H, false)]);
    let before = whole(&m.here);
    let error = m.import(&path, &[(H, TakeIncoming)]).unwrap_err();
    assert_eq!(error.code, "conflict.state");
    assert_eq!(before, whole(&m.here));
    // Nghiệm thu P-E28: làm theo lời khuyên trên màn, xóa giá trị ở máy kia rồi xuất lại, thì nhập được.
    m.there.write(|tx| {
        tx.execute("DELETE FROM wiki_attributes WHERE attribute_code='age'", [])?;
        Ok(())
    });
    m.import(&m.package(), &[(H, TakeIncoming)]).unwrap();
}

fn reviews(f: &Fixture) -> Vec<(String, String, String)> {
    f.read(|db| {
        db.prepare(
            "SELECT item_kind, state, coalesce(payload->>'$.outside_profile_id',
                    payload->>'$.purged_profile_id')
             FROM review_queue ORDER BY 1, 2, 3",
        )?
        .query_map([], |row| Ok((row.get(0)?, row.get(1)?, row.get(2)?)))?
        .collect()
    })
}

// Ca 6, 18.
#[test]
fn settles_reviews_of_changed_references() {
    let refer = |tx: &Transaction<'_>, field: Uuid, position: i64, target: Uuid| {
        tx.execute(
            "INSERT INTO wiki_attribute_refs VALUES (?1,?2,?3,'wiki_profile')",
            params![field.as_bytes(), position, target.as_bytes()],
        )
    };
    // Hai trường trỏ hồ sơ ở Truyện khác, một trường trỏ Lão Lục.
    let [a, b, c] = [61, 62, 63].map(Uuid::from_u128);
    let m = {
        let there = Fixture::new();
        let (story, other) = (there.story(), there.story());
        there.write(|tx| {
            profile(tx, story, H, "Hạnh")?;
            profile(tx, story, Y, "Lão Lục")?;
            for (id, title) in [(a, "A"), (b, "B"), (c, "C")] {
                profile(tx, other, id, title)?;
            }
            ref_field(tx, story, a)?;
            refer(tx, FIELD, 1, b)?;
            for (id, position) in [(HOME, 1), (JOB, 2)] {
                tx.execute(
                    "INSERT INTO wiki_attributes VALUES (?1,?2,'appearance','contact','[]',?3,7)",
                    params![id.as_bytes(), H.as_bytes(), position],
                )?;
            }
            refer(tx, HOME, 0, a)?;
            refer(tx, JOB, 0, Y)?;
            Ok(())
        });
        let here = Fixture::restore(&there.capture(story, &WikiCodec), &WikiCodec).unwrap();
        for f in [&here, &there] {
            let library = ScopeTarget::Library(LibraryId(f.library()));
            for scope in [library, ScopeTarget::Story(StoryId(story))] {
                set_wiki_level(&f.vault, scope, ModuleLevel::Basic);
            }
        }
        Machines { here, there, story }
    };
    // Lão Lục bị dọn hẳn ở cả hai máy, nên trường JOB có việc mở ở máy.
    for f in [&m.here, &m.there] {
        archive_profile(&f.vault, &operation(Y, 9)).unwrap();
        purge_profile(&f.vault, &operation(Y, 10)).unwrap();
    }
    let row =
        |kind: &str, state: &str, id: Uuid| (kind.to_owned(), state.to_owned(), id.to_string());
    let (outside, purged) = ("wiki_ref_outside_package", "wiki_ref_purged");
    assert_eq!(
        reviews(&m.here),
        [
            row(outside, "open", a),
            row(outside, "open", a),
            row(outside, "open", b),
            row(purged, "open", Y),
        ]
    );
    // Gói bỏ JOB và HOME, đổi FIELD: bỏ A, giữ B, thêm C và Lão Lục đã dọn.
    m.there.write(|tx| {
        for id in [HOME, JOB] {
            tx.execute(
                "DELETE FROM wiki_attribute_refs WHERE attribute_id=?1",
                [id.as_bytes()],
            )?;
            tx.execute(
                "DELETE FROM wiki_attributes WHERE attribute_id=?1",
                [id.as_bytes()],
            )?;
        }
        tx.execute("DELETE FROM wiki_attribute_refs WHERE position=0", [])?;
        refer(tx, FIELD, 2, c)?;
        refer(tx, FIELD, 3, Y)?;
        Ok(())
    });
    m.take();
    assert_eq!(
        reviews(&m.here),
        [
            row(outside, "done", a),
            row(outside, "done", a),
            row(outside, "open", b),
            row(outside, "open", c),
            row(purged, "done", Y),
            row(purged, "open", Y),
        ]
    );
}

// Ca 7.
#[test]
fn keeps_an_archived_profile_on_the_shelf() {
    let m = machines(|_, _| Ok(()));
    archive_profile(&m.here.vault, &operation(H, 8)).unwrap();
    summary(&m.there, H, "Bản trong gói", 9);
    m.take();
    let object = m.here.vault.read_object(H).unwrap().unwrap();
    assert_eq!(object.lifecycle, "archived");
    assert_eq!(wiki(&m.here), wiki(&m.there));
}

// Ca 8 và dòng nghiệm thu về xem trước.
#[test]
fn refuses_a_different_merge_state() {
    for merged_there in [true, false] {
        for id in [H, Y] {
            let m = machines(|_, _| Ok(()));
            // Hồ sơ không dính lượt gộp vẫn lấy được.
            let lamp = Uuid::from_u128(64);
            for (f, title) in [(&m.here, "Đèn ở máy"), (&m.there, "Đèn trong gói")] {
                f.write(|tx| profile(tx, m.story, lamp, title));
            }
            for (f, text) in [(&m.here, "ở máy"), (&m.there, "trong gói")] {
                summary(f, H, text, 8);
                summary(f, Y, text, 8);
            }
            let side = if merged_there { &m.there } else { &m.here };
            merge_profiles(&side.vault, OpId::new(), Y, H, 9).unwrap();
            assert!(m.item(&m.package(), lamp).take_incoming_allowed);
            m.refuses(id, "merge_state", "merged differently");
        }
    }
}

// Ca kề 8: hai bên cùng đã gộp như nhau thì vẫn lấy được cả nguồn lẫn đích.
#[test]
fn takes_profiles_merged_on_both_sides() {
    let mut m = machines(|_, _| Ok(()));
    merge_profiles(&m.there.vault, OpId::new(), Y, H, 9).unwrap();
    m.here = Fixture::restore(&m.package(), &WikiCodec).unwrap();
    summary(&m.there, H, "Bản trong gói", 10);
    summary(&m.there, Y, "Bản trong gói", 10);
    let path = m.package();
    assert_eq!(m.pending(&path), [(H, true), (Y, true)]);
    let expected = merges(&m.here);
    assert_eq!(expected.len(), 1);
    m.import(&path, &[(H, TakeIncoming), (Y, TakeIncoming)])
        .unwrap();
    assert_eq!(m.pending(&path), []);
    assert_eq!(merges(&m.here), expected);
    assert_eq!(
        m.here
            .count("SELECT count(*) FROM wiki_profiles WHERE summary='Bản trong gói'"),
        2
    );
}

// Ca kề 8, 21: lấy một đầu của lượt gộp, chép đầu kia. Lượt gộp ở máy không đổi.
#[test]
fn takes_one_end_of_a_merge_while_copying_the_other() {
    for taken in [H, Y] {
        let mut m = machines(|_, _| Ok(()));
        let merge = merge_profiles(&m.there.vault, OpId::new(), Y, H, 9).unwrap();
        m.here = Fixture::restore(&m.package(), &WikiCodec).unwrap();
        summary(&m.there, taken, "Bản trong gói", 10);
        let copied = if taken == H { Y } else { H };
        let path = m.package();
        m.import(&path, &[(taken, TakeIncoming), (copied, Copy)])
            .unwrap();
        let rows = merges(&m.here);
        assert!(rows.contains(&(merge, Y, H, Some(H))));
        // Chép nguồn thì bản sao cũng đã gộp vào Hạnh. Chép đích thì không thêm lượt nào.
        assert_eq!(rows.len(), if copied == Y { 2 } else { 1 });
        assert!(rows.iter().all(|row| row.2 == H && row.3 == Some(H)));
        // Bản sao của Lão Lục gộp thêm vào Hạnh nên Hạnh ở máy khác gói thật.
        let left = if copied == Y {
            vec![(H, false)]
        } else {
            vec![]
        };
        assert_eq!(m.pending(&path), left);
    }
}

// Ca kề 21: chép Lão Lục không làm Hạnh, đang trỏ tới Lão Lục, bị coi là khác.
#[test]
fn copying_a_target_leaves_its_referrers_alone() {
    let m = machines(rich);
    let path = m.package();
    let before = wiki(&m.here);
    let report = m.import(&path, &[(Y, Copy)]).unwrap();
    assert_eq!(report["unresolved_items"], json!([]));
    let after = wiki(&m.here);
    assert!(before.iter().all(|row| after.contains(row)));
    assert_eq!(m.here.count("SELECT count(*) FROM wiki_profiles"), 3);
}

// Ca 9.
#[test]
fn sources_leave_with_their_field() {
    let cite = |tx: &Transaction<'_>, story: Uuid| -> Result<(), AppError> {
        let source = Uuid::new_v4();
        tx.execute(
            "INSERT INTO wiki_sources (source_id,scope_id,title,created_utc_ms) VALUES (?1,?2,'Sổ',1)",
            params![source.as_bytes(), story.as_bytes()],
        )?;
        tx.execute(
            "INSERT INTO wiki_citations (citation_id,profile_id,attribute_id,source_id)
             VALUES (randomblob(16),?1,?2,?3)",
            params![H.as_bytes(), TITLE.as_bytes(), source.as_bytes()],
        )?;
        Ok(())
    };
    let m = machines(rich);
    m.here.write(|tx| cite(tx, m.story));
    summary(&m.there, H, "Bản trong gói", 9);
    // Trường được trích còn trong gói thì lấy bình thường.
    m.take();
    assert_eq!(m.here.count("SELECT count(*) FROM wiki_citations"), 1);
    sql(
        &m.there,
        "DELETE FROM wiki_attributes WHERE attribute_id=?1",
        [TITLE.as_bytes()],
    );
    // P-K20 ca 7: nguồn đi theo trường, không còn chặn lượt Lấy.
    m.take();
    assert_eq!(m.here.count("SELECT count(*) FROM wiki_citations"), 0);
}

#[test]
fn refuses_to_drop_a_written_section_but_releases_a_linked_name() {
    let m = machines(rich);
    let body = m.here.body(m.story);
    m.here.write(|tx| {
        tx.execute(
            "UPDATE wiki_sections SET body_doc_id=?1 WHERE section_code='appearance'",
            [body.doc_id.to_bytes()],
        )?;
        Ok(())
    });
    m.there.write(|tx| {
        for table in ["wiki_attribute_refs", "wiki_attributes", "wiki_sections"] {
            tx.execute(&format!("DELETE FROM {table}"), [])?;
        }
        Ok(())
    });
    // Phiếu P-E28: lý do thật là bài ở máy mất chỗ gắn, không phải bị chỗ khác dùng.
    m.refuses(H, "body_unlinked", "appearance");

    let m = machines(rich);
    let body = m.here.body(m.story);
    let (doc, anchor) = (body.doc_id.to_bytes(), Uuid::new_v4());
    m.here.write(|tx| {
        tx.pragma_update(None, "defer_foreign_keys", true)?;
        for statement in [
            "INSERT INTO text_anchors VALUES (?1,?2,?3,1,'link','m02_wiki',1)",
            "INSERT INTO anchor_revisions (anchor_id,binding_no,doc_id,revision_id,start_paragraph_id,
                start_offset,end_paragraph_id,end_offset,attachment_code,bound_utc_ms)
             SELECT ?1,1,?2,revision_id,'p1',0,'p1',1,'exact',1 FROM doc_revisions
             WHERE doc_id=?2 AND ?3 IS NOT NULL LIMIT 1",
            "INSERT INTO wiki_text_links (link_id,profile_id,context_id,anchor_id,binding_no,
                name_id,confirm_code,created_utc_ms)
             SELECT randomblob(16),profile_id,?3,?1,1,name_id,'confirmed',1 FROM wiki_names
             WHERE name_text='Hạt' AND ?2 IS NOT NULL",
        ] {
            let values = params![anchor.as_bytes(), doc, body.context_id.to_bytes()];
            assert_eq!(tx.execute(statement, values)?, 1);
        }
        Ok(())
    });
    sql(&m.there, "DELETE FROM wiki_names WHERE name_text='Hạt'", []);
    // Từ P-K04 liên kết đi theo gói: gỡ tên như gỡ bí danh, liên kết ở lại.
    let linked = "SELECT count(*) FROM wiki_text_links WHERE name_id IS NOT NULL";
    assert_eq!(m.here.count(linked), 1);
    m.take();
    assert_eq!(m.here.count(linked), 0);
    assert_eq!(
        m.here
            .count("SELECT count(*) FROM wiki_text_links WHERE profile_id IS NOT NULL"),
        1
    );
}

// Ca 17.
#[test]
fn takes_the_profile_but_keeps_its_body() {
    let there = Fixture::new();
    let story = there.story();
    there.write(|tx| profile(tx, story, H, "Hạnh"));
    let body = there.body(story);
    sql(
        &there,
        "UPDATE wiki_profiles SET body_doc_id=?2 WHERE profile_id=?1",
        params![H.as_bytes(), body.doc_id.to_bytes()],
    );
    let here = Fixture::restore(&there.capture(story, &WikiCodec), &WikiCodec).unwrap();
    write_body(&here, body, "Bài ở máy");
    write_body(&there, body, "Bài trong gói");
    summary(&there, H, "Bản trong gói", 9);
    let m = Machines { here, there, story };
    let heads = |f: &Fixture| dump_tables(f, &["doc_heads".to_owned()]);
    let before = heads(&m.here);
    let path = m.package();
    let doc = Uuid::from_bytes(body.doc_id.to_bytes());
    m.import(&path, &[(H, TakeIncoming), (doc, KeepLocal)])
        .unwrap();
    assert_eq!(before, heads(&m.here));
    assert_eq!(wiki(&m.here), wiki(&m.there));
}

pub(super) fn write_body(f: &Fixture, target: DocTarget, text: &str) {
    let editor = Editor::new(f.vault.clone());
    let pane = "m88-body";
    let head = editor
        .ed_doc_open(EdDocOpenReq {
            continue_writing: false,
            target,
            pane_id: pane.into(),
            is_main_pane: false,
            workspace_key: None,
        })
        .unwrap();
    editor
        .ed_doc_save(EdDocSaveReq {
            op_id: OpId::new(),
            target,
            pane_id: pane.into(),
            edit_token: editor.acquire_edit_rights(target, pane).unwrap(),
            expected_rev: head.revision_id,
            save_kind: SaveKind::Manual,
            content: json!({"type":"doc","content":[{"type":"paragraph",
                "content":[{"type":"text","text":text}]}]}),
        })
        .unwrap();
}

// Ca 19.
#[test]
fn resumes_after_a_replaced_batch() {
    let m = machines(rich);
    m.there.write(|tx| {
        tx.execute(
            "DELETE FROM wiki_attributes WHERE attribute_id=?1",
            [TITLE.as_bytes()],
        )?;
        tx.execute("DELETE FROM wiki_names WHERE name_text='Hạt'", [])?;
        Ok(())
    });
    summary(&m.there, H, "Bản trong gói", 9);
    let path = m.package();
    let job = Uuid::new_v4();
    let run = || m.import_job(&path, &[(H, TakeIncoming)], job);
    let (stopped, _) = with_breakpoints(&[(BATCH, NonZeroUsize::new(1).unwrap())], run).unwrap();
    assert!(is_breakpoint(&stopped.unwrap_err(), BATCH));
    let (stopped, _) = with_breakpoints(&[(BATCH, NonZeroUsize::new(1).unwrap())], run).unwrap();
    assert!(is_breakpoint(&stopped.unwrap_err(), BATCH));
    assert_ne!(m.here.vault.job_status(job).unwrap().phase, JobPhase::Done);
    assert_eq!(wiki(&m.here), wiki(&m.there));
    run().unwrap();
    assert_eq!(wiki(&m.here), wiki(&m.there));
    assert_eq!(m.pending(&path), []);
}

// Gợi ý duyệt vòng 1: bản ghi cũ chỉ có tên và loại thì mọi hàng con ở máy ở lại.
#[test]
fn takes_an_old_record_without_touching_child_rows() {
    let m = machines(rich);
    summary(&m.here, H, "Bản ở máy", 8);
    let children = [
        "wiki_names",
        "wiki_sections",
        "wiki_attributes",
        "wiki_attribute_refs",
        "wiki_tag_links",
    ]
    .map(str::to_owned);
    let before = dump_tables(&m.here, &children);
    let mut record = base(m.story, H, "Hạnh trong gói");
    record["updated_utc_ms"] = json!(9);
    let other = base(m.story, Y, "Lão Lục");
    let path = m.there.capture(m.story, &Wire(vec![record, other]));
    assert_eq!(m.pending(&path), [(H, true)]);
    m.import(&path, &[(H, TakeIncoming)]).unwrap();
    assert_eq!(before, dump_tables(&m.here, &children));
    let row: (String, String) = m.here.read(|db| {
        db.query_row(
            "SELECT title, summary FROM wiki_profiles WHERE profile_id=?1",
            [H.as_bytes()],
            |row| Ok((row.get(0)?, row.get(1)?)),
        )
    });
    assert_eq!(row, ("Hạnh trong gói".to_owned(), "Bản ở máy".to_owned()));
}

fn merges(f: &Fixture) -> Vec<(Uuid, Uuid, Uuid, Option<Uuid>)> {
    f.read(|db| {
        db.prepare(
            "SELECT m.merge_id, m.merged_profile_id, m.kept_profile_id, r.to_profile_id
             FROM wiki_merges m LEFT JOIN wiki_redirects r USING(merge_id) ORDER BY 1",
        )?
        .query_map([], |row| {
            let id = |i| row.get(i).map(Uuid::from_bytes);
            Ok((
                id(0)?,
                id(1)?,
                id(2)?,
                row.get::<_, Option<[u8; 16]>>(3)?.map(Uuid::from_bytes),
            ))
        })?
        .collect()
    })
}

// Ca 21: chỉ sao chép Hạnh, Lão Lục trong gói đã gộp vào Hạnh.
#[test]
fn copied_destination_keeps_its_source_merged() {
    let source = Fixture::new();
    let story = source.story();
    source.write(|tx| profile(tx, story, H, "Hạnh"));
    // Kho có Hạnh, chưa có Lão Lục.
    let known = Fixture::restore(&source.capture(story, &WikiCodec), &WikiCodec).unwrap();
    source.write(|tx| profile(tx, story, Y, "Lão Lục"));
    // Kho có cả hai, Lão Lục còn riêng.
    let apart = Fixture::restore(&source.capture(story, &WikiCodec), &WikiCodec).unwrap();
    set_wiki_level(
        &source.vault,
        ScopeTarget::Library(LibraryId(source.library())),
        ModuleLevel::Basic,
    );
    set_wiki_level(
        &source.vault,
        ScopeTarget::Story(StoryId(story)),
        ModuleLevel::Basic,
    );
    let merge = merge_profiles(&source.vault, OpId::new(), Y, H, 8).unwrap();
    let path = source.capture(story, &WikiCodec);
    let done = Fixture::restore(&path, &WikiCodec).unwrap();
    let copy = |f: &Fixture| choose(f, &path, &[(H, Copy)], Uuid::new_v4()).unwrap();

    copy(&known);
    assert_eq!(merges(&known), [(merge, Y, H, Some(H))]);
    assert_eq!(known.count("SELECT count(*) FROM wiki_profiles"), 3);
    let left = preview(&known, &path).items;
    assert!(left.iter().all(|item| item.kind != "wiki_profile"));

    let empty = Fixture::new();
    copy(&empty);
    let rows = merges(&empty);
    assert_eq!(rows.len(), 1);
    let (id, from, kept, to) = rows[0];
    assert_ne!(id, merge);
    assert_eq!(from, Y);
    assert_eq!(to, Some(kept));
    assert_ne!(kept, H);
    assert_eq!(empty.count("SELECT count(*) FROM wiki_profiles"), 2);

    copy(&done);
    assert_eq!(merges(&done), [(merge, Y, H, Some(H))]);

    // Trạng thái gộp do máy giữ: Lão Lục đang riêng ở máy thì vẫn riêng.
    let choices = [(H, Copy), (Y, KeepLocal)];
    choose(&apart, &path, &choices, Uuid::new_v4()).unwrap();
    assert_eq!(merges(&apart), []);
}
