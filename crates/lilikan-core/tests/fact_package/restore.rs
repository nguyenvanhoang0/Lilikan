//! Sao lưu rồi dựng kho mới.
use super::fixture::*;

// Nghiệm thu P-M85: ca 1, 2.
#[test]
fn restored_vault_answers_like_the_source_in_both_scopes() {
    let c = Case::new();
    let seen = c.seen();
    let job = |c: &Case, chapter| c.state(c.id.sau, JOB, chapter);
    assert_eq!(job(&c, 5), Status::Value(json!("chèo đò")));
    assert_eq!(job(&c, 10), Status::Value(json!("bỏ nghề")));
    for scope in [PackageScope::Story(c.id.story.0), PackageScope::Library] {
        let restored = c.restore(&c.capture(scope, &writers()).unwrap()).unwrap();
        assert_eq!(restored.all(), c.all());
        assert_eq!(restored.seen(), seen);
    }
    // Mọi dạng biên codec mang được đều có mặt ở dữ liệu vừa so.
    let modes: i64 = c.one(
        "SELECT count(DISTINCT mode) FROM (SELECT start_mode mode FROM moc_fact_states
         UNION ALL SELECT end_mode FROM moc_fact_states)",
        &[],
    );
    assert_eq!((c.all().len(), modes), (10, 4));
}

// Nghiệm thu P-M85: ca 3.
#[test]
fn a_removed_fact_stays_in_history_and_can_come_back() {
    let c = Case::new();
    let restored = c.twin();
    let removed = |c: &Case| {
        let mut items = c.history(c.id.sau);
        items.retain(|item| item.removed_utc_ms.is_some());
        items
    };
    let found = removed(&restored);
    assert_eq!(found, removed(&c));
    assert_eq!((found.len(), found[0].removed_utc_ms), (1, Some(77)));
    for c in [&c, &restored] {
        c.facts(c.id.sau, HOME, |f| f.restore_fact(found[0].fact_id, 9));
        assert_eq!(c.state(c.id.sau, HOME, 7), Status::Value(json!("Xóm Chài")));
    }
    assert_eq!(restored.all(), c.all());
}

// Nghiệm thu P-M85: ca 4.
#[test]
fn switches_do_not_decide_what_is_backed_up() {
    let c = Case::new();
    let seen = c.seen();
    let keys = ["wiki.time", "wiki.prof", "tl.lin"];
    for key in keys {
        c.feature(key, false);
    }
    let restored = c.twin();
    assert_eq!(restored.all(), c.all());
    for key in keys {
        restored.feature(key, true);
    }
    assert_eq!(restored.seen(), seen);
}

// Nghiệm thu P-M85: ca 5.
#[test]
fn facts_at_archived_places_travel_and_line_up_again() {
    let c = Case::new();
    let before = c.seen();
    c.archive_chapter(4);
    c.archive_chapter(9);
    c.archive_scene(1);
    // Biên ở Lưu trữ tính từ đơn vị kế tiếp (P-G71), ở cả hai kho.
    let restored = c.twin();
    for c in [&c, &restored] {
        assert_eq!(c.state(c.id.sau, JOB, 10), Status::Value(json!("bỏ nghề")));
        assert_eq!(c.state(c.id.sau, HOME, 5), Status::Value(json!("Bến Gió")));
        assert_eq!(c.state(c.id.sau, HOME, 7), Status::Empty);
    }
    assert_eq!(restored.all(), c.all());
    for c in [&c, &restored] {
        c.restore_chapter(4);
        c.restore_chapter(9);
        restore_scene(&c.v, c.id.ctx, c.id.scene[1], OpId::new(), 8).unwrap();
    }
    assert_eq!(restored.seen(), before);
    assert_eq!(c.seen(), before);
}

