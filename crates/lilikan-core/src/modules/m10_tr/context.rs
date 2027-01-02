//! Xem trước chỉ chứa các mục chọn đích danh. Kiểm lại khi chốt để tránh đổi tên ngầm.
use super::{require_translation, source::require_pair_enabled, terms};
use crate::{
    common::{
        UtcMs,
        core_text::{TextLanguage, core_text},
        error::AppError,
        id::{ContextId, DocId, StoryId},
    },
    contracts::wiki::v1::*,
    foundation::n4_versions::revision_content,
};
use rusqlite::{Connection, OptionalExtension, Transaction, params};
use serde_json::{Value, json};
use std::{collections::BTreeMap, ops::Range};
use uuid::Uuid;

/// Nguồn tác giả chọn đích danh.
#[derive(Clone, Debug, PartialEq)]
pub enum Choice {
    /// Tên hồ sơ.
    Profile(Uuid),
    /// Thuật ngữ đã duyệt.
    Term(Uuid),
    /// Ghi chú của tác giả về cảnh.
    SceneNote(Uuid, String),
    /// Ghi chú tự do.
    Free(String),
}
/// Bản văn và mục đi kèm cho một người nhận.
#[derive(Clone, Debug, PartialEq)]
pub struct Selection {
    /// Ngữ cảnh nguồn.
    pub context_id: ContextId,
    /// Doc nguồn.
    pub doc_id: DocId,
    /// Mốc đã lưu.
    pub revision_id: Uuid,
    /// Ngôn ngữ đích.
    pub target_lang: String,
    /// Người nhận.
    pub recipient: String,
    /// Khoảng nửa mở theo ký tự Unicode, bỏ trống lấy cả Doc.
    pub range: Option<Range<usize>>,
    /// Ghi chú phạm vi.
    pub scope_note: Option<String>,
    /// Thứ tự mục duyệt tay.
    pub items: Vec<Choice>,
}
/// Gợi ý chưa được chọn.
pub struct Suggestions {
    /// Hồ sơ hoạt động có liên kết xác nhận.
    pub ids: Vec<Uuid>,
    /// Không có nhà cung cấp Wiki đang bật.
    pub wiki_off: bool,
}
/// Mục được chốt nguyên trạng.
#[derive(Debug, PartialEq)]
pub struct Item {
    /// Loại mục trong danh mục.
    pub kind: &'static str,
    /// ID và loại đối tượng nguồn.
    pub source: Option<(Uuid, &'static str)>,
    /// Nội dung xuất.
    pub snapshot: Value,
}
/// Nội dung để duyệt, tên thay thế chỉ dùng khi xem trước.
#[derive(Debug, PartialEq)]
pub struct Preview {
    selection: Selection,
    /// Mục xuất theo thứ tự.
    pub items: Vec<Item>,
    /// Tên khác của hồ sơ theo thứ tự Wiki.
    pub alternatives: BTreeMap<Uuid, Vec<String>>,
    /// Wiki đang tắt.
    pub wiki_off: bool,
}
fn validate(db: &Connection, r: &Selection) -> Result<Value, AppError> {
    require_translation(db, r.context_id, r.doc_id)?;
    require_pair_enabled(db, r.context_id, r.doc_id)?;
    revision_content(db, r.context_id, r.doc_id, r.revision_id)
}
fn active(
    db: &Connection,
    w: &dyn WikiProvider<Connection>,
    id: Uuid,
    off: &mut bool,
) -> Result<Option<ProfileCard>, AppError> {
    if *off {
        return Ok(None);
    }
    match w.profile_get(db, ProfileGetRequest { ids: vec![id] }) {
        Ok(result) => Ok(result
            .profiles
            .into_iter()
            .find(|p| p.lifecycle == Lifecycle::Active)),
        Err(e) if e.code == "contract.provider_off" => {
            *off = true;
            Ok(None)
        }
        Err(e) => Err(e),
    }
}
/// Chỉ gợi ý liên kết tại mốc chọn. Sai mốc trả notfound.object, tắt cặp trả module.off.
pub fn suggestions(
    db: &Connection,
    w: &dyn WikiProvider<Connection>,
    r: &Selection,
) -> Result<Suggestions, AppError> {
    validate(db, r)?;
    let mut result = Suggestions {
        ids: vec![],
        wiki_off: false,
    };
    match w.linked_profiles(
        db,
        LinkedProfilesRequest {
            doc_id: r.doc_id.0,
            revision_id: Some(r.revision_id),
        },
    ) {
        Ok(links) => {
            for link in links {
                if let Some(p) = active(db, w, link.profile_id, &mut result.wiki_off)? {
                    result.ids.push(p.id)
                }
            }
        }
        Err(e) if e.code == "contract.provider_off" => result.wiki_off = true,
        Err(e) => return Err(e),
    }
    if result.wiki_off {
        result.ids.clear()
    }
    Ok(result)
}

fn plain(node: &Value) -> String {
    match node["type"].as_str() {
        Some("text") => node["text"].as_str().unwrap_or_default().into(),
        Some("hardBreak") => "\n".into(),
        _ => node["content"]
            .as_array()
            .into_iter()
            .flatten()
            .map(plain)
            .collect::<Vec<_>>()
            .join(
                if matches!(node["type"].as_str(), Some("paragraph" | "heading")) {
                    ""
                } else {
                    "\n"
                },
            ),
    }
}
fn invalid() -> AppError {
    AppError::new("input.invalid")
}
/// Đọc mốc từ N4, lọc trước khi tạo nội dung. Sai khoảng trả input.invalid, tắt trả module.off.
pub fn preview(
    db: &Connection,
    w: &dyn WikiProvider<Connection>,
    r: &Selection,
) -> Result<Preview, AppError> {
    let body = plain(&validate(db, r)?);
    if r.recipient.trim().is_empty() || r.target_lang.trim().is_empty() {
        return Err(invalid());
    }
    let text = if let Some(range) = &r.range {
        if range.is_empty() || range.end > body.chars().count() {
            return Err(invalid());
        }
        body.chars().skip(range.start).take(range.len()).collect()
    } else {
        body
    };
    let story = StoryId::from_bytes(db.query_row(
        "SELECT scope_id FROM contexts WHERE context_id=?1",
        [r.context_id.to_bytes()],
        |row| row.get(0),
    )?);
    let approved: Vec<_> = terms(db, story)?
        .into_iter()
        .filter(|t| t.status == "approved" && t.input.target_lang == r.target_lang)
        .collect();
    let mut p = Preview {
        selection: r.clone(),
        wiki_off: false,
        alternatives: BTreeMap::new(),
        items: vec![Item {
            kind: "excerpt",
            source: Some((r.doc_id.0, "doc")),
            snapshot: json!({"text":text,"range":r.range}),
        }],
    };
    // Hồ sơ gốc của thuật ngữ có thể đã gộp. Tra mỗi ID một lần trong ảnh đọc.
    let mut destinations = BTreeMap::new();
    for choice in &r.items {
        let item = match choice {
            Choice::Free(text) => Item {
                kind: "free",
                source: None,
                snapshot: json!({"text":text}),
            },
            Choice::SceneNote(id, text) => {
                if !db.prepare("SELECT 1 FROM objects WHERE object_id=?1 AND kind='tl_scene' AND owner_scope_id=?2 AND
            lifecycle='active' AND presence='present'")?.exists(params![id.as_bytes(),story.to_bytes()])?{return Err(AppError::new("notfound.object"))}
                Item {
                    kind: "scene_note",
                    source: Some((*id, "tl_scene")),
                    snapshot: json!({"text":text}),
                }
            }
            Choice::Term(id) => {
                let Some(t) = approved.iter().find(|t| t.id == *id) else {
                    continue;
                };
                if let Some(pid) = t.input.profile_id
                    && active(db, w, pid, &mut p.wiki_off)?.is_none()
                {
                    continue;
                }
                Item {
                    kind: "term",
                    source: None,
                    snapshot: json!({"term_id":id,"text":format!("{} → {}",t.input.source_text,t.input.target_text)}),
                }
            }
            Choice::Profile(id) => {
                let Some(card) = active(db, w, *id, &mut p.wiki_off)? else {
                    continue;
                };
                let mut translations = Vec::new();
                for term in &approved {
                    let Some(id) = term.input.profile_id else {
                        continue;
                    };
                    let target = match destinations.entry(id) {
                        std::collections::btree_map::Entry::Occupied(e) => *e.get(),
                        std::collections::btree_map::Entry::Vacant(e) => {
                            *e.insert(active(db, w, id, &mut p.wiki_off)?.map(|profile| profile.id))
                        }
                    };
                    if target == Some(card.id) {
                        translations.push(term.input.target_text.clone());
                    }
                }
                let mut names = translations.into_iter().chain(
                    card.names
                        .iter()
                        .filter(|n| {
                            n.language_tag == r.target_lang && n.role == NameRole::Translated
                        })
                        .map(|n| n.text.clone()),
                );
                let first = names.next();
                let missing = first.is_none();
                let name = first.unwrap_or(card.title);
                p.alternatives
                    .insert(*id, names.filter(|n| n != &name).collect());
                Item {
                    kind: "profile",
                    source: Some((card.id, "wiki_profile")),
                    snapshot: json!({"text":name,"missing":missing}),
                }
            }
        };
        p.items.push(item)
    }
    Ok(p)
}

/// Chốt trong giao dịch ghi. Nội dung đổi trả input.invalid, tắt trả module.off.
pub fn export(
    tx: &Transaction<'_>,
    w: &dyn WikiProvider<Connection>,
    p: &Preview,
    now: UtcMs,
) -> Result<Uuid, AppError> {
    let r = &p.selection;
    if preview(tx, w, r)? != *p {
        return Err(invalid());
    }
    let id = Uuid::new_v4();
    let meta = json!({"doc_id":r.doc_id.0,"revision_id":r.revision_id,"target_lang":r.target_lang,"scope_note":r.scope_note});
    tx.execute(
        "INSERT INTO tr_context_packages(package_id, context_id, recipient, reveal_limit,
            created_utc_ms, exported_utc_ms) VALUES(?1, ?2, ?3, ?4, ?5, ?5)",
        params![
            id.as_bytes(),
            r.context_id.to_bytes(),
            r.recipient,
            meta.to_string(),
            now
        ],
    )?;
    for (i, item) in p.items.iter().enumerate() {
        tx.execute(
            "INSERT INTO tr_context_items(package_id, item_no, item_kind, source_id, source_kind,
            approved_snapshot) VALUES(?1, ?2, ?3, ?4, ?5, ?6)",
            params![
                id.as_bytes(),
                i64::try_from(i).map_err(|_| invalid())?,
                item.kind,
                item.source.map(|s| s.0.into_bytes()),
                item.source.map(|s| s.1),
                item.snapshot.to_string()
            ],
        )?;
    }
    Ok(id)
}
/// Dựng Markdown từ ảnh chụp bất biến, không tra Wiki. Chữ của app theo ngôn ngữ của bài nguồn. Gói chưa xuất trả notfound.object.
pub fn open_export(db: &Connection, id: Uuid) -> Result<String, AppError> {
    let (revision, date, language): (String, String, Option<String>) = db
        .query_row(
            "SELECT json_extract(reveal_limit, '$.revision_id'), date(exported_utc_ms/1000,
            'unixepoch'), (SELECT language_tag FROM docs
            WHERE doc_id=unhex(replace(json_extract(reveal_limit, '$.doc_id'), '-', '')))
            FROM tr_context_packages WHERE package_id=?1 AND exported_utc_ms IS NOT NULL",
            [id.as_bytes()],
            |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?)),
        )
        .optional()?
        .ok_or_else(|| AppError::new("notfound.object"))?;
    let language = language.as_deref().map(TextLanguage::of_tag);
    let missing = &core_text()?.export.missing_target_name;
    let missing = missing.get(language.unwrap_or_default());
    let mut out = format!("# {revision} · {date}\n\n");
    let mut stmt = db.prepare(
        "SELECT item_kind, json_extract(approved_snapshot, '$.text'),
            coalesce(json_extract(approved_snapshot, '$.missing'), 0) FROM tr_context_items WHERE
            package_id=?1 ORDER BY item_no",
    )?;
    let mut rows = stmt.query([id.as_bytes()])?;
    while let Some(row) = rows.next()? {
        if row.get::<_, String>(0)? != "excerpt" {
            out.push_str("- ")
        }
        out.push_str(&row.get::<_, String>(1)?);
        if row.get::<_, bool>(2)? {
            out.push(' ');
            out.push_str(missing)
        }
        out.push_str("\n\n")
    }
    Ok(out)
}
