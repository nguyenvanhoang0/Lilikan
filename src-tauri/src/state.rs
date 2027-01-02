//! Trạng thái adapter trong một tiến trình: kho đang mở, dịch vụ soạn thảo và bộ ghi chẩn đoán.
//! Adapter chỉ giữ đối tượng lõi và mã quyền sửa của khung; nghiệp vụ nằm trong `lilikan-core`.

use std::{
    collections::HashMap,
    path::PathBuf,
    sync::{Arc, Mutex, MutexGuard, OnceLock},
    time::{Duration, Instant, SystemTime, UNIX_EPOCH},
};

#[cfg(any(test, windows))]
use lilikan_core::foundation::n6_framework::{
    configuration,
    diagnostics::{UiRecovery, report_directory},
};
use lilikan_core::{
    common::{
        UtcMs,
        core_text::TextLanguage,
        error::AppError,
        id::{LibraryId, OpId},
    },
    foundation::{
        n1_vault::{
            package::PackageCodec,
            storage::{DbFile, Vault},
        },
        n2_library::library_scope_id,
        n3_editor::{DocTarget, Editor, anchor::AnchorSaveHook},
        n5_search::SearchStatus,
        n6_framework::{
            configuration::interface_language,
            diagnostics::{
                Recorder, RunOutcome, SampleReporter, SearchIndexReporter, previous_run_outcome,
            },
        },
    },
    modules::{m02_wiki::WikiAnchorSave, m04_tl::TimelineAnchorSave},
};
use uuid::Uuid;

use crate::{
    backup::automatic::{AutomaticBackup, idle::IdleWatch},
    default_parameter,
    editor::SaveOutages,
    journal::{Clock, Journal, Timing},
    search::indexing::Indexing,
    vault::known::LastWritten,
};

/// Hộp chọn thư mục kho. Bản chạy thật mở hộp thoại hệ điều hành; bộ thử cấp thư mục tạm.
pub(crate) type FolderPicker = Box<dyn Fn() -> Option<PathBuf> + Send + Sync>;
/// Hộp chọn một hay nhiều tệp; rỗng khi tác giả hủy.
pub(crate) type FilesPicker = Box<dyn Fn() -> Option<Vec<PathBuf>> + Send + Sync>;
/// Hộp lưu tệp, nhận tên gợi ý.
pub(crate) type SavePicker = Box<dyn Fn(&str) -> Option<PathBuf> + Send + Sync>;
type SavePick = Arc<OnceLock<Option<SaveTarget>>>;

/// Nơi lưu tác giả vừa chọn. Tệp đã có lúc hộp đóng thì hộp của Windows đã hỏi thay.
#[derive(Clone)]
pub(crate) struct SaveTarget {
    pub(crate) path: PathBuf,
    pub(crate) existed: bool,
}

/// Hai chỗ được phép đặt kho ở lần mở đầu tiên (P-E78). Rỗng thì không tự tạo kho.
#[derive(Clone, Debug, Default)]
pub(crate) struct HomeFolders {
    /// Thư mục Documents của tài khoản, thử trước.
    pub(crate) documents: Option<PathBuf>,
    /// Hồ sơ người dùng, dùng khi Documents ở nơi đồng bộ hoặc không ghi được.
    pub(crate) profile: Option<PathBuf>,
}

/// Quyền sửa mà adapter đã nhận cho một khung, giữ để điền `edit_token` khi lưu.
pub(crate) struct EditGrant {
    pub(crate) target: DocTarget,
    pub(crate) pane_id: String,
    pub(crate) token: Uuid,
}

