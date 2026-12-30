//! Mở kho không chờ FTS5 tự kiểm; phép kiểm đủ chạy ở nền (P-C36).

use std::{
    fs,
    num::NonZeroU32,
    path::Path,
    sync::{
        Arc,
        atomic::{AtomicBool, AtomicUsize, Ordering},
        mpsc,
    },
    thread,
};

use rusqlite::Connection;

use crate::{
    common::error::AppError,
    foundation::{
        n1_vault::storage::{DbFile, Vault, on_index_check_step},
        n3_editor::DocTarget,
        n5_search::{
            SearchIndex, SearchQueryReq, SearchScope, run_search_index, search_query, search_status,
        },
    },
};

use super::{BATCH_LIMIT, NOW, WAIT, Workspace, save};

const TEXT: &str = "trăng trên bến cũ";
const LIMIT: NonZeroU32 = NonZeroU32::new(100).unwrap();

/// Kho đã đóng, chỉ mục ở thế hệ 2 và đủ lớn để phép kiểm đủ xem cờ hủy nhiều lần.
fn closed_workspace() -> (Workspace, DocTarget) {
    let mut workspace = Workspace::new();
    let editor = workspace.editor();
    let target = workspace.create_doc(&editor, "Bản thảo");
    save(&editor, target, TEXT);
    workspace.update();
    set_consumer(workspace.vault(), "rebuild_needed");
    workspace.update();
    workspace
        .vault()
        .write(DbFile::Index, |tx| {
            // Hàng không có nguồn: phép kiểm đọc tới, lượt tìm thì không thấy.
            tx.execute(
                "WITH RECURSIVE n(i) AS (SELECT 1000 UNION ALL SELECT i + 1 FROM n WHERE i < 5000)
                 INSERT INTO search_postings (rowid, body, body_folded)
                 SELECT i, 'hàng độn ' || i, 'hang don ' || i FROM n",
                [],
            )?;
            Ok(())
        })
        .unwrap();
    drop(editor);
    workspace.close();
    (workspace, target)
}

fn reopen(workspace: &mut Workspace) {
    workspace.vault = Some(Vault::open(&workspace.directory).unwrap());
}

fn set_consumer(vault: &Vault, state: &str) {
    vault
        .write(DbFile::Workspace, |tx| {
            tx.execute(
                "UPDATE event_consumers SET state = ?1 WHERE consumer_key = 'search'",
                [state],
            )?;
            Ok(())
        })
        .unwrap();
}

fn make_read_only(workspace: &mut Workspace) {
    reopen(workspace);
    workspace
        .vault()
        .write(DbFile::Workspace, |tx| {
            tx.execute(
                "INSERT INTO vault_capabilities
                    (capability_key, owner_part, format_version, need_to_write,
                     first_app_version, added_utc_ms)
                 VALUES ('test.unknown', 'test', 1, 1, '9.0.0', 1)",
                [],
            )?;
            Ok(())
        })
        .unwrap();
    workspace.close();
}

fn index_path(workspace: &Workspace) -> std::path::PathBuf {
    workspace.directory.join("index.sqlite3")
}

/// Đổi 8 byte giữa một trang lá của chỉ mục từ, thẳng trong tệp. Cấu trúc các bảng vẫn đúng.
fn flip_bytes(path: &Path) {
    let block: Vec<u8> = Connection::open(path)
        .unwrap()
        .query_row(
            "SELECT block FROM search_postings_data WHERE id > 10
             ORDER BY length(block) DESC LIMIT 1",
            [],
            |row| row.get(0),
        )
        .unwrap();
    let middle = &block[block.len() / 2..][..32];
    let mut bytes = fs::read(path).unwrap();
    let at = bytes
        .windows(middle.len())
        .position(|window| window == middle)
        .unwrap();
    for byte in &mut bytes[at..at + 8] {
        *byte ^= 0x15;
    }
    fs::write(path, bytes).unwrap();
}

