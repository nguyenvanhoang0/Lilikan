//! Kho có Chương 14 đầy dữ liệu của mọi mô-đun, mỗi loại hàng có ở cả hai nửa.

use std::{collections::BTreeMap, fs, path::PathBuf};

pub use lilikan_core::{
    common::{error::AppError, id::*},
    contracts::text_move::{SplitCounts, TextMoveHook},
    foundation::{
        n1_vault::{
            object_registry::create_object,
            storage::{DbFile, Vault},
        },
        n2_library::*,
        n3_editor::{
            DocTarget, EdDocOpenReq, EdDocSaveReq, Editor, NoteAnchorSave, SaveKind,
            anchor::{self, AnchorRange, Boundary},
        },
    },
    modules::{
        m01_idea::IdeaTextMove,
        m02_wiki::{WikiAnchorSave, WikiTextMove},
        m03_rel::RelationTextMove,
        m04_tl::{TimelineAnchorSave, TimelineReadProvider, TimelineTextMove},
        m05_cal::SceneTimeReviews,
        m06_prop::{PropositionPlaces, PropositionTextMove},
        m07_facts::{FactsShift, FactsTextMove},
        m10_tr::TranslationTextMove,
    },
};
pub use rusqlite::{Connection, Transaction, params, types::Value as Cell};
pub use serde_json::{Value, json};
pub use uuid::Uuid;

/// Đủ điểm nối như `module_hooks.rs` của adapter.
pub const HOOKS: &[&dyn TextMoveHook] = &[
    &IdeaTextMove,
    &WikiTextMove,
    &RelationTextMove,
    &TimelineTextMove,
    &PropositionTextMove,
    &FactsTextMove,
    &TranslationTextMove,
];
pub const PARAGRAPHS: usize = 12;
/// 30 ký tự mỗi đoạn, không kể số đoạn đứng đầu hai chữ số.
pub const TEXT: &str = "Hạnh nhóm bếp đợi ông Sáu về.";

pub fn narrative<'a>() -> [&'a dyn NarrativeChangeHook; 3] {
    const PROPOSITIONS: PropositionPlaces<'static, TimelineReadProvider> = PropositionPlaces {
        timeline: &TimelineReadProvider,
        hide: None,
    };
    const FACTS: FactsShift<'static> = FactsShift(&TimelineReadProvider);
    const TIMES: SceneTimeReviews<'static> = SceneTimeReviews(&TimelineReadProvider);
    [&PROPOSITIONS, &FACTS, &TIMES]
}

pub fn paragraph(id: &str, text: &str) -> Value {
    json!({"type": "paragraph", "attrs": {"id": id}, "content": [{"type": "text", "text": text}]})
}

pub fn text_of(content: &Value) -> String {
    content["content"]
        .as_array()
        .unwrap()
        .iter()
        .flat_map(|block| block["content"].as_array().into_iter().flatten())
        .map(|inline| inline["text"].as_str().unwrap_or("\n"))
        .collect()
}

struct Dir(PathBuf);

