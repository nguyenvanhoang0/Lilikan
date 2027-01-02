//! M2 · Đổi tên hồ sơ có thay chữ trong bản văn (17 §6.9, phiếu P-F21). Chữ do N3 lưu, liên kết và tên
//! do M2 ghi, tất cả trong một giao dịch.

use std::collections::{BTreeMap, BTreeSet};

use rusqlite::{Connection, OptionalExtension, Transaction, params};
use serde::{Deserialize, Serialize, de::DeserializeOwned};
use uuid::Uuid;

use super::{
    OWNER_PART, invalid,
    profile::{
        self, NameChange, ProfileHead, editable_head, finish_edit, point_link, primary_name,
        read_head,
    },
    require_wiki_enabled,
};
use crate::{
    common::{
        UtcMs,
        breakpoint::breakpoint,
        error::AppError,
        id::{ContextId, DocId, OpId},
        tag_name::normalized_name,
    },
    foundation::{
        n1_vault::storage::{DbFile, Vault},
        n3_editor::{
            DocTarget,
            anchor::{self, AnchorSaveHook},
            prose::{Prose, TextEdit},
        },
    },
};

mod casing;
mod places;
mod shift;

pub use casing::Casing;
use places::{DocRow, FoundPlace, read_links, sort_out};
pub use places::{
    RenameDoc, RenameDocPlaces, RenamePlace, RenamePreview, SkipReason, SkippedPlace,
};

/// Các chỗ cần thay trong một bản văn, theo lần xem trước mà tác giả đang thấy.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RenameChoice {
    pub target: DocTarget,
    pub expected_rev: Uuid,
    pub anchor_ids: Vec<Uuid>,
}

/// Một lượt đổi tên. `replaced_name` vắng là tên chính trước lượt này; có thì thay chữ của tên đó, kể
/// cả khi tên chính không đổi.
#[derive(Clone, Debug)]
pub struct RenameProfile<'a> {
    pub op_id: OpId,
    pub profile_id: Uuid,
    pub title: &'a str,
    pub replaced_name: Option<&'a str>,
    pub keep_old_name: bool,
    pub places: &'a [RenameChoice],
}

/// Một bản văn vừa đổi chữ. `edits` theo vị trí trên `previous_revision_id`, để khung đang mở dời con trỏ.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct ChangedDoc {
    pub target: DocTarget,
    pub previous_revision_id: Uuid,
    pub revision_id: Uuid,
    pub edits: Vec<ChangedText>,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct ChangedText {
    pub paragraph_id: String,
    pub start: i64,
    pub end: i64,
    /// Số ký tự của chữ mới.
    pub length: i64,
}

/// `main_behind`: Chương vừa thay mà bản chính là bản khác và còn ghi tên cũ.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Renamed {
    pub replaced: usize,
    pub docs: Vec<ChangedDoc>,
    pub main_behind: Vec<RenameDoc>,
}

/// `kept`: chỗ của lượt đó đã sửa tay, đã đổi liên kết hoặc không còn sửa được, nên giữ nguyên.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct RenameUndone {
    pub restored: usize,
    pub kept: usize,
    pub docs: Vec<ChangedDoc>,
}

/// Một Doc trong nhật ký của lượt thay, kèm từng chỗ đã thay.
#[derive(Serialize, Deserialize)]
struct LoggedDoc {
    #[serde(flatten)]
    change: ChangedDoc,
    places: Vec<LoggedPlace>,
}

#[derive(Serialize, Deserialize)]
struct LoggedPlace {
    anchor_id: Uuid,
    link_id: Uuid,
    name_id: Option<Uuid>,
    old: String,
    new: String,
}

struct Logged {
    profile: Uuid,
    old_title: String,
    new_title: String,
    replaced_name: String,
    kept_old_name: bool,
    docs: Vec<LoggedDoc>,
}

