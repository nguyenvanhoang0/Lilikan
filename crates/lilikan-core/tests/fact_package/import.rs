//! Nhập vào kho đã có Truyện: chuỗi dữ kiện đi theo quyết định của hồ sơ, của quan hệ.
use super::fixture::*;

/// Hai kho cùng Truyện, mỗi bên sửa hồ sơ, dữ kiện và giá trị quan hệ một kiểu.
fn diverged() -> (Case, Case) {
    let theirs = Case::new();
    let ours = theirs.twin();
    for (c, title, job, mood) in [
        (&theirs, "Ông Sáu Đò", "\"đi biển\"", "\"lạnh nhạt\""),
        (&ours, "Sáu già", "\"giữ kho\"", "\"giận\""),
    ] {
        c.rename(c.id.sau, title);
        c.from(c.id.sau, JOB, job, c.at(5));
        c.value_from(c.id.mentor[0], mood, c.at(6));
        c.sql(
            "UPDATE rel_relations SET scope_note=?2 WHERE relation_id=?1",
            &[&bytes(c.id.mentor[0]), &title],
        );
    }
    // Hàng chỉ có ở máy: lấy bản gói thì phải đi hết, không trộn hai chuỗi.
    ours.span(ours.id.sau, HOME, "\"Kho cũ\"", ours.at(2), ours.at(3));
    (theirs, ours)
}

/// Nhập lại cùng gói: không báo khác, không đổi hàng nào.
fn assert_settled(c: &Case, package: &std::path::Path) {
    let before = c.all();
    assert!(c.differing(package).is_empty());
    c.import(package, &[]).unwrap();
    assert_eq!(c.all(), before);
}

// Nghiệm thu P-M85: ca 8, 9.
#[test]
fn a_chain_follows_the_decision_of_its_parent() {
    let (theirs, ours) = diverged();
    let i = ours.id;
    let package = theirs.package();
    let before = ours.all();
    assert_eq!(
        ours.import(&package, &[]).unwrap_err().code,
        "conflict.state"
    );
    let relation = i.mentor[0];
    ours.import(&package, &[(i.sau, KeepLocal), (relation, KeepLocal)])
        .unwrap();
    assert_eq!(ours.all(), before);

    // Quan hệ lấy bản gói thì chỉ giá trị của nó đổi.
    let others = |c: &Case| {
        let mut rows = c.all();
        let id = relation.to_string();
        rows.retain(|row| !row.contains(&id));
        rows
    };
    let kept = others(&ours);
    ours.import(&package, &[(i.sau, KeepLocal), (relation, TakeIncoming)])
        .unwrap();
    assert_eq!(ours.of(relation), theirs.of(relation));
    assert_eq!(others(&ours), kept);

    ours.import(&package, &[(i.sau, TakeIncoming)]).unwrap();
    let ours = ours.reopen();
    assert_eq!(ours.all(), theirs.all());
    assert_eq!(ours.seen(), theirs.seen());
    assert_settled(&ours, &package);
}

// Nghiệm thu P-M85: ca 10.
#[test]
fn a_change_only_in_facts_is_reported_on_the_profile() {
    let theirs = Case::new();
    let ours = theirs.twin();
    let i = ours.id;
    theirs.from(i.sau, JOB, "\"đi biển\"", theirs.at(5));
    let package = theirs.package();
    let before = ours.all();
    assert_eq!(
        ours.differing(&package),
        [(i.sau, Some("child_groups".to_string()))]
    );
    assert_eq!(
        ours.import(&package, &[]).unwrap_err().code,
        "conflict.state"
    );
    assert_eq!(ours.all(), before);
    ours.import(&package, &[(i.sau, KeepLocal)]).unwrap();
    assert_eq!(ours.all(), before);
    ours.import(&package, &[(i.sau, TakeIncoming)]).unwrap();
    assert_eq!(ours.all(), theirs.all());
    assert_settled(&ours, &package);
}

