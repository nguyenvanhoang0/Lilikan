//! M2 · Liên kết từ một chỗ trong bản văn tới hồ sơ Wiki. Chữ thuộc bản văn, neo thuộc N3,
//! quyết định «chỗ này là ai» thuộc M2 và gắn theo lần gắn của neo (phiếu P-M93).

use std::collections::BTreeSet;

use rusqlite::{Connection, OptionalExtension, Transaction, params};
use uuid::Uuid;

use super::{
    OWNER_PART, invalid, lifecycle::resolve_profile_in, profile::read_head, require_wiki_enabled,
    scope::ensure_reference,
};
use crate::{
    common::{UtcMs, error::AppError, id::OpId, tag_name::normalized_name},
    foundation::{
        n1_vault::storage::{DbFile, Vault},
        n3_editor::{
            DocTarget,
            anchor::{self, AnchorBinding, AnchorRange, Attachment, Boundary, ReturningAnchor},
        },
        n5_search::fold_accents,
    },
};

mod reader;

use reader::StoredPlace;
pub(super) use reader::read_places;
pub use reader::{LinkedPlace, LinkedProfileName, LostPlace, PlaceDecision, TextLinks};

/// Vai của neo giữ liên kết tên, tách khỏi neo của ý đưa vào hồ sơ.
pub(super) const NAME_ROLE: &str = "wiki_name";

/// Vùng trong một đoạn của revision đang xem, gồm biên đầu và loại trừ biên cuối.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TextSpan {
    pub start: Boundary,
    pub end: Boundary,
}

/// Chỗ được quyết định: vùng tác giả vừa chọn, hoặc neo đã có trong danh sách.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum LinkPlace {
    New(TextSpan),
    Anchor(Uuid),
}

/// Quyết định của tác giả cho một chỗ. `Clear` đưa chỗ đó về lúc chưa ai quyết định.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum LinkDecision {
    Confirm { profile_id: Uuid },
    Reject,
    Clear,
}

/// Quyết định đang có, dùng để màn làm Hoàn tác. Hồ sơ là ID hiện hành sau gộp.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DecidedAs {
    Confirmed { profile_id: Uuid },
    Rejected,
}

/// Một lượt quyết định trên bản văn mà tác giả đang xem.
#[derive(Clone, Debug)]
pub struct DecideTextLink {
    pub op_id: OpId,
    pub target: DocTarget,
    pub expected_rev: Uuid,
    pub place: LinkPlace,
    pub decision: LinkDecision,
}

/// `link_id` trống sau `Clear`. `previous` trống khi trước đó chỗ này chưa có quyết định.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct DecidedTextLink {
    pub anchor_id: Uuid,
    pub link_id: Option<Uuid>,
    pub previous: Option<DecidedAs>,
}

/// Ghi quyết định trong một giao dịch riêng. Lỗi như [`decide_text_link_in`].
pub fn decide_text_link(
    vault: &Vault,
    req: &DecideTextLink,
    now: UtcMs,
) -> Result<DecidedTextLink, AppError> {
    vault.write(DbFile::Workspace, |tx| decide_text_link_in(tx, req, now))
}

/// Ghi quyết định trong giao dịch của bên gọi. Lỗi không để lại neo, liên kết hay quan hệ nào.
///
/// Bản văn đã sang revision khác trả `conflict.stale`. Vùng chồng liên kết đang xác nhận, neo đang
/// mất chỗ, hoặc `op_id` đã dùng cho nội dung khác trả `conflict.state`. Vùng, đích hoặc hồ sơ
/// ngoài phạm vi trả `input.invalid`; bản văn, Chương, Truyện hoặc hồ sơ ở Lưu trữ trả
/// `notfound.archived`; Wiki tắt trả `module.off`.
pub fn decide_text_link_in(
    tx: &Transaction<'_>,
    req: &DecideTextLink,
    now: UtcMs,
) -> Result<DecidedTextLink, AppError> {
    if let Some(done) = repeated(tx, req)? {
        return Ok(done);
    }
    let story = open_story_doc(tx, req.target, req.expected_rev)?;
    atomic(tx, || {
        let place = open_place(tx, req, now)?;
        match req.decision {
            LinkDecision::Clear => {
                tx.execute(
                    "DELETE FROM wiki_text_links WHERE anchor_id = ?1",
                    [place.anchor_id.as_bytes()],
                )?;
                Ok(DecidedTextLink {
                    anchor_id: place.anchor_id,
                    link_id: None,
                    previous: place.decided,
                })
            }
            LinkDecision::Reject => write_decision(tx, req, &place, None, now),
            LinkDecision::Confirm { profile_id } => {
                let profile = open_profile(tx, story, profile_id, now)?;
                let name = matching_name(tx, profile, &place.excerpt)?;
                write_decision(tx, req, &place, Some((profile, name)), now)
            }
        }
    })
}

