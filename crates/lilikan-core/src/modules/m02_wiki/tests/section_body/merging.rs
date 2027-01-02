//! Nghiệm thu P-K09: gộp mang đủ bài của mục, hoàn tác trả đúng chỗ.

use std::{collections::BTreeSet, num::NonZeroUsize};

use rusqlite::params;

use super::*;
use crate::{
    common::breakpoint::{is_breakpoint, with_breakpoints},
    modules::m02_wiki::lifecycle::{
        AFTER_MOVING_REFS, HiddenBodies, HiddenSection, merge_previewed, merge_profiles,
        merge_profiles_with_hooks, preview_merge, undo_merge,
    },
};

/// Mã, tên, mục cha, cờ ẩn và chữ của bài.
type Row = (String, String, Option<String>, bool, Option<String>);

struct Case {
    directory: TestDirectory,
    vault: Vault,
    editor: Editor,
    /// «Sáu lái đò».
    from: Uuid,
    /// «Ông Sáu».
    to: Uuid,
}

impl Case {
    fn new() -> Self {
        let (directory, vault) = vault();
        let from = add_titled(&vault, STORY, "Sáu lái đò");
        let to = add_titled(&vault, STORY, "Ông Sáu");
        Self {
            editor: Editor::new(vault.clone()),
            directory,
            vault,
            from,
            to,
        }
    }

    fn empty(&self, profile: Uuid, code: &str) -> DocId {
        if !sections(&self.vault, profile)
            .iter()
            .any(|s| s.code == code)
        {
            add_catalog_section(&self.vault, profile, code, 99).unwrap();
        }
        body(&self.vault, profile, code)
    }

    fn write(&self, profile: Uuid, code: &str, text: &str) -> DocId {
        let doc = self.empty(profile, code);
        write_text(&self.editor, target(&self.vault, doc), text).unwrap();
        doc
    }

    fn child(&self, profile: Uuid, parent: &str, name: &str) -> String {
        create_subsection(&self.vault, profile, parent, name, 0).unwrap()
    }

    fn hide(&self, profile: Uuid, code: &str) {
        set_subsection_hidden(&self.vault, profile, code, true).unwrap();
    }

    fn text(&self, doc: DocId) -> String {
        open(&self.editor, target(&self.vault, doc)).unwrap().1
    }

    fn rows(&self, profile: Uuid) -> Vec<Row> {
        sections(&self.vault, profile)
            .into_iter()
            .map(|s| {
                let text = s.body_doc_id.map(|doc| self.text(doc));
                (s.code, s.name.unwrap(), s.parent_code, s.hidden, text)
            })
            .collect()
    }

    /// Gộp theo dấu xem trước. Ở mọi ca, số bài đã xem trước phải bằng số bài thật chuyển, và số
    /// bài khuất phải bằng số bài tác giả hết thấy.
    fn merge(&self) -> Uuid {
        let docs = |profile, hidden| -> BTreeSet<Uuid> {
            list_sections(&self.vault, profile, hidden)
                .unwrap()
                .into_iter()
                .filter_map(|section| Some(section.body_doc_id?.0))
                .collect()
        };
        let (all, visible) = (docs(self.from, true), docs(self.from, false));
        let seen = preview_merge(&self.vault, self.from, self.to, &[]).unwrap();
        assert_eq!(seen.block, None);
        let done = merge_previewed(
            &self.vault,
            OpId::new(),
            self.from,
            self.to,
            &seen.stamp,
            &[],
            5,
            &[],
        )
        .unwrap();
        assert_eq!(done.totals, seen.totals);
        let moved: BTreeSet<_> = &all - &docs(self.from, true);
        assert_eq!(done.totals.counts.bodies as usize, moved.len());
        let lost = &(&moved & &visible) - &docs(self.to, false);
        assert_eq!(done.totals.counts.bodies_into_hidden as usize, lost.len());
        let named: u32 = done.hidden_bodies.iter().map(|item| item.count).sum();
        assert_eq!(named as usize, lost.len());
        assert_eq!(done.hidden_bodies, seen.hidden_bodies);
        done.merge_id
    }

    fn state(&self) -> [Vec<ProfileSection>; 2] {
        [self.from, self.to].map(|profile| ranked(&self.vault, profile))
    }

