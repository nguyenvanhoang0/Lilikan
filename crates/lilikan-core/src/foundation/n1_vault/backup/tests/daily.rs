//! Bảng ca P-G15: quá năm bản thì dọn bản tự động trùng ngày trước.

use super::{
    catch_up::{draft, rename, save},
    workflow::add_story,
    *,
};
use crate::common::file_ops::{Fault, with_faults};
use crate::foundation::n2_library::{
    LibChapterCreateReq, LibStoryCreateReq, lib_chapter_create, lib_story_create,
};
use std::num::NonZeroUsize;

const HOUR_MS: i64 = 3_600_000;
const DAY_MS: i64 = 24 * HOUR_MS;
const VIETNAM: i32 = 420;

/// Giờ lịch ở Việt Nam đổi sang UTC. Đêm 1 là một ngày tùy ý sau gốc 1970.
fn at(night: i64, hour: i64) -> i64 {
    (20_000 + night) * DAY_MS + (hour - 7) * HOUR_MS
}

fn request_as(f: &Fixture, scope: PackageScope, policy: BackupPolicy) -> BackupRequest<'_> {
    BackupRequest {
        policy,
        tz_offset_min: VIETNAM,
        ..manual(&f.destination, scope)
    }
}

/// Đổi tên Truyện rồi sao lưu, để hai lượt liền nhau không trùng nội dung. Không có lượt lưu nào.
fn renamed(
    f: &Fixture,
    scope: PackageScope,
    utc_ms: i64,
    policy: BackupPolicy,
) -> BackupGeneration {
    f.clock.set_utc_ms(utc_ms);
    rename(f, scope, &format!("Name {}", Uuid::new_v4()));
    publish(f, &request_as(f, scope, policy))
}

fn automatic(f: &Fixture, scope: PackageScope, utc_ms: i64) -> BackupGeneration {
    renamed(f, scope, utc_ms, BackupPolicy::SessionEnd)
}

/// Lưu chữ thật vào giờ đã cho. Bộ soạn thảo ghi giờ hệ thống, nên đặt lại giờ của lượt vừa lưu;
/// trigger bất biến được dựng lại ngay trong cùng giao dịch.
fn save_at(f: &Fixture, editor: &Editor, target: DocTarget, utc_ms: i64, text: &str) {
    const TRIGGER: &str = "doc_revisions_immutable";
    f.clock.set_utc_ms(utc_ms);
    save(editor, target, text);
    f.vault
        .write(DbFile::Workspace, |tx| {
            let trigger: String = tx.query_row(
                "SELECT sql FROM sqlite_schema WHERE type='trigger' AND name=?1",
                [TRIGGER],
                |row| row.get(0),
            )?;
            tx.execute_batch(&format!("DROP TRIGGER {TRIGGER}"))?;
            let moved = tx.execute(
                "UPDATE doc_revisions SET saved_utc_ms=?1 WHERE saved_utc_ms > ?1",
                [utc_ms],
            )?;
            assert!(moved > 0);
            tx.execute_batch(&trigger)?;
            Ok(())
        })
        .unwrap();
}

fn on_disk(root: &Path) -> Vec<String> {
    let mut names: Vec<_> = fs::read_dir(root)
        .unwrap()
        .map(|entry| entry.unwrap())
        .filter(|entry| entry.path().is_dir())
        .map(|entry| entry.file_name().into_string().unwrap())
        .collect();
    names.sort_unstable();
    names
}

/// Đúng các bản nêu ra còn trên đĩa, không hơn không kém.
fn assert_kept(all: &[BackupGeneration], kept: &[usize]) {
    let left: Vec<_> = (0..all.len())
        .filter(|&index| all[index].directory.is_dir())
        .collect();
    assert_eq!(left, kept);
    let root = all[0].directory.parent().unwrap();
    assert_eq!(on_disk(root).len(), kept.len());
}