/// Gắn neo đang mất chỗ vào vùng mới, giữ nguyên quyết định. Trả số lần gắn hiện hành.
///
/// `op_id` không có chỗ lưu, nên lượt gửi lại được nhận ra bằng chính kết quả: neo đã gắn đúng
/// vùng trên đúng revision thì không ghi thêm. Neo chưa mất hoặc vùng đang có quyết định khác trả
/// `conflict.state`; các lỗi còn lại như [`decide_text_link_in`].
pub fn relink_text_link(
    vault: &Vault,
    _op_id: OpId,
    anchor_id: Uuid,
    span: &TextSpan,
    expected_rev: Uuid,
    now: UtcMs,
) -> Result<i64, AppError> {
    vault.write(DbFile::Workspace, |tx| {
        let current = name_anchor(tx, anchor_id)?;
        let range = range_of(span, expected_rev);
        if current.attachment == Attachment::Relinked && current.range == range {
            return Ok(current.binding_no);
        }
        open_story_doc(tx, current.target, expected_rev)?;
        if current.attachment != Attachment::Lost {
            return Err(AppError::new("conflict.state").with_detail("Text link is not lost"));
        }
        let taken = places_in(tx, current.target, span)?
            .iter()
            .any(|place| place.anchor_id != anchor_id && place.blocks(span));
        if taken {
            return Err(overlap());
        }
        atomic(tx, || {
            let binding_no =
                anchor::relink(tx, anchor_id, OWNER_PART, &range, Attachment::Relinked, now)?;
            require_words(&name_anchor(tx, anchor_id)?)?;
            Ok(binding_no)
        })
    })
}

/// Bỏ các neo không được trở lại dù chữ đã về đúng chỗ (P-G03, bất biến 3), giữ nguyên quyết định.
///
/// Chỗ còn neo chặn như khi gắn lại bằng tay. Hai neo cùng trở lại loại nhau khi trùng khít, hoặc
/// khi cả hai đã xác nhận mà chồng nhau; loại cả hai để kết quả không theo thứ tự ID.
pub(super) fn choose_returning(
    conn: &Connection,
    target: DocTarget,
    mut returning: Vec<ReturningAnchor>,
) -> Result<Vec<ReturningAnchor>, AppError> {
    let ids: BTreeSet<_> = returning.iter().map(|anchor| anchor.anchor_id).collect();
    let (mut back, others): (Vec<_>, Vec<_>) = read_places(conn, target, None)?
        .into_iter()
        .partition(|place| ids.contains(&place.anchor_id));
    // Neo đi theo đoạn vừa dán thì xét ở chỗ sắp tới, không phải chỗ đã mất (P-G47).
    for place in &mut back {
        if let Some(anchor) = returning
            .iter()
            .find(|anchor| anchor.anchor_id == place.anchor_id)
        {
            place.span = TextSpan {
                start: anchor.range.start.clone(),
                end: anchor.range.end.clone(),
            };
        }
    }
    let refused: BTreeSet<_> = back
        .iter()
        .filter(|place| {
            others
                .iter()
                .any(|other| other.attachment != Attachment::Lost && other.blocks(&place.span))
                || back.iter().any(|other| {
                    other.anchor_id != place.anchor_id
                        && (other.covers_exactly(&place.span)
                            || (other.is_confirmed()
                                && place.is_confirmed()
                                && other.overlaps(&place.span)))
                })
        })
        .map(|place| place.anchor_id)
        .collect();
    returning.retain(|anchor| !refused.contains(&anchor.anchor_id));
    Ok(returning)
}

/// Đọc mọi chỗ đã có quyết định trong bản văn của một Truyện, xếp theo vị trí. Neo mất chỗ ở phần
/// riêng. Wiki tắt trả `contract.provider_off`, thiếu Doc trả `notfound.object`.
pub fn list_text_links(tx: &Connection, target: DocTarget) -> Result<TextLinks, AppError> {
    let doc = read_doc(tx, target)?;
    super::wiki_reader::require_provider(tx, doc.scope)?;
    reader::list(tx, target)
}

pub(super) struct DocHead {
    pub(super) scope: Uuid,
    pub(super) is_story_text: bool,
    archived: bool,
    working: Uuid,
}