// Nghiệm thu P-M85: ca 1. Truyện chưa có ở kho đích thì mọi dữ kiện vào nguyên vẹn.
#[test]
fn importing_into_another_vault_equals_the_source() {
    let c = Case::new();
    let target = Case::plain();
    let own = target.from(target.id.sau, JOB, "\"thợ hồ\"", target.at(1));
    let package = c.package();
    let present =
        |c: &Case, record: &Value| c.write(|tx| FactPackageCodec.import_child_present(tx, record));
    for record in c.records() {
        assert_eq!(present(&target, &record), Some(false));
        assert_eq!(present(&c, &record), Some(true));
    }
    target.import(&package, &[]).unwrap();
    let target = target.reopen();
    assert_eq!(target.rows(Some(c.id.ctx)), c.all());
    assert_eq!(target.rows(Some(target.id.ctx))[0][0], own.to_string());
    assert_settled(&target, &package);
}

// Nghiệm thu P-M85: ca 14.
#[test]
fn a_package_without_facts_still_restores_and_imports() {
    let c = Case::plain();
    let old = c
        .capture(PackageScope::Story(c.id.story.0), &writers_with(None))
        .unwrap();
    let opened = open_package(&old, &writers()).unwrap();
    assert!(
        !opened
            .manifest
            .files
            .iter()
            .any(|f| f.path.contains("m07_moc"))
    );
    assert!(c.restore(&old).unwrap().all().is_empty());
    c.from(c.id.sau, JOB, "\"chèo đò\"", c.at(1));
    let before = c.all();
    c.import(&old, &[]).unwrap();
    assert_eq!(c.all(), before);
}

// Nghiệm thu P-M85: Hợp đồng `load_import`. Gói không có bản ghi con nào của cha được lấy thì
// chuỗi của máy ở lại, vì gỡ chỉ đánh dấu nên gói trống nghĩa là bên kia chưa từng ghi.
#[test]
fn an_empty_incoming_chain_leaves_the_local_one() {
    let theirs = Case::new();
    let ours = theirs.twin();
    let i = ours.id;
    theirs.rename(i.luc, "Lục rèn");
    ours.from(i.luc, JOB, "\"thợ rèn\"", ours.at(2));
    let before = ours.all();
    ours.import(&theirs.package(), &[(i.luc, TakeIncoming)])
        .unwrap();
    assert_eq!(ours.all(), before);
}

// Nghiệm thu P-M85: ca 17.
#[test]
fn a_local_row_the_codec_cannot_carry_is_never_deleted() {
    for (change, field) in [(TO_WORLD, "start_mode"), (TO_LINE, "line_id")] {
        let theirs = Case::new();
        let ours = theirs.twin();
        let i = ours.id;
        theirs.from(i.sau, JOB, "\"đi biển\"", theirs.at(5));
        let odd = ours.span(i.sau, HOME, "\"Kho cũ\"", ours.at(2), ours.at(3));
        ours.spoil(odd, change);
        let package = theirs.package();
        let before = ours.all();
        let error = ours.import(&package, &[(i.sau, TakeIncoming)]).unwrap_err();
        assert_eq!(refusal(error), unreadable(&[field], "mode_not_supported"));
        assert_eq!(ours.all(), before);

        // Cùng hồ sơ nhưng ở ngữ cảnh gói không mang thì nhập được, hàng đó còn.
        let (_, elsewhere) = ours.new_story();
        ours.sql(
            "UPDATE moc_fact_states SET context_id=?2 WHERE fact_id=?1",
            &[&bytes(odd), &elsewhere.to_bytes()],
        );
        let kept = ours.rows(Some(elsewhere));
        assert_eq!(kept.len(), 1);
        ours.import(&package, &[(i.sau, TakeIncoming)]).unwrap();
        assert_eq!(ours.rows(Some(elsewhere)), kept);
        assert_eq!(ours.rows(Some(i.ctx)), theirs.all());
    }
}

// Duyệt vòng 1 #1536: ca 8, 9. Gộp hồ sơ chuyển bản ghi sang cha khác mà giữ ID, nên lấy chuỗi của
// cha cũ phải báo đúng cha đó và không đụng gì.
fn assert_moved(c: &Case, package: &std::path::Path, parent: (&str, Uuid), keep: &[Uuid]) {
    let before = c.all();
    let mut choices: Vec<_> = keep.iter().map(|id| (*id, KeepLocal)).collect();
    choices.push((parent.1, TakeIncoming));
    let (code, fields) = refusal(c.import(package, &choices).unwrap_err());
    assert_eq!(code, "conflict.state");
    let named = format!("{}:{}", parent.0, parent.1);
    assert_eq!(fields, [(named, "missing_record".to_string())]);
    assert_eq!(c.all(), before);
}