/// Kho đã mở và dịch vụ soạn thảo dùng chung cho các cửa sổ của tiến trình (MHT-05).
pub(crate) struct Session {
    library_id: Option<LibraryId>,
    pub(crate) vault_id: Option<Uuid>,
    pub(crate) vault: Vault,
    pub(crate) editor: Editor,
    pub(crate) edit_grant: Mutex<Option<EditGrant>>,
    pub(crate) save_outages: SaveOutages,
    /// Giờ viết sau cùng, ghi vào sổ kho (P-F88).
    last_written: LastWritten,
    /// Bộ ghi phiên của lần mở kho này (P-B12); rỗng khi kho chỉ đọc hoặc không mở được luồng.
    pub(crate) journal: Option<Journal>,
    /// Rỗng khi kho chỉ đọc: không có luồng nào cập nhật chỉ mục.
    search: Option<Indexing>,
    /// Sao lưu tự động của lần mở kho này (P-B61).
    pub(crate) automatic: AutomaticBackup,
    /// Hẹn giờ sao lưu khi ngừng gõ (P-E97); rỗng khi kho chỉ đọc hoặc không mở được luồng.
    idle: Option<IdleWatch>,
    /// Lựa chọn của hộp chọn ảnh theo `op_id` (P-B58); rỗng bên trong nghĩa là tác giả đã hủy.
    image_picks: Mutex<HashMap<OpId, ImagePick>>,
    save_picks: Mutex<HashMap<OpId, SavePick>>,
}

/// Mỗi thao tác một ô: lượt đến sau chờ lượt đang mở hộp rồi dùng chung lựa chọn.
type ImagePick = Arc<OnceLock<Option<PathBuf>>>;

/// Codec bộ thử thêm vào lượt sao lưu để giữ lượt đang chạy. Bản chạy thật luôn rỗng.
pub(crate) type ExtraCodec = Option<Arc<dyn PackageCodec>>;

impl Session {
    pub(crate) fn request_search_update(&self) {
        if let Some(search) = &self.search {
            search.request(&self.vault);
        }
    }

    /// Câu tìm mới khi chỉ mục đang kẹt thì thử lại (P-G26). Lượt đọc trạng thái không gọi hàm này.
    pub(crate) fn retry_stalled_search(&self, query: &str) {
        if let Some(search) = &self.search {
            search.retry_for(&self.vault, query);
        }
    }

    /// Chỉ mục thiếu chữ mà không có lượt nào đang bù. `status` đọc trước khi gọi.
    pub(crate) fn search_is_stalled(&self, status: &SearchStatus) -> bool {
        self.search
            .as_ref()
            .map_or(status.updating, |search| search.is_stalled(status.updating))
    }

    #[cfg(test)]
    fn with_search_worker<T>(
        &self,
        read: impl FnOnce(&mut crate::search::worker::SearchWorker) -> T,
    ) -> Option<T> {
        self.search.as_ref()?.with_worker(read)
    }

    /// Dời lần thử lại gần nhất về trước, thay cho việc chờ thật trong bộ thử.
    #[cfg(test)]
    pub(crate) fn age_search_retry(&self, by: std::time::Duration) {
        self.search.as_ref().unwrap().age_retry(by);
    }

    #[cfg(test)]
    pub(crate) fn search_probe(&self) -> Arc<crate::search::worker::Probe> {
        self.with_search_worker(|worker| worker.probe.clone())
            .unwrap()
    }

    #[cfg(test)]
    pub(crate) fn search_diagnostic(&self) -> Option<String> {
        self.with_search_worker(|worker| worker.diagnostic())?
    }

    #[cfg(test)]
    pub(crate) fn search_cancellation(&self) -> Arc<std::sync::atomic::AtomicBool> {
        self.with_search_worker(|worker| worker.cancellation())
            .unwrap()
    }

    #[cfg(test)]
    pub(crate) fn observe_search_close(&self) -> std::sync::mpsc::Receiver<Instant> {
        self.with_search_worker(|worker| worker.observe_close())
            .unwrap()
    }

    fn close(&self) {
        self.save_outages.close();
        // Có thể còn lệnh giữ Arc<Session>. Ngắt đường đánh thức ngay tại mốc đóng.
        let closing = self.search.as_ref().and_then(Indexing::begin_close);
        self.automatic.cancel();
        if let Some(idle) = &self.idle {
            idle.join();
        }
        if let Some(journal) = &self.journal {
            journal.close();
        }
        if let Some((mut worker, start)) = closing {
            worker.close(start);
        }
    }

    // Kho trống có thể chỉ được N2 tạo Thư viện khi tạo Truyện đầu tiên.
    pub(crate) fn library_id(&self) -> Result<LibraryId, AppError> {
        if let Some(id) = self.library_id {
            return Ok(id);
        }
        library_scope_id(&self.vault)?
            .ok_or_else(|| AppError::new("notfound.object").with_detail("Library scope not found"))
    }

