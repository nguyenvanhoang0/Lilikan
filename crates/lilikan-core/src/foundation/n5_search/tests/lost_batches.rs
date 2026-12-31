//! Mất điện làm tệp chỉ mục lùi về trước con trỏ `search` (P-G16 Phần 2). Không dựng được mất điện thật,
//! nên chép tệp chỉ mục trước lô rồi trả lại sau khi đóng kho.

use std::{
    fs,
    num::{NonZeroU32, NonZeroUsize},
    path::PathBuf,
    sync::{Arc, Mutex},
};

use rusqlite::{Connection, params};

use crate::{
    common::{
        breakpoint::{is_breakpoint, with_breakpoints},
        error::AppError,
    },
    foundation::{
        n1_vault::{
            core_events::CoreEvent,
            storage::{DbFile, Vault},
        },
        n3_editor::DocTarget,
        n5_search::{
            SearchIndex, SearchProjection, SearchProjector, SearchProjectors, SearchTarget,
            run_search_index, search_status, start_search_after_restore, update_search_index,
        },
    },
};

use super::support::{event_head, index_snapshot};
use super::{BATCH_LIMIT, NOW, Workspace, save};

const OLD_TEXT: &str = "trăng trên bến cũ";
const NEW_TEXT: &str = "đèn dầu bên cửa sổ";
/// Mỗi lô một sự kiện, để một lần lưu là một lô.
const ONE_BY_ONE: NonZeroU32 = NonZeroU32::MIN;

/// Nguồn không có đích, chỉ ghi lại các sự kiện mà N5 đã đọc.
struct SeenSaves(Arc<Mutex<Vec<i64>>>);

impl SearchProjector for SeenSaves {
    fn name(&self) -> &'static str {
        "seen saves"
    }

    fn source_part(&self) -> &'static str {
        "m01_idea"
    }

    fn source_kind(&self) -> &'static str {
        "idea"
    }

    fn event_kinds(&self) -> &'static [&'static str] {
        &["doc.saved"]
    }

    fn targets(&self, _: &Connection, event: &CoreEvent) -> Result<Vec<SearchTarget>, AppError> {
        self.0.lock().unwrap().push(event.seq);
        Ok(Vec::new())
    }

    fn snapshot_targets(&self, _: &Connection) -> Result<Vec<SearchTarget>, AppError> {
        Ok(Vec::new())
    }

    fn project(
        &self,
        _: &Connection,
        _: SearchTarget,
    ) -> Result<Option<SearchProjection>, AppError> {
        Ok(None)
    }
}

struct Desk {
    workspace: Workspace,
    target: DocTarget,
    seen: Arc<Mutex<Vec<i64>>>,
}

/// Nội dung `index.sqlite3` và WAL của nó. Không lấy `-shm`: SQLite tự dựng lại, và Windows khóa tệp đó.
type IndexFiles = [Option<Vec<u8>>; 2];

impl Desk {
    /// Kho đang mở, chỉ mục đã đủ `OLD_TEXT`.
    fn new() -> Self {
        let workspace = Workspace::new();
        let target = workspace.create_doc(&workspace.editor(), "Chương 12");
        save(&workspace.editor(), target, OLD_TEXT);
        let desk = Self {
            workspace,
            target,
            seen: Arc::default(),
        };
        desk.bind();
        desk.run(BATCH_LIMIT).unwrap();
        assert_eq!(desk.status(), (false, Some(1)));
        desk
    }

    fn vault(&self) -> &Vault {
        self.workspace.vault()
    }

    fn bind(&self) {
        let mut projectors = SearchProjectors::default();
        projectors.register(SeenSaves(self.seen.clone())).unwrap();
        let index = SearchIndex::bind(self.vault(), projectors).unwrap();
        assert!(self.workspace.search.set(index).is_ok());
    }

    fn open(&mut self) {
        self.workspace.vault = Some(Vault::open(&self.workspace.directory).unwrap());
        self.seen.lock().unwrap().clear();
        self.bind();
    }

    /// Đợi cả luồng dựng nền nhả kho, để lượt mở sau là một lượt mở mới.
    fn close(&mut self) {
        self.workspace.close();
        self.workspace.wait_until_released();
    }

