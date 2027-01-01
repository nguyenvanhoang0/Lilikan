//! Dấu so trùng là bộ nhớ đệm. Chỉ tin khi còn đúng thế hệ đã xác thực.
use super::{
    AppError, Deserialize, Digest, PackageManifest, Path, Publication, Serialize, Sha256,
    StagingIo, Verified, encode_json, read_json, sync_directory, write_json,
};

const COVERAGE: &str = "coverage.json";
pub(super) const TEMP_COVERAGE: &str = ".tmp-coverage";

#[derive(Serialize, Deserialize)]
struct Marker {
    job_id: super::Uuid,
    seq: i64,
    checksum: String,
}

impl Verified {
    // Hash manifest đã kiểm bao gồm kho, phạm vi, chính sách, cấu hình và danh sách tệp.
    pub(in crate::foundation::n1_vault::backup) fn checksum(
        &self,
        seq: i64,
    ) -> Result<String, AppError> {
        let bytes = encode_json(&(seq, &self.info))?;
        Ok(format!("{:x}", Sha256::digest(bytes)))
    }

    pub(in crate::foundation::n1_vault::backup) fn load_marker(
        &mut self,
        vault: &super::Vault,
        io: StagingIo<'_>,
        root: &Path,
    ) -> Result<(), AppError> {
        // P-A17 giữ ID và mốc nhưng không mang theo sổ việc của Workspace cũ.
        // Chỉ biên nhận đã chốt trong chính SQLite này mới chứng minh cùng lịch sử.
        let confirmed = |job: super::Uuid, checksum: &str| {
            vault.read(super::DbFile::Workspace, |conn| {
                Ok(conn.query_row(
                    "SELECT EXISTS (SELECT 1 FROM op_jobs JOIN op_item_results USING(job_id)
                     WHERE job_id=?1 AND phase='done' AND job_kind='vault_backup_now'
                       AND item_key=?2 AND target_id=?3 AND result='done')",
                    super::params![job.as_bytes(), checksum, self.info.generation.id.as_bytes()],
                    |row| row.get::<_, bool>(0),
                )?)
            })
        };
        if let Some(marker) = read_json::<Marker>(io, &root.join(COVERAGE))?
            && marker.seq >= self.manifest.snapshot_commit_seq
            && marker.checksum == self.checksum(marker.seq)?
            && confirmed(marker.job_id, &marker.checksum)?
        {
            self.covered_seq = marker.seq;
            self.trusted = true;
        } else {
            self.trusted = confirmed(self.info.generation.id, &self.checksum(self.covered_seq)?)?;
        }
        Ok(())
    }

    pub(in crate::foundation::n1_vault::backup) fn remember(
        &self,
        io: StagingIo<'_>,
        root: &Path,
        job_id: super::Uuid,
        seq: i64,
        before: impl FnOnce() -> Result<(), AppError>,
    ) -> Result<(), AppError> {
        let temp = root.join(TEMP_COVERAGE);
        write_json(
            io,
            &temp,
            &Marker {
                job_id,
                seq,
                checksum: self.checksum(seq)?,
            },
        )?;
        before()?;
        io.rename("backup.rename_pointer", &temp, &root.join(COVERAGE))?;
        sync_directory(io, root)
    }

    /// Nhật ký trong gói có đúng như lúc chụp `info` không. Lượt chụp không đọc dấu thì chỉ xét có kèm hay không.
    pub(in crate::foundation::n1_vault::backup) fn same_journal(&self, info: &Publication) -> bool {
        self.journal.is_intact()
            && info.journal_hash.is_some() == self.info.journal_hash.is_some()
            && (info.journal_stamp.is_none() || info.journal_stamp == self.info.journal_stamp)
    }

    /// So phần truyện, không xét nhật ký.
    pub(in crate::foundation::n1_vault::backup) fn same_stories(
        &self,
        info: &Publication,
        staged: &PackageManifest,
        mut compare: impl FnMut() -> Result<(), AppError>,
    ) -> Result<bool, AppError> {
        let old = &self.manifest;
        if info.shared_deps_stamp != self.info.shared_deps_stamp
            || old.files.len() != staged.files.len()
        {
            return Ok(false);
        }
        // Danh sách đã sắp xếp theo đường dẫn. So cả loại, codec, độ dài và SHA-256.
        for (left, right) in old.files.iter().zip(&staged.files) {
            compare()?;
            if left != right {
                return Ok(false);
            }
        }
        Ok(old.format_version == staged.format_version
            && old.min_reader_format_version == staged.min_reader_format_version
            && old.vault_id == staged.vault_id
            && old.kind == staged.kind
            && old.scope == staged.scope
            && old.policy_version == staged.policy_version
            && old.config_version == staged.config_version
            && old.history_level == staged.history_level
            && old.external_endpoints == staged.external_endpoints
            && old.module_codecs == staged.module_codecs)
    }
}
