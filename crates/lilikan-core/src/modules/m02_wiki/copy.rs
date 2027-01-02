//! Bản sao Wiki độc lập trong Truyện, cùng giao dịch với dấu nguồn N1.
use super::{
    PROFILE_KIND,
    citations::copy_citations,
    invalid,
    lifecycle::resolve_profile_in,
    profile::{emit_profile_changed, read_head},
    profile_scope,
    scope::require_story,
    section::copy_bodies,
};
use crate::{
    common::{UtcMs, error::AppError, id::OpId, tag_name::normalized_name},
    contracts::profile_merge::ProfileTakeOverHook,
    foundation::n1_vault::{
        object_registry::create_object,
        provenance::{NewProvenance, ProvenanceOperation, list_provenance, record_provenance},
        storage::{DbFile, Vault},
    },
};
use rusqlite::{OptionalExtension, Transaction, params};
use std::collections::BTreeMap;
use uuid::Uuid;

mod fields;
mod take_over;
#[cfg(test)]
pub(super) use take_over::AFTER_COPY;
pub use take_over::{MovedUses, preview_take_over, undo_take_over};

/// Kết quả sao chép và những giá trị không mang được sang Truyện.
#[derive(Debug)]
pub struct CopyReport {
    /// ID hồ sơ mới, ổn định khi gửi lại.
    pub id: Uuid,
    /// Phân biệt lượt tạo không bỏ gì với lượt gửi lại không có báo cáo.
    pub outcome: CopyOutcome,
    /// Số chỗ bản sao đã nhận. Trống khi không yêu cầu nhận, và khi gửi lại.
    pub moved: Option<MovedUses>,
}

/// Chỉ lượt đầu có dữ liệu về phần bỏ qua.
#[derive(Debug)]
pub enum CopyOutcome {
    /// Đã tạo hồ sơ trong giao dịch này.
    Created(Omissions),
    /// Gửi lại cùng yêu cầu. Không dựng lại báo cáo từ nguồn có thể đã đổi.
    Replayed,
}

/// Phần không chép được khi tạo hồ sơ. Mỗi đích, mỗi trường có một dòng dù bị bỏ ở nhiều chỗ.
#[derive(Debug, Default)]
pub struct Omissions {
    /// Đích ngoài phạm vi hoặc không còn khả dụng.
    pub omitted_refs: Vec<OmittedRef>,
    /// Trường không tương thích ở đích.
    pub omitted_fields: Vec<OmittedField>,
    /// Nguồn nằm ngoài Truyện đích, hoặc của trường không chép được.
    pub omitted_citations: Vec<Uuid>,
}

impl Omissions {
    fn omit(&mut self, id: Uuid, title: String) {
        if !self.omitted_refs.iter().any(|omitted| omitted.id == id) {
            self.omitted_refs.push(OmittedRef { id, title });
        }
    }
}

/// Một hồ sơ mà bản sao không tham chiếu tới được.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct OmittedRef {
    /// ID hồ sơ.
    pub id: Uuid,
    /// Tên lúc sao chép, trống khi hồ sơ đã xóa vĩnh viễn.
    pub title: String,
}

/// Một trường mà Truyện đích đã định nghĩa khác kiểu.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct OmittedField {
    /// Mã trường.
    pub code: String,
    /// Tên trường ở nguồn.
    pub name: String,
}

struct Copy<'a> {
    tx: &'a Transaction<'a>,
    source: Uuid,
    owner: Uuid,
    story: Uuid,
    id: Uuid,
    now: UtcMs,
}

/// Chép từ Thư viện hoặc Truyện khác. Cùng phạm vi trả `input.invalid`, Wiki tắt trả
/// `module.off`, hồ sơ đang ở Lưu trữ trả `conflict.state`. Bài viết của mục thành Doc mới của
/// bản sao.
/// Gửi lại trả ID đã tạo, chỉ lượt ghi đầu báo các phần đã bỏ.
pub fn copy_profile(
    vault: &Vault,
    op_id: OpId,
    source: Uuid,
    story: Uuid,
    now: UtcMs,
) -> Result<CopyReport, AppError> {
    copy(vault, op_id, source, story, None, now)
}

