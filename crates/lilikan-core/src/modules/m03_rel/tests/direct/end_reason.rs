//! P-G83 · Lý do kết thúc đi theo khoảng qua mọi lượt ghi, và chỉ cây gia đình đọc nó.
use super::*;
use crate::modules::m03_rel::commands::{RelBound, RelSpan};

const SPOUSE: &str = "vợ chồng";

fn died(span: Span) -> Span {
    because(span, "death")
}
fn because(span: Span, reason: &str) -> Span {
    Span {
        end_reason: Some(reason.into()),
        ..span
    }
}

impl Fixture {
    fn spans_of(&self, id: Uuid) -> Vec<Span> {
        let r = get_relation(&self.vault, self.context, id).unwrap();
        r.spans
    }
    fn write_spans(&self, id: Uuid, spans: &[Span], seen: &[Span]) -> Result<(), AppError> {
        replace_spans_seen(&self.vault, None, self.context, id, spans, Some(seen))
    }
    fn between(&self, start: Bound, end: Bound) -> Span {
        Span {
            period: Period::Between { start, end },
            ..self.span(1, 1)
        }
    }
}

// Nghiệm thu P-G83: 4, 5. Qua đời vẫn là kết thúc: người còn lại lấy người khác không bị nhắc.
#[test]
fn a_marriage_ended_by_death_leaves_room() {
    let f = ready();
    let before = Span {
        period: Period::BeforeStory,
        ..f.span(1, 1)
    };
    for old in [f.range(1, 20), before] {
        let first = f
            .add(&f.edge(SPOUSE, 0, 1, vec![died(old.clone())]))
            .unwrap();
        let second = f.add(&f.edge(SPOUSE, 0, 2, vec![f.since(30)])).unwrap();
        for id in [first, second] {
            let found = overlapping_relations(&f.vault, &f.wiki, &f.line(), f.context, id);
            assert_eq!(found.unwrap(), [] as [Uuid; 0]);
        }
        for id in [first, second] {
            set_archived(&f.vault, f.context, id, OpId::new(), true, 4).unwrap();
        }
    }
}

// Nghiệm thu P-G83: 10
#[test]
fn a_reason_needs_an_ended_span_and_a_known_code() {
    let f = ready();
    let chapter = |n: usize| Bound::Chapter(f.chapters[n - 1]);
    let refused = [
        died(f.since(3)),
        died(f.between(Bound::Unknown, Bound::Ongoing)),
        because(f.range(1, 2), "divorce"),
        because(f.range(1, 2), ""),
    ];
    for span in refused {
        f.invalid(&f.edge(SPOUSE, 0, 1, vec![span.clone()]));
    }
    let accepted = vec![
        died(f.between(chapter(5), Bound::Unknown)),
        died(f.range(1, 2)),
        died(Span {
            period: Period::BeforeStory,
            ..f.span(1, 1)
        }),
    ];
    let id = f.add(&f.edge(SPOUSE, 0, 1, accepted.clone())).unwrap();
    assert_eq!(f.spans_of(id), accepted);
}

// Nghiệm thu P-G83: 11. Đổi lý do rồi Hoàn tác bằng chính lệnh đặt khoảng; `seen` phân biệt lý do.
#[test]
fn changing_the_reason_is_a_real_edit() {
    let f = ready();
    let plain = f.range(1, 20);
    let id = f.add(&f.edge(SPOUSE, 0, 1, vec![plain.clone()])).unwrap();
    let (old, new) = (vec![plain.clone()], vec![died(plain)]);
    f.write_spans(id, &new, &old).unwrap();
    assert_eq!(f.spans_of(id), new);
    // Gửi lại cùng lượt thì thành công; màn còn thấy giá trị cũ thì không ghi đè.
    f.write_spans(id, &new, &old).unwrap();
    let other = [f.range(1, 30)];
    let stale = f.write_spans(id, &other, &old).unwrap_err();
    assert_eq!(stale.code, "conflict.stale");
    f.write_spans(id, &old, &new).unwrap();
    assert_eq!(f.spans_of(id), old);
}

// Nghiệm thu P-G83: 11, vế gỡ rồi lấy lại.
#[test]
fn removing_and_restoring_keeps_the_reason() {
    let f = ready();
    let spans = vec![died(f.range(1, 20))];
    let id = f.add(&f.edge(SPOUSE, 0, 1, spans.clone())).unwrap();
    set_archived(&f.vault, f.context, id, OpId::new(), true, 4).unwrap();
    set_archived(&f.vault, f.context, id, OpId::new(), false, 5).unwrap();
    assert_eq!(f.spans_of(id), spans);
}

