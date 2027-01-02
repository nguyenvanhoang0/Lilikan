//! Điều phối dựng Workspace mới. Sổ trên máy do adapter thực hiện giao diện đăng ký.

use std::{
    collections::BTreeSet,
    fs::{self, File, OpenOptions},
    io,
    path::{Path, PathBuf},
};

use sha2::{Digest, Sha256};
use uuid::Uuid;

use super::{
    super::{
        backup::{check_location, destination_of, highest_commit_seq, published_with},
        file_errors::with_file_retry,
        package::{
            PackageFile, PackageFileKind, PackageManifest, PackageScope, RestoreCodecRegistry,
            RestorePackage, StagingIo, open_package_for_restore, peek_manifest,
            verify_merged_package,
        },
        storage::Vault,
    },
    files::{restore_assets, verify_restored_assets},
    folder::resolved_destination,
    journal::{JournalRestore, restore_journal},
    merge::{Merged, MergedSource},
    payload,
};
use crate::common::{
    breakpoint::breakpoint,
    clock::{Clock, SystemClock},
    error::{AppError, FieldError},
};

/// Yêu cầu dựng kho từ bộ tệp cục bộ. Adapter dùng cùng gốc vùng tạm riêng
/// cho các lượt dựng, trên cùng ổ với Workspace chính thức và ngoài bộ tệp.
pub struct RestoreVaultRequest<'a> {
    pub job_id: Uuid,
    pub package_directory: &'a Path,
    pub vault_folder: &'a Path,
    pub staging_root: &'a Path,
}

/// Gói của một Truyện hay một bản thảo rời, cùng kho và chụp sau gói Toàn Thư viện (P-G72).
pub struct NewerPackages {
    pub scope: PackageScope,
    /// Các thế hệ, mới nhất trước. Thế hệ hỏng thì lùi về thế hệ liền sau trong danh sách.
    pub generations: Vec<PathBuf>,
}

/// Gói mới hơn đã được lấy vào kho.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MergedPackage {
    pub scope: PackageScope,
    pub directory: PathBuf,
    /// Giờ chụp ghi trong gói.
    pub created_utc_ms: i64,
    /// Lỗi của thế hệ mới nhất khi phải lùi về thế hệ này.
    pub fallback_from: Option<AppError>,
}

/// Phần viết sau gói Toàn Thư viện mà không lấy được. Kho giữ bản của gói Toàn Thư viện.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SkippedPackage {
    pub scope: PackageScope,
    pub error: AppError,
}

/// Dấu dùng để xác định gửi lại. Đích là đường dẫn đã chuẩn hóa mà kho sẽ dùng.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RestoreIdentity {
    pub job_id: Uuid,
    pub manifest_sha256: [u8; 32],
    pub vault_folder: PathBuf,
    pub source_vault_id: Option<Uuid>,
    /// Giờ của bản sao lưu như tác giả thấy khi chọn: giờ công bố, hoặc giờ chụp nếu gói đứng rời.
    pub backup_utc_ms: i64,
    /// Lượt này thay bản làm việc đã hỏng hoặc mất của chính kho đó (P-G11).
    pub replaces_damaged: bool,
}

/// Danh tính giữ bền trong sổ và tình trạng công bố của lượt dựng.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RestoreRegistration {
    Reserved(Uuid),
    Registered(Uuid),
}

/// Bản dựng đã đóng kết nối và đọc kiểm. Đăng ký chỉ nhận được giá trị này
/// sau khi giao dịch và kiểm dữ liệu hoàn tất.
pub struct VerifiedWorkspace<'a> {
    identity: &'a RestoreIdentity,
    vault_id: Uuid,
    directory: &'a Path,
    merged: &'a [MergedPackage],
    skipped: &'a [SkippedPackage],
    journal: JournalRestore,
}