    /// Mục duy nhất ở đích mà trước khi gộp chưa có.
    fn added(&self, before: &[ProfileSection]) -> ProfileSection {
        let old: BTreeSet<_> = before.iter().map(|s| &s.code).collect();
        let mut added: Vec<_> = sections(&self.vault, self.to)
            .into_iter()
            .filter(|s| !old.contains(&s.code))
            .collect();
        assert_eq!(added.len(), 1);
        added.remove(0)
    }

    fn lifecycle(&self, doc: DocId) -> String {
        self.vault.read_object(doc.0).unwrap().unwrap().lifecycle
    }
}

/// Các mục kèm ID Doc. Số vị trí được đổi thành thứ tự giữa các mục cùng cha, vì chèn mục
/// dồn lại số mà không đổi thứ tự.
fn ranked(vault: &Vault, profile: Uuid) -> Vec<ProfileSection> {
    let mut rows = sections(vault, profile);
    rows.sort_by_key(|s| (s.parent_code.clone(), s.position, s.code.clone()));
    let mut next = 0;
    for i in 0..rows.len() {
        next = match i.checked_sub(1).map(|last| &rows[last]) {
            Some(last) if last.parent_code == rows[i].parent_code => next + 1,
            _ => 0,
        };
        rows[i].position = next;
    }
    rows
}

#[test]
fn merging_keeps_every_body_and_undo_restores_both_profiles() {
    // Ca 1 và 2. Danh mục không có mục «Ngoại hình», dùng `status` thay.
    let case = Case::new();
    case.write(case.from, "overview", "Chèo đò");
    case.write(case.from, "status", "Gầy, da sạm");
    case.write(case.to, "overview", "Ông già ven sông");
    let before = case.state();
    let docs = doc_count(&case.directory);

    let merge = case.merge();
    let rows = case.rows(case.to);
    let text = |text: &str| Some(text.to_owned());
    let find = |code: &str| rows.iter().find(|row| row.0 == code).unwrap();
    assert_eq!(rows.len(), 3);
    assert_eq!(find("overview").4, text("Ông già ven sông"));
    assert_eq!(find("status").2, None);
    assert_eq!(find("status").4, text("Gầy, da sạm"));
    let own = rows.iter().find(|row| row.2.is_some()).unwrap();
    assert_eq!(own.1, "Từ hồ sơ Sáu lái đò");
    assert_eq!(own.2.as_deref(), Some("overview"));
    assert_eq!((own.3, own.4.clone()), (false, text("Chèo đò")));
    assert!(
        sections(&case.vault, case.from)
            .iter()
            .all(|s| s.body_doc_id.is_none())
    );
    assert_eq!(doc_count(&case.directory), docs);

    undo_merge(&case.vault, merge, 6).unwrap();
    assert_eq!(case.state(), before);
}

#[test]
fn a_subsection_only_in_the_source_keeps_its_code() {
    // Bất biến 6: thiếu mục lớn thì thêm trước, trùng tên thì thêm số.
    let case = Case::new();
    let lone = case.empty(case.from, "personality");
    let nested = case.child(case.from, "personality", "Nỗi sợ");
    case.write(case.from, &nested, "Sợ nước lớn");
    let twin = case.child(case.from, "overview", "Bí mật");
    case.write(case.from, &twin, "Giữ thư");
    case.child(case.to, "overview", "Bí mật");
    let before = case.state();

    let merge = case.merge();
    let nested = section(&case.vault, case.to, &nested);
    assert_eq!(nested.parent_code.as_deref(), Some("personality"));
    assert_eq!(nested.name.as_deref(), Some("Nỗi sợ"));
    assert!(nested.body_doc_id.is_some());
    // Bài rỗng ở mục lớn không đi theo.
    assert_eq!(
        section(&case.vault, case.to, "personality").body_doc_id,
        None
    );
    assert_eq!(
        section(&case.vault, case.from, "personality").body_doc_id,
        Some(lone)
    );
    let twin = section(&case.vault, case.to, &twin);
    assert_eq!(twin.name.as_deref(), Some("Bí mật (2)"));

    undo_merge(&case.vault, merge, 6).unwrap();
    assert_eq!(case.state(), before);
}

