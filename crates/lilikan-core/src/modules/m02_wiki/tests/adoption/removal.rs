//! Nghiệm thu P-K50: gỡ một lượt đưa nhầm hồ sơ rồi Hoàn tác.
use super::*;
use crate::modules::m02_wiki::{
    AdoptionRef,
    citations::{CitedIdea, list_citations},
    lifecycle::has_incoming_uses,
    remove_adoption, restore_adoption,
};

type Act = fn(&Vault, &AdoptionRef, i64) -> Result<(), AppError>;

impl Case {
    fn at(&self, scope: Uuid, adoption_id: Uuid) -> AdoptionRef {
        AdoptionRef {
            op_id: OpId::new(),
            context_id: self.context(scope),
            adoption_id,
        }
    }

    fn remove(&self, adoption_id: Uuid) -> Result<(), AppError> {
        remove_adoption(&self.vault, &self.at(self.story, adoption_id), 200)
    }

    fn restore(&self, adoption_id: Uuid) -> Result<(), AppError> {
        restore_adoption(&self.vault, &self.at(self.story, adoption_id), 300)
    }

    /// Danh sách nguồn từ ý ở trang hồ sơ.
    fn sources(&self, profile: Uuid) -> Vec<CitedIdea> {
        self.vault
            .read(DbFile::Workspace, |conn| list_citations(conn, profile))
            .unwrap()
            .ideas
    }

    fn events(&self) -> i64 {
        self.count("SELECT count(*) FROM core_events WHERE event_kind = 'wiki.profile_changed'")
    }
}

// Ca 1, 2: ý và hồ sơ cùng thôi ghi nguồn, mọi chữ còn nguyên. Hoàn tác trả đúng cái cũ, và câu
// trích vẫn đi theo chữ dù ý được sửa trong lúc lượt đang gỡ.
#[test]
fn a_removed_adoption_leaves_both_lists_and_comes_back_whole() {
    let case = Case::new();
    let sau = case.profile(case.story, "Ông Sáu");
    let source = case.quoted_idea(case.story);
    let (field, value) = (Uuid::new_v4(), text(QUOTE));
    let made = adopt_idea(
        &case.vault,
        &AdoptIdea {
            op_id: OpId::new(),
            source: &source,
            target: AdoptionTarget::Existing { profile_id: sau },
            fields: &[set(field, &value)],
            aliases: &["Sáu Đò"],
        },
        NOW,
    )
    .unwrap();
    let id = made.adoption_id;
    let (read, cited) = (case.read(vec![source.idea_id]).unwrap(), case.sources(sau));
    assert_eq!((read.len(), cited.len()), (1, 1));
    assert_eq!(cited[0].excerpt.as_deref(), Some(QUOTE));
    let untouched = |case: &Case| -> Vec<_> {
        let changing = ["wiki_profiles", "wiki_adoptions", "core_events"];
        let mut tables = case.dump();
        tables.retain(|(table, _)| !changing.contains(table));
        tables
    };
    let (kept, events) = (untouched(&case), case.events());

    case.remove(id).unwrap();
    assert_eq!(case.read(vec![source.idea_id]).unwrap(), []);
    assert_eq!(case.sources(sau), []);
    assert_eq!(untouched(&case), kept);
    assert_eq!(case.value(field), value);
    assert_eq!(case.events(), events + 1);

    case.restore(id).unwrap();
    assert_eq!(case.read(vec![source.idea_id]).unwrap(), read);
    assert_eq!(case.sources(sau), cited);
    assert_eq!(untouched(&case), kept);

    case.remove(id).unwrap();
    case.edit(
        case.story,
        &source,
        &format!("Sáng. {BODY}"),
        &[&WikiAnchorSave],
    );
    case.restore(id).unwrap();
    assert_eq!(case.sources(sau), cited);
    let moved = case.read(vec![source.idea_id]).unwrap().remove(0);
    let span = moved.anchor.unwrap().span.unwrap();
    assert_eq!(span.start.offset, 6 + 5);
}

