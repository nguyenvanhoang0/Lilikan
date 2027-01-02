//! Nghiệm thu P-G82: bản riêng nhận chỗ nối của hồ sơ Dùng chung, và Hoàn tác lượt đó.

use std::num::NonZeroUsize;

use rusqlite::params;

use super::*;
use crate::{
    common::{
        breakpoint::{is_breakpoint, with_breakpoints},
        id::StoryId,
    },
    contracts::wiki::v1::ProfilesListRequest,
    foundation::n2_library::{LibChapterCreateReq, lib_chapter_create},
    modules::m02_wiki::{
        candidates::{CandidateItem, DecideCandidates, decide_candidates, find_candidates},
        catalog::initialize_scope,
        commands::{
            WikiProfileCopyReq, WikiProfileTakeOverPreviewReq, wiki_profile_copy,
            wiki_profile_take_over_preview,
        },
        copy::{
            AFTER_COPY, CopyOutcome, CopyReport, MovedUses, copy_and_take_over, copy_profile,
            preview_take_over, undo_take_over,
        },
        definition::{NewDefinition, ValueKind, create_definition},
        lifecycle::list_merges,
        list_profiles,
        profile::restore_profile,
        scope::{reference_profile, unreference_profile},
        section::add_catalog_section,
        value::{AttributeValue, WriteAttribute, write_attribute},
    },
};

const SAU: &str = "Ông Sáu";

fn uses(text_links: u32, attribute_refs: u32) -> MovedUses {
    MovedUses {
        text_links,
        attribute_refs,
        skill_nodes: 0,
    }
}

impl Case {
    fn shared(&self, title: &str) -> Uuid {
        self.profile_in(self.library, title)
    }

    fn take_over(&self, shared: Uuid) -> CopyReport {
        self.take_over_as(OpId::new(), shared).unwrap()
    }

    fn take_over_as(&self, op: OpId, shared: Uuid) -> Result<CopyReport, AppError> {
        copy_and_take_over(&self.vault, op, shared, self.story, 20, &[])
    }

    fn plain_copy(&self, shared: Uuid) -> CopyReport {
        copy_profile(&self.vault, OpId::new(), shared, self.story, 20).unwrap()
    }

    fn undo(&self, own: Uuid) -> Result<(), AppError> {
        self.undo_as(OpId::new(), own)
    }

    fn undo_as(&self, op: OpId, own: Uuid) -> Result<(), AppError> {
        undo_take_over(&self.vault, op, OpId(own), 30, &[], &[])
    }

    fn preview(&self, shared: Uuid) -> MovedUses {
        preview_take_over(&self.vault, shared, self.story, &[]).unwrap()
    }

    /// Mọi hàng của câu hỏi, đủ kiểu và giá trị từng ô.
    fn rows(&self, sql: &str) -> Vec<String> {
        let conn = self.dir.workspace();
        let mut query = conn.prepare(sql).unwrap();
        let width = query.column_count();
        query
            .query_map([], |row| {
                (0..width)
                    .map(|n| row.get_ref(n).map(|cell| format!("{cell:?}")))
                    .collect::<rusqlite::Result<Vec<_>>>()
                    .map(|cells| cells.join("|"))
            })
            .unwrap()
            .collect::<Result<_, _>>()
            .unwrap()
    }

    /// Mọi bảng mà lượt này có thể chạm.
    fn everything(&self) -> Vec<Vec<String>> {
        [
            "objects",
            "wiki_profiles",
            "wiki_names",
            "wiki_sections",
            "wiki_attributes",
            "wiki_attribute_refs",
            "wiki_text_links",
            "wiki_suggestion_marks",
            "scope_shared_refs",
            "provenance",
            "archive_ops",
            "core_events",
            "review_queue",
        ]
        .map(|table| self.rows(&format!("SELECT * FROM {table} ORDER BY 1, 2, 3")))
        .into()
    }

    /// Chỗ nối, trừ hồ sơ và tên mà nó trỏ tới.
    fn bindings(&self) -> Vec<String> {
        self.rows(
            "SELECT link_id, context_id, anchor_id, binding_no, confirm_code, created_utc_ms
             FROM wiki_text_links ORDER BY link_id",
        )
    }

    /// Hồ sơ Truyện thấy, và hồ sơ đó có ở Dùng chung không.
    fn listed(&self, story: Uuid) -> Vec<(Uuid, bool)> {
        self.vault
            .read(DbFile::Workspace, |conn| {
                list_profiles(
                    conn,
                    ProfilesListRequest {
                        scope_id: story,
                        types: None,
                        after: None,
                        limit: None,
                    },
                )
            })
            .unwrap()
            .items
            .iter()
            .map(|item| (item.id, self.owner(item.id) == self.library))
            .collect()
    }

