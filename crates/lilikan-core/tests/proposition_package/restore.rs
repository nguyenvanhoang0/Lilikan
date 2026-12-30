//! Sao lưu rồi dựng kho mới.
use super::fixture::*;

fn unsupported(error: AppError) -> (String, Vec<(String, String)>) {
    let fields = error.fields.unwrap_or_default();
    (
        error.code,
        fields
            .into_iter()
            .map(|f| (f.field, f.reason_key))
            .collect(),
    )
}

// Nghiệm thu P-M86: ca 1, 2, 5. Tắt công tắc chỉ đổi điều đọc được, không đổi điều đi theo gói.
#[test]
fn restored_vault_equals_the_source_in_every_scope_and_switch_state() {
    for on in [true, false] {
        let c = Case::new();
        for key in ["wiki.prop", "wiki.prof", "tl.lin"] {
            c.feature(key, on);
        }
        let seen = c.seen();
        assert_eq!(seen[0].1.len(), 2);
        assert_eq!(seen[0].0.answers.len(), 3);
        // Ngụ ý hai chiều: thiếu một chiều thì phép so bên dưới không có gì để so.
        assert!(
            seen.iter()
                .all(|(_, t)| t.iter().any(|t| t.implication.is_some()))
        );
        for scope in [PackageScope::Story(c.id.story.0), PackageScope::Library] {
            let restored = c.restore(&c.capture(scope, &writers()).unwrap()).unwrap();
            assert_eq!(restored.seen(), seen);
            assert_eq!(restored.state(), c.state());
        }
    }
}

// Nghiệm thu P-M86: ca 3.
#[test]
fn turn_keeps_the_answer_version_it_was_said_with() {
    let restored = Case::new().twin();
    let i = restored.id;
    let versions: i64 = restored.one(
        "SELECT count(*) FROM prop_answers WHERE proposition_id=?1 AND answer_id=?2",
        &[&bytes(i.fire), &bytes(i.tu)],
    );
    assert_eq!(versions, 3);
    let lie = &restored.turns(i.fire)[0];
    let said = lie.answer.as_ref().unwrap();
    assert_eq!((lie.id, said.version, &*said.text), (i.lie, 1, "Thằng Tư"));
    let current = restored.get(i.fire).answers;
    assert_eq!(current.iter().find(|a| a.id == i.tu).unwrap().version, 3);
}

// Nghiệm thu P-M86: ca 4.
#[test]
fn reader_and_missing_reactions_survive() {
    let restored = Case::new().twin();
    let i = restored.id;
    let recipient = |subject, reaction| Recipient { subject, reaction };
    let mut hint = vec![
        recipient(Profile(i.hanh), Some(Doubt)),
        recipient(Reader, Some(Believe)),
    ];
    hint.sort();
    assert_eq!(restored.turns(i.fire)[1].to, hint);
    let mut propaganda = vec![
        recipient(Reader, None),
        recipient(Profile(i.sau), Some(Doubt)),
    ];
    propaganda.sort();
    assert_eq!(restored.turns(i.key)[1].to, propaganda);
}

// Nghiệm thu P-M86: ca 6.
#[test]
fn closed_and_archived_propositions_keep_their_state_and_can_be_restored() {
    let c = Case::new();
    let i = c.id;
    set_closed(&c.v, i.ctx, i.fire, true).unwrap();
    c.archive(i.key, true);
    let restored = c.twin();
    assert_eq!(restored.state(), c.state());
    assert!(restored.get(i.fire).closed);
    let listed = |c: &Case| {
        let all =
            c.write(|tx| list_propositions(tx, &TimelineReadProvider, i.ctx, Filter::default()));
        all.into_iter().map(|p| p.id).collect::<Vec<_>>()
    };
    assert_eq!(listed(&restored), [i.fire]);
    for c in [&c, &restored] {
        c.archive(i.key, false);
        assert_eq!(listed(c).len(), 2);
    }
    assert_eq!(restored.state(), c.state());
}