impl VerifiedWorkspace<'_> {
    /// Dấu yêu cầu đã gắn khi dành chỗ.
    pub fn identity(&self) -> &RestoreIdentity {
        self.identity
    }

    /// ID đã dành trong sổ: ID của gói Toàn Thư viện, hoặc ID mới.
    pub fn vault_id(&self) -> Uuid {
        self.vault_id
    }

    /// Vùng tạm đã xác thực, cùng ổ với bản làm việc chính thức.
    pub fn directory(&self) -> &Path {
        self.directory
    }

    /// Các gói mới hơn đã ghép. Sổ giữ lại để lượt gửi lại nói đúng kết quả cũ.
    pub fn merged(&self) -> &[MergedPackage] {
        self.merged
    }

    /// Phần viết sau gói Toàn Thư viện mà không lấy được.
    pub fn skipped(&self) -> &[SkippedPackage] {
        self.skipped
    }

    /// Kết quả nhật ký viết. Sổ phải lưu bền trước khi công bố kho, để gửi lại vẫn trả đúng lý do.
    pub fn journal(&self) -> JournalRestore {
        self.journal
    }
}

/// Chỗ máy này còn biết số mốc cũ của kho sắp dựng lại, ngoài nơi chứa gói được chọn.
#[derive(Debug, Default, PartialEq, Eq)]
pub struct EarlierTraces {
    /// Số mốc cuối của bản làm việc cũ, nếu còn đọc được.
    pub workspace_seq: Option<i64>,
    /// Các nơi kho đó sao lưu vào.
    pub destinations: Vec<PathBuf>,
}

/// Giao diện giữa A17 và sổ duy nhất của B24. Mọi kiểm tra đồng thời và
/// thay sổ thực hiện theo khóa P-B11. Dành ID không đưa kho vào danh sách.
pub trait RestoreRegistry {
    /// Đích đã là thư mục của một kho trong sổ mà bản làm việc của nó hỏng hoặc mất, và gói là của chính kho
    /// đó: trả đường dẫn đúng như sổ ghi để dựng lại tại chỗ (P-G11). Kho lành trả rỗng, để đi đường kiểm
    /// đích thường. Gói của kho khác trả `vault.id_mismatch`; chưa đọc được kho thì trả lý do đó.
    fn damaged_folder(
        &self,
        _job_id: Uuid,
        _folder: &Path,
        _source_vault_id: Option<Uuid>,
    ) -> Result<Option<PathBuf>, AppError> {
        Ok(None)
    }

    /// Dấu vết số mốc của kho `vault_id` mà lượt này dựng lại với đúng mã cũ. Kho mới dựng phải đếm tiếp sau
    /// chúng, để gói chụp trước lúc dựng không bị coi là mới hơn (P-G72, ca 6b).
    fn earlier_traces(
        &self,
        _identity: &RestoreIdentity,
        _vault_id: Uuid,
    ) -> Result<EarlierTraces, AppError> {
        Ok(EarlierTraces::default())
    }

    /// Đọc kết quả hoặc ý định có sẵn với cùng dấu và đích. Gói hoặc đích
    /// khác của cùng việc trả `conflict.state`; đích đã thuộc kho khác cũng vậy,
    /// kèm trường `vault_folder` có lý do `folder_in_use`.
    fn lookup(&self, identity: &RestoreIdentity) -> Result<Option<RestoreRegistration>, AppError>;

    /// Dành ID bền vững cho việc. Kiểm lại điều kiện lookup dưới khóa ghi;
    /// giữ ID gói Toàn Thư viện khi máy chưa có kho đó, cấp ID mới khi kho đó đang có và mở được
    /// (P-G43) hoặc cho gói Truyện. Kho đó có mà không mở được thì trả `conflict.state`.
    /// Sau khi phục hồi một lần công bố đã ghi ý định, trả trạng thái Registered.
    fn reserve(&self, identity: &RestoreIdentity) -> Result<RestoreRegistration, AppError>;