    fn owner(&self, id: Uuid) -> Uuid {
        self.dir
            .workspace()
            .query_row(
                "SELECT owner_scope_id FROM objects WHERE object_id = ?1",
                [id.as_bytes()],
                |row| row.get(0).map(Uuid::from_bytes),
            )
            .unwrap()
    }

    /// Chữ của tên mà chỗ nối đang ghi, kèm hồ sơ giữ tên đó.
    fn name_at(&self, link: Uuid) -> Option<(String, Uuid)> {
        let name = self.name_id(link)?;
        let found = self
            .dir
            .workspace()
            .query_row(
                "SELECT name_text, profile_id FROM wiki_names WHERE name_id = ?1",
                [name.as_bytes()],
                |row| Ok((row.get(0)?, Uuid::from_bytes(row.get(1)?))),
            )
            .unwrap();
        Some(found)
    }

    /// Trường «Cha» của `owner` trỏ tới `target`.
    fn father(&self, scope: Uuid, owner: Uuid, target: Uuid) -> Uuid {
        initialize_scope(&self.vault, scope, 1).unwrap();
        let known = self
            .dir
            .workspace()
            .prepare("SELECT 1 FROM wiki_attribute_defs WHERE scope_id=?1 AND attribute_code='cha'")
            .unwrap()
            .exists([scope.as_bytes()])
            .unwrap();
        if !known {
            let field = NewDefinition {
                code: "cha",
                name: "Cha",
                kind: ValueKind::Ref,
                unit: None,
                time_varying: false,
                sort: 0,
            };
            create_definition(&self.vault, scope, &field, &[], 2).unwrap();
        }
        add_catalog_section(&self.vault, owner, "overview", 0).unwrap();
        let id = Uuid::new_v4();
        let request = WriteAttribute {
            id,
            profile_id: owner,
            section_code: "overview",
            attribute_code: "cha",
            position: None,
            exact: false,
            value: Some(&AttributeValue::Ref(vec![target])),
        };
        write_attribute(&self.vault, OpId::new(), &request, 3).unwrap();
        id
    }

    /// Đích của trường «Cha» ở một hồ sơ.
    fn fathers(&self, owner: Uuid) -> Vec<Uuid> {
        self.dir
            .workspace()
            .prepare(
                "SELECT r.target_id FROM wiki_attribute_refs r JOIN wiki_attributes USING (attribute_id)
                 WHERE profile_id = ?1 ORDER BY r.position",
            )
            .unwrap()
            .query_map([owner.as_bytes()], |row| row.get(0).map(Uuid::from_bytes))
            .unwrap()
            .collect::<Result<_, _>>()
            .unwrap()
    }

    /// Mở một Truyện khác có bản văn riêng. Trả Truyện và bản văn cũ để quay lại.
    fn switch_story(&mut self, paragraphs: &[&str]) -> (Uuid, Text) {
        let story = lib_story_create(&self.vault, LibStoryCreateReq { op_id: OpId::new() }, 1)
            .unwrap()
            .story_id;
        set_wiki_level(&self.vault, ScopeTarget::Story(story), ModuleLevel::Basic);
        self.editor.release_edit_rights(self.text.token).unwrap();
        let text = open_text(
            &self.editor,
            context_of(&self.vault, story.0),
            DocKind::Prose,
        );
        let before = (
            std::mem::replace(&mut self.story, story.0),
            std::mem::replace(&mut self.text, text),
        );
        self.save(paragraphs);
        before
    }

    fn links_to(&self, shared: Uuid, body: &str, words: &[(&str, usize)]) -> Vec<Uuid> {
        words
            .iter()
            .flat_map(|(word, count)| (0..*count).map(move |n| nth("p0", body, word, n)))
            .map(|at| self.decide(&at, confirm(shared)).unwrap().link_id.unwrap())
            .collect()
    }

    fn state(&self, id: Uuid) -> String {
        self.dir
            .workspace()
            .query_row(
                "SELECT lifecycle FROM objects WHERE object_id = ?1",
                [id.as_bytes()],
                |row| row.get(0),
            )
            .unwrap()
    }
}

fn refused(case: &Case, result: Result<(), AppError>, before: &[Vec<String>]) {
    assert_eq!(code(result), "conflict.state");
    assert_eq!(case.everything(), before);
}