// Ca 3, 4: gỡ đúng một lượt trong hai, rồi đưa lại đúng ý đó vào đúng trường đó.
#[test]
fn only_the_named_adoption_goes_and_it_can_be_made_again() {
    let case = Case::new();
    let [sau, hanh] = ["Ông Sáu", "Hạnh"].map(|title| case.profile(case.story, title));
    let source = case.quoted_idea(case.story);
    let (field, value) = (Uuid::new_v4(), text(QUOTE));
    let fields = [set(field, &value)];
    let first = case.adopt(OpId::new(), &source, sau, &fields).unwrap();
    case.adopt(OpId::new(), &source, hanh, &[]).unwrap();
    let hanh_sources = case.sources(hanh);

    case.remove(first.adoption_id).unwrap();
    assert_eq!(case.sources(sau), []);
    assert_eq!(case.sources(hanh), hanh_sources);
    let left = case.read(vec![source.idea_id]).unwrap();
    assert_eq!(left.len(), 1);
    assert_eq!(left[0].profile_id, hanh);

    let again = case.adopt(OpId::new(), &source, sau, &fields).unwrap();
    assert_ne!(again.adoption_id, first.adoption_id);
    let [cited] = <[_; 1]>::try_from(case.sources(sau)).unwrap();
    assert_eq!(cited.adoption_id, again.adoption_id);
    assert_eq!(cited.excerpt.as_deref(), Some(QUOTE));
    assert_eq!(case.value(field), value);
}

// Ca 5, cho cả gỡ lẫn lấy lại: cất hồ sơ hay cất ý thì không ghi gì.
#[test]
fn archived_ends_refuse_both_directions() {
    for archive_profile_end in [true, false] {
        let case = Case::new();
        let sau = case.profile(case.story, "Ông Sáu");
        let source = case.idea(case.story, BODY);
        let [live, gone] = [(); 2].map(|()| {
            case.adopt(OpId::new(), &source, sau, &[])
                .unwrap()
                .adoption_id
        });
        case.remove(gone).unwrap();
        if archive_profile_end {
            archive_profile(&case.vault, &operation(sau)).unwrap();
        } else {
            case.archive_idea(source.idea_id);
        }
        let before = case.dump();
        assert_eq!(code(case.remove(live)), "notfound.archived");
        assert_eq!(code(case.restore(gone)), "notfound.archived");
        assert_eq!(case.dump(), before);
    }
}

// Ca 6: gửi lại không thêm sự kiện; Wiki tắt thì không ghi.
#[test]
fn resending_changes_nothing_and_a_disabled_wiki_refuses() {
    let case = Case::new();
    let sau = case.profile(case.story, "Ông Sáu");
    let source = case.idea(case.story, BODY);
    let [id, other] = [(); 2].map(|()| {
        case.adopt(OpId::new(), &source, sau, &[])
            .unwrap()
            .adoption_id
    });
    for act in [remove_adoption as Act, restore_adoption, remove_adoption] {
        let request = case.at(case.story, id);
        act(&case.vault, &request, 200).unwrap();
        let before = case.dump();
        act(&case.vault, &request, 201).unwrap();
        assert_eq!(case.dump(), before);
    }
    assert_eq!(code(case.remove(Uuid::new_v4())), "notfound.object");

    let story = ScopeTarget::Story(StoryId(case.story));
    set_wiki_level(&case.vault, story, ModuleLevel::Off);
    let before = case.dump();
    assert_eq!(code(case.remove(other)), "module.off");
    assert_eq!(code(case.restore(id)), "module.off");
    assert_eq!(case.dump(), before);
}

// `context_id` là nơi đang đứng: Truyện của ý, Thư viện, hay Truyện khác cùng dùng hồ sơ. Nơi
// không thấy hồ sơ thì bị từ chối.
#[test]
fn a_shared_profile_drops_a_source_from_any_place_that_shows_it() {
    let case = Case::new();
    let [using, stranger] = [(); 2].map(|()| case.add_story());
    let shared = case.profile(case.library, "Ông Sáu");
    reference_profile(&case.vault, using, shared, 5).unwrap();
    let source = case.idea(case.story, BODY);
    let id = case.adopt(OpId::new(), &source, shared, &[]).unwrap();
    for scope in [case.story, case.library, using] {
        let request = case.at(scope, id.adoption_id);
        remove_adoption(&case.vault, &request, 200).unwrap();
        assert_eq!(case.sources(shared), []);
        restore_adoption(&case.vault, &request, 201).unwrap();
        assert_eq!(case.sources(shared).len(), 1);
    }
    let before = case.dump();
    let hidden = case.at(stranger, id.adoption_id);
    assert_eq!(
        field_error(remove_adoption(&case.vault, &hidden, 200)),
        triple("input.invalid", "context_id", "invalid")
    );
    let nowhere = AdoptionRef {
        context_id: ContextId::new(),
        ..hidden
    };
    assert_eq!(
        code(remove_adoption(&case.vault, &nowhere, 200)),
        "notfound.object"
    );
    assert_eq!(case.dump(), before);

    // Truyện đang đứng tắt Wiki thì không gỡ được từ đó, dù Dùng chung đang bật.
    let story = ScopeTarget::Story(StoryId(using));
    set_wiki_level(&case.vault, story, ModuleLevel::Off);
    let request = case.at(using, id.adoption_id);
    assert_eq!(
        code(remove_adoption(&case.vault, &request, 200)),
        "module.off"
    );
    assert_eq!(case.sources(shared).len(), 1);
}