    /// Nhận vùng tạm đã kiểm, lưu bền ý định trước đổi tên và chốt mục
    /// cùng kết quả việc trong một lần thay sổ. Từ đây sổ sở hữu vùng tạm
    /// nếu có ý định công bố đang chờ phục hồi. Nếu lỗi trước khi ghi ý định,
    /// sổ dọn vùng tạm hoặc để lượt gửi lại dọn sau khi lấy khóa.
    fn publish(&self, workspace: VerifiedWorkspace<'_>) -> Result<(), AppError>;
}

/// Kết quả dựng hoặc kết quả đọc lại từ sổ của cùng việc.
#[derive(Debug, PartialEq, Eq)]
pub struct RestoredVault {
    pub vault_id: Uuid,
    pub unsupported_codecs: Vec<String>,
    /// Giới hạn thứ tự khi nguồn chỉ có revision v2 cũ.
    pub diagnostic: Option<super::super::package::PackageDiagnostic>,
    /// Các gói mới hơn đã ghép. Rỗng khi lượt này chỉ đọc lại kết quả đã đăng ký.
    pub merged: Vec<MergedPackage>,
    pub skipped: Vec<SkippedPackage>,
}

/// Kiểm gói, dựng trong một giao dịch vào Workspace mới, đọc lại rồi đăng ký.
/// Gói hỏng trả `io.unreadable`, gói mới hơn trả `vault.format_newer`,
/// đích đang dựng trả `vault.locked`, và xung đột danh tính trả `conflict.state`.
pub fn vault_backup_restore(
    request: &RestoreVaultRequest<'_>,
    codecs: &RestoreCodecRegistry<'_>,
    registry: &dyn RestoreRegistry,
) -> Result<RestoredVault, AppError> {
    vault_backup_restore_latest(request, &[], codecs, registry)
}

/// Như `vault_backup_restore`, kèm phần viết sau gói Toàn Thư viện (P-G72). Ghép trước, dựng sau:
/// bộ đã ghép qua đúng phép kiểm của một gói. Gói mới hơn nào hỏng hay không ghép được thì bỏ
/// riêng gói đó và nêu ở `skipped`; kho vẫn được dựng.
pub fn vault_backup_restore_latest(
    request: &RestoreVaultRequest<'_>,
    newer: &[NewerPackages],
    codecs: &RestoreCodecRegistry<'_>,
    registry: &dyn RestoreRegistry,
) -> Result<RestoredVault, AppError> {
    restore_vault(request, newer, codecs, registry, &SystemClock::default())
}

pub(super) fn restore_vault(
    request: &RestoreVaultRequest<'_>,
    newer: &[NewerPackages],
    codecs: &RestoreCodecRegistry<'_>,
    registry: &dyn RestoreRegistry,
    clock: &dyn Clock,
) -> Result<RestoredVault, AppError> {
    let source_directory = with_file_retry(clock, || request.package_directory.canonicalize())?;
    // Chỉ đọc kê khai trước: lượt gửi lại phải nhận ra kết quả cũ, và đích sai phải bị từ chối trước khi
    // đọc cả gói (P-G43, ca 4, 4b).
    let (manifest, manifest_sha256) = peek_manifest(&source_directory, codecs, clock)?;
    let mut choices = Choices::read(newer, &manifest, codecs, clock);
    let damaged =
        registry.damaged_folder(request.job_id, request.vault_folder, manifest.vault_id)?;
    let replaces_damaged = damaged.is_some();
    let identity = RestoreIdentity {
        job_id: request.job_id,
        manifest_sha256: choices.digest(manifest_sha256),
        vault_folder: match damaged {
            Some(folder) => folder,
            None => resolved_destination(request.vault_folder, clock)?,
        },
        source_vault_id: manifest.vault_id,
        backup_utc_ms: published_with(&source_directory, StagingIo(Some(clock)))?
            .unwrap_or(manifest.created_utc_ms),
        replaces_damaged,
    };
    let registered = match registry.lookup(&identity)? {
        Some(RestoreRegistration::Registered(vault_id)) => Some(vault_id),
        Some(RestoreRegistration::Reserved(_)) | None => {
            // Thư mục của kho hỏng còn giữ các bản sao lưu, hoặc đang mất cùng ổ: để nguyên cả hai.
            if !replaces_damaged {
                check_new_folder(&identity.vault_folder, clock)?;
            }
            None
        }
    };
    let source = open_supported(&source_directory, codecs, clock)?;
    if source.manifest_sha256 != manifest_sha256 {
        return Err(AppError::new("conflict.state").with_detail("Package changed while restoring"));
    }

    if let Some(vault_id) = registered {
        return Ok(RestoredVault {
            vault_id,
            diagnostic: source.revision_order.diagnostic(),
            unsupported_codecs: source.package.unsupported_codecs,
            merged: Vec::new(),
            skipped: Vec::new(),
        });
    }
    let root = resolved_destination(request.staging_root, clock)?;
    if [&source_directory, &identity.vault_folder]
        .into_iter()
        .any(|path| path.starts_with(&root) || root.starts_with(path))
    {
        return Err(AppError::new("input.invalid")
            .with_detail("Restore source or vault folder overlaps staging"));
    }
    let _lock = lock_destination(&root, &identity.vault_folder, clock)?;
    let mut folder = if replaces_damaged {
        NewFolder::existing(&identity.vault_folder)
    } else {
        NewFolder::create(&identity.vault_folder, clock)?
    };
    let directory = root.join(identity.job_id.to_string());
    let vault_id = match registry.reserve(&identity)? {
        RestoreRegistration::Reserved(id) => id,
        RestoreRegistration::Registered(vault_id) => {
            return Ok(RestoredVault {
                vault_id,
                diagnostic: source.revision_order.diagnostic(),
                unsupported_codecs: source.package.unsupported_codecs,
                merged: Vec::new(),
                skipped: Vec::new(),
            });
        }
    };
    let known_seq = if identity.source_vault_id == Some(vault_id) {
        let traces = registry.earlier_traces(&identity, vault_id)?;
        known_commit_seq(&traces, &source_directory, vault_id, clock)
    } else {
        None
    };
    let build = Build {
        library: &source_directory,
        stage: &directory,
        vault_id,
        folder: &identity.vault_folder,
        known_seq,
        replaces_damaged,
        codecs,
        clock,
    };
    let (mut stage, summary) = build.run(source, &mut choices)?;
    // Nhật ký chỉ có ở gói Toàn Thư viện: nhận một lần, sau khi đã chốt các gói mới hơn. So với băm kê khai của
    // chính gói đó, không phải dấu của việc, vì dấu gồm cả các gói mới hơn.
    let journal = restore_journal(
        &source_directory,
        manifest_sha256,
        &stage.directory,
        vault_id,
        clock,
    )?;
    breakpoint!("rebuild.after_validate", {
        stage.keep = true;
    });
    stage.keep = true;
    // Sổ có thể đã chốt kho rồi mới báo lỗi, nên từ đây không dọn thư mục kho nữa.
    folder.keep = true;
    let (merged, skipped) = choices.outcome();
    registry.publish(VerifiedWorkspace {
        identity: &identity,
        vault_id,
        directory: &stage.directory,
        merged: &merged,
        skipped: &skipped,
        journal,
    })?;
    breakpoint!("rebuild.after_register");

    Ok(RestoredVault {
        vault_id,
        diagnostic: summary.diagnostic,
        unsupported_codecs: summary.unsupported_codecs,
        merged,
        skipped,
    })
}

/// Số lớn nhất từng thấy của kho, hoặc rỗng khi không nơi nào còn dấu vết.
fn known_commit_seq(
    traces: &EarlierTraces,
    package_directory: &Path,
    vault_id: Uuid,
    clock: &dyn Clock,
) -> Option<i64> {
    // Nơi chứa gói được chọn thường trùng một nơi đã biết: chỉ đọc mỗi nơi một lần.
    let destinations: BTreeSet<_> = traces
        .destinations
        .iter()
        .map(PathBuf::as_path)
        .chain(destination_of(package_directory))
        .map(|path| path.canonicalize().unwrap_or_else(|_| path.to_path_buf()))
        .collect();
    destinations
        .iter()
        .map(|path| highest_commit_seq(path, vault_id, clock))
        .chain(traces.workspace_seq)
        .max()
}

fn open_supported(
    directory: &Path,
    codecs: &RestoreCodecRegistry<'_>,
    clock: &dyn Clock,
) -> Result<RestorePackage, AppError> {
    let source = open_package_for_restore(directory, codecs, clock)?;
    for record in &source.package.records {
        if record["codec_version"]
            .as_u64()
            .is_some_and(|version| version > 1)
        {
            return Err(
                AppError::new("vault.format_newer").with_detail("Workspace record codec version")
            );
        }
    }
    Ok(source)
}

/// Lỗi nằm ở dữ liệu của gói, nên bỏ gói đó thì vẫn dựng được. Đĩa đầy, kho bận thì không.
fn is_package_fault(error: &AppError) -> bool {
    matches!(
        error.code.as_ref(),
        "io.unreadable" | "db.integrity" | "vault.format_newer"
    )
}

struct Generation {
    directory: PathBuf,
    manifest_sha256: [u8; 32],
    seq: i64,
    created_utc_ms: i64,
}

/// Một phạm vi có gói mới hơn. `next` là thế hệ đang dùng.
struct Choice {
    scope: PackageScope,
    generations: Vec<Generation>,
    next: usize,
    error: Option<AppError>,
    dropped: bool,
}

struct Choices(Vec<Choice>);

impl Choices {
    /// Chỉ đọc kê khai. Gói không mới hơn, hay của phạm vi khác, không bao giờ được lấy.
    fn read(
        newer: &[NewerPackages],
        library: &PackageManifest,
        codecs: &RestoreCodecRegistry<'_>,
        clock: &dyn Clock,
    ) -> Self {
        let mut choices = Vec::new();
        if library.scope != PackageScope::Library {
            return Self(choices);
        }
        for packages in newer {
            let mut choice = Choice {
                scope: packages.scope,
                generations: Vec::new(),
                next: 0,
                error: None,
                dropped: false,
            };
            for directory in &packages.generations {
                match peek_manifest(directory, codecs, clock) {
                    Ok((manifest, manifest_sha256)) => {
                        if manifest.scope == packages.scope
                            && packages.scope != PackageScope::Library
                            && manifest.snapshot_commit_seq > library.snapshot_commit_seq
                        {
                            choice.generations.push(Generation {
                                directory: directory.clone(),
                                manifest_sha256,
                                seq: manifest.snapshot_commit_seq,
                                created_utc_ms: manifest.created_utc_ms,
                            });
                        }
                    }
                    // Lỗi của thế hệ cũ hơn thế hệ sẽ lấy thì không liên quan tới kết quả.
                    Err(error) if choice.generations.is_empty() => {
                        choice.error.get_or_insert(error);
                    }
                    Err(_) => {}
                }
            }
            choice
                .generations
                .sort_by_key(|generation| std::cmp::Reverse(generation.seq));
            if !choice.generations.is_empty() || choice.error.is_some() {
                choices.push(choice);
            }
        }
        Self(choices)
    }