fn target_of(case: &Case, link: Uuid) -> Option<Uuid> {
    case.dir
        .workspace()
        .query_row(
            "SELECT profile_id FROM wiki_text_links WHERE link_id = ?1",
            [link.as_bytes()],
            |row| row.get::<_, Option<[u8; 16]>>(0),
        )
        .unwrap()
        .map(Uuid::from_bytes)
}

// Ca 1, 2, 3, 8: 42 chỗ sang bản riêng đúng tên, xem trước không ghi gì, Truyện khác không đổi.
#[test]
fn every_place_of_the_story_moves_to_its_own_copy() {
    let body = format!("{}Sáu đò chống sào.", "Ông Sáu ".repeat(41));
    let mut case = Case::with(&[&body]);
    let shared = case.shared(SAU);
    add_alias(&case.vault, OpId::new(), shared, "Sáu đò", 3).unwrap();
    let other_body = "Ông Sáu ghé bến.";
    let (first, text) = case.switch_story(&[other_body]);
    let elsewhere = case.links_to(shared, other_body, &[(SAU, 1)])[0];
    let other = std::mem::replace(&mut case.story, first);
    case.text = text;
    let links = case.links_to(shared, &body, &[(SAU, 41), ("Sáu đò", 1)]);

    let before = case.everything();
    let res = wiki_profile_take_over_preview(
        &case.vault,
        WikiProfileTakeOverPreviewReq {
            profile_id: shared,
            story_id: case.story,
        },
        &[],
    )
    .unwrap();
    assert_eq!((res.text_links, res.attribute_refs), (42, 0));
    assert_eq!(case.everything(), before);

    let of_shared = |case: &Case| {
        ["wiki_profiles", "wiki_names", "wiki_profile_types"].map(|table| {
            let id = shared.simple().to_string().to_uppercase();
            case.rows(&format!(
                "SELECT * FROM {table} WHERE hex(profile_id) = '{id}' ORDER BY 1, 2"
            ))
        })
    };
    let (kept, bindings) = (of_shared(&case), case.bindings());
    let report = case.take_over(shared);
    let own = report.id;
    assert_eq!(report.moved, Some(uses(42, 0)));
    assert_eq!(case.linked(), [(own, 42)]);
    assert_eq!(case.bindings(), bindings);
    assert_eq!(case.name_at(links[0]), Some((SAU.into(), own)));
    assert_eq!(case.name_at(links[41]), Some(("Sáu đò".into(), own)));
    assert_eq!(case.listed(case.story), [(own, false)]);

    assert_eq!(of_shared(&case), kept);
    assert_eq!(target_of(&case, elsewhere), Some(shared));
    assert_eq!(case.name_at(elsewhere), Some((SAU.into(), shared)));
    assert_eq!(case.listed(other), [(shared, true)]);
}

// Ca 4, Bất biến 3: chỗ cần gắn lại, chỗ đã từ chối, lần gắn cũ, Chương và hồ sơ ở Lưu trữ.
#[test]
fn lost_rejected_and_archived_places_keep_their_state() {
    let mut case = Case::with(&[BODY, "Ông Sáu về. Ông Sáu ngủ."]);
    let shared = case.shared(SAU);
    let kept = case.decide(&word(BODY, SAU), confirm(shared)).unwrap();
    let second = "Ông Sáu về. Ông Sáu ngủ.";
    let lost = case
        .decide(&nth("p1", second, SAU, 0), confirm(shared))
        .unwrap();
    case.decide(&nth("p1", second, SAU, 1), LinkDecision::Reject)
        .unwrap();
    // Chữ dời chỗ thì quyết định sau thêm hàng ở lần gắn mới, hàng cũ còn nguyên.
    case.save(&[&format!("Ngớt mưa. {BODY}"), "Về. Ông Sáu ngủ."]);
    case.change(kept.anchor_id, confirm(shared)).unwrap();
    assert_eq!(case.list().lost.len(), 1);
    let rows = case.count("wiki_text_links WHERE profile_id IS NOT NULL") as u32;
    assert_eq!(rows, 3);
    let hanh = case.profile("Hạnh");
    case.father(case.story, hanh, shared);
    case.archive(hanh);
    case.vault
        .write(DbFile::Workspace, |tx| {
            archive(tx, &operation(case.text.target.doc_id.0, 6), &[])
        })
        .unwrap();

    let bindings = case.bindings();
    let report = case.take_over(shared);
    assert_eq!(report.moved, Some(uses(rows, 1)));
    assert_eq!(case.bindings(), bindings);
    let list = case.list();
    assert_eq!(list.lost.len(), 1);
    assert_eq!(list.lost[0].anchor_id, lost.anchor_id);
    assert!(matches!(
        &list.lost[0].decision,
        PlaceDecision::Confirmed(profile) if profile.profile_id == report.id
    ));
    let decisions: Vec<_> = case
        .places()
        .into_iter()
        .map(|(_, profile)| profile)
        .collect();
    assert_eq!(decisions, [Some(report.id), None]);
    assert_eq!(case.fathers(hanh), [report.id]);
    assert_eq!(case.count("wiki_text_links WHERE name_id IS NULL"), 1);
}