/// Bỏ bảng độ dài mà phép xếp hạng cần: lượt tìm lỗi, cấu trúc các bảng vẫn đúng.
fn break_ranking(path: &Path) {
    let db = Connection::open(path).unwrap();
    assert!(
        db.execute("DELETE FROM search_postings_docsize", [])
            .unwrap()
            > 0
    );
}

fn query(workspace: &Workspace) -> Result<usize, AppError> {
    let found = search_query(
        workspace.vault(),
        SearchQueryReq {
            query: TEXT,
            scope: SearchScope::Context(workspace.context),
            limit: BATCH_LIMIT,
            doc_kinds: None,
            source_parts: None,
        },
    )?;
    Ok(found.hits.len())
}

/// `(updating, generation)`.
fn status(workspace: &Workspace) -> (bool, Option<i64>) {
    let status = search_status(workspace.vault()).unwrap();
    (status.updating, status.generation)
}

fn run(workspace: &Workspace, cancel: &Arc<AtomicBool>) -> Result<(), AppError> {
    run_search_index(workspace.search(), LIMIT, NOW, cancel)
}

/// Đếm số lần phép kiểm trên luồng này xem cờ hủy.
fn count_steps() -> Arc<AtomicUsize> {
    let steps = Arc::new(AtomicUsize::new(0));
    let seen = steps.clone();
    on_index_check_step(move || {
        seen.fetch_add(1, Ordering::Relaxed);
    });
    steps
}

// Nghiệm thu P-C36 ca 1: FTS5 hỏng bên trong mà lượt mở không biết, tức là không chạm phép tự kiểm.
// Nghiệm thu P-C36 ca 2b: phép kiểm nền thấy, bỏ thế hệ hỏng rồi mới dựng nên thế hệ đếm lại từ 1.
#[test]
fn opening_skips_the_fts_check_and_the_background_check_rebuilds() {
    let (mut workspace, target) = closed_workspace();
    flip_bytes(&index_path(&workspace));
    reopen(&mut workspace);
    assert_eq!(status(&workspace), (true, Some(2)));

    run(&workspace, &Arc::default()).unwrap();
    assert_eq!(status(&workspace), (false, Some(1)));
    let hits = workspace.query(TEXT);
    assert_eq!(hits.len(), 1);
    assert_eq!(hits[0].source_id, target.doc_id.0);
}

// Nghiệm thu P-C36 ca 2: tệp cụt hay có trang rác thì biết ngay lúc mở, chưa cần lượt nền.
#[test]
fn structural_damage_is_known_as_soon_as_the_vault_opens() {
    let roots = |path: &Path| -> Vec<(String, u32)> {
        let db = Connection::open(path).unwrap();
        let mut tables = db
            .prepare(
                "SELECT name, rootpage FROM sqlite_schema WHERE type = 'table' AND rootpage > 0",
            )
            .unwrap();
        let rows = tables.query_map([], |row| Ok((row.get(0)?, row.get(1)?)));
        rows.unwrap().collect::<Result<_, _>>().unwrap()
    };
    let (mut workspace, _) = closed_workspace();
    let path = index_path(&workspace);
    let sound = fs::read(&path).unwrap();
    let page = usize::from(u16::from_be_bytes([sound[16], sound[17]]));

    let mut damaged = vec![("half".to_owned(), sound[..sound.len() / 2].to_vec())];
    for table in [
        "search_postings_data",
        "search_postings_content",
        "search_sources",
    ] {
        let (name, root) = roots(&path).into_iter().find(|row| row.0 == table).unwrap();
        let mut bytes = sound.clone();
        let end = root as usize * page;
        bytes[end - page..end].fill(0xA5);
        damaged.push((name, bytes));
    }
    for (name, bytes) in damaged {
        fs::write(&path, bytes).unwrap();
        reopen(&mut workspace);
        assert_eq!(status(&workspace), (true, None), "{name}");
        run(&workspace, &Arc::default()).unwrap();
        assert_eq!(status(&workspace), (false, Some(1)), "{name}");
        assert_eq!(query(&workspace).unwrap(), 1, "{name}");
        workspace.close();
    }
}