#[test]
fn copies_of_one_profile_get_a_sibling_right_after_the_shared_subsection() {
    // Ca 3: hai bản sao của hồ sơ Dùng chung có cùng mã mục nhỏ.
    let mut case = Case::new();
    let shared = add_titled(&case.vault, LIBRARY, "Sáu lái đò");
    case.child(shared, "overview", "Sau cùng");
    let twin = case.child(shared, "overview", "Bí mật");
    let copies = [OpId::new(), OpId::new()];
    for op in copies {
        copy_profile(&case.vault, op, shared, STORY, 4).unwrap();
    }
    [case.from, case.to] = copies.map(|op| op.0);
    case.write(case.from, &twin, "Giữ thư");
    case.write(case.to, &twin, "Trốn lính");
    let before = case.state();
    let siblings = order(&case.vault, case.to, Some("overview"));

    let merge = case.merge();
    let added = case.added(&before[1]);
    assert_eq!(added.parent_code.as_deref(), Some("overview"));
    assert_eq!(case.text(added.body_doc_id.unwrap()), "Giữ thư");
    let kept = section(&case.vault, case.to, &twin).body_doc_id.unwrap();
    assert_eq!(case.text(kept), "Trốn lính");
    let mut expected = siblings;
    let at = expected.iter().position(|code| *code == twin).unwrap();
    expected.insert(at + 1, added.code);
    assert_eq!(order(&case.vault, case.to, Some("overview")), expected);

    undo_merge(&case.vault, merge, 6).unwrap();
    assert_eq!(case.state(), before);
}

#[test]
fn a_taken_name_gets_a_number() {
    // Ca 4.
    let case = Case::new();
    case.write(case.from, "overview", "Chèo đò");
    case.write(case.to, "overview", "Ông già");
    case.child(case.to, "overview", "Từ hồ sơ Sáu lái đò");
    case.child(case.to, "overview", "từ hồ sơ sáu lái đò (2)");
    let before = case.state();
    case.merge();
    assert_eq!(
        case.added(&before[1]).name.as_deref(),
        Some("Từ hồ sơ Sáu lái đò (3)")
    );
}

#[test]
fn an_empty_body_gives_way_and_comes_back() {
    // Ca 5.
    let case = Case::new();
    let written = case.write(case.from, "overview", "Chèo đò");
    let empty = case.empty(case.to, "overview");
    let source_empty = case.empty(case.from, "status");
    let kept = case.write(case.to, "status", "Gầy");
    for profile in [case.from, case.to] {
        case.empty(profile, "personality");
    }
    // Từng viết rồi xóa trắng thì vẫn là có bài.
    case.write(case.from, "abilities", "Bơi giỏi");
    let erased = case.write(case.to, "abilities", "Lặn sâu");
    write_text(&case.editor, target(&case.vault, erased), " ").unwrap();
    let before = case.state();

    let merge = case.merge();
    let of = |profile, code| section(&case.vault, profile, code).body_doc_id;
    assert_eq!(of(case.to, "overview"), Some(written));
    assert_eq!(of(case.to, "status"), Some(kept));
    assert_eq!(of(case.from, "status"), Some(source_empty));
    assert_eq!(of(case.to, "abilities"), Some(erased));
    assert_eq!(
        case.added(&before[1]).parent_code.as_deref(),
        Some("abilities")
    );
    assert_eq!(case.lifecycle(empty), "active");

    undo_merge(&case.vault, merge, 6).unwrap();
    assert_eq!(case.state(), before);
}

#[test]
fn hidden_text_never_becomes_visible() {
    // Ca 6. `personality` chỉ có ở nguồn, `status` hiện ở đích và chưa có bài.
    let case = Case::new();
    case.write(case.from, "personality", "Mục đích chưa có");
    case.write(case.from, "status", "Đích đang hiện");
    case.hide(case.from, "personality");
    case.hide(case.from, "status");
    add_catalog_section(&case.vault, case.to, "status", 9).unwrap();
    // Mục nhỏ không ẩn nhưng đang khuất vì mục lớn của nguồn ẩn.
    let covered = case.child(case.from, "status", "Vết sẹo");
    case.write(case.from, &covered, "Sẹo ở tay");
    let before = case.state();
    let visible: BTreeSet<_> = shown(&case.vault, case.to).into_iter().collect();

    let merge = case.merge();
    assert_eq!(
        shown(&case.vault, case.to)
            .into_iter()
            .collect::<BTreeSet<_>>(),
        visible
    );
    let new = section(&case.vault, case.to, "personality");
    assert!(new.hidden && new.body_doc_id.is_some());
    assert!(section(&case.vault, case.to, &covered).hidden);
    let status = section(&case.vault, case.to, "status");
    assert_eq!((status.hidden, status.body_doc_id), (false, None));
    let rows = case.rows(case.to);
    let own = rows.iter().find(|r| r.1 == "Từ hồ sơ Sáu lái đò").unwrap();
    assert_eq!(own.2.as_deref(), Some("status"));
    assert_eq!((own.3, own.4.as_deref()), (true, Some("Đích đang hiện")));

    undo_merge(&case.vault, merge, 6).unwrap();
    assert_eq!(case.state(), before);
}