impl Drop for Dir {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

pub struct Book {
    pub vault: Vault,
    pub editor: Editor,
    pub story: StoryId,
    pub context: ContextId,
    /// Chương 14 và Chương đứng sau nó lúc đầu.
    pub first: ChapterId,
    pub next: ChapterId,
    pub target: DocTarget,
    pub profile: Uuid,
    pub idea: Uuid,
    timeline: Uuid,
    dir: Dir,
}

/// Một vùng trong Chương 14, theo số đoạn và vị trí ký tự.
pub type Range = ((usize, i64), (usize, i64));

impl Book {
    pub fn new() -> Self {
        let dir = Dir(std::env::temp_dir().join(format!("lilikan-a99-{}", Uuid::new_v4())));
        fs::create_dir(&dir.0).unwrap();
        let vault = Vault::open(dir.0.join("workspace")).unwrap();
        vault
            .write(DbFile::Workspace, |tx| {
                let version: i64 = tx.pragma_query_value(None, "user_version", |r| r.get(0))?;
                tx.execute(
                    "INSERT INTO vault_info (singleton, vault_id, format_version, created_utc_ms,
                         created_app_version) VALUES (1, ?1, ?2, 1, '0.1.0')",
                    params![Uuid::new_v4().as_bytes(), version],
                )?;
                Ok(())
            })
            .unwrap();
        let editor = Editor::new_with_anchor_hooks(
            vault.clone(),
            vec![Box::new(WikiAnchorSave), Box::new(TimelineAnchorSave)],
        );
        let story = lib_story_create(&vault, LibStoryCreateReq { op_id: OpId::new() }, 1)
            .unwrap()
            .story_id;
        let context = lib_story_get(&vault, LibStoryGetReq { story_id: story })
            .unwrap()
            .context_id;
        let mut book = Self {
            vault,
            editor,
            story,
            context,
            first: ChapterId(Uuid::nil()),
            next: ChapterId(Uuid::nil()),
            target: DocTarget {
                context_id: context,
                doc_id: DocId(Uuid::nil()),
            },
            profile: Uuid::nil(),
            idea: Uuid::nil(),
            timeline: Uuid::nil(),
            dir,
        };
        let (before, _) = book.chapter("Mưa đầu mùa.");
        let (first, doc) = book.chapter("x");
        let (next, _) = book.chapter("Ghe về bến.");
        assert_ne!(before, first);
        (book.first, book.next, book.target.doc_id) = (first, next, doc);
        let blocks = (0..PARAGRAPHS)
            .map(|n| paragraph(&format!("p{n}"), &format!("{n:02} {TEXT}")))
            .collect::<Vec<_>>();
        book.write(json!({"type": "doc", "content": blocks}));
        book.timeline = Uuid::new_v4();
        book.sql(
            "INSERT INTO tl_timelines (context_id, timeline_id, timeline_kind, name)
             VALUES (?1, ?2, 'story', 'Mạch')",
            params![book.context.to_bytes(), book.timeline.as_bytes()],
        );
        book.profile = book.object("wiki_profile");
        book.idea = book.object("idea");
        book.sql(
            "INSERT INTO wiki_profiles (profile_id, title, created_utc_ms, updated_utc_ms)
             VALUES (?1, 'Ông Sáu', 1, 1)",
            params![book.profile.as_bytes()],
        );
        book.sql(
            "INSERT INTO ideas (idea_id, title, created_utc_ms, updated_utc_ms)
             VALUES (?1, 'Giấu thư', 1, 1)",
            params![book.idea.as_bytes()],
        );
        book
    }

    pub fn workspace_root(&self) -> &std::path::Path {
        &self.dir.0
    }

    pub fn chapter(&self, text: &str) -> (ChapterId, DocId) {
        let created = lib_chapter_create(
            &self.vault,
            LibChapterCreateReq {
                op_id: OpId::new(),
                story_id: self.story,
                volume_id: None,
                context_id: None,
            },
            1,
        )
        .unwrap();
        let target = DocTarget {
            doc_id: created.doc_id,
            context_id: self.context,
        };
        self.save(
            target,
            json!({"type": "doc", "content": [paragraph("q0", text)]}),
        );
        (created.chapter_id, created.doc_id)
    }

    pub fn open(&self, target: DocTarget) -> (Uuid, Value) {
        let opened = self
            .editor
            .ed_doc_open(EdDocOpenReq {
                target,
                pane_id: "main".into(),
                is_main_pane: false,
                workspace_key: None,
                continue_writing: false,
            })
            .unwrap();
        (opened.revision_id, opened.content)
    }

    pub fn save(&self, target: DocTarget, content: Value) -> Uuid {
        let edit_token = self.editor.acquire_edit_rights(target, "main").unwrap();
        let saved = self
            .editor
            .ed_doc_save(EdDocSaveReq {
                op_id: OpId::new(),
                target,
                pane_id: "main".into(),
                edit_token,
                expected_rev: self.open(target).0,
                save_kind: SaveKind::Manual,
                content,
            })
            .unwrap();
        self.editor.release_edit_rights(edit_token).unwrap();
        saved.revision_id
    }

    pub fn write(&self, content: Value) -> Uuid {
        self.save(self.target, content)
    }

    /// Lưu qua điểm nối của ghi chú, như app thật.
    pub fn save_with_notes(&self, content: Value) {
        let edit_token = self
            .editor
            .acquire_edit_rights(self.target, "main")
            .unwrap();
        let req = EdDocSaveReq {
            op_id: OpId::new(),
            target: self.target,
            pane_id: "main".into(),
            edit_token,
            expected_rev: self.open(self.target).0,
            save_kind: SaveKind::Manual,
            content,
        };
        self.editor
            .ed_doc_save_with_hooks(req, &[&NoteAnchorSave])
            .unwrap();
        self.editor.release_edit_rights(edit_token).unwrap();
    }

