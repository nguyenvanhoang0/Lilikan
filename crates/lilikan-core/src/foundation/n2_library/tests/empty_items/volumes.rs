use std::{sync::mpsc, thread, time::Duration};

use rusqlite::{Transaction, params};
use serde_json::Value;

use super::super::chapters;
use super::{TestVault, assert_reused, chapter, story, volume, volume_req, volume_state};
use crate::{
    common::{
        UtcMs,
        error::AppError,
        id::{StoryId, VolumeId},
    },
    foundation::{
        n1_vault::{
            object_registry::create_object,
            storage::{DbFile, notify_on_next_enqueue},
        },
        n2_library::{LibStoryGetReq, LibVolumeCreateRes, lib_story_get, lib_volume_create},
    },
};

// Nghiệm thu P-A29: ca 14 giữ một giao dịch ghi, hai lượt Thêm cùng hàng đợi.
#[test]
fn queued_volume_creates_share_one_empty_volume() {
    const WAIT: Duration = Duration::from_secs(5);
    let test = TestVault::new();
    let vault = test.vault();
    let story_id = story(vault);
    let (ready, held) = mpsc::channel();
    let (unblock, release) = mpsc::channel();
    let (enqueued, queued) = mpsc::channel();
    let (finished, finishing) = mpsc::channel();

    let results: Vec<LibVolumeCreateRes> = thread::scope(|scope| {
        let hold = scope.spawn(move || {
            vault
                .write(DbFile::Workspace, |_| {
                    ready.send(()).unwrap();
                    release.recv_timeout(WAIT).unwrap();
                    Ok(())
                })
                .unwrap();
        });
        held.recv_timeout(WAIT).unwrap();
        for now in [10, 20] {
            let enqueued = enqueued.clone();
            let finished = finished.clone();
            scope.spawn(move || {
                notify_on_next_enqueue(enqueued);
                finished
                    .send(lib_volume_create(vault, volume_req(story_id), now))
                    .unwrap();
            });
        }
        queued.recv_timeout(WAIT).unwrap();
        queued.recv_timeout(WAIT).unwrap();
        let early = finishing.try_recv();
        unblock.send(()).unwrap();
        hold.join().unwrap();
        assert!(matches!(early, Err(mpsc::TryRecvError::Empty)));
        (0..2)
            .map(|_| finishing.recv_timeout(WAIT).unwrap().unwrap())
            .collect()
    });

    let first_id = results[0].volume_id;
    let (rows, events, _) = volume_state(vault, story_id, first_id);
    assert_eq!((rows, events), (1, 1));
    assert_eq!(results[1].volume_id, first_id);
    let reused: Vec<_> = results
        .iter()
        .map(|result| serde_json::to_value(result).unwrap()["reused"].clone())
        .collect();
    assert!(reused.contains(&Value::Bool(false)) && reused.contains(&Value::Bool(true)));
}

fn legacy_volume(
    tx: &Transaction<'_>,
    story_id: StoryId,
    id: VolumeId,
    sort_key: &str,
    now: UtcMs,
) -> Result<VolumeId, AppError> {
    create_object(tx, id.0, "volume", Some(story_id.0), now)?;
    tx.execute("INSERT INTO volumes (volume_id, story_id, title, sort_key, created_utc_ms) VALUES (?1, ?2, '', ?3, ?4)",
        params![id.to_bytes(), story_id.to_bytes(), sort_key, now])?;
    Ok(id)
}

// Nghiệm thu P-A29: ca 17 giữ cả ba Quyển cũ, chọn theo lúc tạo rồi khóa thứ tự.
#[test]
fn selects_newest_legacy_volume_without_removing_others() {
    let test = TestVault::new();
    let vault = test.vault();
    let story_id = story(vault);
    let mut tied_ids = [VolumeId::new(), VolumeId::new()];
    tied_ids.sort_unstable_by_key(|id| id.0);
    let [lower_id, higher_id] = tied_ids;
    let (older, earlier_key, expected) = vault
        .write(DbFile::Workspace, |tx| {
            Ok((
                legacy_volume(tx, story_id, VolumeId::new(), "d", 10)?,
                legacy_volume(tx, story_id, VolumeId::new(), "a", 20)?,
                legacy_volume(tx, story_id, lower_id, "b", 20)?,
            ))
        })
        .unwrap();
    let first = lib_volume_create(vault, volume_req(story_id), 30).unwrap();
    assert_eq!(first.volume_id, expected);
    let volumes = lib_story_get(vault, LibStoryGetReq { story_id })
        .unwrap()
        .volumes;
    assert_eq!(
        volumes
            .iter()
            .map(|item| item.volume_id)
            .collect::<Vec<_>>(),
        [earlier_key, expected, older]
    );
    assert_reused(&first, true);

    vault
        .write(DbFile::Workspace, |tx| {
            legacy_volume(tx, story_id, higher_id, "b", 20)
        })
        .unwrap();
    let reused = lib_volume_create(vault, volume_req(story_id), 31).unwrap();
    assert_eq!(reused.volume_id, higher_id);
    assert_reused(&reused, true);
    assert_eq!(volume_state(vault, story_id, reused.volume_id).0, 4);
}

// Nghiệm thu P-A29: ca 20 MHT-06, gửi lại lượt mở lại ngay trong cùng lần chạy.
#[test]
fn immediate_retry_of_reopen_still_does_not_write() {
    let test = TestVault::new();
    let vault = test.vault();
    let story_id = story(vault);
    let initial = volume(vault, story_id);
    let before = volume_state(vault, story_id, initial);
    let req = volume_req(story_id);
    let reopened = lib_volume_create(vault, req, 10).unwrap();
    let retried = lib_volume_create(vault, req, 20).unwrap();
    assert_eq!(reopened, retried);
    assert_eq!(retried.volume_id, initial);
    assert_eq!(volume_state(vault, story_id, initial), before);
    assert_reused(&retried, true);
}

// Nghiệm thu P-A29: ca 21, gửi lại lượt mở lại sau khi Quyển đã có Chương.
#[test]
fn retry_of_reopen_creates_when_previous_volume_is_no_longer_empty() {
    let test = TestVault::new();
    let vault = test.vault();
    let story_id = story(vault);
    let initial = volume(vault, story_id);
    let req = volume_req(story_id);
    let reopened = lib_volume_create(vault, req, 10).unwrap();
    let original_chapter = chapter(vault, story_id, Some(initial));
    let result = lib_volume_create(vault, req, 20).unwrap();
    let retry = lib_volume_create(vault, req, 30).unwrap();

    assert_eq!(reopened.volume_id, initial);
    assert_eq!(result.volume_id.0, req.op_id.0);
    assert_eq!(retry, result);
    assert_eq!(
        chapters(vault, story_id, Some(initial))[0].chapter_id,
        original_chapter
    );
    assert_eq!(volume_state(vault, story_id, initial).0, 2);
    assert_reused(&reopened, true);
    assert_reused(&result, false);
}