// Nghiệm thu P-C36 ca 3: đang kiểm vẫn lưu được, và cùng lượt chạy đó bắt kịp chữ vừa lưu.
#[test]
fn a_chapter_saved_during_the_check_is_indexed_afterwards() {
    let (mut workspace, target) = closed_workspace();
    reopen(&mut workspace);
    let editor = workspace.editor();
    let index = SearchIndex::for_vault(workspace.search().vault()).unwrap();
    let (entered, checking) = mpsc::channel();
    let (release, resume) = mpsc::channel::<()>();
    let running = thread::spawn(move || {
        let mut held = false;
        on_index_check_step(move || {
            if !std::mem::replace(&mut held, true) {
                entered.send(()).unwrap();
                resume.recv_timeout(WAIT).unwrap();
            }
        });
        run_search_index(&index, LIMIT, NOW, &Arc::default())
    });
    checking.recv_timeout(WAIT).unwrap();
    save(&editor, target, "mưa trên mái lá");
    assert_eq!(status(&workspace), (true, Some(2)));
    release.send(()).unwrap();
    running.join().unwrap().unwrap();

    assert_eq!(status(&workspace), (false, Some(2)));
    assert_eq!(workspace.query("mưa trên mái lá").len(), 1);
}

// Nghiệm thu P-C36 ca 4: hủy giữa phép kiểm thì dừng ở lần xem cờ đó; lượt mở vẫn tính là chưa kiểm.
#[test]
fn cancelling_stops_the_check_at_the_next_look() {
    let (mut workspace, _) = closed_workspace();
    reopen(&mut workspace);
    let cancel = Arc::new(AtomicBool::new(false));
    let steps = Arc::new(AtomicUsize::new(0));
    let (seen, stop) = (steps.clone(), cancel.clone());
    on_index_check_step(move || {
        if seen.fetch_add(1, Ordering::Relaxed) == 2 {
            stop.store(true, Ordering::Relaxed);
        }
    });
    assert_eq!(run(&workspace, &cancel).unwrap_err().code, "op.cancelled");
    assert_eq!(steps.load(Ordering::Relaxed), 3);
    assert_eq!(status(&workspace), (true, Some(2)));
    assert_eq!(query(&workspace).unwrap(), 1);

    let steps = count_steps();
    run(&workspace, &Arc::default()).unwrap();
    assert!(steps.load(Ordering::Relaxed) > 10, "index is too small");
    assert_eq!(status(&workspace), (false, Some(2)));
}

// Nghiệm thu P-C36 ca 4: cờ bật trước khi câu kiểm bắt đầu cũng dừng ở lần xem đầu tiên.
#[test]
fn a_flag_raised_before_the_check_still_cancels_it() {
    let (mut workspace, _) = closed_workspace();
    reopen(&mut workspace);
    let steps = count_steps();
    let error = workspace
        .vault()
        .check_index(&Arc::new(AtomicBool::new(true)))
        .unwrap_err();
    assert_eq!(error.code, "op.cancelled");
    assert_eq!(steps.load(Ordering::Relaxed), 1);
    assert_eq!(status(&workspace), (true, Some(2)));
}

// Nghiệm thu P-C36 ca 5: tệp kho hỏng vẫn không mở được, cùng mã lỗi.
#[test]
fn a_damaged_workspace_file_still_refuses_to_open() {
    let (workspace, _) = closed_workspace();
    let path = workspace.directory.join("workspace.sqlite3");
    fs::OpenOptions::new()
        .write(true)
        .open(path)
        .unwrap()
        .set_len(100)
        .unwrap();
    let error = Vault::open(&workspace.directory).err().unwrap();
    assert_eq!(error.code, "io.unreadable");
}

// Nghiệm thu P-C36 ca 6: mở ra là tìm được, kèm trạng thái đang cập nhật tới khi kiểm xong một lần.
#[test]
fn search_answers_before_the_check_and_settles_after_one_run() {
    let (mut workspace, _) = closed_workspace();
    reopen(&mut workspace);
    assert_eq!(status(&workspace), (true, Some(2)));
    assert_eq!(query(&workspace).unwrap(), 1);

    let steps = count_steps();
    run(&workspace, &Arc::default()).unwrap();
    let once = steps.load(Ordering::Relaxed);
    assert_eq!(status(&workspace), (false, Some(2)));
    workspace.update();
    run(&workspace, &Arc::default()).unwrap();
    assert_eq!(steps.load(Ordering::Relaxed), once, "checked again");
}

