//! Sao chép cả Truyện.
use super::fixture::*;

// Nghiệm thu P-M86: ca 16. So bằng nhãn: ID nào còn trỏ về Truyện gốc sẽ lộ ra ở phép so.
#[test]
fn copied_story_has_its_own_propositions_and_turns() {
    let c = Case::new();
    c.turn(c.id.fire, &c.witness(3));
    c.archive_chapter(3);
    c.archive(c.ask("Ai bắn?", None, &["Tư"], &[]), true);
    let source = c.rows(Some(c.id.ctx));
    let story = c.copy_story();
    let c = c.reopen();
    assert_eq!(c.rows(Some(c.id.ctx)), source);
    assert_eq!(c.labeled(story), c.labeled(c.id.story));
    let copy = c.copied(story);
    let cross: i64 = c.one(
        "SELECT count(*) FROM prop_turns WHERE (proposition_id, implied_proposition_id)
         IN (VALUES(?1, ?2), (?2, ?1))",
        &[&bytes(copy.fire), &bytes(copy.key)],
    );
    assert_eq!(cross, 2);
    // Việc của lượt mất cảnh cũng mở riêng cho bản sao.
    assert_eq!(c.reviews().len(), 2);
}

// Nghiệm thu P-M86: ca 16. ID lượt đổi cả khi kho chưa có Truyện gốc, nên gốc còn vào sau được.
#[test]
fn original_can_follow_a_copy_into_an_empty_vault() {
    let c = Case::new();
    let package = c.package();
    let target = Case::plain();
    target.import(&package, &[(c.id.story.0, Copy)]).unwrap();
    let theirs: Vec<_> = target.rows(None).into_iter().flatten().collect();
    for id in [c.id.fire, c.id.key, c.id.lie, c.id.hint] {
        assert!(!theirs.contains(&id.to_string()));
    }
    target.import(&package, &[]).unwrap();
    assert_eq!(target.rows(Some(c.id.ctx)), c.state());
}

// Nghiệm thu P-M86: ca 16. Chép riêng một mệnh đề: ngụ ý vẫn trỏ mệnh đề còn lại của Truyện.
// N1 đổi cả tham chiếu của mệnh đề kia sang bản sao trước khi so, nên phải nêu giữ bản máy.
#[test]
fn copying_one_proposition_keeps_its_implied_target() {
    let c = Case::new();
    let i = c.id;
    let source = c.state();
    let package = c.package();
    c.import(&package, &[(i.fire, Copy), (i.key, KeepLocal)])
        .unwrap();
    let copy = Uuid::from_bytes(c.one(
        "SELECT proposition_id FROM prop_propositions WHERE proposition_id NOT IN (?1, ?2)",
        &[&bytes(i.fire), &bytes(i.key)],
    ));
    let [old, new] = [i.fire, copy].map(|id| c.turns(id));
    assert_eq!(new.len(), old.len());
    for (old, new) in old.iter().zip(&new) {
        assert_ne!(old.id, new.id);
        assert_eq!(new.implication, old.implication);
    }
    let after = c.state();
    assert!(source.iter().all(|row| after.contains(row)));
}

// Nghiệm thu P-A89: Phần 2 hàng 1. «Chìa khóa» giống hệt nhưng ngụ ý «Ai đốt ghe», nên chép riêng
// «Ai đốt ghe» là phải chọn cho nó. Làm đúng theo danh sách xem trước thì nhập được.
#[test]
fn preview_names_the_proposition_pulled_in_by_a_copy() {
    let theirs = Case::new();
    let ours = theirs.twin();
    let i = ours.id;
    assert!(ours.preview(&theirs.package()).items.is_empty());
    edit_question(&theirs.v, i.ctx, i.fire, "Ai đốt chiếc ghe?").unwrap();
    let package = theirs.package();
    let preview = ours.preview(&package);
    let item = |id| preview.items.iter().find(|item| item.id == id).unwrap();
    assert!(item(i.fire).pulled_by.is_empty());
    assert_eq!(item(i.key).pulled_by, [i.fire]);
    assert!(item(i.key).take_incoming_allowed);
    let counted: usize = preview
        .kind_counts
        .iter()
        .map(|c| c.different + c.collides)
        .sum();
    assert_eq!(counted, preview.items.len());

    let choose = |item: &ImportItem| {
        let choice = if item.pulled_by.is_empty() {
            Copy
        } else {
            KeepLocal
        };
        (item.id, choice)
    };
    let choices: Vec<_> = preview.items.iter().map(choose).collect();
    ours.import(&package, &choices).unwrap();
}
