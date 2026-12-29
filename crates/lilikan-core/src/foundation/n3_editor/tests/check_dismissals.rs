//! Nghiệm thu P-A78: ca dùng của điều bỏ qua, chưa tính gói sao lưu (bộ thử nhập của N1).
use std::slice::from_ref;

use super::super::check_dismissals::{KEY_LIMIT, PARAGRAPH_LIMIT, TEXT_LIMIT};
use super::super::{
    CheckDismissal,
    CheckDismissalScope::{self, Doc, Here, Story},
    EdCheckDismissalAddReq, EdCheckDismissalListReq, EdCheckDismissalRemoveReq,
};
use super::*;
use crate::common::error::AppError;
use crate::foundation::n1_vault::archive::{self, ArchiveOperation};
use crate::foundation::n2_library::{
    LibChapterCreateReq, LibStoryCreateReq, LibStoryGetReq, lib_chapter_create, lib_story_create,
    lib_story_get,
};

struct Case {
    editor: Option<Editor>,
    directory: TempDir,
}

impl Case {
    fn new() -> Self {
        let directory = TempDir::new();
        Self {
            editor: Some(directory.open()),
            directory,
        }
    }

    fn editor(&self) -> &Editor {
        self.editor.as_ref().unwrap()
    }

    /// Truyện mới với một Chương, trả Doc chính của Chương.
    fn chapter(&self) -> DocTarget {
        let vault = &self.editor().vault;
        let story_id = lib_story_create(vault, LibStoryCreateReq { op_id: OpId::new() }, 1)
            .unwrap()
            .story_id;
        let context_id = lib_story_get(vault, LibStoryGetReq { story_id })
            .unwrap()
            .context_id;
        let req = LibChapterCreateReq {
            op_id: OpId::new(),
            story_id,
            context_id: None,
            volume_id: None,
        };
        DocTarget {
            context_id,
            doc_id: lib_chapter_create(vault, req, 2).unwrap().doc_id,
        }
    }

    fn add(&self, req: EdCheckDismissalAddReq) -> Result<CheckDismissal, AppError> {
        self.editor()
            .ed_check_dismissal_add(req)
            .map(|res| res.dismissal)
    }

    fn list(&self, target: DocTarget) -> Vec<CheckDismissal> {
        self.editor()
            .ed_check_dismissal_list(EdCheckDismissalListReq { target })
            .unwrap()
            .dismissals
    }

    fn remove(&self, dismissal_id: Uuid) -> Result<(), AppError> {
        let req = EdCheckDismissalRemoveReq {
            op_id: OpId::new(),
            dismissal_id,
        };
        self.editor().ed_check_dismissal_remove(req).map(|_| ())
    }

    fn sql(&self, statement: &str) {
        self.editor()
            .vault
            .write(DbFile::Workspace, |tx| Ok(tx.execute_batch(statement)?))
            .unwrap();
    }

    fn mark(&self) -> i64 {
        self.editor()
            .vault
            .read(DbFile::Workspace, |conn| {
                Ok(
                    conn.query_row("SELECT commit_seq FROM workspace_marks", [], |row| {
                        row.get(0)
                    })?,
                )
            })
            .unwrap()
    }

    fn reopen(&mut self) {
        self.editor = None;
        self.editor = Some(self.directory.open());
    }
}

fn request(
    target: DocTarget,
    scope: CheckDismissalScope,
    key: &str,
    paragraph_ids: &[&str],
) -> EdCheckDismissalAddReq {
    EdCheckDismissalAddReq {
        op_id: OpId::new(),
        target,
        scope,
        key: key.into(),
        paragraph_ids: paragraph_ids.iter().map(|&id| id.into()).collect(),
        title: "bỗng".into(),
        detail: "4 lần trong 60 tiếng".into(),
    }
}

fn invalid_field(result: Result<CheckDismissal, AppError>) -> String {
    let error = result.unwrap_err();
    assert_eq!(error.code, "input.invalid");
    error.fields.unwrap().remove(0).field
}

