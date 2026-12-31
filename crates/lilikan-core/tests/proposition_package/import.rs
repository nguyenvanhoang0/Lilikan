//! Nhập vào kho đã có Truyện, mỗi mệnh đề nhận quyết định riêng.
use super::fixture::*;
use std::collections::BTreeMap;

/// Lần nhập thứ hai của cùng gói: không báo khác, không đổi hàng nào.
fn assert_settled(c: &Case, package: &std::path::Path) {
    let before = (c.state(), c.reviews());
    assert!(c.differing(package).is_empty());
    assert_eq!(c.preview(package).items.len(), 0);
    c.import(package, &[]).unwrap();
    assert_eq!((c.state(), c.reviews()), before);
}

/// Hai kho sửa khác nhau mọi phần của «Ai đốt ghe»; «chìa khóa» giống nhau.
fn diverged() -> (Case, Case) {
    let theirs = Case::new();
    let ours = theirs.twin();
    for (c, text, who) in [
        (&theirs, "Chính ông Sáu", theirs.id.luc),
        (&ours, "Bọn cướp", ours.id.hanh),
    ] {
        let i = c.id;
        edit_question(&c.v, i.ctx, i.fire, &format!("Ai đốt ghe? {text}")).unwrap();
        add_answer(&c.v, i.ctx, i.fire, OpId::new(), text, 6).unwrap();
        revise_answer(&c.v, i.ctx, i.fire, i.tu, text, 7).unwrap();
        add_participant(&c.v, &WikiReadProvider, i.ctx, i.fire, who, "witness").unwrap();
        c.turn(i.fire, &c.witness(if who == i.luc { 1 } else { 3 }));
    }
    remove_participant(&theirs.v, ours.id.ctx, ours.id.fire, ours.id.hanh, "knower").unwrap();
    ours.pin(ours.id.fire, ours.id.sau, 9);
    (theirs, ours)
}

// Nghiệm thu P-M86: ca 11, 15.
#[test]
fn taking_replaces_exactly_that_proposition_and_keeping_changes_nothing() {
    let (theirs, ours) = diverged();
    let i = ours.id;
    let package = theirs.package();
    let before = ours.state();
    assert_eq!(ours.differing(&package), [i.fire]);
    let item = &ours.preview(&package).items[0];
    assert_eq!(item.title.as_deref(), Some("Ai đốt ghe? Chính ông Sáu"));
    assert!(item.take_incoming_allowed);

    // Chưa quyết định thì không đoán thay tác giả.
    assert_eq!(
        ours.import(&package, &[]).unwrap_err().code,
        "conflict.state"
    );
    assert_eq!(ours.state(), before);

    ours.import(&package, &[(i.fire, KeepLocal)]).unwrap();
    assert_eq!(ours.state(), before);

    ours.import(&package, &[(i.fire, TakeIncoming)]).unwrap();
    let ours = ours.reopen();
    assert_eq!(ours.state(), theirs.state());
    assert_eq!(ours.seen(), theirs.seen());
    assert_settled(&ours, &package);
}

// Nghiệm thu P-M86: ca 11. Mệnh đề kia cũng khác nhưng giữ bản máy thì còn nguyên.
#[test]
fn taking_one_leaves_the_other_edited_proposition_alone() {
    let (theirs, ours) = diverged();
    let i = ours.id;
    edit_question(&theirs.v, i.ctx, i.key, "Ai cầm chìa khóa?").unwrap();
    edit_question(&ours.v, i.ctx, i.key, "Chìa khóa đâu?").unwrap();
    ours.turn(i.key, &ours.witness(3));
    let key = |c: &Case| (c.get(i.key), c.turns(i.key));
    let kept = key(&ours);
    let package = theirs.package();
    ours.import(&package, &[(i.fire, TakeIncoming), (i.key, KeepLocal)])
        .unwrap();
    assert_eq!(key(&ours), kept);
    assert_eq!(ours.get(i.fire), theirs.get(i.fire));
    assert_eq!(ours.turns(i.fire), theirs.turns(i.fire));
    assert_eq!(ours.differing(&package), [i.key]);
}

// Nghiệm thu P-M86: ca 11. Truyện chưa có ở kho đích thì mọi mệnh đề vào nguyên vẹn.
#[test]
fn importing_into_an_empty_vault_equals_the_source() {
    let c = Case::new();
    c.turn(c.id.fire, &c.witness(3));
    c.archive_chapter(3);
    c.archive(c.id.key, true);
    let target = Case::plain();
    let package = c.package();
    target.import(&package, &[]).unwrap();
    let target = target.reopen();
    assert_eq!(target.state(), c.state());
    assert_eq!(target.reviews(), c.reviews());
    assert_settled(&target, &package);
}