// Nghiệm thu P-M86: ca 7. Lượt tác giả ẩn cũng mất Chương, để chỉ cờ ẩn chặn được việc.
#[test]
fn only_visible_orphans_reopen_their_review() {
    let c = Case::new();
    let i = c.id;
    let shown = c.turn(i.fire, &c.witness(3));
    let hidden = c.turn(i.key, &c.witness(3));
    set_turn_hidden(&c.v, i.ctx, i.key, hidden, true, 5).unwrap();
    c.archive_chapter(3);
    c.archive_scene(2, true);
    let flags = |c: &Case, p: Uuid, turn: Uuid| {
        let found = c.turns(p).into_iter().find(|t| t.id == turn).unwrap();
        (found.orphan, found.hidden, found.orphan_hidden)
    };
    let lost = "chapter_archived".to_string();
    let expected = [
        (i.fire, shown, (lost.clone(), false, false)),
        (i.fire, i.hint, ("scene_deleted".into(), false, true)),
        (i.key, hidden, (lost, true, false)),
    ];
    for dismissed in [false, true] {
        if dismissed {
            // Gói không mang lịch sử Cần xử lý nên việc đã Bỏ qua mở lại ở kho mới.
            c.sql(
                "UPDATE review_queue SET state='dismissed', resolved_utc_ms=8",
                &[],
            );
        }
        let restored = c.twin();
        for (p, turn, flag) in &expected {
            assert_eq!(flags(&c, *p, *turn), *flag);
            assert_eq!(flags(&restored, *p, *turn), *flag);
        }
        assert_eq!(restored.state(), c.state());
        assert_eq!(restored.reviews(), [(shown, "open".to_string())].into());
    }
}

// Nghiệm thu P-M86: ca 7. Công tắc tắt hoặc mệnh đề ở Lưu trữ thì không mở việc.
#[test]
fn disabled_or_archived_propositions_open_no_review() {
    for archived in [false, true] {
        let c = Case::new();
        c.turn(c.id.fire, &c.witness(3));
        c.archive_chapter(3);
        if archived {
            c.archive(c.id.fire, true);
        } else {
            c.feature("wiki.prof", false);
        }
        let restored = c.twin();
        assert_eq!(restored.state(), c.state());
        assert_eq!(restored.reviews(), [].into());
    }
}

// Nghiệm thu P-M86: ca 8. Hồ sơ đứng ở cả bốn chỗ của mệnh đề.
#[test]
fn purged_and_outside_endpoints_become_placeholders() {
    for purged in [true, false] {
        let c = Case::new();
        let i = c.id;
        c.write(|tx| {
            for sql in [
                "UPDATE prop_participants SET subject_id=?1 WHERE subject_id=?2",
                "UPDATE prop_turn_people SET subject_id=?1 WHERE subject_id=?2",
                "UPDATE prop_pins SET profile_id=?1 WHERE profile_id=?2",
            ] {
                assert_ne!(tx.execute(sql, [bytes(i.luc), bytes(i.hanh)])?, 0);
            }
            Ok(())
        });
        if purged {
            profile::archive_profile(&c.v, &operation(i.luc)).unwrap();
            lifecycle::purge_profile(&c.v, &operation(i.luc)).unwrap();
        } else {
            let other = lib_story_create(&c.v, LibStoryCreateReq { op_id: OpId::new() }, 1)
                .unwrap()
                .story_id;
            c.sql(
                "UPDATE objects SET owner_scope_id=?1 WHERE object_id=?2",
                &[&other.to_bytes(), &bytes(i.luc)],
            );
        }
        let restored = c.twin();
        assert_eq!(restored.state(), c.state());
        assert_eq!(restored.seen(), c.seen());
        let stub: String = restored.one(
            "SELECT presence || ' ' || lifecycle FROM objects WHERE object_id=?1",
            &[&bytes(i.luc)],
        );
        let lifecycle = if purged { "purged_stub" } else { "active" };
        assert_eq!(stub, format!("outside_package {lifecycle}"));
    }
}

// Nghiệm thu P-M86: Bất biến 6. Cảnh ở điểm bắt đầu, lượt và chỗ đóng đều ngoài phạm vi.
#[test]
fn scenes_outside_the_package_become_placeholders() {
    let c = Case::new();
    let i = c.id;
    let other = lib_story_create(&c.v, LibStoryCreateReq { op_id: OpId::new() }, 1)
        .unwrap()
        .story_id;
    let scene = Uuid::new_v4();
    c.close(i.fire, 2);
    c.write(|tx| create_object(tx, scene, "tl_scene", Some(other.0), 3));
    for (table, column, old) in [
        ("prop_propositions", "start_scene_id", i.scene[0]),
        ("prop_turns", "scene_id", i.scene[2]),
        ("prop_closings", "scene_id", i.scene[2]),
    ] {
        c.sql(
            &format!("UPDATE {table} SET {column}=?1 WHERE {column}=?2"),
            &[&bytes(scene), &bytes(old)],
        );
    }
    let restored = c.twin();
    assert_eq!(restored.state(), c.state());
    let presence: String = restored.one(
        "SELECT presence FROM objects WHERE object_id=?1",
        &[&bytes(scene)],
    );
    assert_eq!(presence, "outside_package");
}