/// Xem trước mọi chỗ đã xác nhận của hồ sơ: chỗ ghi `replaced_name` (vắng là tên chính) thì thay được,
/// chỗ khác kèm lý do. Không ghi gì. Hồ sơ ở Lưu trữ trả `notfound.archived`, Wiki tắt trả `module.off`.
pub fn preview_rename(
    vault: &Vault,
    profile_id: Uuid,
    replaced_name: Option<&str>,
) -> Result<RenamePreview, AppError> {
    vault.read(DbFile::Workspace, |conn| {
        let head = read_head(conn, profile_id)?;
        require_wiki_enabled(conn, head.scope)?;
        if head.archived {
            return Err(AppError::new("notfound.archived"));
        }
        let name = replaced_name.unwrap_or(&head.title);
        let mut preview = RenamePreview {
            replaced_name: name.to_owned(),
            docs: Vec::new(),
            skipped: Vec::new(),
        };
        for (doc, links) in read_links(conn, head.id, None)? {
            if let Some(reason) = doc.closed {
                preview.skipped.extend(
                    links
                        .iter()
                        .filter(|link| same_name(&link.excerpt, name))
                        .map(|link| link.skipped(&doc, reason)),
                );
                continue;
            }
            let prose = Prose::read(conn, doc.target)?;
            let sorted = sort_out(conn, &prose, links, name)?;
            preview.skipped.extend(
                sorted
                    .skipped
                    .iter()
                    .map(|(link, reason)| link.skipped(&doc, *reason)),
            );
            if !sorted.found.is_empty() {
                let main_behind = doc.main_keeps(conn, name)?;
                preview
                    .docs
                    .push(doc.preview(&prose, &sorted.found, name, main_behind));
            }
        }
        Ok(preview)
    })
}

/// Đổi tên chính và thay chữ ở đúng các chỗ đã chọn, một giao dịch cho cả lượt.
///
/// Bản văn hoặc chỗ đã chọn khác lần xem trước trả `conflict.stale`, không đổi gì. `op_id` đã dùng cho
/// yêu cầu khác trả `conflict.state`. Tên trống hoặc có ký tự điều khiển mà lại thay chữ trả
/// `input.invalid`. `hooks` là mọi điểm nối neo đã đăng ký, để neo của phần khác dời theo chữ.
pub fn rename_with_text(
    vault: &Vault,
    req: &RenameProfile<'_>,
    hooks: &[&dyn AnchorSaveHook],
    now: UtcMs,
) -> Result<Renamed, AppError> {
    if !req.places.is_empty() && (req.title.trim().is_empty() || has_control(req.title)) {
        return Err(invalid("title"));
    }
    vault.write(DbFile::Workspace, |tx| {
        if let Some(done) = find_op(tx, req.op_id)? {
            return resend(tx, req, done);
        }
        let head = editable_head(tx, req.profile_id)?;
        let name = req.replaced_name.unwrap_or(&head.title);
        // Chỗ cần thay phải chọn theo chữ trước khi hàng tên đổi.
        let chosen = choose(tx, &head, name, req.places)?;
        let names = profile::rename_with_log(vault, tx, &head, req.title, req.keep_old_name)?;
        if chosen.is_empty() && names.is_empty() {
            return Ok(Renamed::default());
        }
        breakpoint!("m02_wiki.rename.after_names");

        let primary = primary_name(tx, head.id)?;
        let mut docs = Vec::new();
        for Chosen { doc, prose, found } in chosen {
            let edits: Vec<_> = found
                .iter()
                .map(|place| {
                    let casing = Casing::of(&place.text, name);
                    (place, casing.apply(&place.text, req.title))
                })
                .collect();
            let change = write_text(tx, req.op_id, &doc, prose, &edits, hooks, now)?;
            let places = edits
                .into_iter()
                .map(|(place, new)| {
                    point_link(tx, place.link.link_id, primary)?;
                    Ok(LoggedPlace {
                        anchor_id: place.link.anchor_id,
                        link_id: place.link.link_id,
                        name_id: place.link.name_id,
                        old: place.text.clone(),
                        new,
                    })
                })
                .collect::<Result<_, AppError>>()?;
            docs.push(LoggedDoc { change, places });
        }
        let logged = Logged {
            profile: head.id,
            old_title: head.title.clone(),
            new_title: req.title.to_owned(),
            replaced_name: name.to_owned(),
            kept_old_name: req.keep_old_name,
            docs,
        };
        save_op(tx, req.op_id, &logged, &names, now)?;
        finish_edit(tx, req.op_id, &head, now)?;
        outcome(tx, logged)
    })
}

