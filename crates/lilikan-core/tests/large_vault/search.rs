//! Các phép đo tìm kiếm của phiếu P-C35: phạm vi hẹp, lọc loại bản thảo và ô tìm ở trang Ý tưởng; và của
//! P-G02: ô tìm Ý tưởng ở mọi nơi, một từ và nhiều từ.

use std::{
    num::NonZeroU32,
    time::{Duration, Instant},
};

use lilikan_core::{
    foundation::n5_search::{SearchDocKind, SearchScope},
    modules::{
        m01_idea::{
            CreateIdea, ListIdeas,
            commands::{IdeaListReq, IdeaListRes, idea_list},
            create_idea, search_ideas,
        },
        m04_tl::TimelineReadProvider,
    },
};

use super::{
    corpus::{Manuscript, Size},
    measure::{Limits, queries, repeat},
    report::{Group, Groups},
    setting,
    vault::{LargeVault, NOW},
    words::Vocabulary,
};
use lilikan_core::common::id::{OpId, VolumeId};
use uuid::Uuid;

const IDEAS: usize = 200;
const SMALL_VOLUME: usize = 10;
/// Số ý ở Miền hỗ trợ của P-G02, để ở Thư viện nên các nhóm đo một Truyện giữ nguyên.
const LIBRARY_IDEAS: usize = 5_475;
const COMMON_WORDS: usize = 50;

/// Thêm vào Truyện lớn nhất một Quyển nhỏ và 200 ý có thân là một đoạn văn thường.
pub fn add_cases(large: &LargeVault, size: &Size) -> VolumeId {
    let vocabulary = Vocabulary::new();
    let words = common_words(&vocabulary);
    let story = &large.stories[0];
    let volume = large.create_volume(story.story_id);
    for doc in 0..SMALL_VOLUME {
        let doc_id = large.create_chapter(story.story_id, Some(volume));
        let target = lilikan_core::foundation::n3_editor::DocTarget {
            context_id: story.context_id,
            doc_id,
        };
        let manuscript = Manuscript::write(size, &vocabulary, doc);
        large.edit(target, |_| manuscript.content());
    }
    for idea in 0..IDEAS {
        let manuscript = Manuscript::write(size, &vocabulary, idea % size.docs);
        let request = CreateIdea {
            op_id: OpId::new(),
            scope_id: story.story_id.0,
            title: Some("Ghi chép"),
            body: manuscript.texts().next().unwrap(),
        };
        create_idea(large.vault(), request, NOW).unwrap();
    }
    let library = list_ideas(large, None, None).library_id.unwrap();
    for idea in 0..LIBRARY_IDEAS {
        let manuscript = Manuscript::write(size, &vocabulary, idea % size.docs);
        let paragraph = manuscript.texts().nth(1).unwrap();
        // Ý cũ nhất và mới nhất có đủ mọi từ, nên lượt tìm nhiều từ phải đi hết và hai ý nằm xa nhau.
        let every_word = idea == 0 || idea + 1 == LIBRARY_IDEAS;
        let request = CreateIdea {
            op_id: OpId::new(),
            scope_id: library,
            title: Some("Ghi chép"),
            body: if every_word { &words } else { paragraph },
        };
        create_idea(large.vault(), request, NOW).unwrap();
    }
    volume
}

/// Năm mươi từ hay gặp nhất của kho mẫu.
fn common_words(vocabulary: &Vocabulary) -> String {
    vocabulary.words()[..COMMON_WORDS].join(" ")
}

fn list_ideas(large: &LargeVault, scope_id: Option<Uuid>, text: Option<&str>) -> IdeaListRes {
    let request = IdeaListReq {
        scope_id,
        lifecycle_code: None,
        target_id: None,
        use_code: None,
        tag_name: None,
        tag_id: None,
        archived: false,
        cursor: None,
        limit: 24,
        text: text.map(str::to_owned),
    };
    idea_list(large.vault(), &TimelineReadProvider, request).unwrap()
}

/// Mỗi nhóm đo trọn một lệnh tìm như app gửi, sau lượt làm nóng.
pub fn run(large: &LargeVault, volume: VolumeId, limits: Limits) -> Groups {
    let context = large.stories[0].context_id;
    let story = SearchScope::Context(context);
    let every_kind = vec![SearchDocKind::Chapter, SearchDocKind::Draft];
    let cases = [
        ("story", story, None),
        ("both kinds", story, Some(every_kind)),
        ("chapters", story, Some(vec![SearchDocKind::Chapter])),
        ("drafts", story, Some(vec![SearchDocKind::Draft])),
        ("small volume", SearchScope::Volume(context, volume), None),
    ];
    let mut groups = Groups::default();
    let mut push = |name: String, run: &dyn Fn() -> Duration| {
        for _ in 0..2 {
            run();
        }
        let group = Group::new(name, repeat(limits, |_| run()));
        groups.push(group.target(setting("hieu_nang", "tim_p95")));
    };
    for (_, query) in queries() {
        for (name, scope, kinds) in &cases {
            push(format!("{query}, {name}"), &|| {
                large.timed_query(&query, *scope, kinds.clone()).0
            });
        }
        push(format!("{query}, ideas"), &|| {
            let page = ListIdeas {
                scope_id: large.stories[0].story_id.0,
                tag_id: None,
                archived: false,
                cursor: None,
                limit: NonZeroU32::MAX,
            };
            let started = Instant::now();
            let ideas = search_ideas(large.vault(), page, &query).unwrap();
            let elapsed = started.elapsed();
            assert!(ideas.len() <= IDEAS);
            assert!(query != "và" || !ideas.is_empty());
            elapsed
        });
    }
    let words = common_words(&Vocabulary::new());
    let story = large.stories[0].story_id.0;
    for (name, text, least) in [
        ("và", "và", 1),
        ("va", "va", 1),
        ("two common words", "và một", 1),
        ("rare phrase", queries()[1].1.as_str(), 0),
        ("fifty common words", words.as_str(), 2),
    ] {
        for (place, scope) in [("everywhere", None), ("story", Some(story))] {
            push(format!("{name}, idea_list {place}"), &|| {
                let started = Instant::now();
                let page = list_ideas(large, scope, Some(text));
                let elapsed = started.elapsed();
                assert!(scope.is_some() || page.total.unwrap() >= least);
                elapsed
            });
        }
    }
    groups
}
