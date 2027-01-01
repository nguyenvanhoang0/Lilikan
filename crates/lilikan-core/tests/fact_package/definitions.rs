//! Nghiệm thu P-K24: dữ kiện đọc đúng ở kho mới vì định nghĩa và lựa chọn của trường đi cùng.
use super::fixture::*;

const HEALTH: &str = "tinh_trang";
const TRADE: &str = "nghe_nghiep";
const OURS: Uuid = Uuid::from_u128(0x0a);
const THEIRS: Uuid = Uuid::from_u128(0x0b);

fn define(c: &Case, code: &str, kind: &str, many: bool) {
    c.sql(
        "INSERT INTO wiki_attribute_defs (scope_id,attribute_code,name,value_kind,created_utc_ms,many)
         VALUES (?1,?2,'Trường riêng',?3,1,?4)",
        &[&c.id.story.to_bytes(), &code, &kind, &many],
    );
}

fn trade(c: &Case, option: Uuid) {
    define(c, TRADE, "option", false);
    c.sql(
        "INSERT INTO wiki_attribute_options (option_id,scope_id,attribute_code,name)
         VALUES (?1,?2,?3,'Lái đò')",
        &[&bytes(option), &c.id.story.to_bytes(), &TRADE],
    );
}

fn text(option: Uuid) -> String {
    json!(option).to_string()
}

fn at(c: &Case, attribute: &str, chapter: usize) -> StateAt {
    c.facts(c.id.sau, attribute, |f| {
        f.state_at(c.at(chapter), Phase::During)
    })
}

/// Chữ tác giả đọc được ở Chương 8 của Truyện mang phạm vi này.
fn trade_read(c: &Case, story: StoryId) -> Option<String> {
    c.write(|tx| {
        Ok(tx
            .prepare(
                "SELECT op.name FROM moc_fact_states f JOIN contexts USING(context_id)
                 LEFT JOIN wiki_attribute_options op ON op.scope_id=contexts.scope_id
                    AND op.attribute_code=f.attribute_code
                    AND op.option_id=unhex(replace(json_extract(f.value,'$'),'-',''))
                 WHERE contexts.scope_id=?1 AND f.attribute_code=?2",
            )?
            .query_row(params![story.to_bytes(), TRADE], |row| row.get(0))?)
    })
}

fn import_as(c: &Case, package: &std::path::Path, job: Uuid) -> Result<(), AppError> {
    let codecs = readers();
    let staged = stage_import_package(&c.v, package, job, &codecs)?;
    let request = ImportRequest {
        decisions: [(c.id.sau, TakeIncoming)].into(),
        allow_partial: false,
    };
    vault_import(&c.v, staged, &codecs, &request).map(drop)
}

// Nghiệm thu P-K24: ca 1.
#[test]
fn a_field_known_only_by_chapter_reads_the_same_everywhere() {
    let c = Case::plain();
    define(&c, HEALTH, "text", true);
    c.from(c.id.sau, HEALTH, "\"gãy tay trái\"", c.at(5));
    c.from(c.id.sau, HEALTH, "\"sốt\"", c.at(7));
    let expected = at(&c, HEALTH, 8);
    assert_eq!(expected.fact_ids.len(), 2);
    assert_ne!(expected.status, Status::Conflict);
    for scope in [PackageScope::Library, PackageScope::Story(c.id.story.0)] {
        let restored = c.restore(&c.capture(scope, &writers()).unwrap()).unwrap();
        assert_eq!(at(&restored, HEALTH, 8), expected);
    }
    let mut other = Case::plain();
    other.import(&c.package(), &[]).unwrap();
    other.id = c.id;
    assert_eq!(at(&other, HEALTH, 8), expected);
}

// Nghiệm thu P-K24: ca 5. Máy này chưa bật, gói đã bật.
#[test]
fn taking_facts_of_a_many_valued_field_turns_it_on_here() {
    let c = Case::plain();
    define(&c, HEALTH, "text", false);
    let here = c.twin();
    c.sql(
        "UPDATE wiki_attribute_defs SET many=1 WHERE attribute_code=?1",
        &[&HEALTH],
    );
    c.from(c.id.sau, HEALTH, "\"gãy tay trái\"", c.at(5));
    c.from(c.id.sau, HEALTH, "\"sốt\"", c.at(7));
    here.import(&c.package(), &[(c.id.sau, TakeIncoming)])
        .unwrap();
    assert_eq!(here.all(), c.all());
    assert_eq!(at(&here, HEALTH, 8), at(&c, HEALTH, 8));
}

// Nghiệm thu P-K24: ca 5c. Chỉ bản ghi theo Chương dùng trường đó; gỡ bản ghi rồi xuất lại thì
// nhập được, như lời khuyên trên màn nhập.
#[test]
fn a_field_of_another_kind_is_refused_before_the_first_write() {
    let theirs = Case::plain();
    let here = theirs.twin();
    define(&theirs, HEALTH, "text", false);
    define(&here, HEALTH, "number", false);
    let fact = theirs.from(theirs.id.sau, HEALTH, "\"sốt\"", theirs.at(7));
    let package = theirs.package();
    let preview = vault_import_preview(&here.v, &package, &writers(), &readers()).unwrap();
    let seen: Vec<_> = preview
        .conflicts
        .iter()
        .map(|c| (c.field_code.as_str(), c.reason_key.as_str()))
        .collect();
    assert_eq!(seen, [(HEALTH, "field_kind")]);
    let job = Uuid::new_v4();
    let error = import_as(&here, &package, job).unwrap_err();
    assert_eq!(error.code, "conflict.state");
    assert!(here.all().is_empty());
    let receipts = "SELECT count(*) FROM op_item_results WHERE job_id=?1";
    assert_eq!(here.one::<i64>(receipts, &[&bytes(job)]), 0);
    theirs.facts(theirs.id.sau, HEALTH, |f| f.remove_fact(fact, 77));
    here.import(&theirs.package(), &[(here.id.sau, TakeIncoming)])
        .unwrap();
}