// Nghiệm thu P-M85: ca 6.
#[test]
fn facts_of_purged_parents_are_left_behind() {
    let c = Case::new();
    let i = c.id;
    c.from(i.luc, JOB, "\"thợ rèn\"", c.at(2));
    // Hàng codec chưa mang được của cha đã xóa cũng không được làm hỏng lượt sao lưu.
    let odd = c.from(i.luc, HOME, "\"Lò rèn\"", c.at(2));
    c.spoil(odd, TO_WORLD);
    c.write(|tx| {
        tx.execute_batch(&format!(
            "DELETE FROM rel_relations WHERE relation_id=x'{0}';
             UPDATE objects SET lifecycle='purged_stub' WHERE object_id=x'{0}';",
            i.mentor[1].simple()
        ))?;
        Ok(())
    });
    profile::archive_profile(&c.v, &operation(i.luc)).unwrap();
    lifecycle::purge_profile(&c.v, &operation(i.luc)).unwrap();
    assert_eq!((c.of(i.luc).len(), c.of(i.mentor[1]).len()), (2, 2));
    let restored = c.twin();
    let mut expected = c.all();
    let gone = [i.luc, i.mentor[1]].map(|id| id.to_string());
    expected.retain(|row| !gone.iter().any(|id| row.contains(id)));
    assert_eq!(restored.all(), expected);
}

// Nghiệm thu P-M85: ca 7.
#[test]
fn rows_the_codec_cannot_carry_stop_the_backup() {
    type Spoil = fn(&Case, Uuid);
    let cases: [(&[&str], &str, Spoil); 7] = [
        (
            &["moc_claims", "moc_knowledge"],
            "unsupported_table",
            |c, _| {
                c.sql(
                    "INSERT INTO moc_claims(context_id, claim_id, subject_id, subject_kind,
                     claim_kind, truth_code, canon_code, statement)
                     VALUES(?1, ?2, ?2, 'wiki_profile', 'fact', 'true', 'canon', 'x')",
                    &[&c.id.ctx.to_bytes(), &bytes(c.id.sau)],
                );
                c.sql(
                    "INSERT INTO moc_knowledge(knowledge_id, context_id, claim_id, knower_id,
                     knower_kind, belief_code, from_mode)
                     VALUES(?2, ?1, ?2, ?2, 'wiki_profile', 'knows', 'unknown')",
                    &[&c.id.ctx.to_bytes(), &bytes(c.id.sau)],
                );
            },
        ),
        // Bảng thêm sau này cũng không được lọt.
        (&["moc_probe"], "unsupported_table", |c, _| {
            c.write(|tx| Ok(tx.execute_batch("CREATE TABLE moc_probe(v)")?));
            c.package();
            c.sql("INSERT INTO moc_probe VALUES(1)", &[])
        }),
        (&["start_mode"], "mode_not_supported", |c, id| {
            c.spoil(id, TO_WORLD)
        }),
        (&["end_mode"], "mode_not_supported", |c, id| {
            c.spoil(
                id,
                "end_mode='world', end_world_min=5, end_chapter_id=NULL, end_scene_id=NULL",
            )
        }),
        (&["start_mode"], "mode_not_supported", |c, id| {
            let event = Uuid::new_v4();
            c.write(|tx| create_object(tx, event, "cal_event", Some(c.id.story.0), 3));
            c.spoil(
                id,
                &format!(
                    "start_mode='event', start_event_id=x'{}', start_event_edge='after',
                     start_chapter_id=NULL",
                    event.simple()
                ),
            );
            // Sổ đối tượng của Lịch không thuộc bộ thử này.
            c.sql(
                "UPDATE objects SET lifecycle='purged_stub' WHERE object_id=?1",
                &[&bytes(event)],
            )
        }),
        (&["line_id"], "mode_not_supported", |c, id| {
            c.spoil(id, TO_LINE)
        }),
        (&["line_id"], "mode_not_supported", |c, _| {
            c.sql(
                "UPDATE moc_relation_states SET line_id=randomblob(16) WHERE relation_id=?1",
                &[&bytes(c.id.mentor[0])],
            )
        }),
    ];
    for (fields, reason, spoil) in cases {
        let c = Case::plain();
        let id = c.from(c.id.sau, JOB, "\"chèo đò\"", c.at(1));
        c.value_from(c.id.mentor[0], "\"thân thiết\"", c.at(3));
        spoil(&c, id);
        let error = c.try_package().unwrap_err();
        assert_eq!(refusal(error), unreadable(fields, reason));
    }
}

