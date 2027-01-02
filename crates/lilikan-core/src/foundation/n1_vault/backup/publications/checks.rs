//! Kết quả kiểm từng bản của lượt sao lưu gần nhất, giữ ở biên nhận của việc nền (phiếu P-G59).

use std::path::{Path, PathBuf};

use super::{
    AppError, DbFile, Deserialize, Generation, GenerationJournal, Inventory, Serialize, Source,
    UnreadableReason, Vault,
};

/// Khóa phụ trong biên nhận, cạnh các trường của `BackupGeneration`.
pub(in crate::foundation::n1_vault::backup) const CHECKS: &str = "checks";

#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub(in crate::foundation::n1_vault::backup) enum CheckResult {
    Checked,
    ReadFailed,
    Invalid,
}

impl CheckResult {
    pub fn problem(self) -> Option<UnreadableReason> {
        match self {
            Self::Checked => None,
            Self::ReadFailed => Some(UnreadableReason::ReadFailed),
            Self::Invalid => Some(UnreadableReason::Invalid),
        }
    }
}

impl From<UnreadableReason> for CheckResult {
    fn from(reason: UnreadableReason) -> Self {
        match reason {
            UnreadableReason::ReadFailed => Self::ReadFailed,
            UnreadableReason::Invalid => Self::Invalid,
        }
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub(in crate::foundation::n1_vault::backup) struct CheckRecord {
    #[serde(flatten)]
    pub generation: Generation,
    pub result: CheckResult,
    /// Xét riêng với gói: nhật ký hỏng thì truyện vẫn dùng được.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub journal_damaged: bool,
}

impl CheckRecord {
    pub fn is_clean(self) -> bool {
        self.result == CheckResult::Checked && !self.journal_damaged
    }
}

impl Inventory {
    pub fn checks(&self) -> Vec<CheckRecord> {
        let verified = self.verified.iter().map(|item| CheckRecord {
            generation: item.info.generation,
            result: CheckResult::Checked,
            journal_damaged: item.journal == GenerationJournal::Damaged,
        });
        let rejected = self.rejected.iter().map(|item| CheckRecord {
            generation: item.generation,
            result: item.reason.into(),
            journal_damaged: false,
        });
        verified.chain(rejected).collect()
    }
}

/// Kết quả của lượt đã xong gần nhất ở đúng thư mục phạm vi `root`. Rỗng khi chưa có lượt nào, hoặc lượt đó
/// của bản app chưa ghi kết quả.
pub(in crate::foundation::n1_vault::backup) fn recorded_checks(
    vault: &Vault,
    source: Source,
    root: &Path,
) -> Result<Vec<CheckRecord>, AppError> {
    #[derive(Deserialize)]
    struct Receipt {
        directory: PathBuf,
        #[serde(default)]
        checks: Vec<CheckRecord>,
    }
    vault.read(DbFile::Workspace, |conn| {
        // Mới nhất trước theo `rowid`, vì đồng hồ máy có thể lùi.
        let mut query = conn.prepare(
            "SELECT receipt FROM op_jobs
             WHERE scope_id=?1 AND job_kind='vault_backup_now' AND phase='done'
               AND receipt IS NOT NULL
             ORDER BY rowid DESC",
        )?;
        let mut rows = query.query([source.scope_id.as_bytes()])?;
        while let Some(row) = rows.next()? {
            // Toàn Thư viện và bản thảo độc lập chung `scope_id`, và tác giả có thể đã đổi nơi lưu.
            if let Ok(receipt) = serde_json::from_str::<Receipt>(&row.get::<_, String>(0)?)
                && receipt.directory.parent() == Some(root)
            {
                return Ok(receipt.checks);
            }
        }
        Ok(Vec::new())
    })
}