// Nghiệm thu P-G15 ca 1: ba tối, mỗi tối nghỉ tay ba lần, chữ lưu thật ở một Chương.
#[test]
fn three_nights_keep_the_last_backup_of_each_night() {
    let f = Fixture::new();
    let story_id = lib_story_create(&f.vault, LibStoryCreateReq { op_id: OpId::new() }, 1)
        .unwrap()
        .story_id;
    let chapter = lib_chapter_create(
        &f.vault,
        LibChapterCreateReq {
            op_id: OpId::new(),
            story_id,
            context_id: None,
            volume_id: None,
        },
        3,
    )
    .unwrap();
    let context_id = f
        .vault
        .read(DbFile::Workspace, |conn| {
            let id: [u8; 16] = conn.query_row(
                "SELECT context_id FROM contexts WHERE scope_id=?1",
                [story_id.0.as_bytes()],
                |row| row.get(0),
            )?;
            Ok(ContextId(Uuid::from_bytes(id)))
        })
        .unwrap();
    let target = DocTarget {
        doc_id: chapter.doc_id,
        context_id,
    };
    let editor = Editor::new(f.vault.clone());
    let req = request_as(
        &f,
        PackageScope::Story(story_id.0),
        BackupPolicy::SessionEnd,
    );
    let mut all = Vec::new();
    for night in 1..=3 {
        for hour in [20, 21, 22] {
            save_at(
                &f,
                &editor,
                target,
                at(night, hour),
                &format!("Night {night}, {hour}"),
            );
            all.push(publish(&f, &req));
        }
    }
    // Mỗi tối trước còn bản 22 giờ; tối nay còn đủ ba.
    assert_kept(&all, &[2, 5, 6, 7, 8]);

    save_at(&f, &editor, target, at(4, 20), "Night 4");
    all.push(publish(&f, &req));
    assert_kept(&all, &[2, 5, 7, 8, 9]);
}

// Nghiệm thu P-G15 ca 1b: chưa đủ năm bản thì không dọn. Hồi quy, xanh trên mã cũ.
#[test]
fn the_first_night_keeps_every_backup() {
    let f = Fixture::new();
    let scope = add_story(&f, "First night");
    let mut all: Vec<_> = (20..=22)
        .map(|hour| automatic(&f, scope, at(1, hour)))
        .collect();
    assert_kept(&all, &[0, 1, 2]);
    all.extend((23..=24).map(|hour| automatic(&f, scope, at(1, hour) - HOUR_MS / 2)));
    assert_kept(&all, &[0, 1, 2, 3, 4]);
}

// Nghiệm thu P-G15 ca 1c: bản tạo bù mang ngày của lượt lưu nằm trong nó.
#[test]
fn a_catch_up_belongs_to_the_night_that_was_saved() {
    let f = Fixture::new();
    let (editor, target, scope) = draft(&f);
    let mut all = Vec::new();
    for night in 1..=4 {
        // Mở lại vào tối sau: tạo bù phần của tối trước, viết tiếp rồi đóng thẳng cửa sổ.
        if night > 1 {
            f.clock.set_utc_ms(at(night, 20));
            all.push(publish(&f, &request_as(&f, scope, BackupPolicy::CatchUp)));
        }
        save_at(
            &f,
            &editor,
            target,
            at(night, 22),
            &format!("Night {night}"),
        );
    }
    // Tối thứ năm: tạo bù phần tối thứ tư, rồi hai lượt nghỉ tay.
    f.clock.set_utc_ms(at(5, 20));
    all.push(publish(&f, &request_as(&f, scope, BackupPolicy::CatchUp)));
    for hour in [21, 22] {
        save_at(
            &f,
            &editor,
            target,
            at(5, hour),
            &format!("Night 5, {hour}"),
        );
        all.push(publish(
            &f,
            &request_as(&f, scope, BackupPolicy::SessionEnd),
        ));
    }
    // Bản tạo bù của tối bốn (3) không trùng ngày với hai bản tối năm: bản 21 giờ mới là bản trùng.
    assert_kept(&all, &[0, 1, 2, 3, 5]);
}