// Ca 5, 9: trường của hồ sơ trong Truyện đi cùng, Hoàn tác đưa tất cả về như trước.
#[test]
fn fields_follow_and_undo_brings_everything_back() {
    let case = Case::new();
    let shared = case.shared(SAU);
    let link = case.links_to(shared, BODY, &[(SAU, 1)])[0];
    let hanh = case.profile("Hạnh");
    case.father(case.story, hanh, shared);
    // Trường của chính Ông Sáu trỏ về ông: bản nào thì trỏ về bản đó.
    case.father(case.library, shared, shared);
    let links = "SELECT * FROM wiki_text_links";
    let refs = "SELECT * FROM wiki_attribute_refs r JOIN wiki_attributes a USING (attribute_id)
                JOIN wiki_profiles p USING (profile_id) WHERE p.title = 'Hạnh'";
    let before = (case.rows(links), case.rows(refs), case.listed(case.story));

    assert_eq!(case.preview(shared), uses(1, 1));
    let report = case.take_over(shared);
    let own = report.id;
    assert_eq!(report.moved, Some(uses(1, 1)));
    assert_eq!(case.fathers(hanh), [own]);
    assert_eq!(case.fathers(own), [own]);
    assert_eq!(case.fathers(shared), [shared]);
    assert_eq!(target_of(&case, link), Some(own));

    let op = OpId::new();
    case.undo_as(op, own).unwrap();
    let after = (case.rows(links), case.rows(refs), case.listed(case.story));
    assert_eq!(after, before);
    assert_eq!(case.fathers(own), [own]);
    assert_eq!(case.state(own), "archived");

    // Gửi lại: thành công, không ghi, kể cả khi bản riêng đã được lấy ra hay Wiki đã tắt.
    let done = case.everything();
    case.undo_as(op, own).unwrap();
    assert_eq!(case.everything(), done);
    let other = case.take_over(shared).id;
    let before = case.everything();
    refused(&case, case.undo_as(op, other), &before);
    restore_profile(&case.vault, &operation(own, 31)).unwrap();
    let story = ScopeTarget::Story(StoryId(case.story));
    set_wiki_level(&case.vault, story, ModuleLevel::Off);
    case.undo_as(op, own).unwrap();
    assert_eq!(case.state(own), "active");
}

// Ca 6: chỗ nối ghi dưới ID và tên của hồ sơ đã gộp vào bản chung.
#[test]
fn places_recorded_under_a_merged_profile_move_too() {
    let body = "Ông Sáu, Sáu đò, Sáu Lé.";
    let case = Case::with(&[body]);
    let (shared, old) = (case.shared(SAU), case.shared("Sáu đò"));
    add_alias(&case.vault, OpId::new(), old, "Sáu Lé", 3).unwrap();
    add_alias(&case.vault, OpId::new(), shared, "Sáu đò", 3).unwrap();
    let links = case.links_to(old, body, &[("Sáu đò", 1), ("Sáu Lé", 1)]);
    let hanh = case.profile("Hạnh");
    case.father(case.story, hanh, old);
    merge_profiles(&case.vault, OpId::new(), old, shared, 5).unwrap();
    assert_eq!(target_of(&case, links[0]), Some(old));

    assert_eq!(case.preview(old), uses(2, 1));
    let report = case.take_over(old);
    let own = report.id;
    assert_eq!(report.moved, Some(uses(2, 1)));
    assert_eq!(
        links
            .iter()
            .map(|link| target_of(&case, *link))
            .collect::<Vec<_>>(),
        [Some(own); 2]
    );
    // Bản riêng có «Sáu đò» nhưng không có «Sáu Lé», vì tên đó ở lại hồ sơ đã gộp đi.
    assert_eq!(case.name_at(links[0]), Some(("Sáu đò".into(), own)));
    assert_eq!(case.name_at(links[1]), None);
    let titles: Vec<_> = case
        .listed(case.story)
        .into_iter()
        .map(|(id, _)| id)
        .collect();
    assert!(titles.contains(&own) && titles.len() == 2);

    case.undo(own).unwrap();
    assert_eq!(
        links
            .iter()
            .map(|link| target_of(&case, *link))
            .collect::<Vec<_>>(),
        [Some(shared); 2]
    );
    assert_eq!(case.fathers(hanh), [shared]);
}

