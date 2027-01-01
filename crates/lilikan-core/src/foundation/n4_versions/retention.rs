//! Rút gọn lịch sử N4 theo chính sách lưu trữ 17 §5.3.

use std::{
    cmp::Reverse,
    collections::{HashMap, HashSet},
    sync::OnceLock,
};

use rusqlite::Transaction;
use serde::Deserialize;
use uuid::Uuid;

mod storage;

use crate::{
    common::{UtcMs, error::AppError},
    foundation::n1_vault::{
        package::with_content_cleanup,
        storage::{DbFile, Vault},
    },
};
use storage::{read_revisions, read_sessions, release_restore_source_pins};

const MINUTE_MS: i64 = 60 * 1_000;
const HOUR_MS: i64 = 60 * MINUTE_MS;
const DAY_MS: i64 = 24 * HOUR_MS;

#[derive(Deserialize)]
struct Defaults {
    #[serde(rename = "lich_su")]
    history: RetentionPolicy,
}

#[derive(Deserialize)]
pub(super) struct RetentionPolicy {
    #[serde(rename = "moc_ky_thuat_so_luong")]
    technical_count: DefaultValue<usize>,
    #[serde(rename = "moc_ky_thuat_cua_so")]
    technical_hours: DefaultValue<i64>,
    #[serde(rename = "moc_trong_ngay_moi")]
    day_point_minutes: DefaultValue<i64>,
    #[serde(rename = "moc_phien_hang_ngay")]
    daily_days: DefaultValue<i64>,
    #[serde(rename = "moc_phien_hang_tuan_den")]
    weekly_days: DefaultValue<i64>,
    #[serde(rename = "ngan_sach_tu_dong")]
    budget_mib: DefaultValue<u64>,
}

#[derive(Deserialize)]
struct DefaultValue<T> {
    #[serde(rename = "gia_tri")]
    value: T,
}

/// Kết quả dọn lịch sử và byte nén còn do lịch sử tự động giữ.
#[derive(Debug, PartialEq, Eq)]
pub struct HistoryCleanup {
    pub revisions_deleted: usize,
    pub checkpoints_deleted: usize,
    pub blobs_deleted: usize,
    pub automatic_bytes: u64,
}

/// Chính sách giữ lịch sử của `tham_so_mac_dinh.toml`, đọc một lần cho cả tiến trình.
pub(super) fn default_policy() -> Result<&'static RetentionPolicy, AppError> {
    static DEFAULTS: OnceLock<Result<Defaults, AppError>> = OnceLock::new();
    let defaults = DEFAULTS
        .get_or_init(|| {
            toml::from_str(include_str!(concat!(
                env!("CARGO_MANIFEST_DIR"),
                "/../../docs/phat-trien/sqlite/tham_so_mac_dinh.toml"
            )))
            .map_err(|error| AppError::new("internal.bug").with_detail(error.to_string()))
        })
        .as_ref()
        .map_err(Clone::clone)?;
    Ok(&defaults.history)
}

/// Dọn lịch sử của Thư viện trong một giao dịch, giữ mốc có tham chiếu nghiệp vụ.
/// Hàng ghi của Kho tuần tự hóa việc dọn với lần lưu; lỗi lưu trữ trả theo mã `db.*` hoặc `vault.*`.
pub fn prune_history(vault: &Vault, now: UtcMs) -> Result<HistoryCleanup, AppError> {
    let policy = default_policy()?;
    with_content_cleanup(vault, |can_delete_blob| {
        vault.write(DbFile::Workspace, |tx| {
            prune_transaction(tx, now, policy, can_delete_blob)
        })
    })
}

// Ngữ cảnh, Doc và phiên bản: mỗi phiên bản giữ mốc riêng.
pub(super) type HistoryKey = ([u8; 16], [u8; 16], [u8; 16]);

