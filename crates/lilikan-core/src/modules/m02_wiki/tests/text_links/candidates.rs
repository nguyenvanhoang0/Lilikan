//! Nghiệm thu P-K05 trên Chương thật của N2, lưu qua lệnh lưu N3.

use super::*;
use crate::{
    common::id::{ChapterId, StoryId},
    foundation::n2_library::{
        LibChapterCreateReq, LibReviewResolveReq, lib_chapter_create, lib_review_resolve,
    },
    modules::m02_wiki::{
        candidates::{
            CandidateItem, Candidates, ChapterReviewState, DecideCandidates, DecidedCandidates,
            Doubt, ProfileCandidates, RestoreBefore, decide_candidates, find_candidates,
            next_review,
        },
        lifecycle::merge_profiles_with_hooks,
        profile::restore_profile,
    },
};

mod places;
mod postponing;
mod turns;

const LAN: &str = "Dũng gọi Lan. Rồi Lan đi, bỏ Lan với ông hàng xóm bên lan can. Dũng nhìn Lan.";

/// Đổi bản văn đang mở của `case` sang bản văn chính của một Chương mới.
fn open_chapter(case: &mut Case, paragraphs: &[&str]) -> ChapterId {
    let context_id = case.text.target.context_id;
    let created = lib_chapter_create(
        &case.vault,
        LibChapterCreateReq {
            op_id: OpId::new(),
            story_id: StoryId(case.story),
            context_id: Some(context_id),
            volume_id: None,
        },
        3,
    )
    .unwrap();
    let target = DocTarget {
        doc_id: created.doc_id,
        context_id,
    };
    // Một khung chỉ giữ quyền sửa một bản văn.
    case.editor.release_edit_rights(case.text.token).unwrap();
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
    case.save(paragraphs);
    created.chapter_id
}

fn chapter_case(paragraphs: &[&str]) -> (Case, ChapterId) {
    let mut case = Case::new();
    let chapter = open_chapter(&mut case, paragraphs);
    (case, chapter)
}

fn find(case: &Case) -> Candidates {
    find_candidates(&case.vault, case.text.target, case.text.rev).unwrap()
}

fn turn(case: &Case, items: Vec<CandidateItem>) -> DecideCandidates {
    DecideCandidates {
        op_id: OpId::new(),
        target: case.text.target,
        expected_rev: case.text.rev,
        items,
        restore: None,
    }
}

fn send(case: &Case, req: &DecideCandidates) -> Result<DecidedCandidates, AppError> {
    decide_candidates(&case.vault, req, 30, &[])
}

fn run(case: &Case, items: Vec<CandidateItem>) -> DecidedCandidates {
    send(case, &turn(case, items)).unwrap()
}

fn is(place: TextSpan, profile_id: Uuid) -> CandidateItem {
    CandidateItem::Confirm {
        place: LinkPlace::New(place),
        profile_id,
    }
}

fn not(place: TextSpan) -> CandidateItem {
    CandidateItem::Reject {
        place: LinkPlace::New(place),
    }
}

fn later(profile_id: Uuid) -> CandidateItem {
    CandidateItem::Later { profile_id }
}

/// Hồ sơ và số chỗ của từng phần.
fn counts(list: &[ProfileCandidates]) -> Vec<(&str, usize)> {
    list.iter()
        .map(|profile| (profile.title.as_str(), profile.places.len()))
        .collect()
}

/// Việc của hồ sơ: ID hồ sơ và trạng thái, theo thứ tự ghi.
fn items(case: &Case) -> Vec<(String, String)> {
    case.dir
        .workspace()
        .prepare(
            "SELECT json_extract(payload, '$.profile_id'), state FROM review_queue
             WHERE item_kind = 'wiki_candidate' AND target_kind = 'chapter' ORDER BY rowid",
        )
        .unwrap()
        .query_map([], |row| Ok((row.get(0)?, row.get(1)?)))
        .unwrap()
        .collect::<Result<_, _>>()
        .unwrap()
}

fn item(profile: Uuid, state: &str) -> (String, String) {
    (profile.to_string(), state.into())
}

/// Tác giả bỏ qua việc đang mở của hồ sơ qua lệnh của N2.
fn dismiss(case: &Case) {
    let id: [u8; 16] = case
        .dir
        .workspace()
        .query_row(
            "SELECT item_id FROM review_queue WHERE item_kind = 'wiki_candidate' AND state = 'open'",
            [],
            |row| row.get(0),
        )
        .unwrap();
    lib_review_resolve(
        &case.vault,
        LibReviewResolveReq {
            op_id: OpId::new(),
            item_id: Uuid::from_bytes(id),
            expected_state: "open".into(),
            state: "dismissed".into(),
        },
        31,
        &[],
        &[],
    )
    .unwrap();
}