    pub(crate) fn lock_grant(&self) -> Result<MutexGuard<'_, Option<EditGrant>>, AppError> {
        self.edit_grant
            .lock()
            .map_err(|_| AppError::new("internal.bug").with_detail("Edit grant mutex poisoned"))
    }
}

/// Trạng thái quản lý bởi Tauri. Lệnh khóa ngắn để lấy phiên, rồi gọi lõi ngoài khóa.
pub(crate) struct AppState {
    data_directory: PathBuf,
    pick_folder: FolderPicker,
    lifecycle: Mutex<()>,
    pick_zip: FolderPicker,
    pick_image: FolderPicker,
    pick_manuscripts: FilesPicker,
    pick_save: SavePicker,
    home_folders: HomeFolders,
    pub(crate) jobs: crate::jobs::Jobs,
    #[cfg(test)]
    pub(crate) backup_codec: ExtraCodec,
    /// Bộ thử bật để hệ điều hành từ chối tạo luồng chỉ mục (P-G26).
    #[cfg(test)]
    pub(crate) refuse_search_thread: Arc<std::sync::atomic::AtomicBool>,
    session: Mutex<Option<Arc<Session>>>,
    /// Đích đã biết của lượt mở kho gần nhất, kể cả khi lượt đó trả lỗi.
    pub(crate) last_vault_attempt: Mutex<Option<String>>,
    recorder: Mutex<Option<Recorder>>,
    pub(crate) previous_outcome: Option<RunOutcome>,
    clock: Clock,
    /// Nhịp và ngưỡng của bộ ghi phiên; đọc lỗi thì không mở nhật ký (nhật ký không chặn luồng viết).
    journal_timing: Option<Timing>,
    /// `[luu] cho_ket_qua_toi_da`: lượt lưu lâu hơn thì màn đã báo chưa lưu được (P-G41).
    pub(crate) save_limit: Option<Duration>,
}

/// Mọi phần có neo trong bản văn. Tự lưu, sửa ý và khôi phục phiên bản đều lấy danh sách này từ
/// `Editor` của phiên; chỗ khác không giữ danh sách riêng, kẻo lượt ghi ở đó bỏ sót một phần.
pub(crate) fn anchor_hooks() -> Vec<Box<dyn AnchorSaveHook>> {
    vec![Box::new(TimelineAnchorSave), Box::new(WikiAnchorSave)]
}

impl AppState {
    pub(crate) fn new(
        data_directory: PathBuf,
        pick_folder: FolderPicker,
        recorder: Option<Recorder>,
    ) -> Self {
        let previous_outcome = previous_run_outcome(&data_directory).ok().flatten();
        Self {
            data_directory,
            pick_folder,
            lifecycle: Mutex::new(()),
            pick_zip: Box::new(|| None),
            pick_image: Box::new(|| None),
            pick_manuscripts: Box::new(|| None),
            pick_save: Box::new(|_| None),
            home_folders: HomeFolders::default(),
            jobs: crate::jobs::Jobs::default(),
            #[cfg(test)]
            backup_codec: None,
            #[cfg(test)]
            refuse_search_thread: Arc::default(),
            session: Mutex::new(None),
            last_vault_attempt: Mutex::new(None),
            recorder: Mutex::new(recorder),
            previous_outcome,
            clock: Clock::new(),
            journal_timing: Timing::from_defaults().ok(),
            save_limit: default_parameter("luu", "cho_ket_qua_toi_da")
                .ok()
                .and_then(|millis| u64::try_from(millis).ok())
                .map(Duration::from_millis),
        }
    }

    /// Vùng dữ liệu cục bộ của ứng dụng; giao diện không chọn đường dẫn này (B05-Q1).
    pub(crate) fn data_directory(&self) -> &PathBuf {
        &self.data_directory
    }

    /// Thư mục chỉ chứa phần chẩn đoán, tạo khi chưa có để trình quản lý tệp mở đúng chỗ (P-F28).
    #[cfg(any(test, windows))]
    pub(crate) fn report_directory(&self) -> std::io::Result<PathBuf> {
        let directory = report_directory(&self.data_directory);
        std::fs::create_dir_all(&directory)?;
        Ok(directory)
    }