// Nghiệm thu P-G15 ca 2 và 5: bản bấm tay ở giữa không bị dọn và không làm bản tự động bị coi là trùng.
#[test]
fn a_backup_made_by_hand_is_never_a_duplicate() {
    let f = Fixture::new();
    let scope = add_story(&f, "By hand");
    let mut all = vec![
        automatic(&f, scope, at(1, 20)),
        automatic(&f, scope, at(2, 20)),
        renamed(&f, scope, at(2, 21), BackupPolicy::Manual),
        automatic(&f, scope, at(2, 22)),
        automatic(&f, scope, at(3, 20)),
        automatic(&f, scope, at(4, 20)),
    ];
    assert_kept(&all, &[0, 2, 3, 4, 5]);

    // Không còn cặp tự động nào trùng: bản tay cùng ngày với bản tự động không tính, nên bỏ bản cũ nhất.
    all.push(renamed(&f, scope, at(4, 21), BackupPolicy::Manual));
    assert_kept(&all, &[2, 3, 4, 5, 6]);
}

// Nghiệm thu P-G15 ca 3: 23:50 và 00:10 ở Việt Nam là hai ngày dù cùng một ngày UTC, và ngược lại.
#[test]
fn days_follow_the_local_calendar() {
    let minute = HOUR_MS / 60;
    let midnight = at(2, 0);
    for (first, second, kept) in [
        (
            midnight - 10 * minute,
            midnight + 10 * minute,
            [1, 2, 3, 4, 5],
        ),
        // 06:50 và 07:10 cùng ngày ở Việt Nam nhưng khác ngày UTC.
        (
            at(2, 7) - 10 * minute,
            at(2, 7) + 10 * minute,
            [0, 2, 3, 4, 5],
        ),
    ] {
        let f = Fixture::new();
        let scope = add_story(&f, "Midnight");
        let mut all = vec![automatic(&f, scope, at(0, 12))];
        all.extend([first, second].map(|utc_ms| automatic(&f, scope, utc_ms)));
        all.extend((3..=5).map(|night| automatic(&f, scope, at(night, 12))));
        assert_kept(&all, &kept);
    }
}

// Nghiệm thu P-G15 ca 4: sáu ngày liền còn năm bản gần nhất. Hồi quy, xanh trên mã cũ.
#[test]
fn six_different_days_keep_the_last_five() {
    let f = Fixture::new();
    let scope = add_story(&f, "Six days");
    let all: Vec<_> = (1..=6)
        .map(|night| automatic(&f, scope, at(night, 20)))
        .collect();
    assert_kept(&all, &[1, 2, 3, 4, 5]);
}

// Nghiệm thu P-G15 ca 5: đồng hồ lùi về một ngày đã có bản thì hai bản không liền nhau nên không trùng,
// và bản vừa tạo không bao giờ bị dọn dù giờ của nó cũ nhất.
#[test]
fn a_clock_set_back_never_drops_the_newest_backup() {
    let f = Fixture::new();
    let scope = add_story(&f, "Clock");
    let mut all: Vec<_> = (2..=6)
        .map(|night| automatic(&f, scope, at(night, 20)))
        .collect();
    all.push(automatic(&f, scope, at(3, 20)));
    assert_kept(&all, &[1, 2, 3, 4, 5]);
    all.push(automatic(&f, scope, at(1, 20)));
    assert_kept(&all, &[2, 3, 4, 5, 6]);
    // Lùi tiếp trong cùng ngày: bản trước đó trùng ngày, bản mới nhất còn.
    all.push(automatic(&f, scope, at(1, 19)));
    assert_kept(&all, &[2, 3, 4, 5, 7]);
}

