//! N3 · Tạo, mở và ghi bản làm việc của Doc. N4 sở hữu blob, revision và các đầu nội dung.

use std::{
    collections::BTreeSet,
    sync::{Mutex, MutexGuard},
    time::{SystemTime, UNIX_EPOCH},
};

use rusqlite::{Connection, OptionalExtension, Transaction, params};
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use ts_rs::TS;
use uuid::Uuid;

pub mod anchor;
pub(crate) mod body;
mod check_dismissals;
mod copy;
mod empty_drafts;
mod history;
mod language;
pub mod prose;
pub(super) mod rebuild_rows;
mod relocation;
mod rename;
mod resume;
mod split_text;
mod text_move;
mod word_count;
pub(super) use check_dismissals::same_dismissal;
pub use check_dismissals::{
    CheckDismissal, CheckDismissalScope, EdCheckDismissalAddReq, EdCheckDismissalAddRes,
    EdCheckDismissalListReq, EdCheckDismissalListRes, EdCheckDismissalRemoveReq,
    EdCheckDismissalRemoveRes,
};
pub(super) use copy::{create_copied_doc, has_marks, read_copy_source};
pub use empty_drafts::is_empty_body_doc;
pub(super) use empty_drafts::is_empty_doc;
pub use language::{EdDocLanguageSetReq, EdDocLanguageSetRes, LanguageConflict};
pub(super) use relocation::{busy_reasons, has_rescue_buffer, move_doc_rows};
pub use rename::*;
pub use resume::{
    EdResumeGetReq, EdResumeGetRes, EdResumeSetReq, EdResumeSetRes, LostArchiveItem, RecentDoc,
    ResumeFallback, ResumePoint, ResumeScope, ResumeSource,
};

pub(super) use resume::retarget_resume_points;
pub(super) use split_text::{SplitText, remove_split_doc, split_text, write_moved_text};
pub(super) use text_move::EditorTextMove;
pub(super) use word_count::count_content_words;

use super::{
    n1_vault::{
        archive::story_archived,
        core_events::{NewCoreEvent, append_core_event},
        object_registry::create_object,
        storage::{DbFile, Vault},
    },
    n2_library::{draft_volume, place_draft, require_draft_volume},
    n4_versions::{self, ContentBlob},
    n6_framework::configuration::{ScopeTarget, read_scope_setting},
};
use crate::common::{
    UtcMs,
    error::{AppError, FieldError},
    id::{ContextId, DocId, LibraryId, OpId, StoryId, VolumeId},
};

/// Các phạm vi chứa một Doc; rỗng khi Doc không thuộc cấp đó. Kho cũ có thể chưa có Thư viện.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct DocScope {
    pub library_id: Option<LibraryId>,
    pub story_id: Option<StoryId>,
    pub volume_id: Option<VolumeId>,
    /// Doc là bài viết của một hồ sơ Wiki. Loại `body` chưa đủ, vì nội dung ý tưởng cũng thuộc loại đó.
    pub is_wiki_body: bool,
}

/// Đích Doc trong một ngữ cảnh, dùng chung cho mở, cấp quyền và lưu.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct DocTarget {
    pub context_id: ContextId,
    pub doc_id: DocId,
}

/// Vai trò của Doc theo DDL N3.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "snake_case")]
#[ts(export)]
pub enum DocKind {
    Prose,
    Outline,
    Material,
    Body,
}

impl DocKind {
    fn as_str(self) -> &'static str {
        match self {
            Self::Prose => "prose",
            Self::Outline => "outline",
            Self::Material => "material",
            Self::Body => "body",
        }
    }
}

/// Loại lần lưu từ editor theo DDL N4.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum SaveKind {
    Auto,
    SessionEnd,
    Manual,
}

impl SaveKind {
    fn as_str(self) -> &'static str {
        match self {
            Self::Auto => "auto",
            Self::SessionEnd => "session_end",
            Self::Manual => "manual",
        }
    }
}

/// Yêu cầu tạo Doc trắng trong một ngữ cảnh, giữ nguyên `op_id` khi gửi lại.
/// Có `volume_id` thì đặt Bản thảo trực tiếp trong Quyển.
/// Thẻ BCP 47 trong `language_tag` để trống thì Doc mới lấy ngôn ngữ của chỗ chứa.
#[derive(Debug, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct EdDocCreateReq {
    pub op_id: OpId,
    pub context_id: ContextId,
    #[ts(optional)]
    pub volume_id: Option<VolumeId>,
    pub title: String,
    pub doc_kind: DocKind,
    pub language_tag: String,
}

/// ID của Doc và dấu mở lại Bản thảo trống.
#[derive(Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct EdDocCreateRes {
    pub doc_id: DocId,
    pub reused: bool,
}