// Nghiệm thu P-C36 ca 6b: kho chỉ đọc tìm được ngay và không báo đang cập nhật.
#[test]
fn a_read_only_vault_is_ready_without_a_background_check() {
    let (mut workspace, _) = closed_workspace();
    make_read_only(&mut workspace);
    reopen(&mut workspace);
    assert!(workspace.vault().is_read_only());
    assert_eq!(status(&workspace), (false, Some(2)));
    assert_eq!(query(&workspace).unwrap(), 1);
}

// Nghiệm thu P-C36 ca 6b: hỏng cấu trúc thì như nay; hỏng bên trong thì lượt tìm trả lỗi có nghĩa,
// và trạng thái thành chưa đủ để màn báo chỉ mục chưa cập nhật được.
#[test]
fn a_read_only_vault_reports_a_damaged_index() {
    let (mut workspace, _) = closed_workspace();
    make_read_only(&mut workspace);
    let path = index_path(&workspace);
    let sound = fs::read(&path).unwrap();

    break_ranking(&path);
    reopen(&mut workspace);
    assert_eq!(status(&workspace), (false, Some(2)));
    assert_eq!(query(&workspace).unwrap_err().code, "io.unreadable");
    assert_eq!(status(&workspace), (true, None));
    workspace.close();

    fs::write(&path, &sound[..sound.len() / 2]).unwrap();
    reopen(&mut workspace);
    assert_eq!(status(&workspace), (true, None));
    assert_eq!(query(&workspace).unwrap(), 0);
}

// Nghiệm thu P-C36 ca 6c: bên nhận tạm dừng thì vòng bắt kịp thoát ngay và trạng thái như trước.
#[test]
fn a_paused_consumer_does_not_spin_on_an_unchecked_index() {
    let (mut workspace, _) = closed_workspace();
    reopen(&mut workspace);
    set_consumer(workspace.vault(), "paused");
    assert_eq!(status(&workspace), (false, Some(2)));
    let index = SearchIndex::for_vault(workspace.search().vault()).unwrap();
    let (done, finished) = mpsc::channel();
    thread::spawn(move || {
        let _ = done.send(run_search_index(&index, LIMIT, NOW, &Arc::default()));
    });
    finished.recv_timeout(WAIT).unwrap().unwrap();
    assert!(workspace.vault().index_needs_check());

    set_consumer(workspace.vault(), "running");
    assert_eq!(status(&workspace), (true, Some(2)));
    run(&workspace, &Arc::default()).unwrap();
    assert_eq!(status(&workspace), (false, Some(2)));
}

// Nghiệm thu P-C36 bất biến 2: chưa kiểm xong mà lượt đọc gặp tệp hỏng thì tính như phép kiểm báo
// hỏng, ở cả hai đường đọc.
#[test]
fn a_read_that_meets_damage_first_counts_as_a_failed_check() {
    let ranked = |index: &Connection| -> Result<i64, AppError> {
        Ok(index.query_row(
            "SELECT rowid FROM search_postings WHERE search_postings MATCH 'trăng' ORDER BY rank",
            [],
            |row| row.get(0),
        )?)
    };
    for by_file in [false, true] {
        let (mut workspace, _) = closed_workspace();
        break_ranking(&index_path(&workspace));
        reopen(&mut workspace);
        assert_eq!(status(&workspace), (true, Some(2)));
        if by_file {
            let error = workspace.vault().read(DbFile::Index, ranked).unwrap_err();
            assert_eq!(error.code, "io.unreadable");
        } else {
            assert_eq!(query(&workspace).unwrap(), 0);
        }
        assert_eq!(status(&workspace), (true, None));
        run(&workspace, &Arc::default()).unwrap();
        assert_eq!(status(&workspace), (false, Some(1)));
        assert_eq!(query(&workspace).unwrap(), 1);
    }
}