/// Giữ bản máy cho cha đã bị báo thì nhập được, chuỗi ở máy còn nguyên.
fn assert_keeping_works(c: &Case, package: &std::path::Path, keep: &[Uuid]) {
    let before = c.all();
    let choices: Vec<_> = keep.iter().map(|id| (*id, KeepLocal)).collect();
    c.import(package, &choices).unwrap();
    assert_eq!(c.all(), before);
}

#[test]
fn refuses_a_chain_whose_rows_moved_to_another_parent() {
    let c = Case::plain();
    let i = c.id;
    c.from(i.luc, JOB, "\"thợ rèn\"", c.at(2));
    let package = c.package();
    c.merge(i.luc, i.sau);
    let keep = [i.sau, i.mentor[1]];
    assert_moved(&c, &package, ("wiki_profile", i.luc), &keep);
    assert_keeping_works(&c, &package, &[i.sau, i.luc, i.mentor[1]]);
}

// Kề bên: chỉ một bản đã gỡ bị chuyển, và cha đang giữ nó cũng có chuỗi riêng trong gói.
#[test]
fn refuses_a_chain_whose_removed_row_moved() {
    let c = Case::plain();
    let i = c.id;
    c.from(i.sau, JOB, "\"chèo đò\"", c.at(1));
    c.from(i.luc, JOB, "\"thợ rèn\"", c.at(2));
    let removed = c.span(i.luc, HOME, "\"Lò rèn\"", c.at(2), c.at(3));
    c.facts(i.luc, HOME, |f| f.remove_fact(removed, 77));
    let package = c.package();
    c.merge(i.luc, i.sau);
    c.sql(
        "DELETE FROM moc_fact_states WHERE profile_id=?1 AND removed_utc_ms IS NULL",
        &[&bytes(i.sau)],
    );
    let keep = [i.sau, i.mentor[1]];
    assert_moved(&c, &package, ("wiki_profile", i.luc), &keep);
    assert_keeping_works(&c, &package, &[i.sau, i.luc, i.mentor[1]]);
}

#[test]
fn refuses_relation_values_moved_by_the_other_vault() {
    let theirs = Case::plain();
    let i = theirs.id;
    theirs.value_from(i.mentor[1], "\"xa cách\"", theirs.at(3));
    let (ours, other) = (theirs.twin(), theirs.twin());
    theirs.merge(i.luc, i.sau);
    let package = theirs.package();
    let keep = [i.sau, i.luc, i.mentor[1]];
    assert_moved(&ours, &package, ("rel_relation", i.mentor[0]), &keep);
    assert_keeping_works(&other, &package, &[i.sau, i.luc, i.mentor[0], i.mentor[1]]);
}

// Kề bên: cha mới chưa có ở máy cũng có thể mang bản ghi máy đang giữ ở cha khác.
#[test]
fn refuses_a_new_parent_carrying_a_row_held_elsewhere() {
    let theirs = Case::plain();
    let i = theirs.id;
    theirs.from(i.luc, JOB, "\"thợ rèn\"", theirs.at(2));
    let ours = theirs.twin();
    let new = theirs.profile("Lục già");
    theirs.merge(i.luc, new);
    let keep = [i.sau, i.luc, i.mentor[1]];
    assert_moved(&ours, &theirs.package(), ("wiki_profile", new), &keep);
}

// Kề bên: lấy cả hai cha thì cả hai chuỗi được thay, bản ghi về đúng chỗ trong gói.
#[test]
fn taking_both_parents_puts_moved_rows_back() {
    let c = Case::plain();
    let i = c.id;
    c.value_from(i.mentor[0], "\"thân thiết\"", c.at(1));
    c.value_from(i.mentor[1], "\"xa cách\"", c.at(3));
    let package = c.package();
    let before = c.all();
    // Đúng điều lượt gộp làm với giá trị quan hệ: đổi cha, giữ ID.
    c.sql(
        "UPDATE moc_relation_states SET relation_id=?2 WHERE relation_id=?1",
        &[&bytes(i.mentor[1]), &bytes(i.mentor[0])],
    );
    let both = [(i.mentor[0], TakeIncoming), (i.mentor[1], TakeIncoming)];
    c.import(&package, &both).unwrap();
    assert_eq!(c.all(), before);
}