/// Yêu cầu đọc bản làm việc ở một khung.
#[derive(Debug, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct EdDocOpenReq {
    #[serde(flatten)]
    pub target: DocTarget,
    pub pane_id: String,
    /// Adapter xác định khung chính để lịch sử không tính lượt mở tham chiếu.
    #[serde(default)]
    pub is_main_pane: bool,
    /// Không gian có điểm Viết tiếp cần đọc kèm.
    pub workspace_key: Option<String>,
    // Chỉ Viết tiếp dùng phiên bản của điểm cục bộ.
    #[serde(default)]
    pub continue_writing: bool,
}

impl EdDocOpenReq {
    /// Trả `input.invalid` trước khi adapter nhận quyền sửa nếu Viết tiếp thiếu khóa.
    pub fn validate_workspace(&self) -> Result<(), AppError> {
        if self.continue_writing {
            resume::validate_workspace_key(self.workspace_key.as_deref().unwrap_or_default())?;
        }
        Ok(())
    }
}

/// Nội dung và mốc làm việc đã commit, kèm quyền của khung yêu cầu.
/// `resume_relocated` cho biết vị trí đã được dò lại trên mốc làm việc.
#[derive(Debug, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct EdDocOpenRes {
    pub revision_id: Uuid,
    pub version_id: Uuid,
    pub can_edit: bool,
    pub content: Value,
    /// Điểm Viết tiếp khi adapter cấp không gian.
    pub resume: Option<ResumePoint>,
    pub resume_relocated: bool,
    pub fallback: Option<ResumeFallback>,
    pub lost_version_id: Option<Uuid>,
    pub language_tag: String,
}

/// Yêu cầu lưu nội dung đã chốt với mốc gốc và mã quyền của khung.
#[derive(Debug, Serialize, Deserialize)]
pub struct EdDocSaveReq {
    pub op_id: OpId,
    #[serde(flatten)]
    pub target: DocTarget,
    pub pane_id: String,
    pub edit_token: Uuid,
    pub expected_rev: Uuid,
    pub save_kind: SaveKind,
    pub content: Value,
}

/// Mốc bền của lần lưu, hoặc mốc cũ nếu nội dung tương đương.
#[derive(Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct EdDocSaveRes {
    pub revision_id: Uuid,
}

/// Ca dùng soạn thảo cho một không gian sáng tác. Các cửa sổ của không gian
/// dùng chung đối tượng này để chỉ một khung có quyền sửa bất cứ lúc nào.
pub struct Editor {
    vault: Vault,
    edit_grant: Mutex<Option<EditGrant>>,
    anchor_hooks: Vec<Box<dyn anchor::AnchorSaveHook>>,
    damaged_history: Mutex<history::DamagedHistory>,
}

struct EditGrant {
    target: DocTarget,
    pane_id: String,
    token: Uuid,
}

impl EditGrant {
    fn matches(&self, target: DocTarget, pane_id: &str) -> bool {
        self.target == target && self.pane_id == pane_id
    }
}

impl Editor {
    /// Dựng dịch vụ lõi dùng chung cho các khung của một không gian sáng tác.
    pub fn new(vault: Vault) -> Self {
        Self::new_with_anchor_hooks(vault, Vec::new())
    }

    /// Đăng ký điểm nối cho các lượt ghi của Editor, gồm lưu và khôi phục mốc.
    pub fn new_with_anchor_hooks(
        vault: Vault,
        anchor_hooks: Vec<Box<dyn anchor::AnchorSaveHook>>,
    ) -> Self {
        Self {
            vault,
            edit_grant: Mutex::new(None),
            anchor_hooks,
            damaged_history: Mutex::default(),
        }
    }

    /// Mở lại Bản thảo còn trống hoặc tạo Doc cùng bản trắng v1 trong một giao dịch.
    /// Lỗi `notfound.*` báo ngữ cảnh hoặc Quyển không dùng được, `input.invalid` báo sai chỗ chứa.
    /// Gửi lại mã thao tác cho yêu cầu khác trả `conflict.state`.
    pub fn ed_doc_create(&self, req: EdDocCreateReq) -> Result<EdDocCreateRes, AppError> {
        self.vault.write(DbFile::Workspace, |tx| {
            create_doc_in_transaction(tx, req, true)
        })
    }

