//! Đọc trạng thái trong lúc một lượt chụp khác giữ hàng (phiếu P-E94, ca 15).

use std::{sync::mpsc, thread, time::Duration};

use super::*;
use crate::{
    common::id::StoryId,
    foundation::{
        n1_vault::backup::{BackupStatus, queue::lock},
        n2_library::{LibStoryCreateReq, lib_story_create},
    },
};

// Đủ dài cho máy chậm; mã cũ chờ hết lượt chụp nên luôn chạm hạn này.
const LIMIT: Duration = Duration::from_secs(5);

fn story(f: &Fixture, title: &str) -> PackageScope {
    let req = LibStoryCreateReq { op_id: OpId::new() };
    let id = lib_story_create(&f.vault, req, 1).unwrap().story_id.0;
    // Truyện trống được tạo lại thì trả đúng Truyện cũ, nên đặt tên ngay.
    f.vault
        .write(DbFile::Workspace, |tx| {
            tx.execute(
                "UPDATE stories SET title=?1 WHERE story_id=?2",
                params![title, id.as_bytes()],
            )?;
            Ok(())
        })
        .unwrap();
    PackageScope::Story(id)
}

/// Đọc trạng thái `scope` ở luồng khác giữa lượt chụp Toàn Thư viện. Rỗng khi không trả về trong hạn.
fn read_during_library(f: &Fixture, scope: PackageScope) -> Option<BackupStatus> {
    let backup = Backup::new(&f.vault, f.clock.as_ref());
    let library = manual(&f.destination, PackageScope::Library);
    let (send, receive) = mpsc::channel();
    let mut seen = None;
    thread::scope(|threads| {
        backup
            .run_observed(
                Uuid::new_v4(),
                &library,
                &CodecRegistry::default(),
                &AtomicBool::new(false),
                &mut |boundary| {
                    if matches!(boundary, Boundary::Capture(Phase::BeforeSnapshot)) {
                        let send = send.clone();
                        threads.spawn(move || {
                            let backup = Backup::new(&f.vault, f.clock.as_ref());
                            let req = manual(&f.destination, scope);
                            let _ = send.send(backup.status(&req, &CodecRegistry::default()));
                        });
                        seen = receive.recv_timeout(LIMIT).ok();
                    }
                    Ok(())
                },
                |path| fs2::available_space(path),
            )
            .unwrap();
    });
    seen.map(Result::unwrap)
}

#[test]
fn a_story_shows_its_settled_result_while_the_library_is_being_captured() {
    let f = Fixture::new();
    let (covered, never) = (story(&f, "A"), story(&f, "B"));
    let published = publish(&f, &manual(&f.destination, covered));

    let status = read_during_library(&f, covered).expect("Status waited for the library capture");
    assert_eq!(status.generations, std::slice::from_ref(&published));
    assert_eq!(status.coverage.unwrap().generation_id, published.id);
    assert_eq!(status.state, BackupState::UpToDate);

    let status = read_during_library(&f, never).expect("Status waited for the library capture");
    assert_eq!(status.state, BackupState::Pending);
    assert!(status.generations.is_empty());

    // Đã sửa sau gói gần nhất thì đang chụp phạm vi khác vẫn nói đúng là chưa phủ.
    set_mark(&f.vault, f.mark() + 1);
    let status = read_during_library(&f, covered).expect("Status waited for the library capture");
    assert_eq!(status.state, BackupState::Pending);
    assert_eq!(status.generations, [published]);
}

#[test]
fn a_reader_behind_a_waiting_capture_does_not_wait_for_it() {
    // Kề bên: mở thẻ gửi nhiều lượt đọc cùng lúc, lượt chụp chen vào giữa hai lượt đọc.
    let f = Fixture::new();
    let queue = Backup::new(&f.vault, f.clock.as_ref()).queue;
    let waiting = |count| {
        while lock(&queue.state).waiting.len() != count {
            thread::yield_now();
        }
    };
    let (story, other) = (PackageScope::Story(Uuid::new_v4()), PackageScope::Library);
    let first = queue.wait_to_read(story).unwrap();
    let (send, receive) = mpsc::channel();
    thread::scope(|threads| {
        let queue = &queue;
        threads.spawn(move || {
            let turn = queue.wait(other);
            let skipped = receive.recv_timeout(LIMIT);
            drop(turn);
            assert_eq!(skipped, Ok(true));
        });
        waiting(1);
        threads.spawn(move || send.send(queue.wait_to_read(story).is_none()));
        waiting(2);
        drop(first);
    });
    // Hàng còn dùng được sau khi lượt đọc rời hàng.
    assert!(queue.wait_to_read(story).is_some());
}

#[test]
fn a_scope_is_named_until_it_is_gone() {
    let f = Fixture::new();
    let backup = Backup::new(&f.vault, f.clock.as_ref());
    let (_, target) = independent_doc(&f.vault);
    let draft = PackageScope::LibraryItem(target.doc_id.0);
    assert_eq!(backup.scope_title(draft).unwrap(), "Bản thảo");
    let named = story(&f, "Mùa gió chướng");
    assert_eq!(backup.scope_title(named).unwrap(), "Mùa gió chướng");
    assert_eq!(backup.scope_title(PackageScope::Library).unwrap(), "");
    for gone in [
        PackageScope::Story(StoryId::new().0),
        PackageScope::LibraryItem(Uuid::new_v4()),
    ] {
        assert_eq!(
            backup.scope_title(gone).unwrap_err().code,
            "notfound.object"
        );
    }
}