    /// Dấu của cả lựa chọn, để gửi lại cùng việc với bộ gói khác không bị coi là một.
    fn digest(&self, library: [u8; 32]) -> [u8; 32] {
        if self.0.is_empty() {
            return library;
        }
        let mut parts: Vec<_> = self
            .0
            .iter()
            .flat_map(|choice| &choice.generations)
            .map(|generation| generation.manifest_sha256)
            .collect();
        parts.sort_unstable();
        let mut digest = Sha256::new();
        digest.update(library);
        for part in parts {
            digest.update(part);
        }
        digest.finalize().into()
    }

    /// Vị trí các phạm vi còn thế hệ dùng được, theo thứ tự chụp.
    fn usable(&self, among: &[usize]) -> Vec<usize> {
        let mut picked: Vec<_> = among
            .iter()
            .copied()
            .filter(|&index| self.0[index].next < self.0[index].generations.len())
            .collect();
        picked.sort_by_key(|&index| self.0[index].generations[self.0[index].next].seq);
        picked
    }

    fn outcome(self) -> (Vec<MergedPackage>, Vec<SkippedPackage>) {
        let (mut merged, mut skipped) = (Vec::new(), Vec::new());
        for choice in self.0 {
            match choice.generations.into_iter().nth(choice.next) {
                Some(taken) if !choice.dropped => merged.push(MergedPackage {
                    scope: choice.scope,
                    directory: taken.directory,
                    created_utc_ms: taken.created_utc_ms,
                    fallback_from: choice.error,
                }),
                _ => skipped.extend(choice.error.map(|error| SkippedPackage {
                    scope: choice.scope,
                    error,
                })),
            }
        }
        (merged, skipped)
    }
}

struct Summary {
    diagnostic: Option<super::super::package::PackageDiagnostic>,
    unsupported_codecs: Vec<String>,
}

/// Dựng vào vùng tạm và đọc kiểm. Gói Toàn Thư viện hỏng thì lượt phục hồi hỏng; gói mới hơn
/// hỏng thì chỉ mất phần của gói đó.
struct Build<'a> {
    library: &'a Path,
    stage: &'a Path,
    vault_id: Uuid,
    folder: &'a Path,
    /// Số mốc lớn nhất từng thấy của kho; rỗng khi kho dựng ra mang mã mới.
    known_seq: Option<i64>,
    replaces_damaged: bool,
    codecs: &'a RestoreCodecRegistry<'a>,
    clock: &'a dyn Clock,
}