    /// Chạy `run` trong lúc khóa phiên đang bị giữ, như khi một lệnh kẹt.
    #[cfg(test)]
    pub(crate) fn hold_session<T>(&self, run: impl FnOnce() -> T) -> Result<T, AppError> {
        let _guard = self.lock_session()?;
        Ok(run())
    }

    /// Ngôn ngữ của hộp Windows và cửa sổ Sự cố (P-U06): theo giao diện của kho đang mở. Chưa mở kho, đọc lỗi
    /// hoặc phiên đang bị giữ thì theo `system`, ngôn ngữ hiển thị của Windows: lúc giao diện kẹt thì không chờ khóa.
    pub(crate) fn shell_language(&self, system: &str) -> TextLanguage {
        self.idle_vault()
            .and_then(|vault| vault.read(DbFile::Workspace, interface_language).ok())
            .unwrap_or_else(|| TextLanguage::of_tag(system))
    }

    /// Kho đang mở nếu phiên không bị giữ.
    fn idle_vault(&self) -> Option<Vault> {
        Some(self.session.try_lock().ok()?.as_ref()?.vault.clone())
    }

    /// Mã `ui.theme` của kho đang mở, cho cửa sổ Sự cố. Rỗng khi chưa mở kho, đọc lỗi hoặc phiên đang bị giữ:
    /// lúc giao diện kẹt thì không chờ khóa (P-F28).
    #[cfg(any(test, windows))]
    pub(crate) fn chosen_theme(&self) -> Option<String> {
        let vault = self.idle_vault()?;
        let setting = configuration::cfg_local_get(
            &vault,
            configuration::CfgLocalGetReq {
                key: "ui.theme".to_owned(),
                target: None,
            },
        )
        .ok()?;
        setting.value.as_str().map(str::to_owned)
    }

    pub(crate) fn pick_folder(&self) -> Option<PathBuf> {
        (self.pick_folder)()
    }

    /// Gắn hộp chọn ZIP của hệ điều hành khi khởi động ứng dụng.
    pub(crate) fn with_zip_picker(mut self, pick_zip: FolderPicker) -> Self {
        self.pick_zip = pick_zip;
        self
    }

    /// Chọn một gói ZIP hoặc trả rỗng khi tác giả hủy.
    pub(crate) fn pick_zip(&self) -> Option<PathBuf> {
        (self.pick_zip)()
    }

    /// Gắn hộp chọn ảnh của hệ điều hành khi khởi động ứng dụng.
    pub(crate) fn with_image_picker(mut self, pick_image: FolderPicker) -> Self {
        self.pick_image = pick_image;
        self
    }

    /// Gắn hộp chọn các tệp bản thảo của hệ điều hành khi khởi động ứng dụng.
    pub(crate) fn with_manuscript_picker(mut self, pick_manuscripts: FilesPicker) -> Self {
        self.pick_manuscripts = pick_manuscripts;
        self
    }

    /// Chọn một hay nhiều tệp bản thảo hoặc trả rỗng khi tác giả hủy.
    pub(crate) fn pick_manuscripts(&self) -> Option<Vec<PathBuf>> {
        (self.pick_manuscripts)()
    }

    /// Gắn hộp lưu tệp của hệ điều hành khi khởi động ứng dụng.
    pub(crate) fn with_save_picker(mut self, pick_save: SavePicker) -> Self {
        self.pick_save = pick_save;
        self
    }

    /// Chọn nơi lưu cho thao tác; rỗng khi tác giả hủy. Gửi lại cùng `op_id` trong phiên kho không
    /// mở lại hộp, và giữ nguyên lần đồng ý thay tệp của lượt đầu (MHT-06).
    pub(crate) fn pick_save(
        &self,
        session: &Session,
        op_id: OpId,
        suggested: &str,
    ) -> Result<Option<SaveTarget>, AppError> {
        // Không giữ khóa chung trong lúc hộp chọn đang mở.
        let pick = Arc::clone(
            session
                .save_picks
                .lock()
                .map_err(|_| AppError::new("internal.bug").with_detail("Save pick mutex poisoned"))?
                .entry(op_id)
                .or_default(),
        );
        Ok(pick
            .get_or_init(|| {
                (self.pick_save)(suggested).map(|path| SaveTarget {
                    existed: path.symlink_metadata().is_ok(),
                    path,
                })
            })
            .clone())
    }