    /// Đọc mốc và blob tại cùng một snapshot theo đầu làm việc hoặc đích Viết tiếp.
    /// Trả `notfound.*` cho đích không dùng được, hoặc `db.integrity` khi blob không toàn vẹn.
    pub fn ed_doc_open(&self, req: EdDocOpenReq) -> Result<EdDocOpenRes, AppError> {
        req.validate_workspace()?;
        let grant = self.lock_grant()?;
        let open = |conn: &Connection, probe: &history::HistoryProbe| {
            let can_edit = grant
                .as_ref()
                .is_some_and(|grant| grant.matches(req.target, &req.pane_id));
            if let Some(key) = req.workspace_key.as_deref() {
                let dest = resume::destination(conn, key, req.target, req.continue_writing, probe)?;
                return Ok(EdDocOpenRes {
                    revision_id: dest.point.revision_id,
                    version_id: dest.point.version_id,
                    can_edit,
                    content: dest.content,
                    resume: Some(dest.point),
                    resume_relocated: dest.relocated,
                    fallback: dest.fallback,
                    lost_version_id: dest.lost_version_id,
                    language_tag: read_doc_language(conn, req.target.doc_id)?,
                });
            }
            read_context_scope(conn, req.target.context_id)?;
            read_doc_scope(conn, req.target.doc_id)?;
            let revision =
                n4_versions::read_working_revision(conn, req.target.context_id, req.target.doc_id)?;
            Ok(EdDocOpenRes {
                revision_id: revision.revision_id,
                version_id: revision.version_id,
                can_edit,
                content: n4_versions::read_content(conn, &revision.content_key)?,
                resume: None,
                resume_relocated: false,
                fallback: None,
                lost_version_id: None,
                language_tag: read_doc_language(conn, req.target.doc_id)?,
            })
        };
        self.probe_history(|probe| {
            if req.is_main_pane && !self.vault.is_read_only() {
                self.vault.write(DbFile::Workspace, |tx| {
                    let result = open(tx, probe)?;
                    resume::record_open(tx, req.target, utc_now()?)?;
                    // Khung chính của một không gian thành nguồn dự phòng của Viết tiếp (P-B12, A09-Q2).
                    if let Some(key) = req.workspace_key.as_deref() {
                        resume::record_main_pane(
                            tx,
                            key,
                            &req.pane_id,
                            req.target,
                            result.version_id,
                            result.revision_id,
                        )?;
                    }
                    Ok(result)
                })
            } else {
                self.vault.read(DbFile::Workspace, |conn| open(conn, probe))
            }
        })
    }

    /// Thư viện, Truyện và Quyển chứa Doc trong nhánh, để bên nối bộ ghi phiên đọc cờ ghi hiệu lực
    /// theo đích (17 §6.6, P-B12). Doc hay nhánh không dùng được trả `notfound.*`.
    pub fn doc_scope(&self, target: DocTarget) -> Result<DocScope, AppError> {
        self.vault.read(DbFile::Workspace, |conn| {
            read_doc_scope(conn, target.doc_id)?;
            let scope_id = read_context_scope(conn, target.context_id)?;
            Ok(conn.query_row(
                "SELECT (SELECT scope_id FROM scopes WHERE scope_kind = 'library'),
                        (SELECT story_id FROM stories WHERE story_id = ?1),
                        coalesce((SELECT volume_id FROM doc_placements WHERE context_id = ?2 AND doc_id = ?3),
                        (SELECT placement.volume_id
                         FROM chapter_docs AS chapter_doc JOIN chapter_placements AS placement
                           ON placement.context_id = chapter_doc.context_id
                          AND placement.chapter_id = chapter_doc.chapter_id
                         WHERE chapter_doc.context_id = ?2 AND chapter_doc.doc_id = ?3)),
                        EXISTS (SELECT 1 FROM wiki_sections WHERE body_doc_id = ?3)
                        OR EXISTS (SELECT 1 FROM wiki_profiles WHERE body_doc_id = ?3)",
                params![
                    scope_id.as_bytes(),
                    target.context_id.to_bytes(),
                    target.doc_id.to_bytes()
                ],
                |row| {
                    Ok(DocScope {
                        library_id: row
                            .get::<_, Option<[u8; 16]>>(0)?
                            .map(LibraryId::from_bytes),
                        story_id: row.get::<_, Option<[u8; 16]>>(1)?.map(StoryId::from_bytes),
                        volume_id: row.get::<_, Option<[u8; 16]>>(2)?.map(VolumeId::from_bytes),
                        is_wiki_body: row.get(3)?,
                    })
                },
            )?)
        })
    }

    /// Thư viện của kho, để bên nối bộ ghi phiên báo các phạm vi đang tắt ghi lúc mở kho (duyệt #86
    /// C2). Kho cũ chưa có phạm vi Thư viện trả rỗng.
    pub fn library_scope(&self) -> Result<Option<LibraryId>, AppError> {
        self.vault.read(DbFile::Workspace, |conn| {
            Ok(conn
                .query_row(
                    "SELECT scope_id FROM scopes WHERE scope_kind = 'library'",
                    [],
                    |row| row.get::<_, [u8; 16]>(0),
                )
                .optional()?
                .map(LibraryId::from_bytes))
        })
    }