impl Build<'_> {
    fn run(
        &self,
        library: RestorePackage,
        choices: &mut Choices,
    ) -> Result<(Stage, Summary), AppError> {
        let every: Vec<_> = (0..choices.0.len()).collect();
        let error = match self.attempt(Some(library), choices, &every) {
            Err(error) if is_package_fault(&error) && !choices.usable(&every).is_empty() => error,
            done => return done,
        };
        // Chia đôi để tìm đúng phạm vi gây lỗi, không bỏ cả các Truyện khác.
        let mut accepted = Vec::new();
        let mut pending = vec![(choices.usable(&every), error)];
        while let Some((group, error)) = pending.pop() {
            if let [index] = group[..] {
                choices.0[index].dropped = true;
                choices.0[index].error = Some(error);
                continue;
            }
            let (left, right) = group.split_at(group.len() / 2);
            // Nửa sau xét sau, khi đã biết nửa trước giữ được gì.
            let mut faults = Vec::new();
            for half in [left, right] {
                let tried: Vec<_> = accepted.iter().chain(half).copied().collect();
                match self.attempt(None, choices, &tried) {
                    Ok(_) => accepted = tried,
                    Err(error) if is_package_fault(&error) => faults.push((half.to_vec(), error)),
                    Err(error) => return Err(error),
                }
            }
            pending.extend(faults);
        }
        self.attempt(None, choices, &accepted)
    }

    /// Ghép các phạm vi đã chọn rồi dựng. Gói đọc không được thì lùi thế hệ và ghép lại từ đầu,
    /// vì thế hệ cũ hơn có chỗ đứng khác trong thứ tự.
    fn attempt(
        &self,
        library: Option<RestorePackage>,
        choices: &mut Choices,
        among: &[usize],
    ) -> Result<(Stage, Summary), AppError> {
        let mut library = library;
        let source = loop {
            let base = match library.take() {
                Some(base) => base,
                None => open_supported(self.library, self.codecs, self.clock)?,
            };
            let picked = choices.usable(among);
            if picked.is_empty() {
                let assets = asset_entries(&base)
                    .map(|entry| (self.library.to_path_buf(), entry.clone()))
                    .collect();
                break MergedSource {
                    package: base,
                    assets,
                };
            }
            if let Some(merged) = self.merge(base, choices, &picked) {
                let MergedSource { package, assets } = merged.finish();
                let package = verify_merged_package(package, self.codecs)?;
                break MergedSource { package, assets };
            }
        };
        let stage = self.populate(&source)?;
        Ok((
            stage,
            Summary {
                diagnostic: source.package.revision_order.diagnostic(),
                unsupported_codecs: source.package.package.unsupported_codecs,
            },
        ))
    }

    fn merge(
        &self,
        base: RestorePackage,
        choices: &mut Choices,
        picked: &[usize],
    ) -> Option<Merged> {
        let mut merged = Merged::new(base, self.library);
        for &index in picked {
            let choice = &mut choices.0[index];
            let generation = &choice.generations[choice.next];
            match open_supported(&generation.directory, self.codecs, self.clock) {
                Ok(newer) if newer.manifest_sha256 == generation.manifest_sha256 => {
                    merged.apply(newer, &generation.directory);
                }
                result => {
                    let error = result.err().unwrap_or_else(|| {
                        AppError::new("conflict.state")
                            .with_detail("Package changed while restoring")
                    });
                    choice.error.get_or_insert(error);
                    choice.next += 1;
                    return None;
                }
            }
        }
        Some(merged)
    }

    /// Số mốc của kho vừa dựng. Kho thay bản hỏng luôn đứng sau mọi số từng thấy. Kho giữ mã cũ trên máy mới chỉ
    /// bước qua khi còn gói mới hơn phần đã lấy; không còn thì giữ số của gói như kho mang mã mới.
    fn first_commit_seq(&self, source_seq: i64) -> Result<i64, AppError> {
        match self.known_seq {
            Some(known) if self.replaces_damaged || known > source_seq => {
                known.max(source_seq).checked_add(1).ok_or_else(|| {
                    AppError::new("io.unreadable").with_detail("Commit sequence is exhausted")
                })
            }
            _ => Ok(source_seq),
        }
    }

    fn populate(&self, source: &MergedSource) -> Result<Stage, AppError> {
        #[cfg_attr(not(test), expect(unused_mut))]
        let mut stage = Stage::create(self.stage.to_path_buf(), self.clock)?;
        let package = &source.package;
        let commit_seq = self.first_commit_seq(package.package.manifest.snapshot_commit_seq)?;
        let vault = Vault::open(&stage.directory)?;
        restore_assets(&source.assets, &stage.directory, self.clock)?;
        let loaded = payload::populate(
            &vault,
            package,
            self.codecs,
            self.vault_id,
            self.folder,
            commit_seq,
        );
        #[cfg(test)]
        let loaded = loaded.inspect_err(|error| {
            if crate::common::breakpoint::is_breakpoint(error, "rebuild.after_first_blob") {
                stage.keep = true;
            }
        });
        loaded?;
        drop(vault);

        let vault = Vault::open(&stage.directory)?;
        payload::verify(
            &vault,
            package,
            self.codecs,
            self.vault_id,
            self.folder,
            commit_seq,
        )?;
        verify_restored_assets(&stage.directory, &package.package.manifest, self.clock)?;
        drop(vault);
        Ok(stage)
    }
}