// Ca 7, 7b: Truyện chưa dùng bản chung thì chỉ sao chép; Hoàn tác không tự thêm bản chung.
#[test]
fn a_story_that_never_used_the_shared_profile_is_only_given_a_copy() {
    let case = Case::new();
    let shared = case.shared(SAU);
    assert_eq!(case.preview(shared), uses(0, 0));
    let report = case.take_over(shared);
    assert_eq!(report.moved, Some(uses(0, 0)));
    assert_eq!(case.listed(case.story), [(report.id, false)]);

    let linked = case.decide(&word(BODY, SAU), confirm(report.id)).unwrap();
    let before = case.everything();
    refused(&case, case.undo(report.id), &before);
    case.change(linked.anchor_id, LinkDecision::Clear).unwrap();
    case.undo(report.id).unwrap();
    assert_eq!(case.state(report.id), "archived");
    assert!(case.listed(case.story).is_empty());
    assert_eq!(case.count("scope_shared_refs"), 0);
}

// Truyện đang dùng bản chung mà chưa có chỗ nối: Hoàn tác vẫn cho dùng lại.
#[test]
fn undo_shares_the_profile_again_even_without_places() {
    let case = Case::new();
    let shared = case.shared(SAU);
    reference_profile(&case.vault, case.story, shared, 5).unwrap();
    let own = case.take_over(shared).id;
    assert_eq!(case.listed(case.story), [(own, false)]);
    case.undo(own).unwrap();
    assert_eq!(case.listed(case.story), [(shared, true)]);
}

// Ca 7c: trường trỏ hồ sơ Dùng chung theo bản riêng duy nhất đang dùng của Truyện.
#[test]
fn a_copied_field_points_to_the_only_copy_in_the_story() {
    let case = Case::new();
    let (sau, hanh) = (case.shared(SAU), case.shared("Hạnh"));
    case.father(case.library, hanh, sau);
    let omitted = |report: &CopyReport| match &report.outcome {
        CopyOutcome::Created(omissions) => omissions
            .omitted_refs
            .iter()
            .map(|target| (target.id, target.title.clone()))
            .collect::<Vec<_>>(),
        CopyOutcome::Replayed => panic!("expected a fresh copy"),
    };
    // Chưa có bản riêng nào: như nay.
    let none = case.plain_copy(hanh);
    assert_eq!(omitted(&none), [(sau, SAU.into())]);
    reference_profile(&case.vault, case.story, sau, 5).unwrap();
    assert_eq!(case.fathers(case.plain_copy(hanh).id), [sau]);

    let first = case.take_over(sau).id;
    for report in [case.plain_copy(hanh), case.take_over(hanh)] {
        assert_eq!(case.fathers(report.id), [first]);
        assert!(omitted(&report).is_empty());
    }
    let second = case.plain_copy(sau).id;
    let unsure = case.plain_copy(hanh);
    assert_eq!(omitted(&unsure), [(sau, SAU.into())]);
    assert!(case.fathers(unsure.id).is_empty());

    // Bản chung không đi cùng gói (chỉ còn hàng giữ chỗ): bỏ trống như nay, lượt chép vẫn xong.
    let present = |state: &str| {
        let sql = "UPDATE objects SET presence = ?2 WHERE object_id = ?1";
        let conn = case.dir.workspace();
        conn.execute(sql, params![sau.as_bytes(), state]).unwrap();
    };
    present("outside_package");
    assert_eq!(omitted(&case.plain_copy(hanh)), [(sau, SAU.into())]);
    present("present");

    // Bản ở Lưu trữ không tính; hai bản đã gộp làm một thì chỉ còn một.
    case.archive(second);
    assert_eq!(case.fathers(case.plain_copy(hanh).id), [first]);
    let third = case.plain_copy(sau).id;
    merge_profiles(&case.vault, OpId::new(), first, third, 25).unwrap();
    assert_eq!(case.fathers(case.plain_copy(hanh).id), [third]);

    // Bản chung đã gộp đi: bản riêng chép từ ID cũ vẫn là bản riêng của hồ sơ đang giữ.
    let kept = case.shared("Sáu lái đò");
    merge_profiles(&case.vault, OpId::new(), sau, kept, 26).unwrap();
    assert_eq!(case.fathers(case.plain_copy(hanh).id), [third]);
}