#[test]
fn a_hidden_shared_subsection_stays_hidden_beside_the_visible_one() {
    // Ca 6, trùng ở mục nhỏ.
    let mut case = Case::new();
    let shared = add_titled(&case.vault, LIBRARY, "Sáu lái đò");
    let twin = case.child(shared, "overview", "Bí mật");
    let copies = [OpId::new(), OpId::new()];
    for op in copies {
        copy_profile(&case.vault, op, shared, STORY, 4).unwrap();
    }
    [case.from, case.to] = copies.map(|op| op.0);
    case.write(case.from, &twin, "Giữ thư");
    case.hide(case.from, &twin);
    let before = case.state();
    case.merge();
    let added = case.added(&before[1]);
    assert!(added.hidden && added.body_doc_id.is_some());
    assert_eq!(added.parent_code.as_deref(), Some("overview"));
    let kept = section(&case.vault, case.to, &twin);
    assert_eq!((kept.hidden, kept.body_doc_id), (false, None));
}

#[test]
fn text_written_after_the_merge_survives_undo() {
    // Ca 7.
    let case = Case::new();
    let moved = case.write(case.from, "overview", "Chèo đò");
    let own = case.write(case.to, "overview", "Ông già");
    let before = case.state();
    let merge = case.merge();
    let longer = format!("Chèo đò{}", " chữ".repeat(20));
    write_text(&case.editor, target(&case.vault, moved), &longer).unwrap();
    write_text(&case.editor, target(&case.vault, own), "Ông già đã sửa").unwrap();
    undo_merge(&case.vault, merge, 6).unwrap();
    assert_eq!(case.state(), before);
    assert_eq!(case.text(moved), longer);
    assert_eq!(case.text(own), "Ông già đã sửa");
}

#[test]
fn chained_merges_undo_from_the_latest() {
    // Ca 9.
    let case = Case::new();
    let last = add_titled(&case.vault, STORY, "Sáu già");
    for (profile, text) in [(case.from, "Một"), (case.to, "Hai"), (last, "Ba")] {
        case.write(profile, "overview", text);
    }
    let all = || [case.from, case.to, last].map(|id| ranked(&case.vault, id));
    let start = all();
    let first = case.merge();
    let middle = all();
    let second = merge_profiles(&case.vault, OpId::new(), case.to, last, 6).unwrap();
    let texts: BTreeSet<_> = case
        .rows(last)
        .into_iter()
        .filter_map(|row| row.4)
        .collect();
    assert_eq!(texts, ["Một", "Hai", "Ba"].map(str::to_owned).into());

    assert_eq!(code_of(undo_merge(&case.vault, first, 7)), "conflict.state");
    undo_merge(&case.vault, second, 8).unwrap();
    assert_eq!(all(), middle);
    undo_merge(&case.vault, first, 9).unwrap();
    assert_eq!(all(), start);
}

#[test]
fn a_failure_midway_leaves_both_profiles_untouched() {
    // Ca 10: ngắt khi bài đã chuyển mà chưa có nhật ký.
    let case = Case::new();
    case.write(case.from, "overview", "Chèo đò");
    case.write(case.from, "status", "Gầy");
    case.write(case.to, "overview", "Ông già");
    let before = case.state();
    let run = || merge_profiles(&case.vault, OpId::new(), case.from, case.to, 5);
    let once = NonZeroUsize::new(1).unwrap();
    let (stopped, _) = with_breakpoints(&[(AFTER_MOVING_REFS, once)], run).unwrap();
    assert!(is_breakpoint(&stopped.unwrap_err(), AFTER_MOVING_REFS));
    assert_eq!(case.state(), before);
}