/// Trả tên, tên khác và chữ của đúng một lượt đổi tên. Chỗ đã sửa tay, đã đổi liên kết, hoặc nằm trong
/// Chương đã cất thì giữ nguyên và được đếm.
///
/// Không có lượt đó trả `notfound.object`; đã hoàn tác bằng lượt khác, hoặc tên chính đã đổi tiếp trả
/// `conflict.state`.
pub fn undo_rename(
    vault: &Vault,
    op_id: OpId,
    target_op_id: OpId,
    hooks: &[&dyn AnchorSaveHook],
    now: UtcMs,
) -> Result<RenameUndone, AppError> {
    vault.write(DbFile::Workspace, |tx| {
        let missing = || AppError::new("notfound.object").with_detail("Wiki rename not found");
        let logged = find_op(tx, target_op_id)?.ok_or_else(missing)?;
        let (names, undone) = tx.query_row(
            "SELECT names, undo_op_id, undone FROM local_wiki_rename_ops WHERE op_id = ?1",
            [target_op_id.to_bytes()],
            |row| {
                Ok((
                    row.get::<_, String>(0)?,
                    row.get::<_, Option<[u8; 16]>>(1)?
                        .zip(row.get::<_, Option<String>>(2)?),
                ))
            },
        )?;
        if let Some((by, result)) = undone {
            return if by == op_id.to_bytes() {
                parse(&result)
            } else {
                Err(AppError::new("conflict.state").with_detail("Wiki rename already undone"))
            };
        }
        let head = editable_head(tx, logged.profile)?;
        if logged.old_title != logged.new_title && head.title != logged.new_title {
            return Err(AppError::new("conflict.state").with_detail("Wiki profile renamed again"));
        }
        let wanted: BTreeSet<_> = logged
            .docs
            .iter()
            .map(|doc| doc.change.target)
            .map(key)
            .collect();
        let mut current: BTreeMap<_, _> = read_links(tx, head.id, Some(&wanted))?
            .into_iter()
            .map(|(doc, links)| (key(doc.target), (doc, links)))
            .collect();

        if logged.old_title != logged.new_title {
            let names: NameChange = parse(&names)?;
            profile::undo_rename(tx, &head, &names, &logged.old_title)?;
        }
        breakpoint!("m02_wiki.rename.after_undo_names");
        let mut undone = RenameUndone::default();
        for LoggedDoc { change, places } in logged.docs {
            let total = places.len();
            let Some((doc, links)) = current.remove(&key(change.target)) else {
                undone.kept += total;
                continue;
            };
            if doc.closed.is_some() {
                undone.kept += total;
                continue;
            }
            let prose = Prose::read(tx, doc.target)?;
            let mut standing = places::locate_all(tx, &prose, links)?;
            let mut edits = Vec::new();
            for place in &places {
                // Chữ phải còn đúng như lượt đó để lại, kể cả hoa thường.
                if let Some(found) = standing
                    .iter()
                    .position(|found| {
                        found.link.anchor_id == place.anchor_id && found.text == place.new
                    })
                    .map(|index| standing.swap_remove(index))
                {
                    edits.push((found, place));
                }
            }
            undone.kept += total - edits.len();
            if edits.is_empty() {
                continue;
            }
            let texts: Vec<_> = edits
                .iter()
                .map(|(found, place)| (found, place.old.clone()))
                .collect();
            let written = write_text(tx, op_id, &doc, prose, &texts, hooks, now)?;
            for (found, place) in &edits {
                point_link(tx, found.link.link_id, place.name_id)?;
            }
            undone.restored += edits.len();
            undone.docs.push(written);
        }
        tx.execute(
            "UPDATE local_wiki_rename_ops SET undo_op_id = ?2, undone = ?3 WHERE op_id = ?1",
            params![target_op_id.to_bytes(), op_id.to_bytes(), to_json(&undone)?],
        )?;
        finish_edit(tx, op_id, &head, now)?;
        Ok(undone)
    })
}