// Ca 9a, 9d: không có bản chung để trả về, hoặc lượt đó không nhận chỗ nối.
#[test]
fn undo_needs_a_recorded_take_over_and_a_usable_shared_profile() {
    let case = Case::new();
    let shared = case.shared(SAU);
    case.links_to(shared, BODY, &[(SAU, 1)]);
    let plain = case.plain_copy(shared).id;
    let before = case.everything();
    refused(&case, case.undo(plain), &before);
    refused(&case, case.undo(Uuid::new_v4()), &before);

    let own = case.take_over(shared).id;
    case.archive(shared);
    let before = case.everything();
    refused(&case, case.undo(own), &before);
    purge_profile(&case.vault, &operation(shared, 7)).unwrap();
    let before = case.everything();
    refused(&case, case.undo(own), &before);

    // Sự kiện đã bị cắt sau 90 ngày, hoặc không đi theo gói.
    let shared = case.shared("Bà Tư");
    let own = case.take_over(shared).id;
    let forget = "DELETE FROM core_events WHERE event_kind = 'wiki.profile_taken_over'";
    assert!(case.dir.workspace().execute(forget, []).unwrap() > 0);
    let before = case.everything();
    refused(&case, case.undo(own), &before);
}

// Nghiệm thu P-C50, hàng 7: chỗ của lượt gộp cũ đã sang bản riêng thì lượt đó không báo hoàn tác được. Hoàn tác
// bản riêng trước thì lượt gộp gỡ lại được.
#[test]
fn a_merge_whose_places_were_taken_over_cannot_be_undone() {
    let case = Case::new();
    let (old, shared) = (case.shared("Sáu đò"), case.shared(SAU));
    let hanh = case.profile("Hạnh");
    case.father(case.story, hanh, old);
    let merge = merge_profiles(&case.vault, OpId::new(), old, shared, 5).unwrap();
    let can_undo = || {
        let merges = list_merges(&case.vault, shared).unwrap();
        assert_eq!(merges.len(), 1);
        (merges[0].can_undo, merges[0].blocked_by)
    };
    assert_eq!(can_undo(), (true, None));

    let own = case.take_over(shared).id;
    assert_eq!(case.fathers(hanh), [own]);
    assert_eq!(can_undo(), (false, None));
    let before = case.everything();
    refused(&case, undo_merge(&case.vault, merge, 25), &before);

    case.undo(own).unwrap();
    assert_eq!(can_undo(), (true, None));
    undo_merge(&case.vault, merge, 31).unwrap();
    assert_eq!(case.fathers(hanh), [old]);
}

// Nghiệm thu P-C50, hàng 7b: Truyện chưa dùng hồ sơ Dùng chung (ca 7b của P-G82) thì lượt nối lại không tự từ
// chối hồ sơ ở Lưu trữ; lượt hoàn tác phải tự xét.
#[test]
fn an_unused_shared_profile_in_the_archive_refuses_the_undo() {
    let case = Case::new();
    let shared = case.shared(SAU);
    let report = case.take_over(shared);
    assert_eq!(report.moved, Some(uses(0, 0)));
    case.archive(shared);
    let before = case.everything();
    refused(&case, case.undo(report.id), &before);
}

// Kề ca 9: bản riêng đã vào Lưu trữ hay đã vào một lượt gộp thì không tự tháo ra.
#[test]
fn undo_refuses_a_copy_that_was_archived_or_merged() {
    let case = Case::new();
    let shared = case.shared(SAU);
    case.links_to(shared, BODY, &[(SAU, 1)]);
    let own = case.take_over(shared).id;
    let other = case.profile("Sáu lái đò");
    for (source, kept) in [(own, other), (other, own)] {
        let merge = OpId::new();
        merge_profiles(&case.vault, merge, source, kept, 21).unwrap();
        let before = case.everything();
        refused(&case, case.undo(own), &before);
        undo_merge(&case.vault, merge.0, 22).unwrap();
    }
    case.archive(own);
    let before = case.everything();
    refused(&case, case.undo(own), &before);
}