    /// Cấp mã quyền cho đích và khung, hoặc trả lại mã đang giữ của cùng đích.
    /// Trả `conflict.edit_rights` khi một lượt sửa khác đang giữ quyền.
    pub fn acquire_edit_rights(&self, target: DocTarget, pane_id: &str) -> Result<Uuid, AppError> {
        if self.vault.is_read_only() {
            return Err(AppError::new("vault.read_only"));
        }
        let mut grant = self.lock_grant()?;
        if let Some(grant) = grant.as_ref() {
            return if grant.matches(target, pane_id) {
                Ok(grant.token)
            } else {
                Err(AppError::new("conflict.edit_rights"))
            };
        }
        self.vault.read(DbFile::Workspace, |conn| {
            read_context_scope(conn, target.context_id)?;
            read_doc_scope(conn, target.doc_id)?;
            n4_versions::read_working_revision(conn, target.context_id, target.doc_id)?;
            Ok(())
        })?;
        let token = Uuid::new_v4();
        *grant = Some(EditGrant {
            target,
            pane_id: pane_id.to_owned(),
            token,
        });
        Ok(token)
    }

    /// Trả quyền bằng đúng mã của lượt sửa sau khi chốt hoặc hủy phần đang sửa.
    /// Mã không còn hiệu lực trả `conflict.edit_rights`.
    pub fn release_edit_rights(&self, edit_token: Uuid) -> Result<(), AppError> {
        let mut grant = self.lock_grant()?;
        if !grant
            .as_ref()
            .is_some_and(|grant| grant.token == edit_token)
        {
            return Err(AppError::new("conflict.edit_rights"));
        }
        *grant = None;
        Ok(())
    }

    /// Lưu sau khi kiểm quyền và mốc gốc. Nội dung sai schema trả `input.invalid`.
    /// Mốc cũ trả `conflict.stale`, mã quyền sai trả `conflict.edit_rights`.
    pub fn ed_doc_save(&self, req: EdDocSaveReq) -> Result<EdDocSaveRes, AppError> {
        self.ed_doc_save_with_hooks(req, &self.registered_anchor_hooks())
    }

    /// Lưu và báo phần sở hữu đang nhận dò khi nội dung đổi, trong cùng giao dịch.
    /// Giữ nguyên lỗi của lệnh lưu hoặc của điểm nối làm giao dịch quay lui.
    pub fn ed_doc_save_with_hooks(
        &self,
        req: EdDocSaveReq,
        hooks: &[&dyn anchor::AnchorSaveHook],
    ) -> Result<EdDocSaveRes, AppError> {
        // Giữ quyền tới khi commit xong để một khung khác không nhận quyền giữa lần lưu.
        let grant = self.lock_grant()?;
        if !grant.as_ref().is_some_and(|grant| {
            grant.matches(req.target, &req.pane_id) && grant.token == req.edit_token
        }) {
            return Err(AppError::new("conflict.edit_rights"));
        }
        self.vault
            .write(DbFile::Workspace, |tx| self.save_doc(tx, req, hooks))
    }

    /// Giữ quyền sửa đến khi giao dịch khôi phục xong, rồi thu quyền cũ của đúng Doc và nhánh.
    /// Lỗi ghi hoặc gửi lại một lần đã thành công giữ nguyên quyền đang cấp.
    pub(super) fn with_restore<T>(
        &self,
        target: DocTarget,
        now: UtcMs,
        restore: impl FnOnce(&Transaction<'_>) -> Result<(T, RestoreWrite), AppError>,
    ) -> Result<T, AppError> {
        let mut grant = self.lock_grant()?;
        let (result, restored) = self.vault.write(DbFile::Workspace, |tx| {
            let (result, write) = restore(tx)?;
            if let RestoreWrite::ContentChanged(revision) = &write {
                anchor::scan_saved_doc(
                    tx,
                    target,
                    revision.revision_id,
                    &revision.content_key,
                    now,
                    &self.registered_anchor_hooks(),
                    &BTreeSet::new(),
                )?;
            }
            Ok((result, !matches!(write, RestoreWrite::Replay)))
        })?;
        if restored && grant.as_ref().is_some_and(|grant| grant.target == target) {
            *grant = None;
        }
        Ok(result)
    }

    /// Các điểm nối đã đăng ký, để adapter truyền cho ca dùng tự ghi Doc của mình qua `body::save`.
    pub fn registered_anchor_hooks(&self) -> Vec<&dyn anchor::AnchorSaveHook> {
        self.anchor_hooks.iter().map(Box::as_ref).collect()
    }

    fn lock_grant(&self) -> Result<MutexGuard<'_, Option<EditGrant>>, AppError> {
        self.edit_grant
            .lock()
            .map_err(|_| AppError::new("internal.bug").with_detail("Edit rights mutex poisoned"))
    }

