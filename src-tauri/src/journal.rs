//! Nối bộ ghi phiên N6 vào luồng viết thật (17 §6.6, phiếu P-B12). Bộ ghi chạy ở luồng riêng của
//! mỗi lần mở kho, vì nó mượn `Vault` suốt vòng đời; lệnh chỉ gửi tín hiệu và không chờ ghi.
//! Nhật ký không chặn luồng viết: lỗi đọc cờ, mở hay ghi nhật ký đều bị bỏ qua, lô lỗi được bộ ghi
//! giữ để lần ghi sau thử lại. Hành trình viết (M8) không được đọc ở đây, nên tắt M8 vẫn ghi.

use std::{
    sync::{
        Mutex,
        mpsc::{self, Receiver, Sender},
    },
    thread::{self, JoinHandle},
    time::Instant,
};

use chrono::{Local, Offset};
use lilikan_core::{
    common::{error::AppError, id::OpId},
    foundation::{
        n1_vault::storage::Vault,
        n3_editor::{DocTarget, Editor},
        n6_framework::{
            configuration::{
                CfgLocalGetReq, LocalSettingSource, ScopeSource, ScopeTarget, cfg_local_get,
            },
            session_recorder::{
                Edit, Observation, RecordingScope, Scope, SessionBoundary, SessionRecorder,
                TransactionKind,
            },
        },
    },
};

use crate::state::utc_now_ms;

// Khóa thiết lập ghi nhật ký theo `danh_muc_ma.toml` (`journal.enabled`, chủ n6).
const RECORDING_SETTING: &str = "journal.enabled";

enum Signal {
    /// Khung chính mở hoặc đổi sang một Doc, kèm phạm vi đang cấp cờ ghi cho Doc đó.
    DocOpened {
        now: Observation,
        setting_scope: Option<RecordingScope>,
    },
    /// Lần lưu đã tạo revision mới.
    Edited { now: Observation, edit: Edit },
    /// Đóng kho: khép phiên và khoảng chưa đo tại mốc này rồi dừng luồng.
    Closed { now: Observation },
}

/// Bộ ghi phiên của một lần mở kho. Đóng bằng `close`; bỏ đi mà không đóng thì lần mở sau khép
/// phần còn mở theo dấu vết bền cuối (17 §6.6, bất biến 5).
pub(crate) struct Journal {
    sender: Sender<Signal>,
    worker: Mutex<Option<JoinHandle<()>>>,
    // Lần lưu cuối đã báo. Gửi lại chỉ đến trước mọi mutation khác (MHT-06), nên giữ một mã là đủ.
    last_save: Mutex<Option<OpId>>,
}

impl Journal {
    /// Mở bộ ghi ở luồng riêng. Kho chỉ đọc không ghi nhật ký.
    pub(crate) fn start(vault: &Vault) -> Option<Self> {
        if vault.is_read_only() {
            return None;
        }
        let vault = vault.clone();
        let (sender, receiver) = mpsc::channel();
        let worker = thread::Builder::new()
            .name("journal".into())
            .spawn(move || run(&vault, &receiver))
            .ok()?;
        Some(Self {
            sender,
            worker: Mutex::new(Some(worker)),
            last_save: Mutex::new(None),
        })
    }

    /// Báo khung chính đã mở Doc: đổi Doc cắt quãng (C03-2), và ghi trạng thái cờ của phạm vi cấp
    /// cờ để phạm vi đang tắt có khoảng chưa đo từ mốc này.
    pub(crate) fn doc_opened(
        &self,
        clock: &Clock,
        editor: &Editor,
        vault: &Vault,
        target: DocTarget,
    ) {
        if let Ok((recording_enabled, setting_scope)) = recording_setting(editor, vault, target)
            && let Ok(now) = clock.observe(recording_enabled)
        {
            let _ = self.sender.send(Signal::DocOpened { now, setting_scope });
        }
    }

    /// Báo một lần lưu đã tạo revision mới của Doc. Lượt gửi lại cùng `op_id` không báo lần hai.
    pub(crate) fn edited(
        &self,
        clock: &Clock,
        editor: &Editor,
        vault: &Vault,
        target: DocTarget,
        op_id: OpId,
    ) {
        let Ok(mut last_save) = self.last_save.lock() else {
            return;
        };
        if last_save.replace(op_id) == Some(op_id) {
            return;
        }
        drop(last_save);
        if let Ok((recording_enabled, _)) = recording_setting(editor, vault, target)
            && let Ok(now) = clock.observe(recording_enabled)
        {
            // Còn lại: B12-Q1, B12-Q2. Lần lưu chưa phân loại giao dịch và chưa đếm từ (quy tắc đếm của
            // N3 chưa có), nên mỗi lần lưu là một lượt gõ không cộng số từ, phạm vi toàn Thư viện.
            let edit = Edit {
                doc: target.doc_id,
                scope: Scope::All,
                version_id: None,
                kind: TransactionKind::Typing,
                added: 0,
                removed: 0,
            };
            let _ = self.sender.send(Signal::Edited { now, edit });
        }
    }