    pub fn tx<T>(&self, write: impl FnOnce(&Transaction<'_>) -> Result<T, AppError>) -> T {
        self.vault.write(DbFile::Workspace, write).unwrap()
    }

    pub fn sql(&self, sql: &str, values: impl rusqlite::Params) {
        self.tx(|tx| {
            assert_eq!(tx.execute(sql, values)?, 1, "{sql}");
            Ok(())
        });
    }

    pub fn rows(&self, sql: &str) -> Vec<Vec<Cell>> {
        self.vault
            .read(DbFile::Workspace, |db| {
                let mut statement = db.prepare(sql)?;
                let width = statement.column_count();
                let rows =
                    statement.query_map([], |row| (0..width).map(|i| row.get(i)).collect())?;
                Ok(rows.collect::<Result<_, _>>()?)
            })
            .unwrap()
    }

    pub fn count(&self, sql: &str) -> i64 {
        match self.rows(sql)[0][0] {
            Cell::Integer(n) => n,
            ref other => panic!("{other:?}"),
        }
    }

    pub fn object(&self, kind: &str) -> Uuid {
        let id = Uuid::new_v4();
        self.tx(|tx| create_object(tx, id, kind, Some(self.story.0), 1));
        id
    }

    /// Neo trên mốc đang viết của Chương 14.
    pub fn anchor(&self, owner: &str, role: &str, (start, end): Range) -> Uuid {
        let at = |(index, offset): (usize, i64)| Boundary {
            paragraph_id: format!("p{index}"),
            offset,
        };
        let range = AnchorRange {
            revision_id: self.open(self.target).0,
            start: at(start),
            end: at(end),
        };
        self.tx(|tx| anchor::create(tx, self.target, role, owner, &range, 1))
    }

    pub fn scene(&self, range: Range) -> Uuid {
        let (scene, part) = (self.object("tl_scene"), Uuid::new_v4());
        self.sql(
            "INSERT INTO tl_scenes (context_id, scene_id, timeline_id, title, created_utc_ms)
             VALUES (?1, ?2, ?3, 'Bếp', 1)",
            params![
                self.context.to_bytes(),
                scene.as_bytes(),
                self.timeline.as_bytes()
            ],
        );
        let anchor = self.anchor("m04_tl", "prose", range);
        self.sql(
            "INSERT INTO tl_scene_parts (context_id, scene_id, scene_part_id, part_order,
                 prose_anchor_id, prose_binding_no) VALUES (?1, ?2, ?3, 1, ?4, 1)",
            params![
                self.context.to_bytes(),
                scene.as_bytes(),
                part.as_bytes(),
                anchor.as_bytes()
            ],
        );
        scene
    }