    fn save_doc(
        &self,
        tx: &Transaction<'_>,
        req: EdDocSaveReq,
        hooks: &[&dyn anchor::AnchorSaveHook],
    ) -> Result<EdDocSaveRes, AppError> {
        Self::write_doc(
            tx,
            DocWrite {
                op_id: req.op_id,
                target: req.target,
                expected_rev: req.expected_rev,
                save_kind: req.save_kind,
                content: req.content,
            },
            true,
            hooks,
            utc_now,
        )
    }

    fn write_doc(
        tx: &Transaction<'_>,
        req: DocWrite,
        allow_version_tip: bool,
        hooks: &[&dyn anchor::AnchorSaveHook],
        now: impl FnOnce() -> Result<UtcMs, AppError>,
    ) -> Result<EdDocSaveRes, AppError> {
        read_context_scope(tx, req.target.context_id)?;
        let scope_id = read_doc_scope(tx, req.target.doc_id)?;
        // Revision của lần ghi trước là dấu nhận của op_id. Chỉ kiểm tip
        // cho lần ghi mới, vì lượt gửi lại có thể đến sau khi tip đã đổi.
        let prior = n4_versions::find_revision(tx, req.op_id.0)?;
        let current = if allow_version_tip && prior.is_none() {
            n4_versions::read_expected_tip(
                tx,
                req.target.context_id,
                req.target.doc_id,
                req.expected_rev,
            )?
        } else {
            // Ghi thân từ mô-đun vẫn chỉ được dùng đầu làm việc.
            let working =
                n4_versions::read_working_revision(tx, req.target.context_id, req.target.doc_id)?;
            if prior.is_none() && working.revision_id != req.expected_rev {
                return Err(AppError::new("conflict.stale"));
            }
            working
        };
        let blob = ContentBlob::from_content(req.content)?;
        if let Some(prior) = prior {
            if prior.doc_id != req.target.doc_id
                || prior.context_id != req.target.context_id
                || prior.parent_revision_id != Some(req.expected_rev)
                || prior.content_key != blob.key()
                || prior.save_kind != req.save_kind.as_str()
            {
                return Err(op_conflict());
            }
            if !allow_version_tip && prior.revision_id != current.revision_id {
                return Err(AppError::new("conflict.stale"));
            }
            return Ok(EdDocSaveRes {
                revision_id: prior.revision_id,
            });
        }
        let content_changed = blob.key() != current.content_key;
        let session_end = req.save_kind == SaveKind::SessionEnd;
        if !content_changed && !session_end {
            return Ok(EdDocSaveRes {
                revision_id: current.revision_id,
            });
        }

        let now = now()?;
        let revision_id = if content_changed {
            let revision_id = req.op_id.0;
            n4_versions::write_revision(
                tx,
                &current,
                revision_id,
                &blob,
                req.save_kind.as_str(),
                now,
            )?;
            record_content_write(tx, req.target, scope_id, revision_id, req.op_id, now)?;
            anchor::scan_saved_doc(
                tx,
                req.target,
                revision_id,
                blob.key(),
                now,
                hooks,
                &BTreeSet::new(),
            )?;
            revision_id
        } else {
            current.revision_id
        };
        if session_end {
            n4_versions::record_session_end(
                tx,
                req.target.context_id,
                req.target.doc_id,
                revision_id,
                req.op_id,
                now,
            )?;
        }
        Ok(EdDocSaveRes { revision_id })
    }
}

/// Kết quả ghi của N4 để N3 chỉ dò revision khôi phục mới có nội dung đổi.
pub(super) enum RestoreWrite {
    Replay,
    SameContent,
    ContentChanged(n4_versions::Revision),
}

struct DocWrite {
    op_id: OpId,
    target: DocTarget,
    expected_rev: Uuid,
    save_kind: SaveKind,
    content: Value,
}

/// Ghi thời điểm sửa Doc và phát `doc.saved` trong giao dịch đã ghi revision đổi nội dung.
pub(super) fn record_content_write(
    tx: &Transaction<'_>,
    target: DocTarget,
    scope_id: Option<Uuid>,
    revision_id: Uuid,
    op_id: OpId,
    now: UtcMs,
) -> Result<(), AppError> {
    tx.execute(
        "UPDATE docs SET updated_utc_ms = ?2 WHERE doc_id = ?1",
        params![target.doc_id.to_bytes(), now],
    )?;
    append_core_event(
        tx,
        &NewCoreEvent {
            event_kind: "doc.saved",
            scope_id,
            context_id: Some(target.context_id.0),
            object_id: Some(target.doc_id.0),
            object_kind: Some("doc"),
            payload: Some(&json!({ "revision_id": revision_id, "op_id": op_id })),
        },
        now,
    )?;
    Ok(())
}