    fn reopen(&mut self) {
        self.close();
        self.open();
    }

    fn save(&self, text: &str) {
        save(&self.workspace.editor(), self.target, text);
    }

    fn run(&self, limit: NonZeroU32) -> Result<(), AppError> {
        run_search_index(self.workspace.search(), limit, NOW, &Arc::default())
    }

    /// `(updating, generation)`.
    fn status(&self) -> (bool, Option<i64>) {
        let status = search_status(self.vault()).unwrap();
        (status.updating, status.generation)
    }

    fn hits(&self, text: &str) -> usize {
        self.workspace.query(text).len()
    }

    /// Các lần lưu mà N5 đã đọc từ lượt mở gần nhất.
    fn replayed(&self) -> Vec<i64> {
        self.seen.lock().unwrap().clone()
    }

    fn saves_after(&self, seq: i64) -> Vec<i64> {
        self.vault()
            .read(DbFile::Workspace, |conn| {
                Ok(conn
                    .prepare(
                        "SELECT seq FROM core_events
                         WHERE seq > ?1 AND event_kind = 'doc.saved' ORDER BY seq",
                    )?
                    .query_map([seq], |row| row.get(0))?
                    .collect::<rusqlite::Result<_>>()?)
            })
            .unwrap()
    }

    fn index_paths(&self) -> [PathBuf; 2] {
        ["index.sqlite3", "index.sqlite3-wal"].map(|name| self.workspace.directory.join(name))
    }

    fn copy_index(&self) -> IndexFiles {
        self.index_paths()
            .map(|path| path.exists().then(|| fs::read(path).unwrap()))
    }

    /// Đóng kho rồi đưa chỉ mục về đúng bản đã chép, `workspace` giữ nguyên.
    fn put_index_back(&mut self, files: IndexFiles) {
        self.close();
        for (path, bytes) in self.index_paths().into_iter().zip(files) {
            let _ = fs::remove_file(&path);
            if let Some(bytes) = bytes {
                fs::write(path, bytes).unwrap();
            }
        }
    }

    /// Sửa thẳng tệp chỉ mục khi kho đã đóng.
    fn edit_index(&mut self, sql: &str) {
        self.close();
        Connection::open(&self.index_paths()[0])
            .unwrap()
            .execute_batch(sql)
            .unwrap();
    }

    fn snapshot(&self) -> super::support::IndexSnapshot {
        self.vault()
            .read(DbFile::Index, |conn| Ok(index_snapshot(conn)))
            .unwrap()
    }

    /// Chữ mới tìm ra đúng một dòng, chữ cũ không còn, con trỏ và mốc cùng ở đầu sự kiện.
    fn assert_caught_up(&self, generation: i64) {
        assert_eq!(self.hits(NEW_TEXT), 1);
        assert_eq!(self.hits(OLD_TEXT), 0);
        assert_eq!(self.status(), (false, Some(generation)));
        let head = event_head(self.vault());
        assert_eq!(self.workspace.cursor(), head);
        assert_eq!(self.mark(), Some(head));
    }

    fn mark(&self) -> Option<i64> {
        self.vault()
            .read(DbFile::Index, |conn| {
                Ok(conn.query_row("SELECT indexed_seq FROM search_meta", [], |row| row.get(0))?)
            })
            .unwrap()
    }
}

// Nghiệm thu P-G16 Phần 2 ca 1: mất đúng lô cuối thì mở lại chỉ làm lại lô đó và tìm ra.
#[test]
fn a_lost_last_batch_is_replayed_on_the_next_opening() {
    let mut desk = Desk::new();
    desk.workspace.close();
    let before = desk.copy_index();
    desk.open();
    let known = desk.workspace.cursor();
    desk.save(NEW_TEXT);
    desk.run(BATCH_LIMIT).unwrap();
    let lost = desk.saves_after(known);
    assert_eq!(lost.len(), 1);

    desk.put_index_back(before);
    desk.open();
    assert_eq!(desk.hits(OLD_TEXT), 0);
    desk.run(BATCH_LIMIT).unwrap();
    desk.assert_caught_up(1);
    assert_eq!(desk.replayed(), lost);
}