#[test]
fn retry_returns_the_same_row_and_other_content_conflicts() {
    let case = Case::new();
    let target = case.chapter();
    let req = request(target, Doc, "repeat:bỗng", &[]);
    let first = case.add(req.clone()).unwrap();
    assert_eq!(first.dismissal_id, req.op_id.0);
    let mark = case.mark();
    assert_eq!(case.add(req.clone()).unwrap(), first);
    assert_eq!(case.mark(), mark);

    let other = case.chapter();
    for changed in [
        EdCheckDismissalAddReq {
            key: "repeat:gió".into(),
            ..req.clone()
        },
        EdCheckDismissalAddReq {
            scope: Here,
            ..req.clone()
        },
        EdCheckDismissalAddReq {
            paragraph_ids: vec!["p1".into()],
            ..req.clone()
        },
        EdCheckDismissalAddReq {
            title: "khác".into(),
            ..req.clone()
        },
        EdCheckDismissalAddReq {
            detail: "khác".into(),
            ..req.clone()
        },
        EdCheckDismissalAddReq {
            target: other,
            ..req.clone()
        },
    ] {
        assert_eq!(case.add(changed).unwrap_err().code, "conflict.state");
    }
    // Hai Truyện khác nhau, cùng phạm vi và khóa: chỉ ngữ cảnh khác vẫn là nội dung khác.
    let story = request(target, Story, "repeat:bỗng", &[]);
    case.add(story.clone()).unwrap();
    let moved = EdCheckDismissalAddReq {
        target: other,
        ..story
    };
    assert_eq!(case.add(moved).unwrap_err().code, "conflict.state");
    assert_eq!(case.list(target).len(), 2);
    assert!(case.list(other).is_empty());
}

#[test]
fn removing_twice_succeeds_without_writing() {
    let case = Case::new();
    let target = case.chapter();
    let row = case.add(request(target, Doc, "repeat:bỗng", &[])).unwrap();
    case.remove(row.dismissal_id).unwrap();
    assert!(case.list(target).is_empty());
    let mark = case.mark();
    case.remove(row.dismissal_id).unwrap();
    assert_eq!(case.mark(), mark);
}

#[test]
fn read_only_vault_lists_but_rejects_changes() {
    let mut case = Case::new();
    let target = case.chapter();
    let row = case.add(request(target, Doc, "repeat:bỗng", &[])).unwrap();
    case.sql("INSERT INTO vault_capabilities VALUES ('future.testing','future',1,0,1,'future',1)");
    case.reopen();
    assert!(case.editor().vault.is_read_only());
    assert_eq!(case.list(target), from_ref(&row));
    let add = case.add(request(target, Here, "repeat:gió", &["p1"]));
    assert_eq!(add.unwrap_err().code, "vault.read_only");
    let remove = case.remove(row.dismissal_id);
    assert_eq!(remove.unwrap_err().code, "vault.read_only");
}

#[test]
fn story_scope_is_one_row_seen_by_every_chapter_of_that_story_only() {
    let case = Case::new();
    let (target, other_story) = (case.chapter(), case.chapter());
    let first = case
        .add(request(target, Story, "repeat:bỗng", &[]))
        .unwrap();
    assert_eq!(first.doc_id, None);
    let again = case
        .add(request(target, Story, "repeat:bỗng", &[]))
        .unwrap();
    assert_eq!(again, first);

    // Một Doc khác cùng Truyện thấy điều của Truyện, không thấy điều riêng của Chương.
    let sibling = create_doc(case.editor(), target.context_id);
    let own = case.add(request(target, Doc, "repeat:bỗng", &[])).unwrap();
    assert_eq!(case.list(sibling), from_ref(&first));
    assert_eq!(case.list(target).len(), 2);
    assert!(case.list(target).contains(&own));

    // Truyện khác bỏ qua cùng khóa là dòng riêng.
    assert!(case.list(other_story).is_empty());
    let theirs = case
        .add(request(other_story, Story, "repeat:bỗng", &[]))
        .unwrap();
    assert_ne!(theirs.dismissal_id, first.dismissal_id);
    case.remove(theirs.dismissal_id).unwrap();
    assert!(case.list(target).contains(&first));
}

#[test]
fn paragraphs_are_part_of_the_identity_as_a_set() {
    let case = Case::new();
    let target = case.chapter();
    let first = case
        .add(request(target, Here, "repeat:gió", &["p2", "p3"]))
        .unwrap();
    let second = case
        .add(request(target, Here, "repeat:gió", &["p40", "p41"]))
        .unwrap();
    let reordered = request(target, Here, "repeat:gió", &["p3", "p2", "p3"]);
    assert_eq!(case.add(reordered.clone()).unwrap(), first);
    assert_eq!(first.paragraph_ids, ["p2", "p3"]);
    assert_eq!(case.list(target).len(), 2);

    // Gửi lại đúng lệnh đã ghi, chỉ khác thứ tự đoạn, không phải nội dung khác.
    let retry = EdCheckDismissalAddReq {
        op_id: OpId(first.dismissal_id),
        ..reordered
    };
    assert_eq!(case.add(retry).unwrap(), first);

    case.remove(first.dismissal_id).unwrap();
    assert_eq!(case.list(target), [second]);
}

#[test]
fn story_scope_needs_a_story() {
    let (_directory, editor, context) = setup();
    let draft = create_doc(&editor, context);
    let error = editor
        .ed_check_dismissal_add(request(draft, Story, "repeat:bỗng", &[]))
        .map(|res| res.dismissal);
    assert_eq!(invalid_field(error), "scope");
    // Bản thảo của Thư viện vẫn bỏ qua được ở hai phạm vi còn lại.
    for scope in [Here, Doc] {
        editor
            .ed_check_dismissal_add(request(draft, scope, "repeat:bỗng", &[]))
            .unwrap();
    }
}

