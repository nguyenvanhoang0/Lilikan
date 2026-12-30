//! P-M88, sửa theo duyệt vòng 1: tham chiếu đổi vì Lấy bản gói phải để lại dấu như khi sửa tay.
use super::super::super::{
    lifecycle::undo_merge,
    value::{AttributeValue, SetAttribute, set_attribute},
};
use super::*;

const S: Uuid = Uuid::from_u128(71);
const T: Uuid = Uuid::from_u128(72);

/// Hạnh có một trường trỏ Lão Lục. Sáu và Tư là hai hồ sơ khác trong Truyện.
fn four_profiles() -> Machines {
    machines(|tx, story| {
        profile(tx, story, S, "Sáu")?;
        profile(tx, story, T, "Tư")?;
        ref_field(tx, story, Y)
    })
}

/// Tác giả sửa tay trường liên hệ của Hạnh.
fn point(f: &Fixture, targets: &[Uuid], now: i64) {
    let value = AttributeValue::Ref(targets.to_vec());
    let request = SetAttribute {
        id: FIELD,
        profile_id: H,
        section_code: "appearance",
        attribute_code: "contact",
        position: 0,
        value: &value,
    };
    set_attribute(&f.vault, &request, now).unwrap();
}

fn targets(f: &Fixture) -> Vec<Uuid> {
    f.read(|db| {
        db.prepare(
            "SELECT target_id FROM wiki_attribute_refs WHERE attribute_id=?1 ORDER BY position",
        )?
        .query_map([FIELD.as_bytes()], |row| row.get(0).map(Uuid::from_bytes))?
        .collect()
    })
}

impl Machines {
    /// Lấy Hạnh, giữ mọi hồ sơ khác đang phải chọn.
    fn take_only(&self, path: &Path) {
        let choices = self
            .pending(path)
            .into_iter()
            .map(|(id, _)| (id, if id == H { TakeIncoming } else { KeepLocal }))
            .collect::<Vec<_>>();
        assert!(choices.contains(&(H, TakeIncoming)));
        let report = self.import(path, &choices).unwrap();
        assert_eq!(report["unresolved_items"], json!([]));
    }

    fn refuses_undo(&self, merge: Uuid) {
        let (before, expected) = (wiki(&self.here), targets(&self.here));
        let error = undo_merge(&self.here.vault, merge, 20).unwrap_err();
        assert_eq!(error.code, "conflict.state");
        assert_eq!(before, wiki(&self.here));
        assert_eq!(expected, targets(&self.here));
    }
}

// P-M12 Bất biến 2, ca 14: giá trị đã thay thì hoàn tác không được đổi nó.
#[test]
fn undo_refuses_after_taking_a_changed_reference() {
    let m = four_profiles();
    let merge = merge_profiles(&m.here.vault, OpId::new(), Y, S, 9).unwrap();
    assert_eq!(targets(&m.here), [S]);
    // Đích đầu trùng đích và vị trí của lượt gộp ở máy.
    point(&m.there, &[S, T], 10);
    m.take_only(&m.package());
    assert_eq!(targets(&m.here), [S, T]);
    m.refuses_undo(merge);
}

// Ca kề: gói bỏ trường rồi gói khác đưa về đúng đích và vị trí cũ.
#[test]
fn undo_refuses_after_a_reference_left_and_returned() {
    for drop_field in [false, true] {
        let m = four_profiles();
        let merge = merge_profiles(&m.here.vault, OpId::new(), Y, S, 9).unwrap();
        point(&m.there, &[S], 10);
        let with_ref = m.package();
        if drop_field {
            m.there.write(|tx| {
                tx.execute("DELETE FROM wiki_attribute_refs", [])?;
                tx.execute("DELETE FROM wiki_attributes", [])?;
                Ok(())
            });
        } else {
            point(&m.there, &[], 11);
        }
        m.take_only(&m.package());
        assert!(targets(&m.here).is_empty());
        m.take_only(&with_ref);
        assert_eq!(targets(&m.here), [S]);
        m.refuses_undo(merge);
    }
}

// Ca kề: gói chỉ đổi phần khác của Hạnh thì hoàn tác vẫn trả đích cũ.
#[test]
fn undo_still_works_when_the_reference_is_unchanged() {
    let m = four_profiles();
    let merge = merge_profiles(&m.here.vault, OpId::new(), Y, S, 9).unwrap();
    point(&m.there, &[S], 10);
    summary(&m.there, H, "Bản trong gói", 11);
    m.take_only(&m.package());
    undo_merge(&m.here.vault, merge, 20).unwrap();
    assert_eq!(targets(&m.here), [Y]);
}