struct Chosen {
    doc: DocRow,
    prose: Prose,
    found: Vec<FoundPlace>,
}

/// Đối chiếu từng chỗ đã chọn với kho lúc ghi. Khác lần xem trước ở bất kỳ điểm nào là `conflict.stale`.
fn choose(
    conn: &Connection,
    head: &ProfileHead,
    name: &str,
    choices: &[RenameChoice],
) -> Result<Vec<Chosen>, AppError> {
    let stale = || AppError::new("conflict.stale").with_detail("Rename places changed");
    let mut wanted = BTreeMap::new();
    for choice in choices {
        let ids: BTreeSet<_> = choice.anchor_ids.iter().copied().collect();
        if ids.is_empty() || wanted.insert(key(choice.target), (choice, ids)).is_some() {
            return Err(invalid("places"));
        }
    }
    if wanted.is_empty() {
        return Ok(Vec::new());
    }
    let docs: BTreeSet<_> = wanted.keys().copied().collect();
    let mut chosen = Vec::new();
    for (doc, links) in read_links(conn, head.id, Some(&docs))? {
        let (choice, ids) = wanted.remove(&key(doc.target)).ok_or_else(stale)?;
        if doc.closed.is_some() {
            return Err(stale());
        }
        let prose = Prose::read(conn, doc.target)?;
        if prose.revision_id != choice.expected_rev {
            return Err(stale());
        }
        let mut found = sort_out(conn, &prose, links, name)?.found;
        found.retain(|place| ids.contains(&place.link.anchor_id));
        if found.len() != ids.len() {
            return Err(stale());
        }
        chosen.push(Chosen { doc, prose, found });
    }
    if wanted.is_empty() {
        Ok(chosen)
    } else {
        Err(stale())
    }
}

/// Ghi chữ mới của một Doc rồi đặt lại mọi neo của M2 chạm vùng vừa thay.
fn write_text(
    tx: &Transaction<'_>,
    op_id: OpId,
    doc: &DocRow,
    mut prose: Prose,
    edits: &[(impl std::borrow::Borrow<FoundPlace>, String)],
    hooks: &[&dyn AnchorSaveHook],
    now: UtcMs,
) -> Result<ChangedDoc, AppError> {
    let target = doc.target;
    let previous_revision_id = prose.revision_id;
    let edits: Vec<_> = edits
        .iter()
        .map(|(place, text)| {
            let span = &place.borrow().span;
            TextEdit {
                paragraph_id: span.start.paragraph_id.clone(),
                start: span.start.offset,
                end: span.end.offset,
                text: text.clone(),
            }
        })
        .collect();
    let moves = shift::own_anchors(tx, target, &prose, &edits)?;
    prose.replace(&edits)?;
    // M2 biết chính xác từng chỗ đi đâu nên tự đặt neo của mình. Để N3 dò chữ trích thì mọi tên vừa
    // thay đều mất chỗ, hoặc nhận nhầm một tên chưa thay cùng đoạn.
    let others: Vec<_> = hooks
        .iter()
        .copied()
        .filter(|hook| hook.owner_part() != OWNER_PART)
        .collect();
    let revision_id = prose.save(tx, target, child_op(op_id, target), &others, now)?;
    breakpoint!("m02_wiki.rename.after_doc");
    anchor::relink_all(tx, target, OWNER_PART, &moves, now)?;
    Ok(ChangedDoc {
        target,
        previous_revision_id,
        revision_id,
        edits: edits
            .into_iter()
            .map(|edit| ChangedText {
                length: edit.text.chars().count() as i64,
                paragraph_id: edit.paragraph_id,
                start: edit.start,
                end: edit.end,
            })
            .collect(),
    })
}

/// N3 lấy `op_id` làm ID mốc, nên mỗi Doc của lượt có một mã riêng, cố định giữa các lần gửi lại.
fn child_op(op_id: OpId, target: DocTarget) -> OpId {
    OpId(Uuid::new_v5(
        &op_id.0,
        format!("doc:{}:{}", target.context_id.0, target.doc_id.0).as_bytes(),
    ))
}

