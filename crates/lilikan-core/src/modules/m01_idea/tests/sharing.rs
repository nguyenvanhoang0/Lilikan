//! Nghiệm thu P-F12 ở lõi: dùng chung, sao chép, nguồn của bản sao và ô tìm của Truyện.
use super::m17::draft;
use super::*;
use crate::foundation::n1_vault::archive;

fn get(vault: &Vault, idea: Uuid) -> commands::IdeaGetRes {
    commands::idea_get(vault, commands::IdeaGetReq { idea_id: idea }).unwrap()
}

pub(super) fn share(vault: &Vault, idea: Uuid, story: StoryId) -> Result<(), AppError> {
    let req = commands::IdeaShareReq {
        op_id: OpId::new(),
        idea_id: idea,
        story_id: story.0,
    };
    commands::idea_share(vault, req, NOW).map(|_| ())
}

fn copy(vault: &Vault, op_id: OpId, idea: Uuid, scope_id: Uuid) -> Result<Uuid, AppError> {
    let req = commands::IdeaCopyReq {
        op_id,
        idea_id: idea,
        scope_id,
    };
    commands::idea_copy(vault, req, NOW).map(|res| res.idea_id)
}

fn archive_object(vault: &Vault, id: Uuid) {
    let operation = ArchiveOperation {
        op_id: OpId::new(),
        root_object_id: id,
        reason: None,
        now: NOW,
    };
    vault
        .write(DbFile::Workspace, |tx| {
            archive::archive(tx, &operation, &[])
        })
        .unwrap();
}

fn found(vault: &Vault, scope: Uuid, term: &str) -> Vec<(String, String)> {
    let page = idea_page(vault, serde_json::json!({"scope_id": scope, "text": term}));
    page["items"]
        .as_array()
        .unwrap()
        .iter()
        .map(|item| {
            (
                item["id"].as_str().unwrap().to_owned(),
                item["source"].as_str().unwrap().to_owned(),
            )
        })
        .collect()
}

#[test]
fn sharing_reports_the_stories_and_checks_the_tool_there() {
    // Nghiệm thu P-F12 ca 1, 8: Truyện chưa có Chương; Ý tưởng tắt ở Truyện thì không ghi.
    let (_dir, vault, library, story) = fixture();
    let idea = create(&vault, library, None, BODY);
    set_quick(&vault, ScopeTarget::Story(story), false);
    assert_eq!(share(&vault, idea, story).unwrap_err().code, "module.off");
    assert!(get(&vault, idea).used_in.is_empty());

    set_quick(&vault, ScopeTarget::Story(story), true);
    share(&vault, idea, story).unwrap();
    share(&vault, idea, story).unwrap();
    let used_in = get(&vault, idea).used_in;
    assert_eq!(used_in.len(), 1);
    assert_eq!(used_in[0].id, story.0);
    assert_eq!(list_ideas(&vault, page(story.0)).unwrap()[0].id, idea);
}

#[test]
fn stories_in_the_archive_are_not_reported() {
    // Nghiệm thu P-F12, Hợp đồng: `used_in` bỏ Truyện ở Lưu trữ.
    let (_dir, vault, library, story) = fixture();
    let idea = create(&vault, library, None, BODY);
    share(&vault, idea, story).unwrap();
    archive_object(&vault, story.0);
    assert!(get(&vault, idea).used_in.is_empty());
}

#[test]
fn unsharing_keeps_the_idea_and_its_uses() {
    // Nghiệm thu P-F12 ca 2.
    let (_dir, vault, library, story) = fixture();
    let idea = create(&vault, library, None, BODY);
    let target = vault
        .write(DbFile::Workspace, |tx| draft(tx, story.0))
        .unwrap();
    attach_idea_use(&vault, OpId::new(), idea, target, NOW).unwrap();
    assert_eq!(get(&vault, idea).used_in.len(), 1);
    for _ in 0..2 {
        let req = commands::IdeaUnshareReq {
            op_id: OpId::new(),
            idea_id: idea,
            story_id: story.0,
        };
        commands::idea_unshare(&vault, req).unwrap();
    }
    let saved = get(&vault, idea);
    assert!(saved.used_in.is_empty());
    assert_eq!(saved.use_summary.reference, 1);
    assert!(list_ideas(&vault, page(story.0)).unwrap().is_empty());
}

#[test]
fn a_copy_names_its_source() {
    // Nghiệm thu P-F12 ca 3, 7: tên như danh sách; chỉ trống khi nguồn đã mất.
    let (_dir, vault, library, story) = fixture();
    let untitled = create(&vault, library, None, BODY);
    let titled = create(&vault, library, Some("Chìa khóa"), BODY);
    assert!(get(&vault, untitled).copied_from.is_none());

    let op = OpId::new();
    let copied = copy(&vault, op, untitled, story.0).unwrap();
    assert_eq!(copy(&vault, op, untitled, story.0).unwrap(), copied);
    assert_eq!(list_ideas(&vault, page(story.0)).unwrap().len(), 1);
    let origin = get(&vault, copied).copied_from.unwrap();
    assert_eq!(origin.id, Some(untitled));
    assert_eq!(origin.title, "Ông Bảy giấu chìa khóa dưới chậu mai.");

    let copied = copy(&vault, OpId::new(), titled, story.0).unwrap();
    assert_eq!(get(&vault, copied).copied_from.unwrap().title, "Chìa khóa");
    archive_object(&vault, titled);
    assert_eq!(get(&vault, copied).copied_from.unwrap().title, "Chìa khóa");

    vault
        .write(DbFile::Workspace, |tx| {
            tx.execute(
                "UPDATE objects SET lifecycle = 'purged_stub', archive_op_id = NULL WHERE object_id = ?1",
                [titled.as_bytes()],
            )?;
            Ok(())
        })
        .unwrap();
    assert_eq!(get(&vault, copied).copied_from.unwrap().title, "");
}

#[test]
fn a_story_search_finds_only_the_library_ideas_it_uses() {
    // Nghiệm thu P-F12 ca 8b: tiêu đề, thẻ, chữ trong thân; cả khi Ý tưởng tắt ở Thư viện.
    let (_dir, vault, library, story) = fixture();
    let index = bind(&vault);
    let shared = create(&vault, library, Some("Tiêu đề"), "Chậu mai");
    let other = create(&vault, library, Some("Tiêu đề"), "Chậu mai");
    let own = create(&vault, story.0, Some("Của Truyện"), "Bến đò");
    let tag = create_tag(&vault, OpId::new(), library, "Manh mối").unwrap();
    for idea in [shared, other] {
        link_tag(&vault, OpId::new(), idea, tag.id, true, NOW).unwrap();
    }
    share(&vault, shared, story).unwrap();
    let hit = vec![(shared.to_string(), "shared".to_owned())];
    for enabled in [true, false] {
        set_quick(&vault, ScopeTarget::Library(LibraryId(library)), enabled);
        catch_up(&index);
        for term in ["tieu de", "manh moi", "chau mai"] {
            assert_eq!(
                found(&vault, story.0, term),
                hit,
                "{term}, library={enabled}"
            );
            let matches = search_ideas(&vault, page(story.0), term).unwrap();
            assert_eq!(matches.len(), 1, "{term}, library={enabled}");
        }
        assert_eq!(
            found(&vault, story.0, "ben do"),
            [(own.to_string(), "owned".to_owned())]
        );
    }
    unshare_idea(&vault, shared, story.0).unwrap();
    assert!(found(&vault, story.0, "chau mai").is_empty());
}
