//! Nghiệm thu P-G09: nhiều việc cùng cảnh và câu đã nói đi theo sao lưu, phục hồi, nhập gói.
use super::{fixture::*, invalid::forged};
use lilikan_core::contracts::profile_merge::ProfileMergeHook;

const SAID: &str = "  «Thằng nhỏ đá bóng làm bể đó bác»\r\n ";

/// Hai việc nữa ở cảnh của `lie`, theo thứ tự.
fn crowd(c: &Case) -> [Uuid; 3] {
    let i = c.id;
    let said = |from, quote: &str| TurnContent {
        quote: quote.into(),
        ..c.say(1, from, &[(Profile(i.sau), Some(Believe))], i.tu, None)
    };
    let second = c.turn(i.fire, &said(i.luc, SAID));
    let third = c.turn(i.fire, &said(i.hanh, ""));
    [i.lie, second, third]
}

fn scene_turns(c: &Case) -> Vec<(Uuid, String)> {
    let scene = Some(c.id.scene[1]);
    let turns = c.turns(c.id.fire).into_iter();
    turns
        .filter(|t| t.scene == scene)
        .map(|t| (t.id, t.quote))
        .collect()
}

fn propositions(package: &std::path::Path) -> Vec<Value> {
    let mut records = open_package(package, &writers()).unwrap().records;
    records.retain(|r| r["kind"] == "prop_proposition");
    records
}

// Ca 8, 9.
#[test]
fn turns_of_one_scene_and_their_quotes_survive_backup_and_import() {
    let theirs = Case::new();
    let ours = theirs.twin();
    let [a, b, c] = crowd(&theirs);
    let expected = [(a, "".into()), (b, SAID.into()), (c, "".into())];
    let theirs = theirs.reopen();
    assert_eq!(scene_turns(&theirs), expected);
    let restored = theirs.twin();
    assert_eq!(scene_turns(&restored), expected);
    assert_eq!(restored.state(), theirs.state());

    let package = theirs.package();
    assert_eq!(ours.differing(&package), [ours.id.fire]);
    ours.import(&package, &[(ours.id.fire, TakeIncoming)])
        .unwrap();
    assert_eq!(scene_turns(&ours), expected);
    assert_eq!(ours.state(), theirs.state());

    let copy = theirs.copied(theirs.copy_story());
    let quoted: i64 = theirs.one(
        "SELECT count(*) FROM prop_turns WHERE proposition_id=?1 AND quote=?2",
        &[&bytes(copy.fire), &SAID],
    );
    assert_eq!(quoted, 1);
}

// Ca 9: chỉ khác câu đã nói cũng là khác, và gói lấy về thay trọn.
#[test]
fn a_quote_alone_makes_a_difference() {
    let theirs = Case::new();
    let ids = crowd(&theirs);
    let ours = theirs.twin();
    ours.sql(
        "UPDATE prop_turns SET quote='Của máy' WHERE turn_id=?1",
        &[&bytes(ids[1])],
    );
    let package = theirs.package();
    assert_eq!(ours.differing(&package), [ours.id.fire]);
    ours.import(&package, &[(ours.id.fire, TakeIncoming)])
        .unwrap();
    assert_eq!(ours.state(), theirs.state());
}

// Ca 9: gói cũ không có trường, và kho không có câu nào thì ghi đúng dạng cũ.
#[test]
fn a_package_without_the_field_reads_as_no_quote() {
    let c = Case::new();
    let plain = propositions(&c.package());
    assert!(!json!(plain).to_string().contains("\"quote\""));
    let ids = crowd(&c);
    let mut records = propositions(&c.package());
    assert_eq!(json!(records).to_string().matches("\"quote\"").count(), 1);
    for record in &mut records {
        for turn in record["turns"].as_array_mut().unwrap() {
            turn.as_object_mut().unwrap().remove("quote");
        }
    }
    let restored = c.restore(&forged(&c, records)).unwrap();
    assert_eq!(scene_turns(&restored), ids.map(|id| (id, String::new())));
}

// Ca 8: gộp hồ sơ người nói của hai việc cùng cảnh, rồi hoàn tác.
#[test]
fn merging_profiles_keeps_both_turns_of_a_scene() {
    let c = Case::new();
    crowd(&c);
    let (seen, before) = (scene_turns(&c), c.state());
    let hooks: [&dyn ProfileMergeHook; 1] = [&PropositionMerge];
    let merge =
        lifecycle::merge_profiles_with_hooks(&c.v, OpId::new(), c.id.luc, c.id.hanh, 5, &hooks)
            .unwrap()
            .merge_id;
    assert_eq!(scene_turns(&c), seen);
    let speakers = c.turns(c.id.fire).into_iter();
    let speakers: Vec<_> = speakers
        .filter(|t| t.scene == Some(c.id.scene[1]))
        .map(|t| t.from)
        .collect();
    assert_eq!(speakers, vec![vec![Profile(c.id.hanh)]; 3]);
    lifecycle::undo_merge_with_hooks(&c.v, merge, 6, &hooks).unwrap();
    assert_eq!(c.state(), before);
}
