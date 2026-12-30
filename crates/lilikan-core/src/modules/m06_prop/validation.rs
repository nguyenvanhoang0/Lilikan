//! Kiểm dữ liệu trong cùng giao dịch ghi với mệnh đề.
use super::*;
use unicode_general_category::get_general_category;
use unicode_normalization::UnicodeNormalization;

pub(super) fn invalid(field: &str) -> AppError {
    let mut e = AppError::new("input.invalid");
    e.fields = Some(vec![FieldError {
        field: field.into(),
        reason_key: "invalid".into(),
    }]);
    e
}
pub(super) fn conflict(id: Uuid) -> AppError {
    AppError::new("conflict.state").with_detail(id.to_string())
}
/// Truyện của ngữ cảnh, không xét công tắc tính năng.
pub(super) fn story_of(c: &Connection, ctx: ContextId) -> Result<StoryId, AppError> {
    c.query_row(
        "SELECT scope_id
             FROM contexts
             JOIN scopes USING(scope_id)
             WHERE context_id=?1
             AND scope_kind='story'",
        [ctx.to_bytes()],
        |r| uuid(r, 0).map(StoryId),
    )
    .optional()?
    .ok_or_else(|| invalid("context_id"))
}
pub(super) fn enabled(c: &Connection, ctx: ContextId) -> Result<StoryId, AppError> {
    let story = story_of(c, ctx)?;
    let features = read_scope_features(c, ScopeTarget::Story(story))?;
    for key in ["wiki.prof", "wiki.prop"] {
        if !features.get(key).is_some_and(|f| f.value) {
            return Err(AppError::new("module.off").with_detail(key));
        }
    }
    Ok(story)
}

fn key(text: &str) -> String {
    text.trim_end_matches(|c: char| {
        c.is_whitespace() || get_general_category(c).abbreviation().starts_with('P')
    })
    .split_whitespace()
    .collect::<Vec<_>>()
    .join(" ")
    .nfc()
    .collect::<String>()
    .to_lowercase()
}

pub(super) fn unique(c: &Connection, ctx: ContextId, id: Uuid, q: &str) -> Result<(), AppError> {
    let target = key(q);
    if target.is_empty() {
        return Err(invalid("question"));
    }
    let mut stmt = c.prepare(
        "SELECT proposition_id, question
             FROM prop_propositions p
             JOIN objects o ON o.object_id=p.proposition_id
             WHERE context_id=?1
             AND proposition_id<>?2
             AND o.lifecycle='active'
             AND o.presence='present'",
    )?;
    let mut rows = stmt.query(params![ctx.to_bytes(), id.as_bytes()])?;
    while let Some(row) = rows.next()? {
        if key(&row.get::<_, String>(1)?) == target {
            return Err(conflict(uuid(row, 0)?));
        }
    }
    Ok(())
}

pub(super) fn check_answer(text: &str) -> Result<(), AppError> {
    if text.trim().is_empty() || fold_accents(text.trim()) == "chua ro" {
        return Err(invalid("answer_text"));
    }
    Ok(())
}

pub(super) fn active(
    c: &Connection,
    story: StoryId,
    id: Uuid,
    kind: &str,
    field: &str,
) -> Result<(), AppError> {
    if !c.query_row(
        "SELECT EXISTS(SELECT 1
             FROM objects
             WHERE object_id=?1
             AND owner_scope_id=?2
             AND kind=?3
             AND presence='present'
             AND lifecycle='active')",
        params![id.as_bytes(), story.to_bytes(), kind],
        |r| r.get::<_, bool>(0),
    )? {
        return Err(invalid(field));
    }
    Ok(())
}

pub(super) fn check_role(role: &str) -> Result<(), AppError> {
    if !matches!(role, "asker" | "knower" | "subject" | "witness") {
        return Err(invalid("role_code"));
    }
    Ok(())
}
pub(super) fn participant<'a>(
    tx: &Transaction<'a>,
    wiki: &impl wiki::WikiProvider<Transaction<'a>>,
    story: StoryId,
    id: Uuid,
    role: &str,
) -> Result<Uuid, AppError> {
    check_role(role)?;
    profile(tx, wiki, story, id, "subject_id").map(|card| card.id)
}

