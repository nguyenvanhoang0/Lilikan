//! Mốc trong ngày (phiếu P-E95): dọn rồi vẫn lấy lại được đoạn lỡ xóa, và `ver_list` kê đúng phần được giữ.

use super::*;
use crate::{
    common::id::OpId,
    foundation::n4_versions::{
        DayRevisions, VerCreateReq, VerListReq, VerListRes, ver_create, ver_list_at, write_revision,
    },
};

const SECOND_MS: i64 = 1_000;
// 20:00 UTC của một ngày còn xa, để bản trắng mang giờ máy lúc tạo Doc nằm ngoài 24 giờ gần nhất.
const DAY: i64 = 40_000;
const EIGHT_PM: i64 = DAY * DAY_MS + 20 * HOUR_MS;

struct Fixture {
    _dir: TestDirectory,
    vault: Vault,
    target: DocTarget,
}

impl Fixture {
    fn new() -> Self {
        let dir = TestDirectory::new();
        let vault = dir.open();
        let target = doc(&Editor::new(dir.open()), context(&vault));
        Self {
            _dir: dir,
            vault,
            target,
        }
    }

    // Ghi vào phiên bản đang viết, theo đúng thứ tự của `times`.
    fn write(&self, content: &ContentBlob, times: impl IntoIterator<Item = UtcMs>) -> Vec<Uuid> {
        self.vault
            .write(DbFile::Workspace, |tx| {
                times
                    .into_iter()
                    .map(|saved| {
                        let id = Uuid::new_v4();
                        let DocTarget { context_id, doc_id } = self.target;
                        let working = read_working_revision(tx, context_id, doc_id)?;
                        write_revision(tx, &working, id, content, "auto", saved)?;
                        Ok(id)
                    })
                    .collect()
            })
            .unwrap()
    }

    fn end_session(&self, revision: Uuid, at: UtcMs) {
        self.vault
            .write(DbFile::Workspace, |tx| {
                add_checkpoint(tx, self.target, revision, "session_end", at)
            })
            .unwrap();
    }

    fn list(&self, now: UtcMs) -> VerListRes {
        let DocTarget { context_id, doc_id } = self.target;
        ver_list_at(&self.vault, VerListReq { context_id, doc_id }, now).unwrap()
    }

    // Dọn, kèm kiểm danh sách trước và sau dọn là một: cột không kê mốc sắp bị bỏ.
    fn prune(&self, now: UtcMs) -> HashSet<Uuid> {
        let before = self.list(now).last_day;
        prune_history(&self.vault, now).unwrap();
        let after = self.list(now);
        assert_eq!(before, after.last_day);
        assert_eq!(
            prune_history(&self.vault, now).unwrap().revisions_deleted,
            0
        );
        after
            .revisions
            .iter()
            .map(|item| item.revision_id)
            .collect()
    }
}

fn every(step: i64, from: i64, to: i64) -> impl Iterator<Item = i64> {
    (from..to).step_by(usize::try_from(step).unwrap())
}

fn saved_times(day: &DayRevisions) -> Vec<i64> {
    day.day_points
        .iter()
        .map(|item| item.saved_utc_ms)
        .collect()
}

// Nghiệm thu P-E95, ca 1, 2: xóa nhầm lúc 20:30, tới 21:00 mới thấy.
#[test]
fn keeps_the_text_from_before_a_deletion_half_an_hour_ago() {
    let f = Fixture::new();
    let deletion = EIGHT_PM + 30 * MINUTE_MS;
    let with_scene = f.write(
        &blob("scene"),
        every(10 * SECOND_MS, deletion - 10 * MINUTE_MS, deletion),
    );
    let without = f.write(
        &blob("gone"),
        every(10 * SECOND_MS, deletion, deletion + 5 * MINUTE_MS),
    );
    assert_eq!((with_scene.len(), without.len()), (60, 30));

    let now = EIGHT_PM + HOUR_MS;
    let kept = f.prune(now);
    let last_with_scene = with_scene.last().unwrap();
    assert!(kept.contains(last_with_scene));
    let points = f.list(now).last_day.day_points;
    assert!(
        points
            .iter()
            .any(|item| item.revision_id == *last_with_scene)
    );
}

// Nghiệm thu P-E95, ca 3, 9: viết liền 8 giờ có tối đa 6 mốc mỗi giờ, cộng 12 lần tự lưu cuối.
#[test]
fn eight_hours_of_writing_list_at_most_six_points_an_hour() {
    let f = Fixture::new();
    let end = EIGHT_PM + 8 * HOUR_MS;
    let ids = f.write(&blob("text"), every(30 * SECOND_MS, EIGHT_PM, end));
    let day = f.list(end).last_day;
    assert_eq!(day.day_points.len(), 48);
    for hour in every(HOUR_MS, EIGHT_PM, end) {
        let times = saved_times(&day);
        let count = times
            .iter()
            .filter(|at| (hour..hour + HOUR_MS).contains(at));
        assert_eq!(count.count(), 6);
    }
    let latest: Vec<_> = day
        .latest_saves
        .iter()
        .map(|item| item.revision_id)
        .collect();
    // Lần lưu cuối là chữ đang có, không tính vào 12.
    assert_eq!(latest, ids[ids.len() - 13..ids.len() - 1]);

    let kept = f.prune(end);
    // Thêm bản trắng lúc tạo Doc.
    assert_eq!(kept.len(), 48 + 12 + 1);
}