/// Doc còn nội dung và đúng loại. Loại khác, Doc thiếu hoặc đã xóa vĩnh viễn trả `notfound.object`.
fn require_doc_kind(conn: &Connection, doc_id: DocId, kind: &str) -> Result<(), AppError> {
    let valid: bool = conn
        .prepare_cached(
            "SELECT EXISTS (SELECT 1 FROM docs d JOIN objects o ON o.object_id = d.doc_id
             WHERE d.doc_id = ?1 AND d.doc_kind = ?2 AND o.presence = 'present'
               AND o.lifecycle <> 'purged_stub')",
        )?
        .query_row(params![doc_id.to_bytes(), kind], |row| row.get(0))?;
    if !valid {
        return Err(AppError::new("notfound.object"));
    }
    Ok(())
}

/// Tạo Doc trắng và ghi `doc.created` trong giao dịch của bên gọi.
/// Lỗi `notfound.*` báo ngữ cảnh không dùng được, `conflict.state` báo dùng lại mã thao tác sai đích.
/// Bên gọi quyết định commit hay rollback cả Doc và thay đổi đi cùng.
pub fn create_doc(tx: &Transaction<'_>, req: EdDocCreateReq) -> Result<EdDocCreateRes, AppError> {
    create_doc_in_transaction(tx, req, false)
}

/// Tạo Bản thảo có sẵn nội dung trong giao dịch của bên gọi, kèm một lượt ghi duy nhất sau Doc trắng.
/// Mọi đoạn nhận ID mới, để Doc nguồn và Bản thảo không trùng ID đoạn. Không mở lại Bản thảo trống.
/// Bên gọi phải tự nhận lượt gửi lại trước khi gọi: Doc đã có theo `op_id` trả `conflict.state`, vì ghi
/// tiếp sẽ đè lên chữ tác giả đã gõ. Doc không thuộc loại `prose` trả `input.invalid`.
pub fn create_filled_draft(
    tx: &Transaction<'_>,
    req: EdDocCreateReq,
    mut content: Value,
) -> Result<DocTarget, AppError> {
    if req.doc_kind != DocKind::Prose {
        return Err(AppError::new("input.invalid").with_detail("Only a prose doc can be prefilled"));
    }
    let (op_id, context_id) = (req.op_id, req.context_id);
    if creation_recorded(tx, &req, DocId(op_id.0))? {
        return Err(op_conflict());
    }
    let created = create_doc(tx, req)?;
    let target = DocTarget {
        context_id,
        doc_id: created.doc_id,
    };
    let blank = n4_versions::read_working_revision(tx, context_id, target.doc_id)?;
    renew_block_ids(&mut content);
    // Doc vừa tạo trong giao dịch này nên chưa thể có neo nào cần dò.
    Editor::write_doc(
        tx,
        DocWrite {
            op_id,
            target,
            expected_rev: blank.revision_id,
            save_kind: SaveKind::Manual,
            content,
        },
        false,
        &[],
        utc_now,
    )?;
    Ok(target)
}

// Chỉ đi theo `content`: dấu định dạng và liên kết nằm ở `marks`, có ID thì là ID của đích.
fn renew_block_ids(node: &mut Value) {
    if let Some(id) = node.pointer_mut("/attrs/id") {
        *id = json!(Uuid::new_v4());
    }
    if let Some(children) = node.get_mut("content").and_then(Value::as_array_mut) {
        children.iter_mut().for_each(renew_block_ids);
    }
}

fn create_doc_in_transaction(
    tx: &Transaction<'_>,
    req: EdDocCreateReq,
    reopen_empty_draft: bool,
) -> Result<EdDocCreateRes, AppError> {
    // Dùng ID thao tác làm ID Doc để nhận ra lần gửi lại ngay cả khi đã mở lại kho.
    let doc_id = DocId(req.op_id.0);
    let scope_id = read_context_scope(tx, req.context_id)?;
    // Nhận lại kết quả đã ghi trước khi kiểm đích của một lượt tạo mới.
    if creation_recorded(tx, &req, doc_id)? {
        return Ok(EdDocCreateRes {
            doc_id,
            reused: false,
        });
    }
    let volume = req
        .volume_id
        .map(|volume| {
            if req.doc_kind == DocKind::Body {
                let mut error = AppError::new("input.invalid")
                    .with_detail("A chapter body cannot be placed directly in a volume");
                error.fields = Some(vec![FieldError {
                    field: "volume_id".into(),
                    reason_key: "invalid".into(),
                }]);
                return Err(error);
            }
            require_draft_volume(tx, req.context_id, volume).map(|story| (story, volume))
        })
        .transpose()?;
    if reopen_empty_draft
        && req.title.is_empty()
        && req.doc_kind != DocKind::Body
        && let Some(doc_id) =
            empty_drafts::empty_draft(tx, req.context_id, req.doc_kind, req.volume_id)?
    {
        return Ok(EdDocCreateRes {
            doc_id,
            reused: true,
        });
    }
    let context = req.context_id;
    let created = create_new_doc(tx, req, scope_id, doc_id)?;
    if let Some((story, volume)) = volume {
        place_draft(tx, context, doc_id, story, Some(volume))?;
    }
    Ok(created)
}