#[test]
fn undo_keeps_added_sections_that_gained_content() {
    // Ca 11: `status` có thêm trường, `personality` có thêm mục nhỏ, `abilities` chỉ đổi cờ.
    let case = Case::new();
    let codes = ["status", "personality", "abilities"];
    let docs = codes.map(|code| case.write(case.from, code, code));
    let before = case.state();
    let merge = case.merge();
    case.vault
        .write(DbFile::Workspace, |tx| {
            tx.execute(
                "INSERT INTO wiki_attributes (attribute_id, profile_id, section_code,
                                              attribute_code, value, position, updated_utc_ms)
                 VALUES (?1, ?2, 'status', 'height', '170', 0, 6)",
                params![Uuid::new_v4().as_bytes(), case.to.as_bytes()],
            )?;
            Ok(())
        })
        .unwrap();
    let child = case.child(case.to, "personality", "Thói quen");
    let fresh = case.write(case.to, &child, "Dậy sớm");
    case.hide(case.to, "abilities");

    undo_merge(&case.vault, merge, 7).unwrap();
    assert_eq!(case.state()[0], before[0]);
    for (code, doc) in codes.iter().zip(docs) {
        assert_eq!(section(&case.vault, case.from, code).body_doc_id, Some(doc));
    }
    let left: BTreeSet<_> = sections(&case.vault, case.to)
        .into_iter()
        .map(|s| (s.code, s.body_doc_id))
        .collect();
    let expected = [
        ("overview".to_owned(), None),
        ("status".to_owned(), None),
        ("personality".to_owned(), None),
        (child, Some(fresh)),
    ];
    assert_eq!(left, expected.into());
}

#[test]
fn a_section_hidden_in_the_destination_stays_hidden_and_is_reported() {
    // Ca 12: `status` chưa có bài, `personality` đã có bài.
    let case = Case::new();
    let sent = case.write(case.from, "status", "Gầy");
    case.write(case.from, "personality", "Ít nói");
    case.write(case.from, "overview", "Chèo đò");
    let kept = case.write(case.to, "personality", "Nóng tính");
    add_catalog_section(&case.vault, case.to, "status", 9).unwrap();
    case.hide(case.to, "status");
    case.hide(case.to, "personality");

    let op = OpId::new();
    let merge =
        |now| merge_profiles_with_hooks(&case.vault, op, case.from, case.to, now, &[]).unwrap();
    let outcome = merge(5);
    let mut reported = outcome.hidden_bodies.iter().collect::<Vec<_>>();
    reported.sort_by_key(|item| &item.sections[0].code);
    let hidden = |code: &str| HiddenBodies {
        sections: vec![HiddenSection {
            code: code.into(),
            name: section(&case.vault, case.to, code).name,
        }],
        count: 1,
    };
    assert_eq!(reported, [&hidden("personality"), &hidden("status")]);
    let counts = &outcome.totals.counts;
    assert_eq!((counts.bodies, counts.bodies_into_hidden), (3, 2));
    assert_eq!(merge(6), outcome);

    let status = section(&case.vault, case.to, "status");
    assert_eq!((status.hidden, status.body_doc_id), (true, Some(sent)));
    let personality = section(&case.vault, case.to, "personality");
    assert_eq!(
        (personality.hidden, personality.body_doc_id),
        (true, Some(kept))
    );
    assert_eq!(shown(&case.vault, case.to), ["overview"]);
}

#[test]
fn every_hidden_level_over_a_body_is_named() {
    // P-K22: mục lớn và mục nhỏ cùng ẩn thì phải nêu cả hai, hiện một mục vẫn chưa thấy bài.
    let mut case = Case::new();
    let shared = add_titled(&case.vault, LIBRARY, "Sáu lái đò");
    let twin = case.child(shared, "overview", "Bí mật");
    let copies = [OpId::new(), OpId::new()];
    for op in copies {
        copy_profile(&case.vault, op, shared, STORY, 4).unwrap();
    }
    [case.from, case.to] = copies.map(|op| op.0);
    case.write(case.from, &twin, "Giữ thư");
    case.hide(case.to, "overview");
    case.hide(case.to, &twin);
    let seen = preview_merge(&case.vault, case.from, case.to, &[]).unwrap();
    let [hidden] = <[_; 1]>::try_from(seen.hidden_bodies).unwrap();
    let codes: Vec<_> = hidden.sections.iter().map(|s| s.code.clone()).collect();
    assert_eq!((codes, hidden.count), (vec!["overview".into(), twin], 1));
    assert_eq!(hidden.sections[1].name.as_deref(), Some("Bí mật"));
    let merge = case.merge();

    // Nhật ký cũ ghi một mục bằng chữ.
    case.directory
        .workspace()
        .execute(
            "UPDATE wiki_merges SET moved_links = json_remove(json_set(moved_links,
               '$.moved_bodies[0].hidden_section', 'overview'), '$.moved_bodies[0].hidden_sections')",
            [],
        )
        .unwrap();
    let again =
        merge_profiles_with_hooks(&case.vault, OpId(merge), case.from, case.to, 6, &[]).unwrap();
    assert_eq!(again.hidden_bodies[0].sections, hidden.sections[..1]);
    undo_merge(&case.vault, merge, 7).unwrap();
}