fn asset_entries(package: &RestorePackage) -> impl Iterator<Item = &PackageFile> {
    package
        .package
        .manifest
        .files
        .iter()
        .filter(|entry| entry.kind == PackageFileKind::Asset)
}

fn lock_destination(root: &Path, destination: &Path, clock: &dyn Clock) -> Result<File, AppError> {
    let key = Sha256::digest(destination.as_os_str().as_encoded_bytes());
    with_file_retry(clock, || fs::create_dir_all(root))?;
    let path = root.join(format!("{key:x}.lock"));
    let file = with_file_retry(clock, || {
        OpenOptions::new()
            .read(true)
            .write(true)
            .create(true)
            .truncate(false)
            .open(&path)
    })?;
    fs2::FileExt::try_lock_exclusive(&file).map_err(|error| {
        if error.raw_os_error() == fs2::lock_contended_error().raw_os_error() {
            AppError::new("vault.locked")
        } else {
            AppError::from(error)
        }
    })?;
    Ok(file)
}

/// Đích của kho mới: chỗ nhận được kho, và còn trống nếu đã có. Chưa có thì sẽ được tạo.
fn check_new_folder(folder: &Path, clock: &dyn Clock) -> Result<(), AppError> {
    check_location(folder)?;
    let used = with_file_retry(clock, || match fs::read_dir(folder) {
        Ok(mut entries) => Ok(entries.next().transpose()?.is_some()),
        Err(error) if error.kind() == io::ErrorKind::NotFound => Ok(false),
        Err(error) => Err(error),
    });
    match used {
        Ok(false) => Ok(()),
        Ok(true) => {
            let mut error =
                AppError::new("conflict.state").with_detail("Vault folder is not empty");
            error.fields = Some(vec![FieldError {
                field: "vault_folder".into(),
                reason_key: "folder_not_empty".into(),
            }]);
            Err(error)
        }
        Err(_) if folder.is_file() => {
            Err(AppError::new("input.invalid").with_detail("Vault folder is not a directory"))
        }
        Err(error) => Err(error),
    }
}

