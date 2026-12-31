//! Nghiệm thu P-G16 ca 8: chỉ mục của bộ phân tích phiên bản 1 vẫn trả lời cho tới khi chỉ mục mới được
//! công bố, và mãi mãi ở kho chỉ đọc.

use super::super::save;
use super::{
    Connection, DbFile, ModuleLevel, SnapshotPause, Uuid, Vault, WAIT, Workspace, mpsc,
    notes_index, params, run, search_status, seed_note, set_level, thread,
};
use crate::foundation::n5_search::{SearchHit, SearchIndex, SearchProjectors};

const OLD_STYLE: &str = "👩‍💻 Hòa ra bến";
const NEW_STYLE: &str = "👩‍💻 Hoà đi chợ";
const NOTE: &str = "Hòa, người lái đò";

struct OldIndex {
    workspace: Workspace,
    old_style: Uuid,
    new_style: Uuid,
    note: Uuid,
}

/// Hai bản thảo và một hồ sơ gõ hai cách đặt dấu, chỉ mục như bản trước P-G16 để lại: khóa có dấu chỉ
/// qua NFC, chưa có hai cột và dòng sổ của index/0003.
fn old_index(read_only: bool) -> OldIndex {
    let mut workspace = Workspace::new();
    let (index, _) = notes_index(&workspace, false);
    set_level(&workspace, ModuleLevel::Basic);
    let [old_style, new_style] = [OLD_STYLE, NEW_STYLE].map(|text| {
        let doc = workspace.create_doc(&workspace.editor(), "Nháp");
        save(&workspace.editor(), doc, text);
        doc.doc_id.0
    });
    let note = Uuid::new_v4();
    seed_note(&workspace, note, NOTE);
    run(&index).unwrap();
    if read_only {
        workspace
            .vault()
            .write(DbFile::Workspace, |tx| {
                tx.execute(
                    "INSERT INTO vault_capabilities
                     VALUES ('future.testing', 'future', 1, 0, 1, 'future', 1)",
                    [],
                )?;
                Ok(())
            })
            .unwrap();
    }
    drop(index);
    workspace.close();
    let conn = Connection::open(workspace.directory.join("index.sqlite3")).unwrap();
    for (source, text) in [(old_style, OLD_STYLE), (new_style, NEW_STYLE), (note, NOTE)] {
        let rows = conn
            .execute(
                "UPDATE search_postings SET body = ?2 WHERE rowid IN (
                     SELECT fts_rowid FROM search_sources WHERE source_id = ?1 AND segment_key <> '')",
                params![source.as_bytes(), text],
            )
            .unwrap();
        assert_eq!(rows, 1);
    }
    conn.execute_batch(
        "UPDATE search_meta SET analyzer_version = 1;
         UPDATE search_sources SET rule_version = 1;
         ALTER TABLE search_sources DROP COLUMN original_text;
         ALTER TABLE search_meta DROP COLUMN indexed_seq;
         DELETE FROM schema_migrations WHERE seq = 3;",
    )
    .unwrap();
    drop(conn);
    workspace.vault = Some(Vault::open(&workspace.directory).unwrap());
    assert_eq!(workspace.vault().is_read_only(), read_only);
    OldIndex {
        workspace,
        old_style,
        new_style,
        note,
    }
}

impl OldIndex {
    /// Nguồn mà câu tìm ra, đã kiểm mỗi kết quả hiện đúng chữ gốc và tô đúng tên.
    fn found(&self, query: &str) -> Vec<Uuid> {
        let mut found: Vec<_> = self
            .workspace
            .query(query)
            .iter()
            .map(|hit| {
                self.check(hit);
                hit.source_id
            })
            .collect();
        found.sort_unstable();
        found
    }

    fn check(&self, hit: &SearchHit) {
        let (text, range) = if hit.source_id == self.note {
            (NOTE, None)
        } else if hit.source_id == self.old_style {
            (OLD_STYLE, Some(6..9))
        } else {
            (NEW_STYLE, Some(6..9))
        };
        assert_eq!((hit.excerpt.as_str(), &hit.match_utf16), (text, &range));
    }