// Nghiệm thu P-M85: ca 15 và Hợp đồng, biên trỏ cảnh ngoài gói.
#[test]
fn a_boundary_at_a_missing_scene_travels_as_a_placeholder() {
    for purged in [true, false] {
        let c = Case::new();
        let scene = Uuid::new_v4();
        let owner = c.new_story().0;
        c.write(|tx| {
            create_object(tx, scene, "tl_scene", Some(owner.0), 3)?;
            if purged {
                tx.execute(
                    "UPDATE objects SET lifecycle='purged_stub' WHERE object_id=?1",
                    [bytes(scene)],
                )?;
            }
            Ok(())
        });
        for (table, end) in [
            ("moc_fact_states", "start"),
            ("moc_fact_states", "end"),
            ("moc_relation_states", "start"),
            ("moc_relation_states", "end"),
        ] {
            let old = if end == "start" { 0 } else { 1 };
            c.sql(
                &format!("UPDATE {table} SET {end}_scene_id=?1 WHERE {end}_scene_id=?2"),
                &[&bytes(scene), &bytes(c.id.scene[old])],
            );
        }
        assert_eq!(
            c.state(c.id.sau, HOME, 5),
            Status::Undetermined("boundary_missing")
        );
        let restored = c.twin();
        assert_eq!(restored.all(), c.all());
        assert_eq!(restored.seen(), c.seen());
        let stub: String = restored.one(
            "SELECT presence || ' ' || lifecycle FROM objects WHERE object_id=?1",
            &[&bytes(scene)],
        );
        let lifecycle = if purged { "purged_stub" } else { "active" };
        assert_eq!(stub, format!("outside_package {lifecycle}"));
        // Kho dựng lại sao lưu tiếp được, và gói vẫn là một.
        assert_eq!(restored.twin().all(), c.all());
        assert!(restored.differing(&c.package()).is_empty());
    }
}

// Nghiệm thu P-M85: ca 12, cả quan hệ trùng mà lượt gộp đã chuyển giá trị.
#[test]
fn a_merge_can_be_undone_in_the_restored_vault() {
    let c = Case::new();
    let i = c.id;
    c.from(i.luc, JOB, "\"thợ rèn\"", c.at(2));
    let before = c.all();
    let merge = c.merge(i.luc, i.sau);
    assert!(c.of(i.mentor[1]).is_empty() && c.of(i.luc).is_empty());
    let restored = c.twin();
    assert_eq!(restored.all(), c.all());
    restored.undo(merge);
    assert_eq!(restored.reopen().all(), before);
}

// Nghiệm thu P-M85: mục Hợp đồng, Phạm vi chụp. Hồ sơ Dùng chung có dữ kiện ở hai Truyện.
#[test]
fn a_story_package_carries_only_its_own_context() {
    let c = Case::new();
    let (_, elsewhere) = c.new_story();
    c.sql(
        "INSERT INTO moc_fact_states(fact_id, context_id, profile_id, profile_kind,
         attribute_code, value, start_mode, end_mode, basis_code, created_utc_ms)
         VALUES(?1, ?2, ?3, 'wiki_profile', 'nghe', '\"thầy đồ\"', 'unknown', 'unknown', 'author', 4)",
        &[&bytes(Uuid::new_v4()), &elsewhere.to_bytes(), &bytes(c.id.sau)],
    );
    assert_eq!(c.twin().all(), c.rows(Some(c.id.ctx)));
}

// Nghiệm thu P-G14: 9. Bản ghi «chỉ trong Chương này» đi theo gói nguyên hai biên.
#[test]
fn a_fact_of_one_chapter_only_survives_a_restore() {
    let c = Case::new();
    let Bound::Chapter(chapter) = c.at(4) else {
        panic!("chapter expected");
    };
    let neighbours = [3, 5].map(|n| c.state(c.id.sau, JOB, n));
    c.facts(c.id.sau, JOB, |f| {
        f.record_here(OpId::new(), r#""đi học""#, chapter, 8)
    });
    let restored = c.twin();
    assert_eq!(restored.all(), c.all());
    for c in [&c, &restored] {
        assert_eq!(c.state(c.id.sau, JOB, 4), Status::Value(json!("đi học")));
        assert_eq!([3, 5].map(|n| c.state(c.id.sau, JOB, n)), neighbours);
    }
}