    /// Gắn thư mục của tài khoản khi khởi động ứng dụng; bộ thử cấp thư mục tạm.
    pub(crate) fn with_home_folders(mut self, home_folders: HomeFolders) -> Self {
        self.home_folders = home_folders;
        self
    }

    pub(crate) fn home_folders(&self) -> &HomeFolders {
        &self.home_folders
    }

    /// Chọn một tệp ảnh cho thao tác; rỗng khi tác giả hủy. Gửi lại cùng `op_id` trong phiên kho
    /// không mở lại hộp chọn (MHT-06).
    pub(crate) fn pick_image(
        &self,
        session: &Session,
        op_id: OpId,
    ) -> Result<Option<PathBuf>, AppError> {
        // Không giữ khóa chung trong lúc hộp chọn đang mở.
        let pick = Arc::clone(
            session
                .image_picks
                .lock()
                .map_err(|_| {
                    AppError::new("internal.bug").with_detail("Image pick mutex poisoned")
                })?
                .entry(op_id)
                .or_default(),
        );
        Ok(pick.get_or_init(|| (self.pick_image)()).clone())
    }

    pub(crate) fn extra_codec(&self) -> ExtraCodec {
        #[cfg(test)]
        let codec = self.backup_codec.clone();
        #[cfg(not(test))]
        let codec = None;
        codec
    }

    /// Kho hiện tại để đọc việc đã lưu, kể cả khi chưa có phiên đang mở.
    pub(crate) fn current_vault(&self) -> Result<Option<Vault>, AppError> {
        Ok(self
            .lock_session()?
            .as_ref()
            .map(|session| session.vault.clone()))
    }

    /// Phiên đang mở. Lệnh gọi trước `vault_open` nhận `conflict.state`.
    pub(crate) fn session(&self) -> Result<Arc<Session>, AppError> {
        self.lock_session()?
            .clone()
            .ok_or_else(|| AppError::new("conflict.state").with_detail("Vault is not open"))
    }

    /// Giữ kho vừa mở làm phiên hiện tại. Mở lại cùng kho dùng lại dịch vụ soạn thảo đã có;
    /// mở kho khác thì thay phiên, quyền sửa của kho cũ hết cùng phiên cũ và nhật ký của kho cũ
    /// được đóng (17 §6.6: đóng kho là ranh giới vòng đời của bộ ghi).
    pub(crate) fn keep_session(
        &self,
        vault_id: Option<Uuid>,
        vault: Vault,
    ) -> Result<Arc<Session>, AppError> {
        // Chỉ tuần tự hóa mở/đóng. Không giữ mutex tra phiên khi chờ các luồng.
        let _guard = self
            .lifecycle
            .lock()
            .map_err(|_| AppError::new("internal.bug"))?;
        let mut current = self.lock_session()?;
        if let Some(active) = current.as_ref()
            && active.vault_id == vault_id
        {
            return Ok(active.clone());
        }
        let library_id = library_scope_id(&vault)?;
        let search = (!vault.is_read_only()).then(|| {
            Indexing::start(
                &vault,
                self.search_index_reporter(),
                #[cfg(test)]
                self.refuse_search_thread.clone(),
            )
        });
        let previous = current.take();
        drop(current);
        if let Some(old) = previous {
            self.close_session(&old);
        }
        let editor = Editor::new_with_anchor_hooks(vault.clone(), anchor_hooks());
        let journal = self
            .journal_timing
            .and_then(|timing| Journal::start(&editor, &vault, self.clock, timing));
        let automatic = AutomaticBackup::new(
            self.sample_reporter(),
            journal.as_ref().map(Journal::settler),
        );
        let session = Arc::new_cyclic(|session| Session {
            image_picks: Mutex::default(),
            save_picks: Mutex::default(),
            library_id,
            idle: (!vault.is_read_only())
                .then(|| automatic.watch_idle(session.clone(), self.extra_codec()))
                .flatten(),
            automatic,
            vault_id,
            editor,
            vault,
            edit_grant: Mutex::new(None),
            save_outages: SaveOutages::new(self.sample_reporter(), self.save_limit),
            last_written: LastWritten::default(),
            journal,
            search,
        });
        *self.lock_session()? = Some(session.clone());
        Ok(session)
    }