pub(super) fn read_doc(conn: &Connection, target: DocTarget) -> Result<DocHead, AppError> {
    conn.query_row(
        "SELECT c.scope_id, c.context_kind = 'main' AND s.scope_kind = 'story',
                h.working_revision_id,
                EXISTS (SELECT 1 FROM objects o WHERE o.lifecycle = 'archived' AND o.object_id IN (
                    h.doc_id, c.scope_id,
                    (SELECT chapter_id FROM chapter_docs d
                     WHERE d.context_id = h.context_id AND d.doc_id = h.doc_id)))
         FROM doc_heads h JOIN contexts c ON c.context_id = h.context_id
         JOIN scopes s ON s.scope_id = c.scope_id
         WHERE h.context_id = ?1 AND h.doc_id = ?2",
        params![target.context_id.to_bytes(), target.doc_id.to_bytes()],
        |row| {
            Ok(DocHead {
                scope: Uuid::from_bytes(row.get(0)?),
                is_story_text: row.get(1)?,
                working: Uuid::from_bytes(row.get(2)?),
                archived: row.get(3)?,
            })
        },
    )
    .optional()?
    .ok_or_else(|| AppError::new("notfound.object").with_detail("Text link target not found"))
}

/// Trả Truyện chứa Doc. Bản thảo ở Thư viện bị từ chối vì có liên kết thì N2 không cho đưa nó vào
/// Truyện. `anchor::create` nhận cả bản cũ còn đọc được, nên M2 tự so với đầu làm việc.
pub(super) fn open_story_doc(
    conn: &Connection,
    target: DocTarget,
    expected_rev: Uuid,
) -> Result<Uuid, AppError> {
    let doc = read_doc(conn, target)?;
    if !doc.is_story_text {
        return Err(invalid("target"));
    }
    require_wiki_enabled(conn, doc.scope)?;
    // Cất Chương chỉ đánh dấu Chương, không đánh dấu Doc của nó, nên phải xét cả hai và Truyện.
    if doc.archived {
        return Err(AppError::new("notfound.archived"));
    }
    if doc.working != expected_rev {
        return Err(AppError::new("conflict.stale").with_detail("Document has a newer revision"));
    }
    Ok(doc.scope)
}

/// Chỗ đã có neo gắn được, cùng quyết định đang có trước lượt này.
struct OpenPlace {
    anchor_id: Uuid,
    binding_no: i64,
    excerpt: String,
    decided: Option<DecidedAs>,
}

fn open_place(
    tx: &Transaction<'_>,
    req: &DecideTextLink,
    now: UtcMs,
) -> Result<OpenPlace, AppError> {
    let (span, own) = match &req.place {
        LinkPlace::New(span) => (span.clone(), None),
        LinkPlace::Anchor(anchor_id) => {
            let binding = name_anchor(tx, *anchor_id)?;
            if binding.target != req.target {
                return Err(invalid("anchor_id"));
            }
            if binding.attachment == Attachment::Lost {
                return Err(AppError::new("conflict.state").with_detail("Text link is lost"));
            }
            let AnchorRange { start, end, .. } = binding.range;
            (TextSpan { start, end }, Some(*anchor_id))
        }
    };
    if own.is_none() && req.decision == LinkDecision::Clear {
        // Vùng mới chưa có quyết định nào để xóa.
        return Err(invalid("decision"));
    }

    let places = places_in(tx, req.target, &span)?;
    let reused = match own {
        Some(anchor_id) => places.iter().find(|place| place.anchor_id == anchor_id),
        // Chỗ từng bị từ chối hoặc đã hoàn tác giữ neo cũ. Chỗ đang xác nhận chỉ nhận lại đúng
        // quyết định đó, vì lượt sửa tại chỗ gửi lại không có dấu riêng.
        None => {
            let mut same: Vec<_> = places
                .iter()
                .filter(|place| place.covers_exactly(&span))
                .filter(|place| !place.is_confirmed() || asks_again(tx, req, place))
                .collect();
            same.sort_by_key(|place| place.decided.is_none());
            same.first().copied()
        }
    };
    let own = own.or(reused.map(|place| place.anchor_id));
    if req.decision != LinkDecision::Clear
        && places.iter().any(|place| {
            Some(place.anchor_id) != own && place.is_confirmed() && place.overlaps(&span)
        })
    {
        return Err(overlap());
    }

    let anchor_id = match own {
        Some(anchor_id) => anchor_id,
        None => anchor::create(
            tx,
            req.target,
            NAME_ROLE,
            OWNER_PART,
            &range_of(&span, req.expected_rev),
            now,
        )?,
    };
    let binding = name_anchor(tx, anchor_id)?;
    require_words(&binding)?;
    Ok(OpenPlace {
        anchor_id,
        binding_no: binding.binding_no,
        excerpt: binding.boundary_excerpt.unwrap_or_default(),
        decided: reused.and_then(|place| place.decided),
    })
}