// Nghiệm thu P-G16 Phần 2 ca 2: mất nhiều lô còn nằm trong WAL, chỉ mục giữ được tới giữa chừng.
#[test]
fn several_lost_batches_are_replayed_from_the_last_kept_one() {
    let mut desk = Desk::new();
    desk.save("một chữ");
    desk.run(ONE_BY_ONE).unwrap();
    let kept = desk.workspace.cursor();
    let before = desk.copy_index();
    assert!(before[1].as_ref().is_some_and(|wal| !wal.is_empty()));
    for text in ["hai chữ", "ba chữ", "bốn chữ", NEW_TEXT] {
        desk.save(text);
        desk.run(ONE_BY_ONE).unwrap();
    }
    let lost = desk.saves_after(kept);
    assert_eq!(lost.len(), 4);

    desk.put_index_back(before);
    desk.open();
    // Lô nhỏ hơn phần thiếu: giữa chừng vẫn phải biết mình chưa đủ.
    update_search_index(desk.workspace.search(), ONE_BY_ONE, NOW).unwrap();
    assert_eq!(desk.status(), (true, Some(1)));
    desk.run(ONE_BY_ONE).unwrap();
    desk.assert_caught_up(1);
    assert_eq!(desk.replayed(), lost);
}

// Nghiệm thu P-G16 Phần 2 ca 3: chỉ mục đi trước con trỏ đúng lô đang dở thì làm lại lô đó, không trùng hàng.
#[test]
fn a_batch_ahead_of_the_cursor_is_redone_without_duplicates() {
    const POINT: &str = "search.after_index_commit";
    for limit in [BATCH_LIMIT, ONE_BY_ONE] {
        let mut desk = Desk::new();
        let cursor = desk.workspace.cursor();
        desk.save("một chữ");
        desk.save(NEW_TEXT);
        let batch = desk.saves_after(cursor);
        let (result, _) = with_breakpoints(&[(POINT, NonZeroUsize::MIN)], || {
            update_search_index(desk.workspace.search(), BATCH_LIMIT, NOW)
        })
        .unwrap();
        assert!(is_breakpoint(&result.unwrap_err(), POINT));
        assert_eq!(desk.workspace.cursor(), cursor);
        let ahead = desk.snapshot();

        desk.reopen();
        assert_eq!(desk.status(), (true, Some(1)));
        desk.run(limit).unwrap();
        desk.assert_caught_up(1);
        assert_eq!(desk.replayed(), batch);
        assert_eq!(desk.snapshot().1.len(), ahead.1.len());
    }
}

// Nghiệm thu P-G16 Phần 2 ca 4: chỉ mục khớp con trỏ thì mở lại không làm lại gì, kể cả khi lô cuối không
// có nguồn nào đổi.
#[test]
fn a_matching_index_is_left_alone() {
    let mut desk = Desk::new();
    desk.save(NEW_TEXT);
    desk.run(BATCH_LIMIT).unwrap();
    for unrelated in [false, true] {
        if unrelated {
            desk.vault()
                .write(DbFile::Workspace, |tx| {
                    tx.execute(
                        "INSERT INTO core_events (event_kind, committed_utc_ms)
                         VALUES ('xyz.changed', ?1)",
                        [NOW],
                    )?;
                    Ok(())
                })
                .unwrap();
            desk.run(BATCH_LIMIT).unwrap();
        }
        let before = desk.snapshot();
        desk.reopen();
        desk.run(BATCH_LIMIT).unwrap();
        desk.assert_caught_up(1);
        assert!(desk.replayed().is_empty());
        assert_eq!(desk.snapshot(), before);
    }
}