// Ca kề bên của ca 5: đổi múi giờ thì mỗi bản giữ ngày theo độ lệch lúc chụp.
#[test]
fn each_backup_keeps_the_offset_of_its_own_capture() {
    let f = Fixture::new();
    let scope = add_story(&f, "Travel");
    let shifted = |utc_ms: i64, tz_offset_min: i32| {
        f.clock.set_utc_ms(utc_ms);
        rename(&f, scope, &format!("Name {utc_ms}"));
        publish(
            &f,
            &BackupRequest {
                tz_offset_min,
                ..request_as(&f, scope, BackupPolicy::SessionEnd)
            },
        )
    };
    let mut all = vec![
        shifted(at(1, 12), VIETNAM),
        // 23:00 ở Việt Nam, rồi hai giờ sau ở nơi lệch UTC-5: vẫn là ngày 2 theo lịch máy lúc đó.
        shifted(at(2, 23), VIETNAM),
        shifted(at(2, 25), -300),
    ];
    all.extend((4..=6).map(|night| shifted(at(night, 12), VIETNAM)));
    assert_kept(&all, &[0, 2, 3, 4, 5]);
}

fn publication(generation: &BackupGeneration) -> serde_json::Value {
    serde_json::from_slice(&fs::read(generation.directory.join("publication.json")).unwrap())
        .unwrap()
}

/// Bỏ trường ngày để bản giống bản do app cũ ghi.
fn forget_day(generation: &BackupGeneration) {
    let mut info = publication(generation);
    info.as_object_mut().unwrap().remove("content_day");
    fs::write(
        generation.directory.join("publication.json"),
        serde_json::to_vec(&info).unwrap(),
    )
    .unwrap();
}

// Nghiệm thu P-G15 ca 5b: bản cũ chưa ghi ngày dùng giờ công bố với độ lệch của bản mới nhất.
#[test]
fn an_old_backup_without_a_day_uses_its_publication_time() {
    let f = Fixture::new();
    let scope = add_story(&f, "Before the update");
    // 01:00 và 08:00 cùng ngày ở Việt Nam, khác ngày UTC.
    let mut all = vec![automatic(&f, scope, at(1, 12))];
    all.extend([1, 8].map(|hour| automatic(&f, scope, at(2, hour))));
    all.extend((3..=4).map(|night| automatic(&f, scope, at(night, 12))));
    all.iter().for_each(forget_day);
    all.push(automatic(&f, scope, at(5, 12)));
    assert_kept(&all, &[0, 2, 3, 4, 5]);
    assert_eq!(
        publication(&all[5])["content_day"]["tz_offset_min"],
        VIETNAM
    );
    assert!(publication(&all[4]).get("content_day").is_none());
}

// Ca kề bên của Bất biến 4: bản hỏng trùng ngày bị bỏ trước, bản lành còn nguyên.
#[test]
fn a_damaged_backup_of_the_same_day_does_not_replace_a_good_one() {
    let f = Fixture::new();
    let scope = add_story(&f, "Damaged");
    let mut all: Vec<_> = (1..=4)
        .map(|night| automatic(&f, scope, at(night, 20)))
        .collect();
    all.push(automatic(&f, scope, at(4, 21)));
    fs::write(all[4].package_directory().join("manifest.json"), b"{").unwrap();
    all.push(automatic(&f, scope, at(5, 20)));
    assert_kept(&all, &[0, 1, 2, 3, 5]);
}

// Ca kề bên của Bất biến 5: lượt chỉ đổi tên không có lượt lưu mới, nên lấy giờ công bố.
#[test]
fn a_backup_without_a_new_save_belongs_to_the_day_it_was_made() {
    let f = Fixture::new();
    let (editor, target, scope) = draft(&f);
    let mut all = Vec::new();
    for night in 1..=6 {
        // Chỉ hai tối đầu có chữ mới; các tối sau chỉ đổi tên.
        if night <= 2 {
            save_at(
                &f,
                &editor,
                target,
                at(night, 20),
                &format!("Night {night}"),
            );
        }
        f.clock.set_utc_ms(at(night, 21));
        f.vault
            .write(DbFile::Workspace, |tx| {
                tx.execute(
                    "UPDATE docs SET title=?1 WHERE doc_id=?2",
                    params![format!("Title {night}"), target.doc_id.0.as_bytes()],
                )?;
                Ok(())
            })
            .unwrap();
        all.push(publish(
            &f,
            &request_as(&f, scope, BackupPolicy::SessionEnd),
        ));
    }
    assert_kept(&all, &[1, 2, 3, 4, 5]);
}