/// Như [`copy_profile`], rồi chuyển mọi chỗ của Truyện đang trỏ hồ sơ Dùng chung sang bản sao và thôi
/// dùng bản chung, trong cùng giao dịch. `hooks` chuyển chỗ của mô-đun khác. Nguồn không thuộc Thư viện
/// trả `input.invalid`.
pub fn copy_and_take_over(
    vault: &Vault,
    op_id: OpId,
    source: Uuid,
    story: Uuid,
    now: UtcMs,
    hooks: &[&dyn ProfileTakeOverHook],
) -> Result<CopyReport, AppError> {
    copy(vault, op_id, source, story, Some(hooks), now)
}

fn copy(
    vault: &Vault,
    op_id: OpId,
    source: Uuid,
    story: Uuid,
    take_over: Option<&[&dyn ProfileTakeOverHook]>,
    now: UtcMs,
) -> Result<CopyReport, AppError> {
    vault.write(DbFile::Workspace, |tx| {
        require_story(tx, story)?;
        let id = op_id.0;
        // Dấu nguồn lưu ID yêu cầu ban đầu để nhận ra lượt gửi lại kể cả sau gộp hoặc hoàn tác.
        if let Some(matches) = tx
            .query_row(
                "SELECT owner_scope_id IS ?2 AND kind=?3 FROM objects WHERE object_id=?1",
                params![id.as_bytes(), story.as_bytes(), PROFILE_KIND],
                |r| r.get::<_, bool>(0),
            )
            .optional()?
        {
            if matches
                && list_provenance(tx, id)?.iter().any(|p| {
                    p.operation_kind == "copy"
                        && p.operation_id == Some(op_id)
                        && p.source_object_id == Some(source)
                })
                && take_over::recorded(tx, id)?.is_some() == take_over.is_some()
            {
                return Ok(CopyReport {
                    id,
                    outcome: CopyOutcome::Replayed,
                    moved: None,
                });
            }
            return Err(AppError::new("conflict.state").with_detail("Copy operation already used"));
        }
        let current = resolve_profile_in(tx, source)?;
        let owner = profile_scope(tx, current)?;
        if owner == story {
            return Err(invalid("scope_id"));
        }
        if take_over.is_some() {
            take_over::require_shared(tx, owner)?;
        }
        if read_head(tx, current)?.archived {
            return Err(AppError::new("conflict.state").with_detail("Wiki profile is archived"));
        }
        let copy = Copy {
            tx,
            source: current,
            owner,
            story,
            id,
            now,
        };
        create_object(tx, id, PROFILE_KIND, Some(story), now)?;
        let names = copy.profile()?;
        copy_bodies(vault, tx, (current, owner), (id, story), now)?;
        let mut omissions = Omissions::default();
        let fields = copy.fields(&mut omissions)?;
        omissions.omitted_citations = copy_citations(tx, current, id, story, &fields)?;
        copy.tags()?;
        record_provenance(
            tx,
            &NewProvenance {
                dest_object_id: id,
                source_object_id: source,
                source_kind: PROFILE_KIND,
                source_vault_id: None,
                source_revision_id: None,
                operation_kind: ProvenanceOperation::Copy,
                operation_id: op_id,
                recorded_utc_ms: now,
            },
        )?;
        let moved = take_over
            .map(|hooks| copy.take_over(op_id, &names, hooks))
            .transpose()?;
        emit_profile_changed(tx, op_id, story, id, now)?;
        Ok(CopyReport {
            id,
            outcome: CopyOutcome::Created(omissions),
            moved,
        })
    })
}