    /// Đóng cả hai luồng của phiên trước khi cho phép mở lại.
    pub(crate) fn close_vault(&self) {
        let _guard = self
            .lifecycle
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner);
        let previous = self
            .lock_session()
            .ok()
            .and_then(|mut current| current.take());
        if let Some(old) = previous {
            self.close_session(&old);
        }
    }

    /// Lượt lưu vừa tạo bản chữ mới.
    pub(crate) fn note_written(&self, session: &Session) {
        session
            .last_written
            .note(self.data_directory(), session.vault_id);
    }

    fn close_session(&self, session: &Session) {
        session.close();
        session
            .last_written
            .close(self.data_directory(), session.vault_id);
    }

    fn lock_session(&self) -> Result<MutexGuard<'_, Option<Arc<Session>>>, AppError> {
        self.session
            .lock()
            .map_err(|_| AppError::new("internal.bug").with_detail("Session mutex poisoned"))
    }

    pub(crate) fn lock_recorder(&self) -> Result<MutexGuard<'_, Option<Recorder>>, AppError> {
        self.recorder
            .lock()
            .map_err(|_| AppError::new("internal.bug").with_detail("Recorder mutex poisoned"))
    }

    /// Tay cầm yếu: phiên kho còn sống không giữ bộ ghi mở lúc thoát.
    fn search_index_reporter(&self) -> SearchIndexReporter {
        self.lock_recorder()
            .ok()
            .and_then(|recorder| recorder.as_ref().map(Recorder::search_index_reporter))
            .unwrap_or_default()
    }

    /// Tay cầm yếu để báo lỗi lưu, sao lưu và phục hồi (P-G41).
    pub(crate) fn sample_reporter(&self) -> SampleReporter {
        self.lock_recorder()
            .ok()
            .and_then(|recorder| recorder.as_ref().map(Recorder::sample_reporter))
            .unwrap_or_default()
    }

    /// Để lại một dòng khi adapter tự tải lại giao diện vì treo (P-G42).
    #[cfg(any(test, windows))]
    pub(crate) fn report_unresponsive_reload(&self) {
        self.sample_reporter()
            .ui_recovery(UiRecovery::UnresponsiveReload);
    }

    /// Để lại một dòng khi WebView2 không nhận tùy chọn giữ bản chụp lúc sập ở lại máy (P-G42).
    #[cfg(windows)]
    pub(crate) fn report_crash_report_option_rejected(&self) {
        self.sample_reporter().crash_report_option_rejected();
    }

    /// Chốt kết cục sạch và chờ lô chẩn đoán cuối khi tiến trình thoát bình thường.
    pub(crate) fn finish_recorder(&self) {
        if let Ok(mut recorder) = self.lock_recorder()
            && let Some(recorder) = recorder.take()
        {
            recorder.finish(RunOutcome::Clean);
            recorder.shutdown();
        }
    }

    /// Giới hạn chờ cả kết cục và bộ ghi. Khi hết hạn, hệ điều hành kết thúc luồng cùng tiến trình.
    pub(crate) fn finish_incident(
        &self,
        outcome: RunOutcome,
        deadline: Instant,
        #[cfg(test)] before_return: impl FnOnce(bool),
    ) {
        // Kết cục phải kịp hạn, nên đợt lỗi lưu còn mở chỉ được xả khi không phải chờ khóa nào.
        if let Ok(current) = self.session.try_lock()
            && let Some(session) = current.as_ref()
        {
            session.save_outages.try_close();
        }
        let recorder = self.lock_recorder().ok().and_then(|mut slot| slot.take());
        let confirmed = recorder.is_some_and(|recorder| recorder.finish_before(outcome, deadline));
        #[cfg(test)]
        before_return(confirmed);
        #[cfg(not(test))]
        let _ = confirmed;
    }
}

/// Mốc UTC mili giây cho ca dùng lõi nhận `now` (MHT-04: mốc lịch là UTC mili giây).
pub(crate) fn utc_now_ms() -> Result<UtcMs, AppError> {
    let elapsed = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_err(|error| AppError::new("internal.bug").with_detail(error.to_string()))?;
    UtcMs::try_from(elapsed.as_millis())
        .map_err(|error| AppError::new("internal.bug").with_detail(error.to_string()))
}