// Nghiệm thu P-M86: ca 12.
#[test]
fn review_of_a_dropped_orphan_turn_is_closed() {
    let c = Case::new();
    let package = c.package();
    let lost = c.turn(c.id.fire, &c.witness(3));
    c.archive_chapter(3);
    assert_eq!(c.reviews(), [(lost, "open".to_string())].into());
    let decisions = [
        (c.id.fire, TakeIncoming),
        (c.id.story.0, KeepLocal),
        (c.id.ch[3].0, KeepLocal),
    ];
    c.import(&package, &decisions).unwrap();
    assert!(c.turns(c.id.fire).iter().all(|t| t.id != lost));
    assert_eq!(c.reviews(), [(lost, "done".to_string())].into());
}

// Nghiệm thu P-M86: ca 13.
#[test]
fn implying_an_answer_the_kept_proposition_lacks_is_refused() {
    let theirs = Case::new();
    let ours = theirs.twin();
    let i = ours.id;
    let new = add_answer(&theirs.v, i.ctx, i.key, OpId::new(), "Bà Ba", 6).unwrap();
    let to = [(Reader, Some(Believe))];
    theirs.turn(i.fire, &theirs.say(0, i.luc, &to, i.tu, Some((i.key, new))));
    let package = theirs.package();
    let before = (ours.state(), ours.reviews());
    let error = ours
        .import(&package, &[(i.fire, TakeIncoming), (i.key, KeepLocal)])
        .unwrap_err();
    assert_eq!(error.code, "conflict.state");
    let detail = error.detail.unwrap_or_default();
    assert!(detail.contains(&i.key.to_string()), "{detail}");
    assert_eq!((ours.state(), ours.reviews()), before);
    // Chọn cùng một bên cho hai mệnh đề thì qua, như lời báo hướng dẫn.
    ours.import(&package, &[(i.fire, TakeIncoming), (i.key, TakeIncoming)])
        .unwrap();
    assert_eq!(ours.state(), theirs.state());
    assert_settled(&ours, &package);
}

/// Mọi bảng trừ sổ việc của lượt nhập.
fn whole(c: &Case) -> BTreeMap<String, Vec<Vec<rusqlite::types::Value>>> {
    let read = |sql: &str| {
        c.v.read(DbFile::Workspace, |db| {
            let mut query = db.prepare(sql)?;
            let n = query.column_count();
            Ok(query
                .query_map([], |r| (0..n).map(|i| r.get(i)).collect())?
                .collect::<rusqlite::Result<Vec<Vec<_>>>>()?)
        })
        .unwrap()
    };
    read(
        "SELECT name FROM sqlite_master WHERE type='table' AND name NOT LIKE 'sqlite_%'
         AND name NOT IN ('op_jobs','op_attempts','op_item_results')",
    )
    .into_iter()
    .map(|row| match &row[0] {
        rusqlite::types::Value::Text(name) => {
            (name.clone(), read(&format!("SELECT * FROM \"{name}\"")))
        }
        other => panic!("{other:?}"),
    })
    .collect()
}

// Nghiệm thu P-A89: Bất biến 1 với codec thật. Trên mã cũ, hồ sơ mới của gói đã vào kho.
#[test]
fn a_missing_implied_answer_is_refused_before_anything_is_written() {
    let theirs = Case::new();
    let ours = theirs.twin();
    let i = ours.id;
    let new = add_answer(&theirs.v, i.ctx, i.key, OpId::new(), "Bà Ba", 6).unwrap();
    let to = [(Reader, Some(Believe))];
    theirs.turn(i.fire, &theirs.say(0, i.luc, &to, i.tu, Some((i.key, new))));
    theirs.profile("Bà Ba");
    let before = whole(&ours);
    let choices = [(i.fire, TakeIncoming), (i.key, KeepLocal)];
    let error = ours.import(&theirs.package(), &choices).unwrap_err();
    assert!(whole(&ours) == before, "{error:?}");
    assert_eq!(error.code, "conflict.state");
    assert_eq!(error.detail, Some(i.key.to_string()));
}