// Nghiệm thu P-M86: ca 9.
#[test]
fn rows_the_codec_cannot_carry_stop_the_backup() {
    for (table, sql) in [
        (
            "prop_endpoints",
            "INSERT INTO prop_endpoints(context_id, proposition_id, rule_code, state)
             SELECT context_id, proposition_id, 'R01', 'pending' FROM prop_propositions LIMIT 1",
        ),
        (
            "prop_turn_templates",
            "INSERT INTO prop_turn_templates(template_id, scope_id, name, spec)
             SELECT zeroblob(16), story_id, 'Mẫu', '{}' FROM stories",
        ),
        ("prop_probe", "INSERT INTO prop_probe VALUES(1)"),
    ] {
        let c = Case::new();
        // Bảng trống không cản sao lưu.
        c.write(|tx| Ok(tx.execute_batch("CREATE TABLE prop_probe(value)")?));
        c.package();
        c.sql(sql, &[]);
        let error = c
            .capture(PackageScope::Story(c.id.story.0), &writers())
            .unwrap_err();
        assert_eq!(
            unsupported(error),
            (
                "io.unreadable".into(),
                vec![(table.into(), "unsupported_table".into())]
            )
        );
    }
}

// Nghiệm thu P-M86: mục Hợp đồng. Nhánh phụ ngoài miền: báo lỗi thay vì chỉ mang một nhánh.
#[test]
fn proposition_in_two_contexts_stops_the_backup() {
    let c = Case::new();
    lib_story_create(&c.v, LibStoryCreateReq { op_id: OpId::new() }, 1).unwrap();
    c.sql(
        "INSERT INTO prop_propositions(context_id, proposition_id, question, start_chapter_id,
         created_utc_ms) SELECT c.context_id, proposition_id, question, start_chapter_id, 3
         FROM prop_propositions p JOIN contexts c ON c.context_id<>p.context_id
         JOIN stories ON story_id=scope_id WHERE proposition_id=?1",
        &[&bytes(c.id.fire)],
    );
    let error = c
        .capture(PackageScope::Story(c.id.story.0), &writers())
        .unwrap_err();
    assert_eq!(error.code, "io.unreadable");
    assert!(error.detail.unwrap().contains(&c.id.fire.to_string()));
}

// Nghiệm thu P-M86: ca 18.
#[test]
fn resending_a_turn_without_sort_finds_the_old_turn() {
    let c = Case::new();
    let p = c.ask("Ai nghe tiếng nổ?", None, &["Hạnh"], &[]);
    // ID giảm dần để thứ tự theo ID không thể vô tình trùng thứ tự tạo.
    let ops = [3, 2, 1].map(|n| OpId(Uuid::from_u128(n)));
    let sent = [1, 2, 3].map(|chapter| c.witness(chapter));
    for (op, content) in ops.iter().zip(&sent) {
        c.turn_as(p, *op, content);
    }
    let restored = c.twin();
    let before = restored.state();
    for c in [&c, &restored] {
        assert_eq!(c.turn_as(p, ops[1], &sent[1]), ops[1].0);
    }
    assert_eq!(restored.state(), before);
}

// Nghiệm thu P-K03 ca 8: «Nền» đi theo gói, gói không có «Nền» giữ nguyên dạng cũ.
#[test]
fn the_place_before_the_story_survives() {
    let c = Case::new();
    let packed = |c: &Case| -> Vec<Value> {
        let package = open_package(&c.package(), &writers()).unwrap();
        let mut records = package.records;
        records.retain(|r| r["kind"] == "prop_proposition");
        records
    };
    let older = packed(&c);
    assert!(!older.is_empty() && !json!(older).to_string().contains("before_story"));

    let id = c.ask_at("Lá thư ở đâu?", NarrativePlace::BeforeStory);
    let known = TurnContent {
        place: NarrativePlace::BeforeStory,
        ..c.witness(0)
    };
    let turns = [c.turn(id, &known), c.turn(id, &known)];
    let restored = c.twin();
    assert_eq!(restored.seen(), c.seen());
    assert_eq!(restored.state(), c.state());
    assert!(restored.get(id).before_story);
    let found = restored.turns(id);
    assert_eq!(found.iter().map(|t| t.id).collect::<Vec<_>>(), turns);
    assert!(found.iter().all(|t| t.before_story));
    // Các mệnh đề khác không đổi một chữ nào trong gói.
    let newer = packed(&c);
    assert!(older.iter().all(|record| newer.contains(record)));

    // Bản sao của Truyện giữ «Nền».
    let copy = c.copied(c.copy_story());
    let count: i64 = c.one(
        "SELECT count(*) FROM prop_turns JOIN prop_propositions USING(context_id, proposition_id)
         WHERE context_id=?1 AND before_story=1 AND start_before_story=1",
        &[&copy.ctx.to_bytes()],
    );
    assert_eq!(count, 2);
}