// Nghiệm thu P-K24: ca 5d, 7.
#[test]
fn a_choice_added_on_both_machines_reads_by_the_local_id() {
    let theirs = Case::plain();
    let here = theirs.twin();
    trade(&theirs, THEIRS);
    trade(&here, OURS);
    theirs.from(theirs.id.sau, TRADE, &text(THEIRS), theirs.at(7));
    let package = theirs.package();
    here.import(&package, &[(here.id.sau, TakeIncoming)])
        .unwrap();
    assert_eq!(at(&here, TRADE, 8).status, Status::Value(json!(OURS)));
    assert_eq!(trade_read(&here, here.id.story).as_deref(), Some("Lái đò"));
    let options = "SELECT count(*) FROM wiki_attribute_options";
    assert_eq!(here.one::<i64>(options, &[]), 1);
    // Nhập lại đúng gói: không mục nào khác, không thêm dòng.
    let before = here.all();
    assert!(here.differing(&package).is_empty());
    here.import(&package, &[]).unwrap();
    assert_eq!((here.all(), here.one::<i64>(options, &[])), (before, 1));
    // Phục hồi cả kho giữ nguyên ID.
    assert_eq!(at(&theirs.twin(), TRADE, 8), at(&theirs, TRADE, 8));
}

// Nghiệm thu P-K24: ca 7. Ngắt sau lô Wiki, trước lô Dữ kiện; ở giữa tác giả đổi tên lựa chọn.
#[test]
fn the_choice_map_survives_an_interruption() {
    let theirs = Case::plain();
    let here = theirs.twin();
    trade(&theirs, THEIRS);
    trade(&here, OURS);
    theirs.from(theirs.id.sau, TRADE, &text(THEIRS), theirs.at(7));
    let (package, job) = (theirs.package(), Uuid::new_v4());
    let run = |c: &Case, sql: &str| c.write(|tx| Ok(tx.execute_batch(sql)?));
    run(
        &here,
        "CREATE TRIGGER stop_facts BEFORE INSERT ON moc_fact_states
         BEGIN SELECT RAISE(ABORT,'stop'); END",
    );
    import_as(&here, &package, job).unwrap_err();
    assert!(here.all().is_empty());
    let here = here.reopen();
    run(&here, "DROP TRIGGER stop_facts");
    here.sql("UPDATE wiki_attribute_options SET name='Chèo đò'", &[]);
    import_as(&here, &package, job).unwrap();
    assert_eq!(at(&here, TRADE, 8).status, Status::Value(json!(OURS)));
    assert_eq!(here.all().len(), 1);
}

// Nghiệm thu P-K24: ca 3. Trường chỉ còn ở bản ghi đã gỡ và ở lượt gộp; kho phục hồi hoàn tác được.
#[test]
fn removed_facts_and_merges_keep_their_definition() {
    let c = Case::plain();
    define(&c, HEALTH, "text", true);
    trade(&c, THEIRS);
    let gone = c.from(c.id.sau, HEALTH, "\"sốt\"", c.at(7));
    c.facts(c.id.sau, HEALTH, |f| f.remove_fact(gone, 77));
    c.from(c.id.luc, TRADE, &text(THEIRS), c.at(7));
    let merge = c.merge(c.id.luc, c.id.sau);
    let restored = c.twin();
    let kept: i64 = restored.one("SELECT count(*) FROM wiki_attribute_defs", &[]);
    assert_eq!(kept, 2);
    for c in [&c, &restored] {
        c.undo(merge);
        assert_eq!(c.state(c.id.luc, TRADE, 8), Status::Value(json!(THEIRS)));
    }
    assert_eq!(restored.all(), c.all());
}

// Nghiệm thu P-K24: ca 3, 5d. Nhật ký gộp giữ giá trị của dữ kiện nên phải đổi ID cùng dữ kiện.
#[test]
fn a_merge_can_be_undone_after_its_choice_changed_id() {
    let theirs = Case::plain();
    trade(&theirs, THEIRS);
    theirs.from(theirs.id.luc, TRADE, &text(THEIRS), theirs.at(7));
    let merge = theirs.merge(theirs.id.luc, theirs.id.sau);
    let mut here = Case::plain();
    // ID đã có chủ ở Truyện khác của kho này, nên lựa chọn của gói phải nhận ID mới.
    trade(&here, THEIRS);
    let package = theirs.package();
    here.import(&package, &[]).unwrap();
    here.id = theirs.id;
    let moved = at(&here, TRADE, 8).status;
    assert_ne!(moved, Status::Value(json!(THEIRS)));
    assert_eq!(trade_read(&here, here.id.story).as_deref(), Some("Lái đò"));
    assert!(here.differing(&package).is_empty());
    here.import(&package, &[]).unwrap();
    here.undo(merge);
    assert_eq!(here.state(here.id.luc, TRADE, 8), moved);
}

// Nghiệm thu P-K24: ca 5d ở bản sao. Lựa chọn của Truyện mới có ID mới, dữ kiện trỏ theo.
#[test]
fn a_copied_story_points_at_its_own_choice() {
    let c = Case::plain();
    trade(&c, OURS);
    c.from(c.id.sau, TRADE, &text(OURS), c.at(7));
    let story = c.copy_story();
    assert_eq!(trade_read(&c, story).as_deref(), Some("Lái đò"));
    assert_eq!(trade_read(&c, c.id.story).as_deref(), Some("Lái đò"));
}