const RENAME_OLD: &str = "backup.rename_pruned";
const REMOVE_OLD: &str = "backup.remove_pruned";

fn first(point: &'static str, fault: Fault) -> [(&'static str, NonZeroUsize, Fault); 1] {
    [(point, NonZeroUsize::MIN, fault)]
}

// Nghiệm thu P-G15 ca 6: bản cũ đang bị giữ thì để lại, lượt này vẫn thành công, lượt sau dọn.
#[test]
fn a_held_backup_waits_for_the_next_turn() {
    let f = Fixture::new();
    let scope = add_story(&f, "Held");
    let mut all = vec![
        automatic(&f, scope, at(1, 20)),
        automatic(&f, scope, at(2, 20)),
    ];
    all.extend([20, 21, 22].map(|hour| automatic(&f, scope, at(3, hour))));
    let (newest, _) = with_faults(&first(RENAME_OLD, Fault::AccessDenied), || {
        automatic(&f, scope, at(4, 20))
    })
    .unwrap();
    all.push(newest);
    assert_kept(&all, &[0, 1, 2, 3, 4, 5]);
    let backup = Backup::new(&f.vault, f.clock.as_ref());
    let req = request_as(&f, scope, BackupPolicy::SessionEnd);

    let status = backup.status(&req, &CodecRegistry::default()).unwrap();
    assert_eq!(status.state, BackupState::UpToDate);
    assert_eq!(status.generations.len(), 5);
    assert_kept(&all, &[0, 1, 3, 4, 5]);
}

// Nghiệm thu P-G15 ca 6: đổi tên được mà xóa chưa xong thì phần dở không bị đếm là gói hỏng,
// không báo có lượt sao lưu dở, và lượt sau xóa nốt.
#[test]
fn a_half_removed_backup_is_neither_counted_nor_reported() {
    let f = Fixture::new();
    let scope = add_story(&f, "Half removed");
    let mut all: Vec<_> = (1..=5)
        .map(|night| automatic(&f, scope, at(night, 20)))
        .collect();
    let (newest, _) = with_faults(&first(REMOVE_OLD, Fault::AccessDenied), || {
        automatic(&f, scope, at(6, 20))
    })
    .unwrap();
    all.push(newest);
    let root = all[0].directory.parent().unwrap().to_path_buf();
    assert!(!all[0].directory.exists());
    assert_eq!(on_disk(&root).len(), 6, "the leftover is still there");
    let folders = publications::generation_folders(
        &root,
        crate::foundation::n1_vault::package::StagingIo(None),
    )
    .unwrap();
    assert_eq!((folders.complete.len(), folders.partial), (5, false));

    // Vẫn bị giữ ở lượt sau: bỏ qua, không trả lỗi, không dọn thêm bản lành nào.
    let backup = Backup::new(&f.vault, f.clock.as_ref());
    let req = request_as(&f, scope, BackupPolicy::SessionEnd);
    let (status, _) = with_faults(&first(REMOVE_OLD, Fault::AccessDenied), || {
        backup.status(&req, &CodecRegistry::default())
    })
    .unwrap();
    assert_eq!(status.unwrap().generations.len(), 5);
    assert_eq!(on_disk(&root).len(), 6);

    backup.status(&req, &CodecRegistry::default()).unwrap();
    assert_kept(&all, &[1, 2, 3, 4, 5]);
}