fn resend(
    tx: &Transaction<'_>,
    req: &RenameProfile<'_>,
    done: Logged,
) -> Result<Renamed, AppError> {
    let anchors = |ids: &mut dyn Iterator<Item = Uuid>| ids.collect::<BTreeSet<_>>();
    let same = read_head(tx, req.profile_id)?.id == read_head(tx, done.profile)?.id
        && req.title == done.new_title
        && req
            .replaced_name
            .is_none_or(|name| name == done.replaced_name)
        && req.keep_old_name == done.kept_old_name
        && anchors(
            &mut req
                .places
                .iter()
                .flat_map(|doc| doc.anchor_ids.iter().copied()),
        ) == anchors(
            &mut done
                .docs
                .iter()
                .flat_map(|doc| doc.places.iter().map(|place| place.anchor_id)),
        );
    if !same {
        return Err(AppError::new("conflict.state").with_detail("Wiki rename operation reused"));
    }
    outcome(tx, done)
}

fn outcome(conn: &Connection, logged: Logged) -> Result<Renamed, AppError> {
    let wanted: BTreeSet<_> = logged
        .docs
        .iter()
        .map(|doc| key(doc.change.target))
        .collect();
    let mut main_behind = Vec::new();
    if !wanted.is_empty() {
        for (doc, _) in read_links(conn, logged.profile, Some(&wanted))? {
            if doc.main_keeps(conn, &logged.replaced_name)? {
                main_behind.push(doc.summary());
            }
        }
    }
    Ok(Renamed {
        replaced: logged.docs.iter().map(|doc| doc.places.len()).sum(),
        docs: logged.docs.into_iter().map(|doc| doc.change).collect(),
        main_behind,
    })
}

fn find_op(conn: &Connection, op_id: OpId) -> Result<Option<Logged>, AppError> {
    let row = conn
        .query_row(
            "SELECT profile_id, old_title, new_title, replaced_name, kept_old_name, places
             FROM local_wiki_rename_ops WHERE op_id = ?1",
            [op_id.to_bytes()],
            |row| {
                Ok((
                    Logged {
                        profile: Uuid::from_bytes(row.get(0)?),
                        old_title: row.get(1)?,
                        new_title: row.get(2)?,
                        replaced_name: row.get(3)?,
                        kept_old_name: row.get(4)?,
                        docs: Vec::new(),
                    },
                    row.get::<_, String>(5)?,
                ))
            },
        )
        .optional()?;
    row.map(|(logged, docs)| {
        Ok(Logged {
            docs: parse(&docs)?,
            ..logged
        })
    })
    .transpose()
}

fn save_op(
    tx: &Transaction<'_>,
    op_id: OpId,
    logged: &Logged,
    names: &NameChange,
    now: UtcMs,
) -> Result<(), AppError> {
    tx.execute(
        "INSERT INTO local_wiki_rename_ops (op_id, profile_id, old_title, new_title, replaced_name,
                                            kept_old_name, names, places, renamed_utc_ms)
         VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9)",
        params![
            op_id.to_bytes(),
            logged.profile.as_bytes(),
            logged.old_title,
            logged.new_title,
            logged.replaced_name,
            logged.kept_old_name,
            to_json(names)?,
            to_json(&logged.docs)?,
            now,
        ],
    )?;
    Ok(())
}

type DocKey = (ContextId, DocId);

fn key(target: DocTarget) -> DocKey {
    (target.context_id, target.doc_id)
}

/// Cùng tên theo cách viết: bỏ qua hoa thường và khoảng trắng thừa, giữ dấu.
fn same_name(text: &str, name: &str) -> bool {
    let name = normalized_name(name);
    !name.is_empty() && normalized_name(text) == name
}

fn has_control(text: &str) -> bool {
    text.chars().any(char::is_control)
}

fn to_json(value: &impl Serialize) -> Result<String, AppError> {
    serde_json::to_string(value)
        .map_err(|error| AppError::new("internal.bug").with_detail(error.to_string()))
}

fn parse<T: DeserializeOwned>(text: &str) -> Result<T, AppError> {
    serde_json::from_str(text)
        .map_err(|error| AppError::new("db.integrity").with_detail(error.to_string()))
}