// Nghiệm thu P-E95, ca 3b: vượt trần thì bỏ mốc 10 phút trước, dù mốc phiên cũ hơn, rồi mới tới lần tự lưu.
#[test]
fn over_budget_drops_day_points_then_sessions_then_latest_saves() {
    let f = Fixture::new();
    let session_blob = blob("session");
    let [session] = f.write(&session_blob, [EIGHT_PM - 3 * DAY_MS])[..] else {
        panic!("one write")
    };
    f.end_session(session, EIGHT_PM - 3 * DAY_MS);
    let [older] = f.write(&blob("older point"), [EIGHT_PM])[..] else {
        panic!("one write")
    };
    let [newer] = f.write(&blob("newer point"), [EIGHT_PM + 10 * MINUTE_MS])[..] else {
        panic!("one write")
    };
    let latest = f.write(
        &blob("latest"),
        every(
            SECOND_MS,
            EIGHT_PM + 20 * MINUTE_MS,
            EIGHT_PM + 20 * MINUTE_MS + 13 * SECOND_MS,
        ),
    );
    // Lần ghi cuối luôn được giữ nên mang blob khác, để blob của 12 lần tự lưu còn tính dung lượng.
    let end = EIGHT_PM + 21 * MINUTE_MS;
    f.write(&blob("last write"), [end]);

    f.vault
        .write(DbFile::Workspace, |tx| {
            let revisions = read_revisions(tx)?;
            let (groups, _) =
                retention_candidates(&revisions, read_sessions(tx)?, end, default_policy()?);
            let total = apply_budget(&revisions, &mut clone_groups(&groups), u64::MAX)?;
            // Bớt dần trần từng byte một nấc và ghi lại mốc rơi ra theo thứ tự.
            let mut budget = total;
            let mut dropped = Vec::new();
            while budget > 0 {
                let mut selected = clone_groups(&groups);
                budget = apply_budget(&revisions, &mut selected, budget - 1)?;
                let kept: HashSet<_> = selected.iter().flat_map(|group| &group.revisions).collect();
                for id in [session, older, newer, latest[12]] {
                    if !kept.contains(&id) && !dropped.contains(&id) {
                        dropped.push(id);
                    }
                }
            }
            assert_eq!(dropped, [older, newer, session, latest[12]]);
            Ok(())
        })
        .unwrap();
}

fn clone_groups(groups: &[RetainedGroup]) -> Vec<RetainedGroup> {
    groups
        .iter()
        .map(|group| RetainedGroup {
            revisions: group.revisions.clone(),
            checkpoints: group.checkpoints.clone(),
        })
        .collect()
}

// Nghiệm thu P-E95, ca 4: qua 24 giờ thì mốc 10 phút hết được giữ, mốc cuối phiên theo luật ngày.
#[test]
fn points_older_than_a_day_follow_the_daily_rule() {
    let f = Fixture::new();
    let ids = f.write(
        &blob("text"),
        every(MINUTE_MS, EIGHT_PM, EIGHT_PM + HOUR_MS),
    );
    let end = *ids.last().unwrap();
    f.end_session(end, EIGHT_PM + HOUR_MS);
    let edge = EIGHT_PM + 9 * MINUTE_MS + DAY_MS;
    assert_eq!(f.list(edge).last_day.day_points.len(), 6);
    assert_eq!(f.list(edge + 1).last_day.day_points.len(), 5);

    f.write(&blob("today"), [EIGHT_PM + 2 * DAY_MS]);

    let kept = f.prune(EIGHT_PM + 2 * DAY_MS + MINUTE_MS);
    let left: Vec<_> = ids.iter().filter(|id| kept.contains(id)).collect();
    assert_eq!(left, [&end]);
}

// Nghiệm thu P-E95, ca 5: đồng hồ lùi một giờ vẫn giữ bản mới nhất và mọi khung vừa viết; lùi một năm thì
// phần mang giờ tương lai dồn lại một mốc.
#[test]
fn a_clock_moved_back_keeps_the_newest_text_and_does_not_pile_up() {
    for (back, future_points) in [(HOUR_MS, 6), (365 * DAY_MS, 1)] {
        let f = Fixture::new();
        f.write(
            &blob("before"),
            every(MINUTE_MS, EIGHT_PM, EIGHT_PM + HOUR_MS),
        );
        let now = EIGHT_PM + HOUR_MS - back;
        let after = f.write(&blob("after"), every(SECOND_MS, now - 20 * SECOND_MS, now));
        let kept = f.prune(now);
        assert!(kept.contains(after.last().unwrap()));
        let day = f.list(now).last_day;
        assert_eq!(day.day_points.len(), future_points + 1);
        let latest: Vec<_> = day
            .latest_saves
            .iter()
            .map(|item| item.revision_id)
            .collect();
        assert_eq!(latest, after[after.len() - 13..after.len() - 1]);
    }
}

