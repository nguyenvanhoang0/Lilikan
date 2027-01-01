use rusqlite::params;
use serde_json::json;
use uuid::Uuid;

use super::super::types::{SetSourceReq, SourceReference};
use crate::{
    common::{
        file_ops::TempDir,
        id::{ChapterId, ContextId, DocId, OpId, StoryId, VolumeId},
    },
    foundation::{
        n1_vault::storage::{DbFile, Vault},
        n2_library::{
            LibChapterCreateReq, LibStoryCreateReq, LibStoryGetReq, LibVolumeCreateReq,
            lib_chapter_create, lib_story_create, lib_story_get, lib_volume_create,
        },
        n3_editor::{
            DocKind, DocTarget, EdDocCreateReq, EdDocOpenReq, EdDocSaveReq, Editor, SaveKind,
        },
        n4_versions::{DocVersionInfo, VerCreateReq, VerListReq, ver_create, ver_list},
        n6_framework::configuration::{
            CfgModuleSetReq, ModuleChange, ModuleLevel, ScopeTarget, cfg_module_set,
        },
    },
};

pub(super) struct Fixture {
    pub(super) vault: Vault,
    pub(super) editor: Editor,
    pub(super) story_id: StoryId,
    pub(super) context_id: ContextId,
    pub(super) chapter_id: ChapterId,
    pub(super) vi_doc: DocId,
    pub(super) en_doc: DocId,
    pub(super) directory: TempDir,
}

impl Fixture {
    pub(super) fn new() -> Self {
        let directory = TempDir::new();
        let vault = Vault::open(&directory.0).unwrap();
        let editor = Editor::new(vault.clone());
        let story_id = lib_story_create(&vault, LibStoryCreateReq { op_id: OpId::new() }, 1)
            .unwrap()
            .story_id;
        let context_id = lib_story_get(&vault, LibStoryGetReq { story_id })
            .unwrap()
            .context_id;
        let chapter = lib_chapter_create(
            &vault,
            LibChapterCreateReq {
                op_id: OpId::new(),
                story_id,
                context_id: None,
                volume_id: None,
            },
            2,
        )
        .unwrap();
        let en_doc = editor
            .ed_doc_create(EdDocCreateReq {
                op_id: OpId::new(),
                context_id,
                volume_id: None,
                title: "Translation".into(),
                doc_kind: DocKind::Prose,
                language_tag: "en".into(),
            })
            .unwrap()
            .doc_id;
        let fixture = Self {
            vault,
            editor,
            story_id,
            context_id,
            directory,
            chapter_id: chapter.chapter_id,
            vi_doc: chapter.doc_id,
            en_doc,
        };
        fixture.set_level(ModuleLevel::Basic);
        fixture
    }

    pub(super) fn set_level(&self, level: ModuleLevel) {
        cfg_module_set(
            &self.vault,
            CfgModuleSetReq {
                op_id: OpId::new(),
                target: ScopeTarget::Story(self.story_id),
                change: ModuleChange::Module {
                    module_code: "m10_tr".into(),
                    level: level.into(),
                },
            },
            3,
        )
        .unwrap();
    }

    pub(super) fn add_volume(&self) -> VolumeId {
        lib_volume_create(
            &self.vault,
            LibVolumeCreateReq {
                op_id: OpId::new(),
                story_id: self.story_id,
            },
            4,
        )
        .unwrap()
        .volume_id
    }

    pub(super) fn versions(&self, doc_id: DocId) -> Vec<DocVersionInfo> {
        ver_list(
            &self.vault,
            VerListReq {
                context_id: self.context_id,
                doc_id,
            },
        )
        .unwrap()
        .versions
    }

    pub(super) fn add_version(&self, doc_id: DocId) -> Uuid {
        let history = ver_list(
            &self.vault,
            VerListReq {
                context_id: self.context_id,
                doc_id,
            },
        )
        .unwrap();
        ver_create(
            &self.vault,
            VerCreateReq {
                op_id: OpId::new(),
                context_id: self.context_id,
                doc_id,
                expected_rev: history.working_revision_id,
                source_revision_id: None,
                label: None,
            },
            5,
        )
        .unwrap()
        .version_id
    }

    pub(super) fn open(&self, doc_id: DocId) -> crate::foundation::n3_editor::EdDocOpenRes {
        self.editor
            .ed_doc_open(EdDocOpenReq {
                continue_writing: false,
                target: self.target(doc_id),
                pane_id: "translation-test".into(),
                is_main_pane: false,
                workspace_key: None,
            })
            .unwrap()
    }