// Nghiệm thu P-G83: 11, vế gộp. Hai quan hệ cùng khoảng mà khác lý do thì không coi là trùng.
#[test]
fn merging_profiles_compares_the_reason() {
    for (reasons, duplicates) in [([true, false], 0), ([true, true], 1), ([false, false], 1)] {
        let f = ready();
        let ids: Vec<_> = reasons
            .into_iter()
            .zip([1, 2])
            .map(|(dead, who)| {
                let span = f.range(1, 20);
                let span = if dead { died(span) } else { span };
                f.add(&f.edge(SPOUSE, 0, who, vec![span])).unwrap()
            })
            .collect();
        let op = crate::contracts::profile_merge::ProfileMerge {
            op_id: OpId::new(),
            scope_id: f.scope,
            source: f.wiki.0[2],
            destination: f.wiki.0[1],
            now: 7,
        };
        let part = f
            .vault
            .write(DbFile::Workspace, |tx| {
                crate::contracts::profile_merge::ProfileMergeHook::merge(
                    &RelationMerge(&f.wiki),
                    tx,
                    &op,
                )
            })
            .unwrap();
        assert_eq!(part.duplicates.len(), duplicates);
        for (id, dead) in ids.into_iter().zip(reasons) {
            assert_eq!(f.spans_of(id)[0].end_reason.is_some(), dead);
        }
    }
}

// Nghiệm thu P-G83: 11. Nhật ký gộp và nhật ký chuyển người giữ: vắng khi trống, đọc lại đúng.
#[test]
fn logs_leave_the_reason_out_when_empty() {
    let f = ready();
    let plain = f.range(1, 2);
    let stored = serde_json::to_value(&plain).unwrap();
    assert!(stored.get("end_reason").is_none());
    assert_eq!(serde_json::from_value::<Span>(stored).unwrap(), plain);
    let dead = died(plain.clone());
    let stored = serde_json::to_value(&dead).unwrap();
    assert_eq!(stored["end_reason"], "death");
    assert_eq!(serde_json::from_value::<Span>(stored).unwrap(), dead);

    // Cùng dạng ở lệnh: màn cũ không gửi trường này vẫn đọc được.
    let wire = serde_json::to_value(RelSpan::from(plain.clone())).unwrap();
    assert!(wire.get("end_reason").is_none());
    let back: RelSpan = serde_json::from_value(wire).unwrap();
    assert_eq!(back, RelSpan::from(plain));
    assert_eq!(back.end_reason, None);
    assert!(matches!(back.end, RelBound::Chapter { .. }));
    let wire = serde_json::to_value(RelSpan::from(dead)).unwrap();
    assert_eq!(wire["end_reason"], "death");
}

// Nghiệm thu P-G83: 9, ca kề. Lượt chuyển người giữ cắt biên cuối nên lý do cũ hết nghĩa.
#[test]
fn a_transfer_cut_drops_the_old_reason() {
    use super::transfer::{HANH, SAU};
    let f = ready();
    let old = f.holds(HANH, vec![died(f.range(1, 20))]);
    f.give(SAU, 9).unwrap();
    assert_eq!(f.spans_of(old)[0].period, f.range(1, 8).period);
    assert_eq!(f.spans_of(old)[0].end_reason, None);
}

// Nghiệm thu P-G83: mã của bản app mới hơn do gói mang tới vẫn sửa được quan hệ.
#[test]
fn an_unknown_stored_reason_survives_edits() {
    let f = ready();
    let id = f.add(&f.edge(SPOUSE, 0, 1, vec![f.range(1, 5)])).unwrap();
    f.vault
        .write(DbFile::Workspace, |tx| {
            tx.execute("UPDATE rel_spans SET end_reason='exile'", [])?;
            Ok(())
        })
        .unwrap();
    let seen = f.spans_of(id);
    assert_eq!(seen[0].end_reason.as_deref(), Some("exile"));
    let mut next = seen.clone();
    next.push(f.range(10, 12));
    f.write_spans(id, &next, &seen).unwrap();
    assert_eq!(f.spans_of(id), next);
    let wrong = [because(f.range(1, 5), "divorce")];
    assert_eq!(
        f.write_spans(id, &wrong, &next).unwrap_err().code,
        "input.invalid"
    );
}