// Kề bên: Truyện thêm hồ sơ Dùng chung từ trước khi gộp vẫn thấy hồ sơ hiện hành, dù gộp một hay
// nhiều lần; Truyện chỉ dùng hồ sơ khác thì không.
#[test]
fn a_story_that_used_the_profile_before_a_merge_can_still_remove_a_source() {
    let case = Case::new();
    let [using, stranger] = [(); 2].map(|()| case.add_story());
    let [oldest, old, current, other] =
        ["Sáu", "Sáu Đò", "Ông Sáu", "Hạnh"].map(|title| case.profile(case.library, title));
    reference_profile(&case.vault, using, oldest, 5).unwrap();
    reference_profile(&case.vault, stranger, other, 5).unwrap();
    let source = case.idea(case.story, BODY);
    let id = case.adopt(OpId::new(), &source, current, &[]).unwrap();
    let request = case.at(using, id.adoption_id);
    let hidden = case.at(stranger, id.adoption_id);
    let refused = triple("input.invalid", "context_id", "invalid");
    // Chưa gộp thì «Sáu» là hồ sơ khác, nơi dùng nó chưa thấy nguồn này.
    assert_eq!(
        field_error(remove_adoption(&case.vault, &request, 200)),
        refused
    );

    for (from, into) in [(oldest, old), (old, current)] {
        merge_profiles(&case.vault, OpId::new(), from, into, 250).unwrap();
    }
    remove_adoption(&case.vault, &request, 300).unwrap();
    assert_eq!(case.sources(current), []);
    assert_eq!(
        field_error(restore_adoption(&case.vault, &hidden, 301)),
        refused
    );
    restore_adoption(&case.vault, &request, 301).unwrap();
    assert_eq!(case.sources(current).len(), 1);
    assert_eq!(
        field_error(remove_adoption(&case.vault, &hidden, 302)),
        refused
    );
}

// Kề bên: hồ sơ đã gộp thì gỡ qua hồ sơ hiện hành; lượt đã gỡ không còn là chỗ dùng hồ sơ.
#[test]
fn follows_a_merge_and_no_longer_counts_as_a_use() {
    let case = Case::new();
    let [old, current] = ["Sáu", "Ông Sáu"].map(|title| case.profile(case.story, title));
    let source = case.idea(case.story, BODY);
    let id = case.adopt(OpId::new(), &source, old, &[]).unwrap();
    let used = |profile| {
        case.vault
            .write(DbFile::Workspace, |tx| has_incoming_uses(tx, profile, &[]))
            .unwrap()
    };
    assert!(used(old));
    case.remove(id.adoption_id).unwrap();
    assert!(!used(old));
    case.restore(id.adoption_id).unwrap();

    merge_profiles(&case.vault, OpId::new(), old, current, 250).unwrap();
    assert_eq!(case.sources(current).len(), 1);
    case.remove(id.adoption_id).unwrap();
    assert_eq!(case.sources(current), []);
    // Hồ sơ hiện hành nhận mốc sửa, vì đó là hồ sơ mà lượt nhập gói sẽ hỏi.
    let stamped =
        "SELECT count(*) FROM wiki_profiles WHERE title = 'Ông Sáu' AND updated_utc_ms = 200";
    assert_eq!(case.count(stamped), 1);
    case.restore(id.adoption_id).unwrap();
    assert_eq!(case.sources(current).len(), 1);
}
