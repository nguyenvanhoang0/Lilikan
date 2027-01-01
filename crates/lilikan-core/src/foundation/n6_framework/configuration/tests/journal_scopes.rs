// Nghiệm thu P-C47 ca 12: biết nơi nào tắt nhật ký bằng một câu SQL, không theo số Truyện.

use std::cell::Cell;

use rusqlite::trace::{TraceEvent, TraceEventCodes};

use super::{super::local::read_journal_disabled_scopes, *};
use crate::{
    common::id::{StoryId, VolumeId},
    foundation::{
        n1_vault::archive::{ArchiveOperation, archive},
        n2_library::{LibStoryCreateReq, LibVolumeCreateReq, lib_story_create, lib_volume_create},
    },
};

thread_local! {
    static STATEMENTS: Cell<usize> = const { Cell::new(0) };
}

/// Truyện có tên và một Quyển. Truyện chưa có tên thì lượt tạo kế dùng lại chính nó.
fn story_with_volume(vault: &Vault) -> (StoryId, VolumeId) {
    let op_id = OpId::new();
    let story_id = lib_story_create(vault, LibStoryCreateReq { op_id }, 1)
        .unwrap()
        .story_id;
    vault
        .write(DbFile::Workspace, |tx| {
            tx.execute(
                "UPDATE stories SET title = 'Truyện' WHERE story_id = ?1",
                [story_id.to_bytes()],
            )?;
            Ok(())
        })
        .unwrap();
    let op_id = OpId::new();
    let volume = lib_volume_create(vault, LibVolumeCreateReq { op_id, story_id }, 1).unwrap();
    (story_id, volume.volume_id)
}

/// Kết quả và số câu SQL đã chạy. Gắn bộ đếm trong cùng lượt đọc, vì lượt đọc sau có thể dùng kết nối khác.
fn counted(vault: &Vault) -> (Vec<ScopeTarget>, usize) {
    let counted = vault.read(DbFile::Workspace, |conn| {
        let hook: fn(TraceEvent<'_>) = |_| STATEMENTS.set(STATEMENTS.get() + 1);
        STATEMENTS.set(0);
        conn.trace_v2(TraceEventCodes::SQLITE_TRACE_STMT, Some(hook));
        let found = read_journal_disabled_scopes(conn);
        conn.trace_v2(TraceEventCodes::empty(), None);
        Ok((found?, STATEMENTS.get()))
    });
    counted.unwrap()
}

#[test]
fn disabled_scopes_take_one_statement_whatever_the_story_count() {
    let directory = TempDir(std::env::temp_dir().join(format!("lilikan-{}", Uuid::new_v4())));
    let vault = Vault::open(&directory.0).unwrap();
    let off = |target| set_journal(&vault, Some(target), json!(false));

    let (story, _) = story_with_volume(&vault);
    off(ScopeTarget::Story(story));
    let (_, volume) = story_with_volume(&vault);
    off(ScopeTarget::Volume(volume));
    // Bật riêng, hoặc thuộc Truyện đã lưu trữ thì không tính.
    let (kept_on, _) = story_with_volume(&vault);
    set_journal(&vault, Some(ScopeTarget::Story(kept_on)), json!(true));
    let (archived, its_volume) = story_with_volume(&vault);
    off(ScopeTarget::Story(archived));
    off(ScopeTarget::Volume(its_volume));
    let op = ArchiveOperation {
        op_id: OpId::new(),
        root_object_id: archived.0,
        reason: None,
        now: 8,
    };
    vault
        .write(DbFile::Workspace, |tx| archive(tx, &op, &[]))
        .unwrap();

    let expected = vec![ScopeTarget::Story(story), ScopeTarget::Volume(volume)];
    assert_eq!(counted(&vault), (expected.clone(), 1));
    for _ in 0..40 {
        story_with_volume(&vault);
    }
    assert_eq!(counted(&vault), (expected, 1));
}
