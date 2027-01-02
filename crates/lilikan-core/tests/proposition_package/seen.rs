//! Nghiệm thu P-G54 ca 5, 9: các đáp án đã thấy của một lượt đi theo sao lưu, phục hồi, nhập gói.
use super::{fixture::*, invalid::forged};

/// Độc giả chứng kiến ở Chương 4, chỉ thấy «Thằng Tư».
fn glimpse(c: &Case) -> Uuid {
    let content = TurnContent {
        seen: vec![c.id.tu],
        ..c.witness(3)
    };
    c.turn(c.id.fire, &content)
}

fn seen(c: &Case, turn: Uuid) -> Vec<Uuid> {
    let found = c.turns(c.id.fire).into_iter().find(|t| t.id == turn);
    found.unwrap().seen.into_iter().map(|a| a.id).collect()
}

fn propositions(package: &std::path::Path) -> Vec<Value> {
    let mut records = open_package(package, &writers()).unwrap().records;
    records.retain(|r| r["kind"] == "prop_proposition");
    records
}

#[test]
fn seen_answers_survive_backup_import_and_copy() {
    let theirs = Case::new();
    let ours = theirs.twin();
    let turn = glimpse(&theirs);
    assert_eq!(seen(&theirs, turn), [theirs.id.tu]);
    let theirs = theirs.reopen();
    let restored = theirs.twin();
    assert_eq!(seen(&restored, turn), [theirs.id.tu]);
    assert_eq!(restored.state(), theirs.state());

    let package = theirs.package();
    assert_eq!(ours.differing(&package), [ours.id.fire]);
    for _ in 0..2 {
        // Lấy lại lần nữa đi qua đường thay tại chỗ với hàng đã có.
        ours.import(&package, &[(ours.id.fire, TakeIncoming)])
            .unwrap();
        assert_eq!(ours.state(), theirs.state());
        ours.sql("DELETE FROM prop_turn_seen_answers", &[]);
        assert_eq!(ours.differing(&package), [ours.id.fire]);
    }

    let copy = theirs.copy_story();
    assert_eq!(theirs.labeled(copy), theirs.labeled(theirs.id.story));
    let rows: i64 = theirs.one("SELECT count(*) FROM prop_turn_seen_answers", &[]);
    assert_eq!(rows, 2);
}

// Gói cũ không có trường, và lượt thấy đủ thì ghi đúng dạng cũ để app cũ vẫn đọc được.
#[test]
fn a_package_without_the_field_reads_as_seeing_everything() {
    let c = Case::new();
    let turn = glimpse(&c);
    let mut records = propositions(&c.package());
    assert_eq!(
        json!(records).to_string().matches("seen_answers").count(),
        1
    );
    for record in &mut records {
        for turn in record["turns"].as_array_mut().unwrap() {
            turn.as_object_mut().unwrap().remove("seen_answers");
        }
    }
    let restored = c.restore(&forged(&c, records)).unwrap();
    assert!(seen(&restored, turn).is_empty());
}

#[test]
fn malformed_seen_answers_are_rejected() {
    let c = Case::new();
    let turn = glimpse(&c);
    let target = c.twin();
    let before = target.state();
    let records = propositions(&c.package());
    let row = |id: Uuid, version: i64| json!({ "answer_id": id, "answer_version": version });
    let good = c.turns(c.id.fire);
    let good = good.iter().find(|t| t.id == turn).unwrap().seen[0].version;
    let tu = c.id.tu;
    for (name, lie, bad) in [
        ("unknown answer", false, json!([row(c.id.keeper, 1)])),
        ("unknown version", false, json!([row(tu, 99)])),
        ("repeated", false, json!([row(tu, good), row(tu, good)])),
        ("null", false, json!(null)),
        ("on a statement", true, json!([row(tu, good)])),
    ] {
        let mut records = records.clone();
        let wanted = if lie { c.id.lie } else { turn };
        let turns = records
            .iter_mut()
            .flat_map(|r| r["turns"].as_array_mut().unwrap());
        for t in turns.filter(|t| t["turn_id"] == json!(wanted)) {
            t["seen_answers"] = bad.clone();
        }
        let package = forged(&c, records);
        let refused = target.import(&package, &[(c.id.fire, TakeIncoming)]);
        assert_eq!(
            refused.map_err(|e| e.code),
            Err("io.unreadable".into()),
            "{name}"
        );
        assert_eq!(target.state(), before, "{name}");
    }
}