/// Thẻ của hồ sơ hiện hành trong phạm vi Truyện (P-M40 Bất biến 5).
/// Sai phạm vi, đã Lưu trữ hoặc không có trả `input.invalid` theo `field`.
pub(super) fn profile<'a>(
    tx: &Transaction<'a>,
    wiki: &impl wiki::WikiProvider<Transaction<'a>>,
    story: StoryId,
    id: Uuid,
    field: &str,
) -> Result<wiki::ProfileCard, AppError> {
    active(tx, story, id, "wiki_profile", field)?;
    let resolved = wiki.resolve(tx, wiki::ResolveRequest { id })?;
    if resolved != id {
        active(tx, story, resolved, "wiki_profile", field)?
    }
    let cards = wiki.profile_get(
        tx,
        wiki::ProfileGetRequest {
            ids: vec![resolved],
        },
    )?;
    cards
        .profiles
        .into_iter()
        .find(|p| p.id == resolved && p.lifecycle == wiki::Lifecycle::Active)
        .ok_or_else(|| invalid(field))
}

/// Chương đang hoạt động và chưa tách khỏi Truyện. Sai trả `input.invalid` theo `field`.
pub(super) fn chapter_in_story(
    c: &Connection,
    story: StoryId,
    chapter: ChapterId,
    field: &str,
) -> Result<(), AppError> {
    active(c, story, chapter.0, "chapter", field)?;
    if !c.query_row(
        "SELECT EXISTS(SELECT 1
             FROM chapters
             WHERE chapter_id=?1
             AND story_id=?2
             AND detached=0)",
        params![chapter.to_bytes(), story.to_bytes()],
        |r| r.get::<_, bool>(0),
    )? {
        return Err(invalid(field));
    }
    Ok(())
}

/// Kiểm chỗ bắt đầu tác giả đưa vào. Nền không cần gì ở kho. Sai trả `input.invalid`.
pub(super) fn check_start<'a>(
    tx: &Transaction<'a>,
    timeline: &impl timeline::TimelineProvider<Transaction<'a>>,
    story: StoryId,
    context_id: ContextId,
    place: NarrativePlace,
) -> Result<(), AppError> {
    if place.is_before_story() {
        return Ok(());
    }
    let chapter = place.chapter().ok_or_else(|| invalid("start_chapter_id"))?;
    chapter_in_story(tx, story, chapter, "start_chapter_id")?;
    let Some(scene) = place.scene() else {
        return Ok(());
    };
    active(tx, story, scene, "tl_scene", "start_scene_id")?;
    let result = match timeline.scene_get(
        tx,
        timeline::SceneGetRequest {
            context_id,
            ids: vec![scene],
        },
    ) {
        Err(e) if e.code == "contract.provider_off" => return Ok(()),
        result => result?,
    };
    if !result.scenes.iter().any(|s| s.id == scene) {
        return Err(invalid("start_scene_id"));
    }
    // Scene không có chapter_id. Vị trí chỉ có trong đơn vị kể của cùng nhánh.
    let units = timeline.narrative_units(
        tx,
        timeline::NarrativeUnitsRequest {
            context_id,
            from_chapter_id: None,
            to_chapter_id: None,
        },
    )?;
    // Cảnh bị lọc vẫn có thể xuất hiện trong scene_get. Chỉ đơn vị kể
    // có đúng ID cảnh và thiếu Chương mới là cảnh chưa đặt vị trí.
    let unit = units
        .iter()
        .find(|unit| unit.scene_id == Some(scene))
        .ok_or_else(|| invalid("start_scene_id"))?;
    if unit.chapter_id.is_some_and(|placed| placed != chapter) {
        return Err(invalid("start_chapter_id"));
    }
    Ok(())
}