/// Phần của một revision mà luật giữ trong ngày cần.
pub(super) struct SavedPoint {
    pub(super) key: HistoryKey,
    pub(super) id: Uuid,
    pub(super) saved: UtcMs,
    pub(super) write_order: i64,
    /// Lần tự lưu không được giữ vì lý do nào khác.
    pub(super) technical: bool,
}

/// Các mốc giữ trong 24 giờ gần nhất, mới ghi đứng trước. Một mốc có thể nằm ở cả hai danh sách.
pub(super) struct DayHistory {
    /// Bản sau cùng của mỗi khung 10 phút có viết.
    pub(super) day_points: Vec<Uuid>,
    /// Các lần tự lưu mới nhất.
    pub(super) latest_saves: Vec<Uuid>,
}

/// Chọn mốc giữ trong ngày (17 §5.3, phiếu P-E95). Lượt dọn và `ver_list` cùng gọi hàm này, để cột
/// Phiên bản không kê mốc mà lượt dọn sẽ bỏ. Thứ tự ghi quyết định bản nào sau cùng, kể cả khi đồng hồ lùi.
pub(super) fn select_day_history(
    mut points: Vec<SavedPoint>,
    now: UtcMs,
    policy: &RetentionPolicy,
) -> DayHistory {
    let window = policy.technical_hours.value * HOUR_MS;
    let interval = policy.day_point_minutes.value * MINUTE_MS;
    let since = now.saturating_sub(window);
    // Đồng hồ lùi để lại mốc mang giờ sau `now`. Giữ từng khung tới 24 giờ phía trước để không mất phần vừa
    // viết; xa hơn thì dồn vào một khung, nếu không chúng được giữ mãi.
    let latest = now.saturating_add(window);
    points.retain(|point| point.saved >= since);
    points.sort_unstable_by_key(|point| Reverse(point.write_order));
    let mut intervals = HashSet::new();
    let mut counts: HashMap<HistoryKey, usize> = HashMap::new();
    let mut history = DayHistory {
        day_points: Vec::new(),
        latest_saves: Vec::new(),
    };
    for point in points {
        if intervals.insert((point.key, point.saved.min(latest).div_euclid(interval))) {
            history.day_points.push(point.id);
        }
        if point.technical {
            let count = counts.entry(point.key).or_default();
            if *count < policy.technical_count.value {
                *count += 1;
                history.latest_saves.push(point.id);
            }
        }
    }
    history
}

struct RevisionEntry {
    key: HistoryKey,
    id: Uuid,
    saved: UtcMs,
    write_order: i64,
    content_key: String,
    stored_bytes: u64,
    technical: bool,
    protected: bool,
}

struct SessionPoint {
    checkpoint_id: Option<Uuid>,
    revision: Uuid,
    created: UtcMs,
    write_order: (i64, i64),
    kind: String,
}

struct Session {
    key: HistoryKey,
    points: Vec<SessionPoint>,
}

#[derive(PartialEq, Eq, Hash)]
enum RetentionBucket {
    Daily(HistoryKey, i64),
    Weekly(HistoryKey, i64),
}

impl RetentionBucket {
    fn for_session(
        key: HistoryKey,
        now: UtcMs,
        saved: UtcMs,
        policy: &RetentionPolicy,
    ) -> Option<Self> {
        let today = now.div_euclid(DAY_MS);
        let day = saved.div_euclid(DAY_MS).min(today);
        let age = today - day;
        if age <= policy.daily_days.value {
            Some(Self::Daily(key, day))
        } else if age <= policy.weekly_days.value {
            // Ngày 0 UTC là thứ năm; tuần UTC bắt đầu thứ hai.
            Some(Self::Weekly(key, (day + 3).div_euclid(7)))
        } else {
            None
        }
    }
}

struct Retained {
    write_order: (i64, i64),
    bucket: RetentionBucket,
    revisions: Vec<Uuid>,
    checkpoints: Vec<Uuid>,
}