#[test]
fn limits_count_characters_and_name_the_field() {
    let case = Case::new();
    let target = case.chapter();
    let ids: Vec<_> = (0..=PARAGRAPH_LIMIT).map(|n| format!("p{n:03}")).collect();
    let full = EdCheckDismissalAddReq {
        key: "ỗ".repeat(KEY_LIMIT),
        paragraph_ids: ids[..PARAGRAPH_LIMIT].to_vec(),
        title: "ỗ".repeat(TEXT_LIMIT),
        detail: "ỗ".repeat(TEXT_LIMIT),
        ..request(target, Here, "", &[])
    };
    let row = case.add(full.clone()).unwrap();
    assert_eq!(case.list(target), [row]);
    let over = |text: &str| format!("{text}ỗ");
    let base = EdCheckDismissalAddReq {
        op_id: OpId::new(),
        ..full
    };
    for (field, req) in [
        (
            "key",
            EdCheckDismissalAddReq {
                key: over(&base.key),
                ..base.clone()
            },
        ),
        (
            "key",
            EdCheckDismissalAddReq {
                key: String::new(),
                ..base.clone()
            },
        ),
        (
            "paragraph_ids",
            EdCheckDismissalAddReq {
                paragraph_ids: ids,
                ..base.clone()
            },
        ),
        (
            "title",
            EdCheckDismissalAddReq {
                title: over(&base.title),
                ..base.clone()
            },
        ),
        (
            "detail",
            EdCheckDismissalAddReq {
                detail: over(&base.detail),
                ..base.clone()
            },
        ),
    ] {
        assert_eq!(invalid_field(case.add(req)), field);
    }
    assert_eq!(case.list(target).len(), 1);
}

#[test]
fn archived_or_foreign_docs_are_refused_and_rows_stay() {
    let case = Case::new();
    let (target, other) = (case.chapter(), case.chapter());
    let row = case.add(request(target, Doc, "repeat:bỗng", &[])).unwrap();
    let foreign = DocTarget {
        doc_id: other.doc_id,
        ..target
    };
    let error = case.add(request(foreign, Doc, "repeat:bỗng", &[]));
    assert_eq!(error.unwrap_err().code, "notfound.object");

    let operation = || ArchiveOperation {
        op_id: OpId::new(),
        root_object_id: target.doc_id.0,
        reason: None,
        now: 10,
    };
    let vault = &case.editor().vault;
    vault
        .write(DbFile::Workspace, |tx| {
            archive::archive(tx, &operation(), &[])
        })
        .unwrap();
    let error = case
        .editor()
        .ed_check_dismissal_list(EdCheckDismissalListReq { target });
    assert_eq!(error.unwrap_err().code, "notfound.archived");
    vault
        .write(DbFile::Workspace, |tx| {
            archive::restore(tx, &operation(), |_, _| Ok(()))
        })
        .unwrap();
    assert_eq!(case.list(target), [row]);
}

// Cỡ thử của phiếu: 5.000 dòng mỗi Truyện, không phân trang.
#[test]
fn lists_five_thousand_rows_through_the_unique_indexes() {
    let case = Case::new();
    let target = case.chapter();
    case.sql(&format!(
        "WITH RECURSIVE n(i) AS (SELECT 1 UNION ALL SELECT i + 1 FROM n WHERE i < 5000)
         INSERT INTO check_dismissals
         SELECT randomblob(16), c.context_id, iif(i % 2, 'story', 'doc'), iif(i % 2, NULL, c.doc_id),
                'repeat:' || i, '[]', '', '', i
         FROM n, (SELECT context_id, doc_id FROM doc_heads WHERE doc_id = X'{}') c",
        target.doc_id.0.simple()
    ));
    let rows = case.list(target);
    assert_eq!(rows.len(), 5000);
    assert!(rows.is_sorted_by_key(|row| row.created_utc_ms));
}

#[test]
fn limits_match_the_catalog() {
    let catalog: toml::Table = toml::from_str(include_str!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../docs/phat-trien/sqlite/tham_so_mac_dinh.toml"
    )))
    .unwrap();
    for (key, limit) in [
        ("bo_qua_khoa_toi_da", KEY_LIMIT),
        ("bo_qua_doan_toi_da", PARAGRAPH_LIMIT),
        ("bo_qua_chu_toi_da", TEXT_LIMIT),
    ] {
        let value = catalog["kiem_tra"][key]["gia_tri"].as_integer();
        assert_eq!(value, i64::try_from(limit).ok(), "{key}");
    }
}