// Nghiệm thu P-A89: Phần 2 hàng 5. Trên mã cũ, lượt nhập trả người đã gộp về mệnh đề.
#[test]
fn taking_a_proposition_about_a_locally_merged_profile_is_refused() {
    let theirs = Case::new();
    let ours = theirs.twin();
    let i = ours.id;
    lilikan_core::modules::m02_wiki::lifecycle::merge_profiles_with_hooks(
        &ours.v,
        OpId::new(),
        i.luc,
        i.sau,
        5,
        &[&PropositionMerge],
    )
    .unwrap();
    let package = theirs.package();
    let mut choices: Vec<_> = ours
        .preview(&package)
        .items
        .iter()
        .map(|item| (item.id, KeepLocal))
        .collect();
    let before = whole(&ours);
    let fire = choices.iter().position(|(id, _)| *id == i.fire).unwrap();
    choices[fire].1 = TakeIncoming;
    let error = ours.import(&package, &choices).unwrap_err();
    assert_eq!(error.code, "conflict.state");
    assert_eq!(error.detail, Some(i.luc.to_string()));
    assert_eq!(whole(&ours), before);
    // Giữ bản máy thì vẫn nhập được phần còn lại.
    choices[fire].1 = KeepLocal;
    ours.import(&package, &choices).unwrap();
}

// Nghiệm thu P-A89: Phần 2 hàng 1. «Chìa khóa» giống hệt nhưng ngụ ý «Ai đốt ghe».
#[test]
fn preview_names_the_proposition_a_copy_pulls_along() {
    let (theirs, ours) = diverged();
    let i = ours.id;
    let package = theirs.package();
    let preview = ours.preview(&package);
    assert_eq!(ours.differing(&package), [i.fire]);
    let pulled: Vec<_> = preview
        .pulled_items
        .iter()
        .map(|item| (item.id, item.pulled_by.clone()))
        .collect();
    assert_eq!(pulled, [(i.key, vec![i.fire])]);
    assert!(preview.pulled_items[0].title.is_some());
    assert!(preview.pulled_items[0].take_incoming_allowed);
    // Đúng điều xem trước nói: thiếu lựa chọn thì bị từ chối, Giữ thì vào được.
    let error = ours.import(&package, &[(i.fire, Copy)]).unwrap_err();
    assert_eq!(error.code, "conflict.state");
    ours.import(&package, &[(i.fire, Copy), (i.key, KeepLocal)])
        .unwrap();
}

// Nghiệm thu P-M86: ca 14.
#[test]
fn answer_still_implied_by_a_kept_proposition_stays() {
    let theirs = Case::new();
    let ours = theirs.twin();
    let i = ours.id;
    edit_question(&theirs.v, i.ctx, i.key, "Ai cầm chìa khóa?").unwrap();
    let held = add_answer(&ours.v, i.ctx, i.key, OpId::new(), "Bà Ba", 6).unwrap();
    let dropped = add_answer(&ours.v, i.ctx, i.key, OpId::new(), "Con Lài", 6).unwrap();
    let to = [(Reader, Some(Believe))];
    ours.turn(i.fire, &ours.say(0, i.luc, &to, i.tu, Some((i.key, held))));
    let fire = (ours.get(i.fire), ours.turns(i.fire));
    let package = theirs.package();
    ours.import(&package, &[(i.fire, KeepLocal), (i.key, TakeIncoming)])
        .unwrap();
    assert_eq!((ours.get(i.fire), ours.turns(i.fire)), fire);
    let key = ours.get(i.key);
    assert_eq!(key.question, "Ai cầm chìa khóa?");
    let has = |id| key.answers.iter().any(|a| a.id == id);
    assert_eq!((has(held), has(dropped)), (true, false));
    // Còn đáp án ngoài gói nên lần nhập sau vẫn báo khác.
    assert!(ours.differing(&package).contains(&i.key));
}

// Nghiệm thu P-M86: ca 20.
#[test]
fn implied_answer_present_on_both_sides_takes_the_package_version() {
    let theirs = Case::new();
    let ours = theirs.twin();
    let i = ours.id;
    set_final(&theirs.v, i.ctx, i.key, i.keeper, true).unwrap();
    let package = theirs.package();
    assert_eq!(ours.differing(&package), [i.key]);
    ours.import(&package, &[(i.key, TakeIncoming), (i.fire, KeepLocal)])
        .unwrap();
    let keeper = ours.get(i.key).answers;
    let keeper = keeper.iter().find(|a| a.id == i.keeper).unwrap();
    assert_eq!((keeper.version, keeper.is_final), (1, true));
    assert_eq!(ours.state(), theirs.state());
    assert_settled(&ours, &package);
}