/// Các nhóm mốc được giữ, nhóm bỏ trước khi vượt ngân sách nằm cuối: mốc 10 phút cũ nhất, rồi mốc phiên cũ
/// nhất, sau cùng mới tới các lần tự lưu mới nhất. Kèm mọi mốc phiên đang có để dọn phần không giữ.
fn retention_candidates(
    revisions: &[RevisionEntry],
    sessions: Vec<Session>,
    now: UtcMs,
    policy: &RetentionPolicy,
) -> (Vec<RetainedGroup>, Vec<Uuid>) {
    let mut session_checkpoints: HashMap<Uuid, Vec<Uuid>> = HashMap::new();
    let mut checkpoints = Vec::new();
    let mut candidates = Vec::new();
    for session in sessions {
        for point in &session.points {
            session_checkpoints
                .entry(point.revision)
                .or_default()
                .extend(point.checkpoint_id);
            checkpoints.extend(point.checkpoint_id);
        }
        if let Some(last) = session.points.last()
            && let Some(bucket) =
                RetentionBucket::for_session(session.key, now, last.created, policy)
        {
            candidates.push(Retained {
                write_order: last.write_order,
                bucket,
                revisions: session.points.iter().map(|point| point.revision).collect(),
                checkpoints: session
                    .points
                    .iter()
                    .filter_map(|point| point.checkpoint_id)
                    .collect(),
            });
        }
    }
    let points = revisions
        .iter()
        .map(|entry| SavedPoint {
            key: entry.key,
            id: entry.id,
            saved: entry.saved,
            write_order: entry.write_order,
            technical: entry.technical
                && !entry.protected
                && !session_checkpoints.contains_key(&entry.id),
        })
        .collect();
    let day = select_day_history(points, now, policy);
    let mut selected: Vec<_> = day
        .latest_saves
        .into_iter()
        .map(|id| RetainedGroup {
            revisions: vec![id],
            checkpoints: Vec::new(),
        })
        .collect();
    // UTC xác định cửa sổ và kỳ lưu. Thứ tự ghi quyết định mốc nào mới hơn.
    candidates.sort_unstable_by_key(|entry| (entry.write_order, entry.revisions.last().copied()));
    let mut periods = HashSet::new();
    for entry in candidates.into_iter().rev() {
        if periods.insert(entry.bucket) {
            selected.push(RetainedGroup {
                revisions: entry.revisions,
                checkpoints: entry.checkpoints,
            });
        }
    }
    // Mốc phiên đi cùng revision được giữ. Bỏ riêng mốc phiên thì lượt dọn sau coi revision là lần tự lưu
    // thường và đẩy mất một lần tự lưu khác.
    selected.extend(day.day_points.into_iter().map(|id| RetainedGroup {
        checkpoints: session_checkpoints.get(&id).cloned().unwrap_or_default(),
        revisions: vec![id],
    }));
    (selected, checkpoints)
}

struct RetainedGroup {
    revisions: Vec<Uuid>,
    checkpoints: Vec<Uuid>,
}

fn apply_budget(
    revisions: &[RevisionEntry],
    selected: &mut Vec<RetainedGroup>,
    budget: u64,
) -> Result<u64, AppError> {
    let protected_blobs: HashSet<_> = revisions
        .iter()
        .filter(|revision| revision.protected)
        .map(|revision| revision.content_key.as_str())
        .collect();
    let chargeable: HashMap<_, _> = revisions
        .iter()
        .filter(|revision| !protected_blobs.contains(revision.content_key.as_str()))
        .map(|revision| (revision.id, revision))
        .collect();
    let mut references: HashMap<&str, usize> = HashMap::new();
    let mut used = 0_u64;
    for id in selected.iter().flat_map(|group| &group.revisions) {
        if let Some(revision) = chargeable.get(id) {
            let count = references.entry(&revision.content_key).or_default();
            if *count == 0 {
                used = used.checked_add(revision.stored_bytes).ok_or_else(|| {
                    AppError::new("db.integrity").with_detail("History byte count overflow")
                })?;
            }
            *count += 1;
        }
    }
    while used > budget {
        let Some(group) = selected.pop() else {
            break;
        };
        // Nhiều mốc có thể cùng giữ một blob. Chỉ trừ byte khi mất tham chiếu cuối.
        for id in group.revisions {
            if let Some(revision) = chargeable.get(&id)
                && let Some(count) = references.get_mut(revision.content_key.as_str())
            {
                *count -= 1;
                if *count == 0 {
                    used -= revision.stored_bytes;
                }
            }
        }
    }
    Ok(used)
}