fn creation_recorded(
    conn: &Connection,
    req: &EdDocCreateReq,
    doc_id: DocId,
) -> Result<bool, AppError> {
    let existing: Option<bool> = conn
        .query_row(
            "SELECT doc_kind = ?2 FROM docs WHERE doc_id = ?1",
            params![doc_id.to_bytes(), req.doc_kind.as_str()],
            |row| row.get(0),
        )
        .optional()?;
    match existing {
        Some(true)
            if n4_versions::has_doc_head(conn, req.context_id, doc_id)?
                && draft_volume(conn, req.context_id, doc_id)? == req.volume_id =>
        {
            Ok(true)
        }
        Some(_) => Err(op_conflict()),
        None => Ok(false),
    }
}

/// Đọc ngôn ngữ của chỗ chứa trong giao dịch tạo Doc. Kho cũ thiếu Thư viện
/// hoặc thiết lập rỗng dùng mặc định danh mục. Giá trị sai kiểu trả `db.integrity`.
pub(crate) fn default_doc_language(
    tx: &Connection,
    context: ContextId,
    volume: Option<VolumeId>,
) -> Result<String, AppError> {
    let (scope, library) = tx.query_row(
        "SELECT scope_id, (SELECT scope_id FROM scopes WHERE scope_kind = 'library')
         FROM contexts WHERE context_id = ?1",
        [context.to_bytes()],
        |row| {
            Ok((
                row.get::<_, [u8; 16]>(0)?,
                row.get::<_, Option<[u8; 16]>>(1)?,
            ))
        },
    )?;
    let target = library.map(|id| match volume {
        Some(volume) => ScopeTarget::Volume(volume),
        None if scope == id => ScopeTarget::Library(LibraryId::from_bytes(id)),
        None => ScopeTarget::Story(StoryId::from_bytes(scope)),
    });
    let mut value = read_scope_setting(tx, target, "lang.default")?;
    if value.as_str() == Some("") {
        value = read_scope_setting(tx, None, "lang.default")?;
    }
    value
        .as_str()
        .filter(|tag| !tag.is_empty())
        .map(str::to_owned)
        .ok_or_else(|| AppError::new("db.integrity").with_detail("Invalid lang.default"))
}

fn create_new_doc(
    tx: &Transaction<'_>,
    req: EdDocCreateReq,
    scope_id: Uuid,
    doc_id: DocId,
) -> Result<EdDocCreateRes, AppError> {
    let language_tag = if req.language_tag.is_empty() {
        default_doc_language(tx, req.context_id, req.volume_id)?
    } else {
        req.language_tag
    };
    let now = utc_now()?;
    insert_doc(
        tx,
        (doc_id, scope_id),
        (&req.title, req.doc_kind, &language_tag),
        now,
    )?;
    let blank = json!({
        "type": "doc",
        "content": [{"type": "paragraph", "attrs": {"id": Uuid::new_v4()}}],
    });
    let revision =
        n4_versions::initialize(tx, req.context_id, doc_id, scope_id, blank, false, now)?;
    publish_doc_created(tx, &revision, scope_id, req.op_id, now)?;
    Ok(EdDocCreateRes {
        doc_id,
        reused: false,
    })
}

/// Doc văn xuôi có sẵn nội dung đọc từ tệp của tác giả.
pub(in crate::foundation) struct ImportedDoc<'a> {
    pub context_id: ContextId,
    /// Phạm vi của ngữ cảnh, bên gọi đã kiểm còn hoạt động.
    pub scope_id: Uuid,
    pub title: &'a str,
    pub language_tag: &'a str,
    pub content: &'a n4_versions::PackedBlob,
    /// Tên của v1, ví dụ «Nhập từ Mua gio chuong.docx».
    pub label: &'a str,
}

/// Tạo Doc kèm nội dung đầu trong giao dịch của bên gọi; `op_id` là lượt nhập. Trả Doc và mốc đầu.
pub(in crate::foundation) fn create_imported_doc(
    tx: &Transaction<'_>,
    doc: &ImportedDoc<'_>,
    op_id: OpId,
    now: UtcMs,
) -> Result<(DocId, Uuid), AppError> {
    let doc_id = DocId::new();
    insert_doc(
        tx,
        (doc_id, doc.scope_id),
        (doc.title, DocKind::Prose, doc.language_tag),
        now,
    )?;
    let revision = n4_versions::initialize_imported(
        tx,
        doc.context_id,
        doc_id,
        doc.scope_id,
        (doc.content, doc.label),
        now,
    )?;
    publish_doc_created(tx, &revision, doc.scope_id, op_id, now)?;
    Ok((doc_id, revision.revision_id))
}