impl Copy<'_> {
    /// Trả cặp tên ở nguồn và tên vừa chép.
    fn profile(&self) -> Result<BTreeMap<Uuid, Uuid>, AppError> {
        let src = self.source.as_bytes();
        let dst = self.id.as_bytes();
        self.tx.execute(
            "INSERT INTO wiki_profiles(profile_id, title, summary, created_utc_ms, updated_utc_ms)
             SELECT ?2, title, summary, ?3, ?3 FROM wiki_profiles WHERE profile_id = ?1",
            params![src, dst, self.now],
        )?;
        // Chỉ mang danh mục được dùng. Tôn trọng định nghĩa có sẵn của Truyện.
        for sql in [
            "INSERT INTO wiki_type_catalog(scope_id, type_code, name, builtin, hidden)
             SELECT ?2, type_code, name, builtin, hidden FROM wiki_type_catalog WHERE scope_id = ?1
             AND type_code IN (SELECT type_code FROM wiki_profile_types WHERE profile_id = ?3)
             ON CONFLICT(scope_id, type_code) DO NOTHING",
            "INSERT INTO wiki_section_catalog(scope_id, section_code, name, applies_to, feature_key,
             builtin, sort)
             SELECT ?2, section_code, name, applies_to, feature_key, builtin, sort
             FROM wiki_section_catalog WHERE scope_id = ?1
             AND section_code IN (SELECT section_code FROM wiki_sections WHERE profile_id = ?3)
             ON CONFLICT(scope_id, section_code) DO NOTHING",
        ] {
            self.tx.execute(sql, params![self.owner.as_bytes(), self.story.as_bytes(), src])?;
        }
        self.tx.execute(
            "INSERT INTO wiki_profile_types(profile_id, type_code) SELECT ?2, type_code
             FROM wiki_profile_types WHERE profile_id = ?1",
            params![src, dst],
        )?;
        self.tx.execute(
            "INSERT INTO wiki_sections(profile_id, section_code, position, collapsed, name,
             parent_section_code, hidden)
             SELECT ?2, section_code, position, collapsed, name, parent_section_code, hidden
             FROM wiki_sections WHERE profile_id = ?1",
            params![src, dst],
        )?;
        let mut copied = BTreeMap::new();
        let mut names = self
            .tx
            .prepare("SELECT name_id FROM wiki_names WHERE profile_id=?1")?;
        for row in names.query_map([src], |r| r.get(0).map(Uuid::from_bytes))? {
            let (old, new) = (row?, Uuid::new_v4());
            self.tx.execute(
                "INSERT INTO wiki_names(name_id, profile_id, language_tag, name_text, name_role,
                 review_code)
                 SELECT ?2, ?3, language_tag, name_text, name_role, review_code FROM wiki_names
                 WHERE name_id = ?1",
                params![old.as_bytes(), new.as_bytes(), dst],
            )?;
            copied.insert(old, new);
        }
        Ok(copied)
    }

    fn tags(&self) -> Result<(), AppError> {
        // Cả hai phía đọc theo byte để tên đầu mỗi nhóm luôn thắng, kể cả gói nạp tên thô.
        let mut known = BTreeMap::new();
        let mut tags = self.tx.prepare(
            "SELECT tag_id, name FROM wiki_tags WHERE scope_id = ?1 ORDER BY name COLLATE BINARY",
        )?;
        let read = |r: &rusqlite::Row<'_>| {
            Ok((
                r.get::<_, [u8; 16]>(0)?,
                normalized_name(&r.get::<_, String>(1)?),
            ))
        };
        for row in tags.query_map([self.story.as_bytes()], read)? {
            let (id, key) = row?;
            known.entry(key).or_insert(id);
        }
        let mut source = self.tx.prepare(
            "SELECT tag_id, name FROM wiki_tags JOIN wiki_tag_links USING(tag_id)
             WHERE profile_id = ?1 ORDER BY name COLLATE BINARY",
        )?;
        for row in source.query_map([self.source.as_bytes()], read)? {
            let (old, key) = row?;
            let id = match known.entry(key) {
                std::collections::btree_map::Entry::Occupied(entry) => *entry.get(),
                std::collections::btree_map::Entry::Vacant(entry) => {
                    let id = *Uuid::new_v4().as_bytes();
                    self.tx
                        .execute("INSERT INTO wiki_tags(tag_id, scope_id, name, color, builtin, hidden)
                             SELECT ?2, ?3, name, color, builtin, hidden FROM wiki_tags WHERE tag_id = ?1", params![old, id, self.story.as_bytes()])?;
                    *entry.insert(id)
                }
            };
            self.tx.execute("INSERT INTO wiki_tag_links(profile_id, tag_id) VALUES(?1, ?2) ON CONFLICT(profile_id,
                 tag_id) DO NOTHING", params![self.id.as_bytes(), id])?;
        }
        Ok(())
    }
}