    /// Kết quả theo luật cũ: có dấu thì chỉ ra đúng cách đặt dấu đã gõ, không dấu thì ra đủ.
    fn check_old_rules(&self) {
        let status = search_status(self.workspace.vault()).unwrap();
        assert!(status.updating);
        assert_eq!(status.analyzer_version, Some(1));
        assert_eq!(self.found("Hòa"), sorted([self.old_style, self.note]));
        assert_eq!(self.found("Hoà"), [self.new_style]);
        assert_eq!(self.found("hoa"), self.everything());
    }

    fn everything(&self) -> Vec<Uuid> {
        sorted([self.old_style, self.new_style, self.note])
    }
}

fn sorted<const N: usize>(mut ids: [Uuid; N]) -> Vec<Uuid> {
    ids.sort_unstable();
    ids.to_vec()
}

fn bind(old: &OldIndex, pause: Option<SnapshotPause>) -> SearchIndex {
    let notes = super::sources::notes();
    *notes.snapshot_pause.lock().unwrap() = pause;
    let mut registry = SearchProjectors::default();
    registry.register(super::NoteProjector(notes)).unwrap();
    SearchIndex::bind(old.workspace.vault(), registry).unwrap()
}

// Nghiệm thu P-G16 ca 8: trước và trong lúc dựng lại, tìm theo luật cũ; công bố xong mới đổi luật, và chỉ
// dựng đúng một lần.
#[test]
fn old_index_answers_until_the_new_one_is_published() {
    let mut old = old_index(false);
    old.check_old_rules();
    let (reached, wait_reached) = mpsc::channel();
    let (resume, wait_resume) = mpsc::channel();
    let pause = SnapshotPause {
        reached,
        resume: wait_resume,
    };
    let index = bind(&old, Some(pause));
    let before = search_status(old.workspace.vault()).unwrap();
    thread::scope(|scope| {
        let running = scope.spawn(|| run(&index));
        wait_reached.recv_timeout(WAIT).unwrap();
        old.check_old_rules();
        resume.send(()).unwrap();
        running.join().unwrap().unwrap();
    });
    let built = search_status(old.workspace.vault()).unwrap();
    assert!(!built.updating);
    assert_eq!(built.analyzer_version, Some(2));
    assert_eq!(built.generation, before.generation.map(|value| value + 1));
    // Hồ sơ gõ «Hòa» vẫn hiện «Hòa» dù khóa trong chỉ mục đã quy về một cách đặt dấu.
    for query in ["Hòa", "Hoà", "hoa"] {
        assert_eq!(old.found(query), old.everything(), "{query}");
    }

    drop(index);
    old.workspace.close();
    old.workspace.vault = Some(Vault::open(&old.workspace.directory).unwrap());
    let index = bind(&old, None);
    run(&index).unwrap();
    assert_eq!(search_status(old.workspace.vault()).unwrap(), built);
}

// Nghiệm thu P-G16 ca 8: kho chỉ đọc dùng mãi chỉ mục cũ, không trống và vẫn báo chưa cập nhật.
#[test]
fn read_only_vault_keeps_using_the_old_index() {
    let mut old = old_index(true);
    old.check_old_rules();
    old.workspace.close();
    old.workspace.vault = Some(Vault::open(&old.workspace.directory).unwrap());
    old.check_old_rules();
}

// Nghiệm thu P-G16 ca 8 · hồi quy: chỉ mục của bản mới hơn thì không đọc, vì chưa biết luật của nó.
#[test]
fn index_from_a_newer_analyzer_is_not_read() {
    let old = old_index(false);
    old.workspace
        .vault()
        .write(DbFile::Index, |tx| {
            tx.execute("UPDATE search_meta SET analyzer_version = 3", [])?;
            Ok(())
        })
        .unwrap();
    assert!(old.found("hoa").is_empty());
    assert!(search_status(old.workspace.vault()).unwrap().updating);
}