fn insert_doc(
    tx: &Transaction<'_>,
    (doc_id, scope_id): (DocId, Uuid),
    (title, kind, language_tag): (&str, DocKind, &str),
    now: UtcMs,
) -> Result<(), AppError> {
    create_object(tx, doc_id.0, "doc", Some(scope_id), now)?;
    tx.execute(
        "INSERT INTO docs (doc_id, title, doc_kind, language_tag, created_utc_ms, updated_utc_ms)
         VALUES (?1, ?2, ?3, ?4, ?5, ?5)",
        params![doc_id.to_bytes(), title, kind.as_str(), language_tag, now],
    )?;
    Ok(())
}

fn publish_doc_created(
    tx: &Transaction<'_>,
    revision: &n4_versions::Revision,
    scope_id: Uuid,
    op_id: OpId,
    now: UtcMs,
) -> Result<(), AppError> {
    append_core_event(
        tx,
        &NewCoreEvent {
            event_kind: "doc.created",
            scope_id: Some(scope_id),
            context_id: Some(revision.context_id.0),
            object_id: Some(revision.doc_id.0),
            object_kind: Some("doc"),
            payload: Some(&json!({ "revision_id": revision.revision_id, "op_id": op_id })),
        },
        now,
    )?;
    Ok(())
}

/// Phạm vi của ngữ cảnh còn mở để viết. Truyện đang ở Lưu trữ trả `notfound.archived`: cất Truyện không đổi trạng thái
/// của ngữ cảnh hay Doc bên trong (P-G31).
fn read_context_scope(conn: &Connection, context_id: ContextId) -> Result<Uuid, AppError> {
    let scope_id = read_context_owner(conn, context_id)?;
    let row = conn
        .query_row(
            "SELECT lifecycle, presence FROM objects WHERE object_id = ?1",
            [scope_id.as_bytes()],
            |row| Ok((scope_id, row.get(0)?, row.get(1)?)),
        )
        .optional()?;
    require_available(row).map_err(|error| match error.code.as_str() {
        "notfound.archived" => story_archived(scope_id),
        _ => error,
    })
}

/// Phạm vi của ngữ cảnh, kể cả khi Truyện đang ở Lưu trữ. Chỉ dùng cho lượt đọc mà phần sở hữu đã cho phép.
fn read_context_owner(conn: &Connection, context_id: ContextId) -> Result<Uuid, AppError> {
    let row = conn
        .query_row(
            "SELECT c.scope_id, o.lifecycle, o.presence
             FROM contexts AS c JOIN objects AS o ON o.object_id = c.context_id
             WHERE c.context_id = ?1",
            [context_id.to_bytes()],
            |row| Ok((row.get::<_, [u8; 16]>(0)?, row.get(1)?, row.get(2)?)),
        )
        .optional()?;
    require_available(row).map(Uuid::from_bytes)
}

/// Ngôn ngữ hiện tại của Doc. Doc không có trả `notfound.object`.
pub(super) fn read_doc_language(conn: &Connection, doc_id: DocId) -> Result<String, AppError> {
    conn.query_row(
        "SELECT language_tag FROM docs WHERE doc_id = ?1",
        [doc_id.to_bytes()],
        |row| row.get(0),
    )
    .optional()?
    .ok_or_else(|| AppError::new("notfound.object"))
}

fn read_doc_scope(conn: &Connection, doc_id: DocId) -> Result<Option<Uuid>, AppError> {
    let row = conn
        .query_row(
            "SELECT owner_scope_id, lifecycle, presence
             FROM objects WHERE object_id = ?1 AND kind = 'doc'",
            [doc_id.to_bytes()],
            |row| Ok((row.get::<_, Option<[u8; 16]>>(0)?, row.get(1)?, row.get(2)?)),
        )
        .optional()?;
    require_available(row).map(|scope| scope.map(Uuid::from_bytes))
}

fn require_available<T>(row: Option<(T, String, String)>) -> Result<T, AppError> {
    match row {
        Some((_, lifecycle, _)) if lifecycle == "archived" => {
            Err(AppError::new("notfound.archived"))
        }
        Some((value, lifecycle, presence)) if lifecycle == "active" && presence == "present" => {
            Ok(value)
        }
        _ => Err(AppError::new("notfound.object")),
    }
}

fn op_conflict() -> AppError {
    AppError::new("conflict.state").with_detail("op_id already belongs to a different request")
}

fn utc_now() -> Result<UtcMs, AppError> {
    let elapsed = SystemTime::now().duration_since(UNIX_EPOCH);
    let millis = match elapsed {
        Ok(duration) => duration.as_millis() as i128,
        Err(error) => -(error.duration().as_millis() as i128),
    };
    UtcMs::try_from(millis)
        .map_err(|error| AppError::new("internal.bug").with_detail(error.to_string()))
}

#[cfg(test)]
mod tests;