// Ca 9c: chỗ nối bằng tên chỉ bản riêng có cũng về bản chung, để trống phần tên.
#[test]
fn places_linked_by_a_newer_name_return_without_a_name() {
    let body = "Ông Sáu, Sáu Lé.";
    let case = Case::with(&[body]);
    let shared = case.shared(SAU);
    let first = case.links_to(shared, body, &[(SAU, 1)])[0];
    let own = case.take_over(shared).id;
    add_alias(&case.vault, OpId::new(), own, "Sáu Lé", 21).unwrap();
    let newer = case.links_to(own, body, &[("Sáu Lé", 1)])[0];
    assert_eq!(case.name_at(newer), Some(("Sáu Lé".into(), own)));
    case.undo(own).unwrap();
    assert_eq!(case.name_at(first), Some((SAU.into(), shared)));
    assert_eq!(target_of(&case, newer), Some(shared));
    assert_eq!(case.name_at(newer), None);
    assert_eq!(case.linked(), [(shared, 2)]);
}

// Ca 10: gửi lại không chuyển lần nữa, và không lẫn với lượt sao chép thường.
#[test]
fn resending_the_copy_reports_a_replay() {
    let body = "Ông Sáu, Ông Sáu.";
    let case = Case::with(&[body]);
    let shared = case.shared(SAU);
    case.links_to(shared, body, &[(SAU, 1)]);
    let op = OpId::new();
    let send = |take_over| {
        let req = WikiProfileCopyReq {
            op_id: op,
            profile_id: shared,
            story_id: case.story,
            take_over,
        };
        wiki_profile_copy(&case.vault, req, 20, &[])
    };
    let first = send(Some(true)).unwrap();
    let moved = first.moved.unwrap();
    assert!(!first.replayed);
    assert_eq!((moved.text_links, moved.attribute_refs), (1, 0));
    // Chỗ nối thêm vào bản chung sau đó không bị kéo theo khi gửi lại.
    let later = case
        .decide(&nth("p0", body, SAU, 1), confirm(shared))
        .unwrap();
    let before = case.everything();
    let again = send(Some(true)).unwrap();
    assert!(again.replayed && again.moved.is_none());
    assert_eq!(again.profile_id, first.profile_id);
    for plain in [None, Some(false)] {
        assert_eq!(code(send(plain)), "conflict.state");
    }
    assert_eq!(case.everything(), before);
    assert_eq!(target_of(&case, later.link_id.unwrap()), Some(shared));

    let plain = case.plain_copy(shared);
    assert_eq!(plain.moved, None);
    let mixed = case.take_over_as(OpId(plain.id), shared);
    assert_eq!(code(mixed), "conflict.state");
}

// Ca 11: ngắt sau khi chép, trước khi chuyển.
#[test]
fn an_interrupted_take_over_changes_nothing() {
    let case = Case::new();
    let shared = case.shared(SAU);
    case.links_to(shared, BODY, &[(SAU, 1)]);
    let (before, op) = (case.everything(), OpId::new());
    let (stopped, _) = with_breakpoints(&[(AFTER_COPY, NonZeroUsize::MIN)], || {
        case.take_over_as(op, shared)
    })
    .unwrap();
    let error = stopped.expect_err("must stop after copying");
    assert!(is_breakpoint(&error, AFTER_COPY));
    assert_eq!(case.everything(), before);
    let report = case.take_over_as(op, shared).unwrap();
    assert_eq!(report.moved, Some(uses(1, 0)));
}

// Hợp đồng: chỉ hồ sơ của Thư viện; lỗi như lượt sao chép.
#[test]
fn only_a_usable_library_profile_can_be_taken_over() {
    let mut case = Case::new();
    let hanh = case.profile("Hạnh");
    let shared = case.shared(SAU);
    case.switch_story(&[BODY]);
    let attempt = |case: &Case, id| {
        (
            case.take_over_as(OpId::new(), id).map(drop),
            preview_take_over(&case.vault, id, case.story, &[]).map(drop),
        )
    };
    let before = case.everything();
    let (copy, preview) = attempt(&case, hanh);
    assert_eq!(field(copy), invalid("profile_id"));
    assert_eq!(field(preview), invalid("profile_id"));
    assert_eq!(case.everything(), before);
    let refused = |case: &Case, expected: &str| {
        let (copy, preview) = attempt(case, shared);
        assert_eq!(
            (code(copy).as_str(), code(preview).as_str()),
            (expected, expected)
        );
    };
    let story = ScopeTarget::Story(StoryId(case.story));
    set_wiki_level(&case.vault, story, ModuleLevel::Off);
    refused(&case, "module.off");
    set_wiki_level(&case.vault, story, ModuleLevel::Basic);
    case.archive(shared);
    refused(&case, "conflict.state");
}