fn prune_transaction(
    tx: &Transaction<'_>,
    now: UtcMs,
    policy: &RetentionPolicy,
    can_delete_blob: &dyn Fn(&str) -> bool,
) -> Result<HistoryCleanup, AppError> {
    release_restore_source_pins(tx)?;
    let revisions = read_revisions(tx)?;
    let (mut selected, checkpoints) =
        retention_candidates(&revisions, read_sessions(tx)?, now, policy);
    let automatic_bytes = apply_budget(
        &revisions,
        &mut selected,
        policy.budget_mib.value * 1024 * 1024,
    )?;
    let retained_checkpoints: HashSet<_> = selected
        .iter()
        .flat_map(|group| &group.checkpoints)
        .collect();
    let retained_revisions: HashSet<_> =
        selected.iter().flat_map(|group| &group.revisions).collect();

    let mut checkpoints_deleted = 0;
    let mut delete_checkpoint =
        tx.prepare_cached("DELETE FROM doc_checkpoints WHERE checkpoint_id = ?1")?;
    for id in checkpoints
        .iter()
        .filter(|id| !retained_checkpoints.contains(id))
    {
        checkpoints_deleted += delete_checkpoint.execute([id.as_bytes()])?;
    }
    let mut revisions_deleted = 0;
    let mut delete_revision =
        tx.prepare_cached("DELETE FROM doc_revisions WHERE revision_id = ?1")?;
    for revision in revisions
        .iter()
        .filter(|revision| !revision.protected && !retained_revisions.contains(&revision.id))
    {
        revisions_deleted += delete_revision.execute([revision.id.as_bytes()])?;
    }
    let blobs_deleted = delete_unheld_blobs(tx, can_delete_blob)?;
    Ok(HistoryCleanup {
        revisions_deleted,
        checkpoints_deleted,
        blobs_deleted,
        automatic_bytes,
    })
}

fn delete_unheld_blobs(
    tx: &Transaction<'_>,
    can_delete_blob: &dyn Fn(&str) -> bool,
) -> Result<usize, AppError> {
    let mut orphaned = tx.prepare_cached(
        "SELECT content_key FROM content_blobs AS b WHERE NOT EXISTS
             (SELECT 1 FROM doc_revisions r WHERE r.content_key = b.content_key)",
    )?;
    let candidates = orphaned
        .query_map([], |row| row.get::<_, String>(0))?
        .collect::<Result<Vec<_>, _>>()?;
    let mut delete_assets =
        tx.prepare_cached("DELETE FROM content_assets WHERE content_key = ?1")?;
    let mut delete_blob = tx.prepare_cached("DELETE FROM content_blobs WHERE content_key = ?1")?;
    let mut deleted = 0;
    // Liên kết ảnh sống cùng blob được giữ, kể cả khi revision cuối đã bị dọn.
    for key in candidates.iter().filter(|key| can_delete_blob(key)) {
        delete_assets.execute([key])?;
        deleted += delete_blob.execute([key])?;
    }
    Ok(deleted)
}

// Ca kiểm chính sách chạy trực tiếp trong giao dịch thử với mọi blob mồ côi đủ điều kiện dọn.
#[cfg(test)]
fn prune(
    tx: &Transaction<'_>,
    now: UtcMs,
    policy: &RetentionPolicy,
) -> Result<HistoryCleanup, AppError> {
    prune_transaction(tx, now, policy, &|_| true)
}

#[cfg(test)]
mod tests;
