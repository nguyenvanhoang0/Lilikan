//! Nghiệm thu P-G09: câu đã nói của sự việc. Phần gói ở `tests/proposition_package/quote.rs`.
use super::*;
use unicode_normalization::UnicodeNormalization;

const SAID: &str = "Thằng nhỏ đá bóng làm bể đó bác";

fn read(f: &Story, id: Uuid) -> String {
    f.vault
        .read(DbFile::Workspace, |c| {
            Ok(turn_read::stored_turn(c, id)?.unwrap().turn.quote)
        })
        .unwrap()
}

// Bất biến 4.
#[test]
fn the_quote_is_kept_exactly_as_typed_and_changes_no_answer() {
    let f = Story::new();
    let pot = f.pot();
    let [lan, me] = ["Lan", "Mẹ"].map(|name| f.profile(name));
    let mut r = f.say(pot, lan, me);
    let id = f.create(pot, &r).unwrap();
    assert_eq!(f.turn(pot, id).quote, "");
    let table = || {
        f.vault
            .write(DbFile::Workspace, |tx| answer_table(tx, &f, f.context, pot))
            .unwrap()
    };
    let before = table();
    let nfd: String = SAID.nfd().collect();
    for quote in [
        SAID.to_owned(),
        format!("  «{nfd}»\r\n\t "),
        "ữ".repeat(2_000),
        String::new(),
    ] {
        r.quote.clone_from(&quote);
        f.update(pot, id, &r).unwrap();
        assert!(f.turn(pot, id).quote == quote, "{quote:.40}");
        assert_eq!(table(), before);
        let fresh = f.create(pot, &r).unwrap();
        assert!(f.turn(pot, fresh).quote == quote, "{quote:.40}");
        f.hide(pot, fresh, true).unwrap();
    }
}

// Ca 10.
#[test]
fn resending_with_another_quote_is_a_conflict() {
    let f = Story::new();
    let pot = f.pot();
    let mut r = f.say(pot, f.profile("Lan"), f.profile("Mẹ"));
    r.quote = SAID.into();
    let op = OpId::new();
    f.create_as(op, pot, &r).unwrap();
    let rows = f.rows();
    assert_eq!(f.create_as(op, pot, &r).unwrap(), op.0);
    for quote in ["", "Không phải con làm", &SAID.nfd().collect::<String>()] {
        r.quote = quote.into();
        super::super::conflict(f.create_as(op, pot, &r).unwrap_err(), op.0);
    }
    assert_eq!(f.rows(), rows);
}

// Bất biến 3.
#[test]
fn an_older_vault_keeps_its_turns_and_gains_empty_quotes() {
    let dir = TempDir::new();
    let old = open_with_workspace_migrations_through(&dir.0, "m06_prop", 6).unwrap();
    let f = Story::in_vault(dir, old);
    let pot = f.old_proposition("Ai làm vỡ chậu cây?", Some(f.s20_1), &["Dũng"]);
    let lan = f.profile("Lan");
    let [second, first] = [7, 3].map(|sort| f.old_evidence(pot, sort, lan));
    let f = f.reopen();
    assert_eq!(f.ids(pot), [first, second]);
    for id in [first, second] {
        assert_eq!(read(&f, id), "");
    }
    let r = TurnContent {
        quote: SAID.into(),
        ..f.evidence(person(lan))
    };
    f.update(pot, first, &r).unwrap();
    assert_eq!(f.ids(pot), [first, second]);
    assert_eq!(read(&f, first), SAID);
}