#[test]
fn the_preview_counts_what_the_hidden_parent_covers() {
    // Ca 12 ở mục nhỏ: chỉ mục lớn đang ẩn mới làm khuất bài có mục riêng.
    for (parent_hidden, twin_hidden, covered) in
        [(true, false, 2), (false, true, 0), (false, false, 0)]
    {
        let mut case = Case::new();
        let shared = add_titled(&case.vault, LIBRARY, "Sáu lái đò");
        let twin = case.child(shared, "overview", "Bí mật");
        let copies = [OpId::new(), OpId::new()];
        for op in copies {
            copy_profile(&case.vault, op, shared, STORY, 4).unwrap();
        }
        [case.from, case.to] = copies.map(|op| op.0);
        case.write(case.from, &twin, "Giữ thư");
        case.write(case.to, &twin, "Trốn lính");
        let only = case.child(case.from, "overview", "Nỗi sợ");
        case.write(case.from, &only, "Sợ nước lớn");
        // Bài chưa có chữ ở lại nguồn nên không được đếm.
        case.empty(case.from, "status");
        if parent_hidden {
            case.hide(case.to, "overview");
        }
        if twin_hidden {
            case.hide(case.to, &twin);
        }
        let seen = preview_merge(&case.vault, case.from, case.to, &[]).unwrap();
        let counts = seen.totals.counts;
        assert_eq!((counts.bodies, counts.bodies_into_hidden), (2, covered));
        case.merge();
    }
}

#[test]
fn a_displaced_empty_body_follows_the_destination_through_the_archive() {
    // Hợp đồng: bài rỗng chỉ còn trong nhật ký vẫn theo hồ sơ, kể cả qua một lượt gộp nữa.
    for chained in [false, true] {
        let case = Case::new();
        case.write(case.from, "overview", "Chèo đò");
        let empty = case.empty(case.to, "overview");
        let before = case.state();
        let first = case.merge();
        let mut root = case.to;
        let mut second = None;
        if chained {
            root = add_titled(&case.vault, STORY, "Sáu già");
            second = Some(merge_profiles(&case.vault, OpId::new(), case.to, root, 6).unwrap());
        }
        archive_profile(&case.vault, &operation(root)).unwrap();
        assert_eq!(case.lifecycle(empty), "archived");
        restore_profile(&case.vault, &operation(root)).unwrap();
        assert_eq!(case.lifecycle(empty), "active");
        for merge in second.into_iter().chain([first]) {
            undo_merge(&case.vault, merge, 10).unwrap();
        }
        assert_eq!(case.state(), before);

        // Đã hoàn tác thì bài rỗng theo mục của chính nó. Gộp lại rồi xóa vĩnh viễn.
        case.merge();
        archive_profile(&case.vault, &operation(case.to)).unwrap();
        purge_profile(&case.vault, &operation(case.to)).unwrap();
        assert_eq!(case.lifecycle(empty), "purged_stub");
    }
}

#[test]
fn two_full_profiles_merge_and_come_back() {
    // Miền hỗ trợ: hai hồ sơ 18 mục, mỗi mục một bài.
    let case = Case::new();
    let codes: Vec<String> = case
        .directory
        .workspace()
        .prepare("SELECT section_code FROM wiki_section_catalog WHERE scope_id = ?1")
        .unwrap()
        .query_map([STORY.as_bytes()], |row| row.get(0))
        .unwrap()
        .collect::<Result<_, _>>()
        .unwrap();
    assert_eq!(codes.len(), 18);
    for profile in [case.from, case.to] {
        for code in &codes {
            case.write(profile, code, code);
        }
    }
    let before = case.state();
    let merge = case.merge();
    let rows = case.rows(case.to);
    assert_eq!(rows.iter().filter(|row| row.4.is_some()).count(), 36);
    undo_merge(&case.vault, merge, 6).unwrap();
    assert_eq!(case.state(), before);
}