    pub fn link(&self, range: Range) -> Uuid {
        let (id, anchor) = (Uuid::new_v4(), self.anchor("m02_wiki", "name", range));
        self.sql(
            "INSERT INTO wiki_text_links (link_id, profile_id, context_id, anchor_id, binding_no,
                 confirm_code, created_utc_ms) VALUES (?1, ?2, ?3, ?4, 1, 'confirmed', 1)",
            params![
                id.as_bytes(),
                self.profile.as_bytes(),
                self.context.to_bytes(),
                anchor.as_bytes()
            ],
        );
        id
    }

    pub fn citation(&self, range: Range) -> Uuid {
        let (id, anchor) = (Uuid::new_v4(), self.anchor("m02_wiki", "citation", range));
        self.sql(
            "INSERT INTO wiki_citations (citation_id, profile_id, doc_id, anchor_id, binding_no)
             VALUES (?1, ?2, ?3, ?4, 1)",
            params![
                id.as_bytes(),
                self.profile.as_bytes(),
                self.target.doc_id.to_bytes(),
                anchor.as_bytes()
            ],
        );
        id
    }

    pub fn idea_use(&self, range: Range) -> Uuid {
        let (id, anchor) = (Uuid::new_v4(), self.anchor("m01_idea", "use", range));
        self.sql(
            "INSERT INTO idea_uses (use_id, idea_id, context_id, target_id, target_kind, use_code,
                 anchor_id, binding_no, operation_id, created_utc_ms)
             VALUES (?1, ?2, ?3, ?4, 'chapter', 'used', ?5, 1, ?1, 1)",
            params![
                id.as_bytes(),
                self.idea.as_bytes(),
                self.context.to_bytes(),
                self.first.to_bytes(),
                anchor.as_bytes()
            ],
        );
        id
    }

    pub fn doc_note(&self, range: Range) -> Uuid {
        let (id, anchor) = (Uuid::new_v4(), self.anchor("n3", "note", range));
        self.sql(
            "INSERT INTO doc_notes (note_id, doc_id, context_id, anchor_id, body, created_utc_ms,
                 updated_utc_ms) VALUES (?1, ?2, ?3, ?4, 'xem lại', 1, 1)",
            params![
                id.as_bytes(),
                self.target.doc_id.to_bytes(),
                self.context.to_bytes(),
                anchor.as_bytes()
            ],
        );
        id
    }

    pub fn chapter_note(&self, range: Range) -> Uuid {
        let (id, anchor) = (Uuid::new_v4(), self.anchor("n1", "note", range));
        self.sql(
            "INSERT INTO chapter_notes (note_id, context_id, chapter_id, anchor_id, binding_no,
                 body, created_utc_ms, updated_utc_ms) VALUES (?1, ?2, ?3, ?4, 1, 'Lan góp ý', 1, 1)",
            params![
                id.as_bytes(),
                self.context.to_bytes(),
                self.first.to_bytes(),
                anchor.as_bytes()
            ],
        );
        id
    }

    pub fn point(&self, paragraph: usize, offset: i64) -> ChapterSplitPoint {
        ChapterSplitPoint {
            context_id: self.context,
            doc_id: self.target.doc_id,
            expected_rev: self.open(self.target).0,
            paragraph_id: format!("p{paragraph}"),
            offset,
        }
    }

    pub fn preview(&self, paragraph: usize, offset: i64) -> LibChapterSplitPreviewRes {
        let req = LibChapterSplitPreviewReq {
            point: self.point(paragraph, offset),
        };
        lib_chapter_split_preview(&self.vault, &req, HOOKS).unwrap()
    }

    pub fn split(&self, paragraph: usize, offset: i64) -> (OpId, LibChapterSplitRes) {
        let req = LibChapterSplitReq {
            op_id: OpId::new(),
            point: self.point(paragraph, offset),
        };
        let res = lib_chapter_split(&self.editor, &req, 50, HOOKS, &narrative()).unwrap();
        self.assert_intact();
        (req.op_id, res)
    }

    pub fn undo(&self, split_op_id: OpId) -> Result<LibChapterSplitUndoRes, AppError> {
        let req = LibChapterSplitUndoReq {
            op_id: OpId::new(),
            split_op_id,
        };
        let res = lib_chapter_split_undo(&self.editor, req, 60, HOOKS, &narrative());
        self.assert_intact();
        res
    }

    pub fn assert_intact(&self) {
        assert_eq!(
            self.rows("PRAGMA foreign_key_check"),
            Vec::<Vec<Cell>>::new()
        );
    }

    /// Mọi hàng của mọi bảng nói lên trạng thái của Chương, không kể lịch sử của chính lượt chia và các
    /// mốc đã lưu. Đầu Doc trỏ mốc mới nên so riêng bằng nội dung.
    pub fn dump(&self) -> BTreeMap<String, Vec<Vec<Cell>>> {
        const HISTORY: [&str; 12] = [
            // Bộ đếm lượt ghi của kho, lượt nào cũng tăng.
            "workspace_marks",
            "objects",
            "core_events",
            "structure_ops",
            "structure_op_items",
            "doc_revisions",
            "content_blobs",
            "doc_heads",
            "doc_version_tips",
            "docs",
            "sqlite_sequence",
            "schema_migrations",
        ];
        self.rows("SELECT name FROM sqlite_schema WHERE type = 'table' ORDER BY name")
            .into_iter()
            .filter_map(|row| match &row[0] {
                Cell::Text(name) if !HISTORY.contains(&name.as_str()) => Some(name.clone()),
                _ => None,
            })
            .map(|table| {
                let mut rows = self.rows(&format!("SELECT * FROM \"{table}\""));
                rows.sort_by_key(|row| format!("{row:?}"));
                (table, rows)
            })
            .filter(|(_, rows)| !rows.is_empty())
            .collect()
    }

    /// So mọi bảng với `before`, chỉ in các bảng lệch.
    pub fn assert_same(&self, before: &BTreeMap<String, Vec<Vec<Cell>>>) {
        let after = self.dump();
        let tables: std::collections::BTreeSet<_> = before.keys().chain(after.keys()).collect();
        for table in tables {
            assert_eq!(after.get(table), before.get(table), "{table}");
        }
    }

    /// Neo của hàng: Doc, trạng thái và chữ trích của lần gắn mà hàng đang trỏ.
    pub fn place(&self, table: &str, key: &str, id: Uuid) -> (DocId, String, String) {
        let binding = match table {
            "doc_notes" => "a.current_binding_no",
            _ => "t.binding_no",
        };
        let row = &self.rows(&format!(
            "SELECT b.doc_id, b.attachment_code, b.boundary_excerpt, a.current_binding_no = b.binding_no
             FROM {table} t JOIN text_anchors a USING (anchor_id)
             JOIN anchor_revisions b ON b.anchor_id = a.anchor_id AND b.binding_no = {binding}
             WHERE t.{key} = x'{}'",
            id.simple()
        ))[0];
        assert_eq!(row[3], Cell::Integer(1), "{table} holds an old binding");
        match (&row[0], &row[1], &row[2]) {
            (Cell::Blob(doc), Cell::Text(state), Cell::Text(text)) => (
                DocId(Uuid::from_slice(doc).unwrap()),
                state.clone(),
                text.clone(),
            ),
            other => panic!("{other:?}"),
        }
    }
}