// Nghiệm thu P-M86: ca 19. Gói chụp khi chưa có codec thì không có thư mục `m06_prop`.
#[test]
fn package_without_propositions_still_restores_and_imports() {
    let c = Case::plain();
    let mut codecs = CodecRegistry::default();
    codecs.register(&WikiPackageCodec).unwrap();
    codecs.register(&TimelineCodec).unwrap();
    let old = c
        .capture(PackageScope::Story(c.id.story.0), &codecs)
        .unwrap();
    let opened = open_package(&old, &writers()).unwrap();
    assert!(
        !opened
            .manifest
            .files
            .iter()
            .any(|f| f.path.contains("m06_prop"))
    );
    assert_eq!(c.restore(&old).unwrap().state(), Rows::new());

    let id = c.ask("Ai đốt ghe?", Some(c.id.scene[0]), &["Thằng Tư"], &[]);
    let before = c.state();
    c.import(&old, &[]).unwrap();
    assert_eq!(c.state(), before);
    assert_eq!(c.get(id).question, "Ai đốt ghe?");
}

// Nghiệm thu P-M86: Bất biến 8. Trùng câu hỏi với ID khác thì giữ cả hai.
#[test]
fn same_question_from_two_machines_is_kept_twice() {
    let theirs = Case::new();
    let ours = theirs.twin();
    let [a, b] = [&theirs, &ours].map(|c| c.ask("Ai bắn?", None, &["Tư"], &[]));
    let package = theirs.package();
    ours.import(&package, &[]).unwrap();
    assert_eq!((ours.get(a).question, ours.get(b).question), {
        let q = "Ai bắn?".to_string();
        (q.clone(), q)
    });
}

/// Mệnh đề có lượt mất cảnh đang hiện, một bên để ở Lưu trữ. Vòng đời không đổi theo gói nên
/// việc Cần xử lý phải theo vòng đời ở máy.
// Nghiệm thu P-M86: mục Hợp đồng, Việc Cần xử lý.
#[test]
fn reviews_follow_the_local_lifecycle_when_replacing() {
    for local_archived in [true, false] {
        let theirs = Case::new();
        let ours = theirs.twin();
        let i = ours.id;
        let lost = theirs.turn(i.fire, &theirs.witness(3));
        theirs.archive_chapter(3);
        (if local_archived { &ours } else { &theirs }).archive(i.fire, true);
        let decisions = [
            (i.fire, TakeIncoming),
            (i.story.0, KeepLocal),
            (i.ch[3].0, KeepLocal),
        ];
        ours.import(&theirs.package(), &decisions).unwrap();
        let lifecycle: String = ours.one(
            "SELECT lifecycle FROM objects WHERE object_id=?1",
            &[&bytes(i.fire)],
        );
        let open = ours
            .reviews()
            .get(&lost)
            .is_some_and(|state| state == "open");
        assert_eq!(open, lifecycle == "active", "{local_archived} {lifecycle}");
    }
}

// Nghiệm thu P-M86: nhập lượt mất cảnh vào Truyện đã đổi mạch kể, rồi xét lại.
#[test]
fn recalculating_after_import_puts_orphan_turns_back_once() {
    let theirs = Case::new();
    let ours = theirs.twin();
    let i = ours.id;
    let lost = theirs.turn(i.fire, &theirs.witness(3));
    theirs.archive_chapter(3);
    let decisions = [
        (i.fire, TakeIncoming),
        (i.story.0, KeepLocal),
        (i.ch[3].0, KeepLocal),
    ];
    ours.import(&theirs.package(), &decisions).unwrap();
    let orphan = |c: &Case| {
        let found = c.turns(i.fire).into_iter().find(|t| t.id == lost);
        found.unwrap().orphan
    };
    assert_eq!(orphan(&ours), "chapter_archived");
    assert_eq!(ours.reviews()[&lost], "open");
    let recalculate = |c: &Case| {
        c.write(|tx| {
            let changes = |tx: &Transaction| {
                tx.query_row("SELECT total_changes()", [], |r| r.get::<_, i64>(0))
            };
            let before = changes(tx)?;
            PLACES.recalculate(tx, i.ctx, None, 9)?;
            Ok(changes(tx)? - before)
        })
    };
    assert_ne!(recalculate(&ours), 0);
    let ours = ours.reopen();
    assert_eq!(orphan(&ours), "none");
    assert_eq!(ours.reviews()[&lost], "done");
    let state = (ours.state(), ours.reviews());
    assert_eq!(recalculate(&ours), 0);
    assert_eq!((ours.state(), ours.reviews()), state);
}