    /// Khép phiên và khoảng chưa đo tại mốc đóng, ghi lô cuối và chờ luồng dừng.
    pub(crate) fn close(&self, clock: &Clock) {
        // Mốc đóng chỉ dùng để khép; cờ ghi không đổi kết quả của `close`.
        if let Ok(now) = clock.observe(true) {
            let _ = self.sender.send(Signal::Closed { now });
        }
        self.join();
    }

    fn join(&self) {
        if let Ok(mut worker) = self.worker.lock()
            && let Some(worker) = worker.take()
        {
            let _ = worker.join();
        }
    }
}

impl Drop for Journal {
    /// Bỏ bộ ghi mà không đóng (đường thoát bất thường, bộ thử): ngắt kênh rồi chờ luồng dừng, để
    /// bản `Vault` của luồng được trả trước khi kho được mở lại. Phần còn mở được khép ở lần mở sau.
    fn drop(&mut self) {
        drop(std::mem::replace(&mut self.sender, mpsc::channel().0));
        self.join();
    }
}

fn run(vault: &Vault, receiver: &Receiver<Signal>) {
    let Ok(mut recorder) = SessionRecorder::open(vault) else {
        return;
    };
    for signal in receiver {
        match signal {
            Signal::DocOpened { now, setting_scope } => {
                if let Some(scope) = setting_scope {
                    recorder.observe_recording_setting(now, scope);
                }
                recorder.observe_doc_change(now);
            }
            Signal::Edited { now, edit } => {
                recorder.record_edit(now, edit);
            }
            Signal::Closed { now } => {
                // Thứ tự đóng kho theo Bàn giao P-C03: `tick` tại mốc đóng, `close`, rồi `flush`.
                recorder.tick(now);
                recorder.close(SessionBoundary::Closed);
                let _ = recorder.flush();
                return;
            }
        }
        // Ghi sau mỗi tín hiệu: tín hiệu đến theo nhịp lưu, nên lô đã gộp các thao tác giữa hai lần
        // lưu, và dấu vết bền luôn mới cho lần phục hồi sau ngắt.
        let _ = recorder.flush();
    }
}

/// Giá trị `journal.enabled` hiệu lực tại Doc (Quyển, rồi Truyện, rồi Thư viện, rồi mặc định) và
/// phạm vi đang cấp giá trị đó, theo N6 (17 §6.6, quyết định 06/12).
fn recording_setting(
    editor: &Editor,
    vault: &Vault,
    target: DocTarget,
) -> Result<(bool, Option<RecordingScope>), AppError> {
    let scope = editor.doc_scope(target)?;
    let setting_target = scope
        .volume_id
        .map(ScopeTarget::Volume)
        .or(scope.story_id.map(ScopeTarget::Story))
        .or(scope.library_id.map(ScopeTarget::Library));
    let effective = cfg_local_get(
        vault,
        CfgLocalGetReq {
            key: RECORDING_SETTING.into(),
            target: setting_target,
        },
    )?;
    let enabled = effective.value.as_bool().ok_or_else(|| {
        AppError::new("internal.bug").with_detail("journal.enabled is not a boolean")
    })?;
    let setting_scope = match effective.source {
        ScopeSource::Local(LocalSettingSource::Volume) => {
            scope.volume_id.map(RecordingScope::Volume)
        }
        ScopeSource::Local(LocalSettingSource::Story) => scope.story_id.map(RecordingScope::Story),
        ScopeSource::Local(LocalSettingSource::Library | LocalSettingSource::Default) => {
            scope.library_id.map(RecordingScope::Library)
        }
        _ => None,
    };
    Ok((enabled, setting_scope))
}

/// Đồng hồ của các tín hiệu trong một tiến trình: mốc UTC, độ lệch múi giờ lúc ghi và đồng hồ đơn
/// điệu chung một gốc (MHT-04).
pub(crate) struct Clock {
    origin: Instant,
}

impl Clock {
    pub(crate) fn new() -> Self {
        Self {
            origin: Instant::now(),
        }
    }

    fn observe(&self, recording_enabled: bool) -> Result<Observation, AppError> {
        let monotonic_ms = i64::try_from(self.origin.elapsed().as_millis())
            .map_err(|error| AppError::new("internal.bug").with_detail(error.to_string()))?;
        Ok(Observation {
            utc_ms: utc_now_ms()?,
            tz_offset_min: Local::now().offset().fix().local_minus_utc() / 60,
            monotonic_ms,
            recording_enabled,
        })
    }
}