// Nghiệm thu P-G16 Phần 2 ca 5: mốc vượt sự kiện cuối của kho, hay thiếu tệp, thì dựng lại từ đầu. Tệp hỏng
// đã có ở `index_check.rs`.
#[test]
fn a_mark_past_the_event_head_or_a_missing_file_rebuilds() {
    let mut desk = Desk::new();
    desk.save(NEW_TEXT);
    desk.run(BATCH_LIMIT).unwrap();
    desk.edit_index("UPDATE search_meta SET indexed_seq = indexed_seq + 1");
    desk.open();
    // Lượt mở thường, không qua đường phục hồi. Một lượt là đủ dựng lại; gọi `run` ở đây thì khi hỏng ca
    // sẽ treo thay vì đỏ.
    assert_eq!(desk.status(), (true, Some(1)));
    update_search_index(desk.workspace.search(), BATCH_LIMIT, NOW).unwrap();
    desk.assert_caught_up(2);

    desk.edit_index("UPDATE search_meta SET indexed_seq = indexed_seq + 1");
    desk.open();
    assert_eq!(
        start_search_status_after_restore(&desk),
        (true, Some(2)),
        "a mark the vault never issued is not a valid index"
    );
    desk.run(BATCH_LIMIT).unwrap();
    desk.assert_caught_up(3);

    desk.put_index_back([None, None]);
    desk.open();
    assert_eq!(desk.status(), (true, None));
    desk.run(BATCH_LIMIT).unwrap();
    desk.assert_caught_up(1);
    assert!(desk.replayed().is_empty());
}

/// Trạng thái ngay lúc mở, sau khi chắc rằng đường phục hồi cũng coi chỉ mục này là chưa dùng được.
fn start_search_status_after_restore(desk: &Desk) -> (bool, Option<i64>) {
    let status = desk.status();
    let job = start_search_after_restore(desk.workspace.search(), BATCH_LIMIT, NOW).unwrap();
    assert!(job.is_some());
    status
}

// Nghiệm thu P-G16 Phần 2 ca 5b: chỉ mục chưa có mốc thì tìm được ngay, dựng lại ở nền đúng một lần.
#[test]
fn an_index_without_a_mark_answers_and_rebuilds_once() {
    let mut desk = Desk::new();
    desk.save(NEW_TEXT);
    desk.run(BATCH_LIMIT).unwrap();
    desk.edit_index("UPDATE search_meta SET indexed_seq = NULL");
    desk.open();
    assert_eq!(desk.status(), (true, Some(1)));
    assert_eq!(desk.hits(NEW_TEXT), 1);
    desk.run(BATCH_LIMIT).unwrap();
    desk.assert_caught_up(2);

    desk.reopen();
    desk.run(BATCH_LIMIT).unwrap();
    desk.assert_caught_up(2);
    assert!(desk.replayed().is_empty());
}

// Nghiệm thu P-G16 Phần 2 ca 5c: một phần sự kiện thiếu đã quá hạn giữ thì dựng lại, không làm lại phần còn sót.
#[test]
fn lost_events_past_their_retention_rebuild_the_index() {
    let mut desk = Desk::new();
    let kept = desk.workspace.cursor();
    let before = desk.copy_index();
    desk.save("một chữ");
    desk.save(NEW_TEXT);
    desk.run(BATCH_LIMIT).unwrap();
    let vault = desk.vault();
    vault
        .write(DbFile::Workspace, |tx| {
            tx.execute(
                "UPDATE core_events SET committed_utc_ms = 0 WHERE seq <= ?1",
                [kept + 1],
            )?;
            Ok(())
        })
        .unwrap();
    assert!(vault.prune_core_events(NOW).unwrap() > 0);
    assert!(!desk.saves_after(kept).is_empty());
    assert_eq!(desk.status(), (false, Some(1)));

    desk.put_index_back(before);
    desk.open();
    assert_eq!(desk.status(), (true, Some(1)));
    desk.run(BATCH_LIMIT).unwrap();
    desk.assert_caught_up(2);
    assert!(desk.replayed().is_empty());
}