// Nghiệm thu P-E95, ca 6: hai phiên bản cùng viết trong một khung 10 phút giữ mốc riêng.
#[test]
fn each_version_keeps_its_own_points() {
    let f = Fixture::new();
    let first = f.write(
        &blob("v1"),
        every(SECOND_MS, EIGHT_PM, EIGHT_PM + 30 * SECOND_MS),
    );
    let DocTarget { context_id, doc_id } = f.target;
    let head = f.list(EIGHT_PM).working_revision_id;
    ver_create(
        &f.vault,
        VerCreateReq {
            op_id: OpId::new(),
            context_id,
            doc_id,
            expected_rev: head,
            source_revision_id: Some(head),
            label: None,
        },
        EIGHT_PM + MINUTE_MS,
    )
    .unwrap();
    let from = EIGHT_PM + 2 * MINUTE_MS;
    let second = f.write(&blob("v2"), every(SECOND_MS, from, from + 30 * SECOND_MS));

    let now = EIGHT_PM + HOUR_MS;
    let kept = f.prune(now);
    let day = f.list(now).last_day;
    let points: Vec<_> = day.day_points.iter().map(|item| item.revision_id).collect();
    assert_eq!(points, [first[29], second[29]]);
    assert_eq!(day.latest_saves.len(), 24);
    assert!(kept.contains(&first[18]) && kept.contains(&second[18]));
}

// Nghiệm thu P-E95, ca 8: 0:20 vẫn còn mốc 23:40 của hôm trước.
#[test]
fn a_point_from_before_midnight_is_still_listed_after_it() {
    let f = Fixture::new();
    let midnight = (DAY + 1) * DAY_MS;
    let written = f.write(
        &blob("scene"),
        every(
            10 * SECOND_MS,
            midnight - 20 * MINUTE_MS,
            midnight - 10 * MINUTE_MS,
        ),
    );
    f.write(
        &blob("gone"),
        every(10 * SECOND_MS, midnight - 10 * MINUTE_MS, midnight),
    );
    let now = midnight + 20 * MINUTE_MS;
    f.prune(now);
    let day = f.list(now).last_day;
    assert_eq!(day.day_points[0].revision_id, *written.last().unwrap());
    assert_eq!(day.day_points.len(), 2);
}

// Nghiệm thu P-E95, ca 10: luật ngày chỉ giữ một phiên, mốc 10 phút giữ thêm bản cuối của hai phiên kia.
#[test]
fn the_ends_of_every_short_session_today_survive() {
    let f = Fixture::new();
    let ends: Vec<_> = [0, 2, 4]
        .map(|hour| {
            let from = EIGHT_PM - 6 * HOUR_MS + hour * HOUR_MS;
            let ids = f.write(
                &blob(hour),
                every(10 * SECOND_MS, from, from + 3 * MINUTE_MS),
            );
            let end = *ids.last().unwrap();
            f.end_session(end, from + 3 * MINUTE_MS);
            end
        })
        .into();
    let kept = f.prune(EIGHT_PM);
    assert!(ends.iter().all(|id| kept.contains(id)));
    let marked: Vec<_> = f.list(EIGHT_PM).checkpoints;
    assert_eq!(marked.len(), 3);
}

// Nghiệm thu P-E95, ca 11: xóa nhầm ngay trong khung 10 phút đang viết thì còn các lần tự lưu cuối.
#[test]
fn a_deletion_within_the_running_interval_is_found_in_the_latest_saves() {
    let f = Fixture::new();
    let from = EIGHT_PM + 21 * MINUTE_MS;
    let written = f.write(
        &blob("scene"),
        every(10 * SECOND_MS, from, from + 7 * MINUTE_MS),
    );
    let deletion = from + 7 * MINUTE_MS;
    let gone = f.write(&blob("gone"), [deletion, deletion + 10 * SECOND_MS]);
    f.end_session(gone[1], deletion + 10 * SECOND_MS);

    let now = EIGHT_PM + 31 * MINUTE_MS;
    f.prune(now);
    let day = f.list(now).last_day;
    assert_eq!(day.day_points.len(), 1);
    assert_eq!(day.day_points[0].revision_id, gone[1]);
    let last_with_scene = written.last().unwrap();
    assert!(
        day.latest_saves
            .iter()
            .any(|item| item.revision_id == *last_with_scene)
    );
}