// Nghiệm thu P-M85: ca nhập gói rồi xét lại, nhận từ P-A84.
#[test]
fn rechecking_after_import_opens_one_review_and_then_rests() {
    let c = Case::plain();
    c.span(c.id.sau, JOB, "\"chèo đò\"", c.at(1), c.at(5));
    c.span(c.id.hanh, JOB, "\"học trò\"", c.at(1), c.at(3));
    c.archive_chapter(5);
    let target = Case::plain();
    target.import(&c.package(), &[]).unwrap();
    assert!(target.reviews().is_empty());
    let target = Case { id: c.id, ..target };
    assert_ne!(target.recheck(), 0);
    let open: String = target.one(
        "SELECT group_concat(json_extract(payload, '$.reason')) FROM review_queue
         WHERE state='open' AND source_part='m07_moc'",
        &[],
    );
    assert_eq!(open, "boundary_missing");
    assert_eq!(target.recheck(), 0);
}

// Nghiệm thu P-M85: Hợp đồng `matches_existing`, cột nào khác cũng phải được báo.
#[test]
fn a_difference_in_any_carried_column_is_reported() {
    let c = Case::plain();
    let i = c.id;
    let fact = c.span(i.sau, JOB, "\"chèo đò\"", c.at(1), c.at(5));
    let state = c.value_span(i.mentor[0], "\"thân thiết\"", c.at(1), c.at(5));
    let package = c.package();
    let to = c.id.ch[6].0.simple();
    let to_chapter = |end: &str| format!("{end}_chapter_id=x'{to}'");
    let to_unknown = |end: &str| format!("{end}_mode='unknown', {end}_chapter_id=NULL");
    let shared = [
        "value='\"chèo  đò\"'".to_string(),
        to_chapter("start"),
        to_unknown("start"),
        to_chapter("end"),
        to_unknown("end"),
        "line_id=randomblob(16)".into(),
    ];
    let only_facts = [
        "attribute_code='noi_o'",
        "basis_code='event'",
        "created_utc_ms=9",
        "removed_utc_ms=9",
    ];
    for (table, key, id, parent, changes) in [
        (
            "moc_fact_states",
            "fact_id",
            fact,
            i.sau,
            [&shared[..], &only_facts.map(String::from)].concat(),
        ),
        (
            "moc_relation_states",
            "state_id",
            state,
            i.mentor[0],
            shared.to_vec(),
        ),
    ] {
        for change in changes {
            let target = c.restore(&package).unwrap();
            assert!(target.differing(&package).is_empty());
            target.sql(
                &format!("UPDATE {table} SET {change} WHERE {key}=?1"),
                &[&bytes(id)],
            );
            let found = target.differing(&package);
            assert_eq!(found.len(), 1, "{table} {change}");
            assert_eq!(found[0].0, parent, "{table} {change}");
        }
    }
}

// Nghiệm thu P-M85: ca 8, kề bên. Việc Cần xử lý của dữ kiện bị thay không còn trỏ vào đâu.
#[test]
fn the_review_of_a_replaced_fact_is_closed() {
    let theirs = Case::new();
    let ours = theirs.twin();
    let i = ours.id;
    theirs.from(i.sau, JOB, "\"đi biển\"", theirs.at(5));
    let package = theirs.package();
    let only_ours = ours.span(i.sau, HOME, "\"Kho cũ\"", ours.at(7), ours.at(8));
    let shared = ours.span(i.luc, HOME, "\"Lò rèn\"", ours.at(7), ours.at(8));
    ours.archive_chapter(8);
    ours.recheck();
    let open = || {
        ours.dump(
            "SELECT substr(dedupe_key, 7) FROM review_queue WHERE state='open'
             AND source_part='m07_moc' ORDER BY 1",
            &[],
        )
    };
    let has = |id: Uuid| open().contains(&vec![id.to_string()]);
    assert!(has(only_ours) && has(shared));
    let decisions = [
        (i.sau, TakeIncoming),
        (i.story.0, KeepLocal),
        (i.ch[7].0, KeepLocal),
    ];
    ours.import(&package, &decisions).unwrap();
    assert!(!ours.all().iter().any(|row| row[0] == only_ours.to_string()));
    assert!(!has(only_ours) && has(shared));
}