// Nghiệm thu P-G16 Phần 2 ca 5d: kho chỉ đọc nói chưa đủ, vẫn tìm được, và không ghi gì vào hai tệp.
#[test]
fn a_read_only_vault_reports_a_stale_index_and_writes_nothing() {
    let cases = [
        (
            "behind",
            "UPDATE search_meta SET indexed_seq = indexed_seq - 1",
        ),
        (
            "other version",
            "UPDATE search_meta SET analyzer_version = 1",
        ),
        ("no mark", "UPDATE search_meta SET indexed_seq = NULL"),
        (
            "no column",
            "ALTER TABLE search_sources DROP COLUMN original_text;
             ALTER TABLE search_meta DROP COLUMN indexed_seq;
             DELETE FROM schema_migrations WHERE seq = 3",
        ),
    ];
    for (name, sql) in cases {
        let mut desk = Desk::new();
        desk.vault()
            .write(DbFile::Workspace, |tx| {
                tx.execute(
                    "INSERT INTO vault_capabilities
                     VALUES ('future.testing', 'future', 1, 0, 1, 'future', 1)",
                    [],
                )?;
                Ok(())
            })
            .unwrap();
        desk.reopen();
        assert!(desk.vault().is_read_only());
        assert_eq!(desk.status(), (false, Some(1)), "{name}: complete index");

        desk.edit_index(sql);
        let files = ["index.sqlite3", "workspace.sqlite3"];
        let bytes =
            |desk: &Desk| files.map(|file| fs::read(desk.workspace.directory.join(file)).unwrap());
        let before = bytes(&desk);
        desk.open();
        assert_eq!(desk.status(), (true, Some(1)), "{name}");
        assert_eq!(desk.hits(OLD_TEXT), 1, "{name}");
        assert_eq!(
            desk.run(BATCH_LIMIT).unwrap_err().code,
            "vault.read_only",
            "{name}"
        );
        assert_eq!(desk.status(), (true, Some(1)), "{name}");
        desk.workspace.close();
        assert!(bytes(&desk) == before, "{name}: files changed");
    }
}

// Nghiệm thu P-G16 Phần 2 ca 6: tệp chỉ mục của kho khác, dù mốc trùng con trỏ kho này, vẫn bị thay.
#[test]
fn an_index_from_another_vault_is_never_trusted() {
    let mut desk = Desk::new();
    let mut other = Desk::new();
    other.save(NEW_TEXT);
    other.run(BATCH_LIMIT).unwrap();
    desk.save("sương sớm");
    desk.run(BATCH_LIMIT).unwrap();
    assert_eq!(desk.workspace.cursor(), other.workspace.cursor());
    other.workspace.close();

    desk.put_index_back(other.copy_index());
    desk.open();
    assert_eq!(desk.status(), (true, Some(1)));
    assert_eq!(desk.hits(NEW_TEXT), 0);
    desk.run(BATCH_LIMIT).unwrap();
    assert_eq!(desk.status(), (false, Some(2)));
    assert_eq!((desk.hits(NEW_TEXT), desk.hits("sương sớm")), (0, 1));
    assert!(desk.replayed().is_empty());
}

// Nghiệm thu P-G16 Phần 2 ca 6: nhập gói đánh dấu cần dựng lại. Mốc của chỉ mục trước lúc nhập, dù khớp con
// trỏ hay đã lùi, không được dùng để bỏ qua lượt dựng.
#[test]
fn an_import_rebuilds_whatever_the_mark_says() {
    for behind in [false, true] {
        let mut desk = Desk::new();
        let before = desk.copy_index();
        desk.save("một chữ");
        desk.run(BATCH_LIMIT).unwrap();
        // Bản văn đến từ gói không có sự kiện `doc.saved` của riêng nó.
        desk.save(NEW_TEXT);
        desk.vault()
            .write(DbFile::Workspace, |tx| {
                let seq: i64 =
                    tx.query_row("SELECT max(seq) FROM core_events", [], |row| row.get(0))?;
                tx.execute(
                    "UPDATE core_events SET event_kind = 'xyz.changed' WHERE seq = ?1",
                    [seq],
                )?;
                tx.execute(
                    "UPDATE event_consumers SET state = 'rebuild_needed', last_seq = ?1
                     WHERE consumer_key = 'search'",
                    params![seq],
                )?;
                Ok(())
            })
            .unwrap();
        if behind {
            desk.put_index_back(before);
        } else {
            desk.edit_index("UPDATE search_meta SET indexed_seq = indexed_seq + 1");
        }
        desk.open();
        desk.run(BATCH_LIMIT).unwrap();
        desk.assert_caught_up(2);
        assert!(desk.replayed().is_empty());
    }
}