/// Lượt mới xin đúng điều chỗ này đang có. Lỗi đọc hồ sơ để bước kiểm hồ sơ báo.
fn asks_again(conn: &Connection, req: &DecideTextLink, place: &StoredPlace) -> bool {
    match (req.decision, place.decided) {
        (LinkDecision::Confirm { profile_id }, Some(DecidedAs::Confirmed { profile_id: kept })) => {
            resolve_profile_in(conn, profile_id).is_ok_and(|current| current == kept)
        }
        _ => false,
    }
}

fn places_in(
    conn: &Connection,
    target: DocTarget,
    span: &TextSpan,
) -> Result<Vec<StoredPlace>, AppError> {
    let mut places = read_places(conn, target, Some(&span.start.paragraph_id))?;
    places.retain(|place| place.attachment != Attachment::Lost);
    Ok(places)
}

pub(super) fn range_of(span: &TextSpan, revision_id: Uuid) -> AnchorRange {
    AnchorRange {
        revision_id,
        start: span.start.clone(),
        end: span.end.clone(),
    }
}

/// Neo của ý hoặc của phần khác không phải một chỗ liên kết tên.
fn name_anchor(conn: &Connection, anchor_id: Uuid) -> Result<AnchorBinding, AppError> {
    let binding = anchor::read_current(conn, anchor_id)?
        .ok_or_else(|| AppError::new("notfound.object").with_detail("Text link not found"))?;
    if binding.owner_part != OWNER_PART || binding.anchor_role != NAME_ROLE {
        return Err(invalid("anchor_id"));
    }
    Ok(binding)
}

/// N3 nhận cả vùng qua nhiều đoạn và vùng trống, còn một tên phải nằm trong một đoạn và có chữ.
fn require_words(binding: &AnchorBinding) -> Result<(), AppError> {
    let one_paragraph = binding.range.start.paragraph_id == binding.range.end.paragraph_id;
    if one_paragraph && has_words(binding) {
        Ok(())
    } else {
        Err(invalid("place"))
    }
}

pub(super) fn has_words(binding: &AnchorBinding) -> bool {
    binding
        .boundary_excerpt
        .as_deref()
        .is_some_and(|text| text.chars().any(char::is_alphanumeric))
}

fn overlap() -> AppError {
    AppError::new("conflict.state").with_detail("Text already has a Wiki link")
}

/// Kiểm hồ sơ trước rồi mới thêm quan hệ dùng chung, để hồ sơ Lưu trữ không để lại quan hệ.
pub(super) fn open_profile(
    tx: &Transaction<'_>,
    story: Uuid,
    profile_id: Uuid,
    now: UtcMs,
) -> Result<Uuid, AppError> {
    let head = read_head(tx, profile_id)?;
    let shared = head.scope != story;
    if shared
        && !tx
            .prepare_cached("SELECT 1 FROM scopes WHERE scope_id = ?1 AND scope_kind = 'library'")?
            .exists([head.scope.as_bytes()])?
    {
        return Err(invalid("profile_id"));
    }
    if head.archived {
        return Err(AppError::new("notfound.archived"));
    }
    if shared {
        ensure_reference(tx, story, head.id, now)?;
    }
    Ok(head.id)
}

/// Tên của chính hồ sơ đích khớp chữ ở chỗ này: đúng dấu trước, rồi tên chính trước bí danh.
fn matching_name(
    conn: &Connection,
    profile: Uuid,
    excerpt: &str,
) -> Result<Option<Uuid>, AppError> {
    let key = fold_accents(excerpt.trim());
    let accented = normalized_name(excerpt);
    let mut names = conn.prepare_cached(
        "SELECT name_id, name_text, name_role <> 'primary' FROM wiki_names WHERE profile_id = ?1",
    )?;
    let mut best = None;
    for name in names.query_map([profile.as_bytes()], |row| {
        Ok((
            Uuid::from_bytes(row.get(0)?),
            row.get::<_, String>(1)?,
            row.get::<_, bool>(2)?,
        ))
    })? {
        let (id, text, is_alias) = name?;
        if fold_accents(text.trim()) == key {
            let rank = (normalized_name(&text) != accented, is_alias, id);
            if best.is_none_or(|known| rank < known) {
                best = Some(rank);
            }
        }
    }
    Ok(best.map(|(_, _, id)| id))
}

