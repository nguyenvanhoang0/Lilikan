//! Chọn phạm vi theo 17 §6.10. Sự kiện chỉ quyết định thứ tự.
use super::{Backup, DbFile, PackageScope, Uuid};
use crate::{
    common::{
        error::AppError,
        id::{DocId, StoryId},
    },
    foundation::{
        n1_vault::object_registry::has_other_story_objects, n3_editor::is_empty_doc,
        n6_framework::configuration::has_story_overrides,
    },
};

impl Backup<'_> {
    /// Liệt kê Truyện và bản thảo độc lập sau khi mở Viết tiếp, kể cả khi thiếu sự kiện.
    /// Trả lỗi db.* nếu không đọc được ảnh chụp Workspace.
    pub fn automatic_scopes(&self) -> Result<Vec<PackageScope>, AppError> {
        self.vault.read_transaction(DbFile::Workspace, |tx| {
            let mut query = tx.prepare(
                "WITH recent AS (
                  SELECT scope_id AS id, seq FROM core_events
                  UNION ALL SELECT object_id, seq FROM core_events
                  ), last_edit AS (SELECT id, MAX(seq) AS seq FROM recent GROUP BY id),
                  candidates AS (
                  SELECT s.story_id AS id, 1 AS story, c.context_id AS root,
                  s.title='' AND s.description IS NULL AND s.cover_asset_id IS NULL
                  AND o.lifecycle='active' AND o.presence='present'
                  AND r.lifecycle='active' AND r.presence='present' AS blank
                  FROM stories s JOIN objects o ON o.object_id=s.story_id
                  LEFT JOIN contexts c ON c.scope_id=s.story_id AND c.context_kind='main'
                  LEFT JOIN objects r ON r.object_id=c.context_id
                  WHERE o.lifecycle <> 'purged_stub'
                  UNION ALL
                  SELECT d.doc_id,0,NULL,0 FROM docs d
                  JOIN objects o ON o.object_id=d.doc_id JOIN scopes s ON s.scope_id=o.owner_scope_id
                  WHERE s.scope_kind='library' AND d.doc_kind <> 'body' AND o.lifecycle <> 'purged_stub'
                  )
                  SELECT id,story,root,coalesce(blank,0) FROM candidates LEFT JOIN last_edit USING(id)
                  ORDER BY seq DESC,id",
            )?;
            let mut rows = query.query([])?;
            let mut scopes = Vec::new();
            while let Some(row) = rows.next()? {
                let id = Uuid::from_bytes(row.get(0)?);
                if row.get::<_, bool>(1)? {
                    if row.get::<_, bool>(3)?
                        && let Some(root) = row.get::<_, Option<[u8; 16]>>(2)?
                        && !has_other_story_objects(tx, id, Uuid::from_bytes(root))?
                        && !has_story_overrides(tx, StoryId(id))?
                    {
                        continue;
                    }
                    scopes.push(PackageScope::Story(id));
                } else if !is_empty_doc(tx, DocId(id))? {
                    scopes.push(PackageScope::LibraryItem(id));
                }
            }
            Ok(scopes)
        })
    }
}
