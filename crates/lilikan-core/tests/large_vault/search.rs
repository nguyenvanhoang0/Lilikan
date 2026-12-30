//! Các phép đo tìm kiếm của phiếu P-C35: phạm vi hẹp, lọc loại bản thảo và ô tìm ở trang Ý tưởng.

use std::{
    num::NonZeroU32,
    time::{Duration, Instant},
};

use lilikan_core::{
    foundation::n5_search::{SearchDocKind, SearchScope},
    modules::m01_idea::{CreateIdea, ListIdeas, create_idea, search_ideas},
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

const IDEAS: usize = 200;
const SMALL_VOLUME: usize = 10;

/// Thêm vào Truyện lớn nhất một Quyển nhỏ và 200 ý có thân là một đoạn văn thường.
pub fn add_cases(large: &LargeVault, size: &Size) -> VolumeId {
    let vocabulary = Vocabulary::new();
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
    volume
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
    groups
}