/// Mỗi lần gắn có tối đa một hàng: cùng lần thì sửa tại chỗ, sang lần mới thì thêm hàng.
fn write_decision(
    tx: &Transaction<'_>,
    req: &DecideTextLink,
    place: &OpenPlace,
    confirmed: Option<(Uuid, Option<Uuid>)>,
    now: UtcMs,
) -> Result<DecidedTextLink, AppError> {
    let profile = confirmed.map(|(profile, _)| *profile.as_bytes());
    let name = confirmed
        .and_then(|(_, name)| name)
        .map(|id| *id.as_bytes());
    let code = if confirmed.is_some() {
        "confirmed"
    } else {
        "rejected"
    };
    let link_id: [u8; 16] = tx
        .prepare_cached(
            "INSERT INTO wiki_text_links
                (link_id, profile_id, context_id, anchor_id, binding_no, name_id, confirm_code,
                 created_utc_ms)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8)
             ON CONFLICT (anchor_id, binding_no) DO UPDATE SET
                profile_id = excluded.profile_id, name_id = excluded.name_id,
                confirm_code = excluded.confirm_code
             RETURNING link_id",
        )?
        .query_row(
            params![
                req.op_id.to_bytes(),
                profile,
                req.target.context_id.to_bytes(),
                place.anchor_id.as_bytes(),
                place.binding_no,
                name,
                code,
                now,
            ],
            |row| row.get(0),
        )?;
    Ok(DecidedTextLink {
        anchor_id: place.anchor_id,
        link_id: Some(Uuid::from_bytes(link_id)),
        previous: place.decided,
    })
}

/// Nhận ra lượt đã tạo hàng, trước mọi phép kiểm khác: bản văn, hồ sơ hay công tắc có thể đã đổi
/// giữa hai lần gửi. Cùng `op_id` mà khác nội dung trả `conflict.state`.
fn repeated(conn: &Connection, req: &DecideTextLink) -> Result<Option<DecidedTextLink>, AppError> {
    let row = conn
        .prepare_cached(
            "SELECT anchor_id, binding_no, profile_id FROM wiki_text_links WHERE link_id = ?1",
        )?
        .query_row([req.op_id.to_bytes()], |row| {
            Ok((
                Uuid::from_bytes(row.get(0)?),
                row.get::<_, i64>(1)?,
                row.get::<_, Option<[u8; 16]>>(2)?.map(Uuid::from_bytes),
            ))
        })
        .optional()?;
    let Some((anchor_id, binding_no, profile)) = row else {
        return Ok(None);
    };
    let binding = anchor::read_binding(conn, anchor_id, binding_no)?.ok_or_else(|| {
        AppError::new("db.integrity").with_detail("Text link has no anchor binding")
    })?;
    let same_place = match &req.place {
        LinkPlace::New(span) => binding.range.start == span.start && binding.range.end == span.end,
        LinkPlace::Anchor(id) => *id == anchor_id,
    };
    let same_decision = match (req.decision, profile) {
        (LinkDecision::Confirm { profile_id }, Some(kept)) => {
            resolve_profile_in(conn, profile_id)? == resolve_profile_in(conn, kept)?
        }
        (LinkDecision::Reject, None) => true,
        _ => false,
    };
    if binding.target != req.target || !same_place || !same_decision {
        return Err(AppError::new("conflict.state").with_detail("Text link operation already used"));
    }
    Ok(Some(DecidedTextLink {
        anchor_id,
        link_id: Some(req.op_id.0),
        previous: reader::decision_before(conn, anchor_id, binding_no)?,
    }))
}

/// Bên gọi có thể ghi nhiều quyết định trong một giao dịch và đi tiếp sau một lượt lỗi, nên lượt
/// lỗi phải tự lùi phần của nó.
pub(super) fn atomic<T>(
    tx: &Transaction<'_>,
    action: impl FnOnce() -> Result<T, AppError>,
) -> Result<T, AppError> {
    tx.execute_batch("SAVEPOINT m2_text_link")?;
    let result = action().and_then(|value| {
        tx.execute_batch("RELEASE m2_text_link")?;
        Ok(value)
    });
    // SQLite có thể đã hủy cả giao dịch khi hết chỗ. Giữ lỗi gốc trong trường hợp đó.
    if result.is_err()
        && !tx.is_autocommit()
        && let Err(error) = tx.execute_batch("ROLLBACK TO m2_text_link; RELEASE m2_text_link")
    {
        if !tx.is_autocommit() {
            tx.execute_batch("ROLLBACK")?;
        }
        return Err(error.into());
    }
    result
}