// Ca kề: hai máy cùng một lượt gộp. Dấu «đã thay» là của từng máy, không làm hai nhật ký
// thành khác nhau.
#[test]
fn takes_a_changed_reference_when_both_sides_share_the_merge() {
    for edited_there in [true, false] {
        let mut m = four_profiles();
        let merge = merge_profiles(&m.there.vault, OpId::new(), Y, S, 9).unwrap();
        m.here = Fixture::restore(&m.package(), &WikiCodec).unwrap();
        for scope in [
            ScopeTarget::Library(LibraryId(m.here.library())),
            ScopeTarget::Story(StoryId(m.story)),
        ] {
            set_wiki_level(&m.here.vault, scope, ModuleLevel::Basic);
        }
        let edited = if edited_there { &m.there } else { &m.here };
        point(edited, &[S, T], 10);
        let path = m.package();
        m.take_only(&path);
        assert_eq!(
            targets(&m.here),
            if edited_there { vec![S, T] } else { vec![S] }
        );
        assert_eq!(m.pending(&path), []);
        m.refuses_undo(merge);
    }
}

/// Việc của trường liên hệ: loại, trạng thái, đã có mốc đóng.
fn field_reviews(f: &Fixture) -> Vec<(String, String, bool)> {
    f.read(|db| {
        db.prepare(
            "SELECT item_kind, state, resolved_utc_ms IS NOT NULL FROM review_queue
             WHERE payload->>'$.attribute_id'=?1 ORDER BY 1",
        )?
        .query_map([FIELD.to_string()], |row| {
            Ok((row.get(0)?, row.get(1)?, row.get(2)?))
        })?
        .collect()
    })
}

fn settle(f: &Fixture) {
    sql(
        f,
        "UPDATE review_queue SET state='dismissed', resolved_utc_ms=12
         WHERE payload->>'$.attribute_id'=?1",
        [FIELD.to_string()],
    );
}

/// Hai máy có trường trỏ một hồ sơ không còn dùng được: đã dọn, hoặc ở ngoài gói.
fn broken_reference(purged: bool) -> Machines {
    if purged {
        let m = four_profiles();
        for f in [&m.here, &m.there] {
            archive_profile(&f.vault, &operation(Y, 9)).unwrap();
            purge_profile(&f.vault, &operation(Y, 10)).unwrap();
        }
        return m;
    }
    let there = Fixture::new();
    let (story, other) = (there.story(), there.story());
    there.write(|tx| {
        profile(tx, story, H, "Hạnh")?;
        profile(tx, other, Y, "Lão Lục")?;
        ref_field(tx, story, Y)
    });
    let here = Fixture::restore(&there.capture(story, &WikiCodec), &WikiCodec).unwrap();
    Machines { here, there, story }
}

fn drop_refs(f: &Fixture) {
    sql(
        f,
        "DELETE FROM wiki_attribute_refs WHERE attribute_id=?1",
        [FIELD.as_bytes()],
    );
}

// Ca 6 và P-M12 Bất biến 5: tham chiếu hỏng quay về thì việc của nó mở lại, vẫn một việc.
#[test]
fn reopens_the_review_when_a_broken_reference_returns() {
    for purged in [true, false] {
        for settled in [false, true] {
            let kind = if purged {
                "wiki_ref_purged"
            } else {
                "wiki_ref_outside_package"
            };
            let row = |state: &str| (kind.to_owned(), state.to_owned(), state != "open");
            let m = broken_reference(purged);
            assert_eq!(field_reviews(&m.here), [row("open")]);
            if settled {
                settle(&m.here);
            }
            let older = m.package();
            drop_refs(&m.there);
            m.take_only(&m.package());
            let state = if settled { "dismissed" } else { "done" };
            assert_eq!(field_reviews(&m.here), [row(state)]);
            m.take_only(&older);
            assert_eq!(targets(&m.here), [Y]);
            assert_eq!(field_reviews(&m.here), [row("open")]);
        }
    }
}

// Ca kề: tham chiếu vẫn ở đó suốt lượt Lấy thì việc tác giả đã xử lý không mở lại.
#[test]
fn keeps_a_settled_review_when_the_reference_stays() {
    for purged in [true, false] {
        let m = broken_reference(purged);
        settle(&m.here);
        let before = field_reviews(&m.here);
        summary(&m.there, H, "Bản trong gói", 11);
        m.take_only(&m.package());
        assert_eq!(field_reviews(&m.here), before);
    }
}

// Ca kề: hồ sơ ngoài gói đã vào kho thật thì tham chiếu quay về không còn hỏng.
#[test]
fn a_returning_reference_to_a_present_profile_opens_nothing() {
    let m = broken_reference(false);
    let older = m.package();
    let other: Uuid = m.there.read(|db| {
        db.query_row(
            "SELECT owner_scope_id FROM objects WHERE object_id=?1",
            [Y.as_bytes()],
            |row| row.get(0).map(Uuid::from_bytes),
        )
    });
    let path = m.there.capture(other, &WikiCodec);
    choose(&m.here, &path, &[], Uuid::new_v4()).unwrap();
    let closed = [(
        "wiki_ref_outside_package".to_owned(),
        "done".to_owned(),
        true,
    )];
    assert_eq!(field_reviews(&m.here), closed);
    drop_refs(&m.there);
    m.take_only(&m.package());
    m.take_only(&older);
    assert_eq!(targets(&m.here), [Y]);
    assert_eq!(field_reviews(&m.here), closed);
}