    /// Đóng rồi mở lại cùng thư mục kho.
    pub(super) fn reopen(self) -> Self {
        let Self {
            vault,
            editor,
            story_id,
            context_id,
            chapter_id,
            vi_doc,
            en_doc,
            directory,
        } = self;
        drop(editor);
        drop(vault);
        let vault = Vault::open(&directory.0).unwrap();
        Self {
            editor: Editor::new(vault.clone()),
            vault,
            story_id,
            context_id,
            chapter_id,
            vi_doc,
            en_doc,
            directory,
        }
    }

    pub(super) fn save(&self, doc_id: DocId, text: &str) -> Uuid {
        self.save_as(doc_id, text, SaveKind::Manual)
    }

    pub(super) fn save_as(&self, doc_id: DocId, text: &str, save_kind: SaveKind) -> Uuid {
        let target = self.target(doc_id);
        let opened = self.open(doc_id);
        let edit_token = self
            .editor
            .acquire_edit_rights(target, "translation-test")
            .unwrap();
        let saved = self.editor.ed_doc_save(EdDocSaveReq {
            op_id: OpId::new(), target, pane_id: "translation-test".into(), edit_token,
            expected_rev: opened.revision_id, save_kind,
            content: json!({"type":"doc","content":[{"type":"paragraph","content":[{"type":"text","text":text}]}]}),
        }).unwrap();
        // Trả quyền để ca kế sửa được Doc ở phía kia.
        self.editor.release_edit_rights(edit_token).unwrap();
        saved.revision_id
    }

    fn target(&self, doc_id: DocId) -> DocTarget {
        DocTarget {
            context_id: self.context_id,
            doc_id,
        }
    }

    pub(super) fn request(
        &self,
        translated_version_id: Uuid,
        source: &DocVersionInfo,
    ) -> SetSourceReq {
        SetSourceReq {
            op_id: OpId::new(),
            context_id: self.context_id,
            translated_doc_id: self.en_doc,
            translated_version_id,
            source: SourceReference::Revision {
                doc_id: self.vi_doc,
                revision_id: source.tip_revision_id,
            },
            confirmed: false,
        }
    }

    pub(super) fn seed_binding(&self, request: &SetSourceReq) -> Uuid {
        let SourceReference::Revision {
            doc_id,
            revision_id,
        } = request.source
        else {
            unreachable!()
        };
        let binding_id = Uuid::new_v4();
        self.vault
            .write(DbFile::Workspace, |tx| {
                tx.execute(
                    "INSERT INTO tr_sources (source_binding_id, context_id, translated_doc_id,
                     translated_version_id, source_doc_id, source_revision_id, confirmed_utc_ms)
                 VALUES (?1, ?2, ?3, ?4, ?5, ?6, 10)",
                    params![
                        binding_id.as_bytes(),
                        request.context_id.to_bytes(),
                        request.translated_doc_id.to_bytes(),
                        request.translated_version_id.as_bytes(),
                        doc_id.to_bytes(),
                        revision_id.as_bytes()
                    ],
                )?;
                Ok(())
            })
            .unwrap();
        binding_id
    }

    pub(super) fn simulate_missing_revision(&self, revision: Uuid) {
        // DDL giữ mốc được tham chiếu. Mô phỏng dữ liệu thiếu chỉ trong bản kho tạm.
        let conn = rusqlite::Connection::open(self.directory.0.join("workspace.sqlite3")).unwrap();
        conn.pragma_update(None, "foreign_keys", false).unwrap();
        assert_eq!(
            conn.execute(
                "DELETE FROM doc_revisions WHERE revision_id = ?1",
                [revision.as_bytes()]
            )
            .unwrap(),
            1
        );
    }

    pub(super) fn bindings(&self) -> Vec<(Uuid, bool, i64)> {
        self.vault.read(DbFile::Workspace, |conn| {
            let mut statement = conn.prepare("SELECT source_binding_id, active, confirmed_utc_ms FROM tr_sources ORDER BY confirmed_utc_ms")?;
            let rows = statement.query_map([], |row| Ok((Uuid::from_bytes(row.get(0)?), row.get(1)?, row.get(2)?)))?;
            Ok(rows.collect::<Result<Vec<_>, _>>()?)
        }).unwrap()
    }
}