/// Thư mục kho do lượt này tạo; lượt hỏng thì bỏ đi nếu còn trống, để không để lại thư mục lạ.
struct NewFolder<'a> {
    path: &'a Path,
    created: bool,
    keep: bool,
}

impl<'a> NewFolder<'a> {
    /// Thư mục của kho đang có: không tạo, không dọn.
    fn existing(path: &'a Path) -> Self {
        Self {
            path,
            created: false,
            keep: true,
        }
    }

    fn create(path: &'a Path, clock: &dyn Clock) -> Result<Self, AppError> {
        let created = with_file_retry(clock, || match fs::create_dir(path) {
            Ok(()) => Ok(true),
            Err(error) if error.kind() == io::ErrorKind::AlreadyExists => Ok(false),
            Err(error) => Err(error),
        })?;
        let folder = Self {
            path,
            created,
            keep: false,
        };
        // Hệ tệp có thể đổi tên lúc tạo; sổ và bản làm việc phải ghi đúng tên thật.
        if with_file_retry(clock, || path.canonicalize())? != path {
            return Err(AppError::new("input.invalid").with_detail("Vault folder name is altered"));
        }
        Ok(folder)
    }
}

impl Drop for NewFolder<'_> {
    fn drop(&mut self) {
        if self.created && !self.keep {
            let _ = fs::remove_dir(self.path);
        }
    }
}

struct Stage {
    directory: PathBuf,
    keep: bool,
}

impl Stage {
    fn create(directory: PathBuf, clock: &dyn Clock) -> Result<Self, AppError> {
        // reserve đã hòa giải ý định có thể công bố. Thư mục mang ID việc
        // còn ở đây thuộc lần dựng dở trước và chỉ lượt giữ khóa mới được dọn.
        with_file_retry(clock, || match fs::remove_dir_all(&directory) {
            Err(error) if error.kind() == io::ErrorKind::NotFound => Ok(()),
            result => result,
        })?;
        with_file_retry(clock, || fs::create_dir(&directory))?;
        Ok(Self {
            directory,
            keep: false,
        })
    }
}

impl Drop for Stage {
    fn drop(&mut self) {
        if !self.keep {
            let _ = fs::remove_dir_all(&self.directory);
        }
    }
}