// Bất biến 3: gợi ý tác giả đã «Để sau» ở một Chương đi theo bản riêng rồi về lại.
#[test]
fn a_postponed_profile_follows_the_copy_and_returns() {
    let mut case = Case::new();
    let created = lib_chapter_create(
        &case.vault,
        LibChapterCreateReq {
            op_id: OpId::new(),
            story_id: StoryId(case.story),
            context_id: Some(case.text.target.context_id),
            volume_id: None,
        },
        3,
    )
    .unwrap();
    case.editor.release_edit_rights(case.text.token).unwrap();
    let target = DocTarget {
        doc_id: created.doc_id,
        context_id: case.text.target.context_id,
    };
    let token = case.editor.acquire_edit_rights(target, PANE).unwrap();
    let rev = case
        .editor
        .ed_doc_open(EdDocOpenReq {
            continue_writing: false,
            target,
            pane_id: PANE.into(),
            is_main_pane: true,
            workspace_key: None,
        })
        .unwrap()
        .revision_id;
    case.text = Text { target, token, rev };
    case.save(&[BODY]);
    let shared = case.shared(SAU);
    reference_profile(&case.vault, case.story, shared, 5).unwrap();
    let request = DecideCandidates {
        op_id: OpId::new(),
        target,
        expected_rev: case.text.rev,
        items: vec![CandidateItem::Later { profile_id: shared }],
        restore: None,
    };
    decide_candidates(&case.vault, &request, 6, &[]).unwrap();
    let postponed = |case: &Case| {
        let found = find_candidates(&case.vault, target, case.text.rev).unwrap();
        assert!(found.profiles.is_empty());
        let open = "SELECT json_extract(payload, '$.profile_id') FROM review_queue
                    WHERE item_kind = 'wiki_candidate' AND state = 'open'";
        let waiting: Vec<String> = case
            .dir
            .workspace()
            .prepare(open)
            .unwrap()
            .query_map([], |row| row.get(0))
            .unwrap()
            .collect::<Result<_, _>>()
            .unwrap();
        let [later] = <[_; 1]>::try_from(found.later).unwrap();
        assert_eq!(waiting, [later.profile_id.to_string()]);
        later.profile_id
    };
    assert_eq!(postponed(&case), shared);
    let own = case.take_over(shared).id;
    assert_eq!(postponed(&case), own);
    case.undo(own).unwrap();
    assert_eq!(postponed(&case), shared);
}

// Kề Bất biến 1: sau khi nhận chỗ nối, không còn gì giữ bản chung lại với Truyện.
#[test]
fn nothing_ties_the_story_to_the_shared_profile_afterwards() {
    let case = Case::new();
    let shared = case.shared(SAU);
    case.links_to(shared, BODY, &[(SAU, 1)]);
    let refused = unreference_profile(&case.vault, case.story, shared);
    assert_eq!(code(refused), "conflict.state");
    case.take_over(shared);
    assert_eq!(case.count("scope_shared_refs"), 0);
    unreference_profile(&case.vault, case.story, shared).unwrap();
    case.archive(shared);
    purge_profile(&case.vault, &operation(shared, 40)).unwrap();
    assert_eq!(case.linked().len(), 1);
}

// Ca 13: số đo ghi ra `p-g82-timing.txt` ở thư mục tạm.
#[test]
#[ignore]
fn takes_over_5000_places() {
    let (case, _) = linked_chapter(5_000, 20, 60_000);
    let shared = case.shared(SAU);
    // Bộ dựng nối 20 hồ sơ của Truyện; dồn hết về một hồ sơ Dùng chung.
    let moved = case
        .dir
        .workspace()
        .execute(
            "UPDATE wiki_text_links SET profile_id = ?1, name_id =
                 (SELECT name_id FROM wiki_names WHERE profile_id = ?1)",
            [shared.as_bytes()],
        )
        .unwrap() as u32;
    assert_eq!(moved, 5_000);
    reference_profile(&case.vault, case.story, shared, 5).unwrap();
    let started = Instant::now();
    assert_eq!(case.preview(shared), uses(moved, 0));
    let previewed = started.elapsed();
    let started = Instant::now();
    let report = case.take_over(shared);
    let taken = started.elapsed();
    assert_eq!(report.moved, Some(uses(moved, 0)));
    let started = Instant::now();
    case.undo(report.id).unwrap();
    let undone = started.elapsed();
    let text =
        format!("{moved} places: preview {previewed:?}, take over {taken:?}, undo {undone:?}\n");
    std::fs::write(std::env::temp_dir().join("p-g82-timing.txt"), text).unwrap();
}
