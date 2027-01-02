//! Nối bộ ghi phiên N6 vào luồng viết thật (17 §6.6, phiếu P-B12). Bộ ghi chạy ở luồng riêng của
//! mỗi lần mở kho, vì nó mượn `Vault` suốt vòng đời; lệnh chỉ gửi tín hiệu và không chờ ghi.
//! Nhật ký không chặn luồng viết: lỗi đọc cờ, mở hay ghi nhật ký đều bị bỏ qua, lô lỗi được bộ ghi
//! giữ để lần ghi sau thử lại. Hành trình viết (M8) không được đọc ở đây, nên tắt M8 vẫn ghi.
//! Quyết định 07/12 (duyệt #86 C1): lần lưu chỉ là hoạt động của phiên sử dụng; phiên viết, quãng, cụm
//! gõ và dòng đếm sinh từ dấu thao tác đã chốt của editor (`cfg_activity_mark`, phiếu P-B14).

use std::{
    collections::{HashMap, HashSet},
    sync::{
        Arc, Mutex,
        mpsc::{self, Sender},
    },
    thread::{self, JoinHandle},
    time::{Duration, Instant},
};

use chrono::{Local, Offset};
use lilikan_core::{
    common::{error::AppError, id::OpId},
    foundation::{
        n1_vault::storage::Vault,
        n2_library::{LibShelfListReq, LibStoryGetReq, lib_shelf_list, lib_story_get},
        n3_editor::{DocTarget, Editor},
        n6_framework::{
            configuration::{
                CfgLocalGetReq, Effective, LocalSettingSource, ScopeSource, ScopeTarget,
                cfg_local_get,
            },
            session_recorder::{
                CfgActivityMarkReq, DEFAULT_ACTIVE_GAP_MS, Edit, EditPlace, Observation,
                RecordingScope, Scope,
            },
        },
    },
};
use serde_json::Value;
use uuid::Uuid;

use crate::{default_parameter, state::utc_now_ms};

mod worker;

pub(crate) use worker::Mark;
use worker::run;
#[cfg(test)]
pub(crate) use worker::{Pace, place_mark, run_with};

// Khóa thiết lập ghi nhật ký theo `danh_muc_ma.toml` (`journal.enabled`, chủ n6).
pub(crate) const RECORDING_SETTING: &str = "journal.enabled";
// Ngừng tay quá bấy nhiêu phút thì thôi tính là đang viết (phiếu P-G98).
pub(crate) const ACTIVE_GAP_SETTING: &str = "journal.active_gap_min";

/// Tín hiệu gửi cho luồng nhật ký, mỗi tín hiệu một mốc quan sát.
pub(crate) enum Signal {
    /// Mốc mở kho, kèm các phạm vi đang tắt ghi (17 §6.6 bất biến 3; duyệt #86 C2). `now` mang ngưỡng ngừng tay
    /// đang đặt.
    Opened {
        now: Observation,
        disabled: Vec<RecordingScope>,
    },
    /// Khung chính mở hoặc đổi sang một Doc, kèm phạm vi đang cấp cờ ghi cho Doc đó.
    DocOpened {
        now: Observation,
        setting_scope: Option<RecordingScope>,
    },
    /// Hoạt động có ích: một lần lưu đã tạo revision mới.
    Activity { now: Observation },
    /// Tác giả vừa đổi `journal.enabled` ở `scope` (phiếu P-F51). `now` mang cờ hiệu lực tại Doc đang viết;
    /// `scope_enabled` là cờ của chính phạm vi vừa đổi, để mở hoặc khép khoảng chưa đo của nó.
    SettingChanged {
        now: Observation,
        scope: RecordingScope,
        scope_enabled: bool,
    },
    /// Tác giả vừa đổi số phút ngừng tay; `now` mang ngưỡng mới, có hiệu lực từ đúng mốc này (phiếu P-G98).
    ActiveGapChanged { now: Observation },
    /// Dấu thao tác của một lượt lưu thành công, theo thứ tự gửi; `received` là mốc nhận của adapter.
    Marks {
        received: Observation,
        marks: Vec<Mark>,
    },
    /// Nhịp quan sát `[phien] nhip_quan_sat`, để nhận rảnh, tắt ghi, đổi đồng hồ và ngủ máy.
    Tick { now: Observation },
    /// Gói sao lưu sắp đọc nhật ký: xả phần đang giữ trong cửa sổ, ghi bền rồi báo `done` (phiếu P-G65).
    Settle { now: Observation, done: Sender<()> },
    /// Đóng kho: khép phiên và khoảng chưa đo tại mốc này rồi dừng luồng.
    Closed { now: Observation },
}

impl Signal {
    fn now(&self) -> Observation {
        match self {
            Self::Opened { now, .. }
            | Self::DocOpened { now, .. }
            | Self::Activity { now }
            | Self::SettingChanged { now, .. }
            | Self::ActiveGapChanged { now }
            | Self::Tick { now }
            | Self::Settle { now, .. }
            | Self::Closed { now } => *now,
            Self::Marks { received, .. } => *received,
        }
    }
}

/// Nhịp quan sát và ngưỡng lệch đồng hồ của bộ ghi, theo `[phien]` của `tham_so_mac_dinh.toml`.
#[derive(Clone, Copy)]
pub(crate) struct Timing {
    pub(crate) tick: Duration,
    pub(crate) boundary_ms: i64,
    /// Thời gian luồng chờ tín hiệu trước khi tự tạo tick; bằng `tick`, trừ bộ thử cần chặn tick thật.
    pub(crate) wait: Duration,
    /// Cửa sổ sắp xếp `[phien] cua_so_sap_xep` (ms): dấu, hoạt động và nhịp được giữ chừng này trước khi
    /// phát cho bộ ghi theo mốc (17 §6.6 bất biến 8; xem `Worker::held`).
    pub(crate) window_ms: i64,
}

impl Timing {
    /// Đọc `nhip_quan_sat`, `lech_ranh_gioi` và `cua_so_sap_xep` (giây). Sai khóa trả `internal.bug`.
    pub(crate) fn from_defaults() -> Result<Self, AppError> {
        let seconds = |key| {
            default_parameter("phien", key).and_then(|value| {
                u64::try_from(value).map_err(|error| {
                    AppError::new("internal.bug").with_detail(format!("[phien] {key}: {error}"))
                })
            })
        };
        let tick = seconds("nhip_quan_sat")?;
        let boundary = seconds("lech_ranh_gioi")?;
        let window = seconds("cua_so_sap_xep")?;
        let millis = |seconds: u64| i64::try_from(seconds.saturating_mul(1000)).unwrap_or(i64::MAX);
        Ok(Self {
            tick: Duration::from_secs(tick),
            wait: Duration::from_secs(tick),
            boundary_ms: millis(boundary),
            window_ms: millis(window),
        })
    }

    /// `nhip_quan_sat + lech_ranh_gioi` (ms): Δ đơn điệu giữa hai mốc vượt mức này là khoảng trống
    /// của luồng tick.
    fn tick_gap_ms(self) -> i64 {
        i64::try_from(self.tick.as_millis())
            .unwrap_or(i64::MAX)
            .saturating_add(self.boundary_ms)
    }
}

/// Đầu gửi của kênh, rỗng khi bộ ghi đã đóng. Dùng chung để `JournalSettler` không giữ kênh mở.
type SignalSender = Arc<Mutex<Option<Sender<Signal>>>>;

fn send(sender: &SignalSender, signal: Signal) {
    if let Ok(sender) = sender.lock()
        && let Some(sender) = sender.as_ref()
    {
        let _ = sender.send(signal);
    }
}

/// Cho lượt sao lưu chờ bộ ghi ghi bền mọi điều đã nhận, để gói có đủ chữ vừa gõ và lựa chọn tắt ghi vừa đổi
/// (phiếu P-G65, ca 1b và 11).
#[derive(Clone)]
pub(crate) struct JournalSettler {
    clock: Clock,
    sender: SignalSender,
}

impl JournalSettler {
    /// Chờ tới khi luồng nhật ký ghi xong. Luồng đã dừng hay dừng giữa chừng thì bỏ cả tín hiệu, nên không
    /// chờ mãi; khi đó gói chụp nhật ký như đang có.
    pub(crate) fn settle(&self) {
        let Ok(now) = self.clock.observe(true) else {
            return;
        };
        let (done, settled) = mpsc::channel();
        send(&self.sender, Signal::Settle { now, done });
        let _ = settled.recv();
    }
}

/// Bộ ghi phiên của một lần mở kho. Đóng bằng `close`; bỏ đi mà không đóng thì lần mở sau khép
/// phần còn mở theo dấu vết bền cuối (17 §6.6, bất biến 5).
pub(crate) struct Journal {
    clock: Clock,
    sender: SignalSender,
    worker: Mutex<Option<JoinHandle<()>>>,
    /// `op_id` của lần lưu cuối đã báo hoạt động, theo từng Doc (duyệt vòng 2 #86 C5). Gửi lại cùng
    /// `op_id` chỉ đến trước mọi mutation khác lên cùng đích (MHT-06), nên giữ một mã mỗi đích là đủ.
    reported: Mutex<Vec<(DocTarget, OpId)>>,
    /// Mọi `op_id` của `cfg_activity_mark` đã nhận trong lần mở kho (MHT-06; Hợp đồng giao tiếp §2, duyệt
    /// #93 C3): lượt gửi lại có thể đến sau lượt dấu mới hơn của cùng Doc.
    marked: Mutex<HashSet<OpId>>,
    /// Đích (Doc, nhánh) và phiên bản của mọi revision khung chính đã mở hoặc đã lưu trong lần mở kho này.
    /// Đích của lô dấu lấy từ `revision_id` (Hợp đồng giao tiếp §2, B14-Q2); adapter không đọc SQL nên
    /// revision chỉ được biết qua `ed_doc_open` và `ed_doc_save` đã đi qua nó.
    revisions: Mutex<HashMap<Uuid, (DocTarget, Uuid)>>,
    /// Doc của tín hiệu viết gần nhất. Đổi thiết lập ghi chỉ khép phiên khi cờ hiệu lực tại Doc này tắt, nên tắt
    /// riêng một Truyện khác không cắt phiên đang viết (phiếu P-F51, ca 1b và 3).
    writing: Mutex<Option<DocTarget>>,
}

impl Journal {
    /// Mở bộ ghi ở luồng riêng và báo mốc mở kho cùng các phạm vi đang tắt ghi. Kho chỉ đọc không
    /// ghi nhật ký.
    pub(crate) fn start(
        editor: &Editor,
        vault: &Vault,
        clock: Clock,
        timing: Timing,
    ) -> Option<Self> {
        Self::start_at(editor, vault, clock, timing, clock.observe(true).ok())
    }

    /// Như `start`, với mốc mở kho cho trước (`None`: không báo mốc mở). Mốc mở là mốc neo đầu của miền đồng hồ
    /// (17 §6.6 bất biến 10); bộ thử dùng chính mốc này làm gốc để giờ lịch suy ra không lệch phần lẻ mili giây.
    pub(crate) fn start_at(
        editor: &Editor,
        vault: &Vault,
        clock: Clock,
        timing: Timing,
        opened: Option<Observation>,
    ) -> Option<Self> {
        if vault.is_read_only() {
            return None;
        }
        let owned = vault.clone();
        let (sender, receiver) = mpsc::channel();
        let worker = thread::Builder::new()
            .name("journal".into())
            .spawn(move || run(&owned, &receiver, clock, timing))
            .ok()?;
        let journal = Self {
            clock,
            sender: Arc::new(Mutex::new(Some(sender))),
            worker: Mutex::new(Some(worker)),
            reported: Mutex::new(Vec::new()),
            marked: Mutex::new(HashSet::new()),
            revisions: Mutex::new(HashMap::new()),
            writing: Mutex::new(None),
        };
        if let Some(now) = opened {
            let disabled = disabled_scopes(editor, vault).unwrap_or_default();
            let now = Observation {
                active_gap_ms: active_gap_ms(vault).unwrap_or(DEFAULT_ACTIVE_GAP_MS),
                ..now
            };
            journal.send(Signal::Opened { now, disabled });
        }
        Some(journal)
    }

    /// Báo khung chính đã mở Doc ở `revision_id` của phiên bản `version_id`: đổi Doc (C03-2), và trạng thái
    /// cờ của phạm vi cấp cờ để phạm vi đang tắt có khoảng chưa đo.
    pub(crate) fn doc_opened(
        &self,
        editor: &Editor,
        vault: &Vault,
        target: DocTarget,
        version_id: Uuid,
        revision_id: Uuid,
    ) {
        if let Ok(mut revisions) = self.revisions.lock() {
            revisions.insert(revision_id, (target, version_id));
        }
        self.set_writing(target);
        if let Ok((recording_enabled, setting_scope)) = recording_setting(editor, vault, target)
            && let Ok(now) = self.clock.observe(recording_enabled)
        {
            self.send(Signal::DocOpened { now, setting_scope });
        }
    }

    /// Ghi nhận revision mới của một lần lưu: cùng Doc, nhánh và phiên bản với revision gốc `expected_rev`.
    pub(crate) fn saved(&self, expected_rev: Uuid, revision_id: Uuid) {
        if let Ok(mut revisions) = self.revisions.lock()
            && let Some(&origin) = revisions.get(&expected_rev)
        {
            revisions.insert(revision_id, origin);
        }
    }

    /// Báo một lần lưu đã tạo revision mới: hoạt động có ích của phiên sử dụng. Lượt gửi lại cùng
    /// `op_id` (MHT-06) không phải hoạt động mới: mốc hoạt động vẫn là của lượt đã báo.
    pub(crate) fn activity(&self, editor: &Editor, vault: &Vault, target: DocTarget, op_id: OpId) {
        if !first_report(&self.reported, target, op_id) {
            return;
        }
        self.set_writing(target);
        if let Ok((recording_enabled, _)) = recording_setting(editor, vault, target)
            && let Ok(now) = self.clock.observe(recording_enabled)
        {
            self.send(Signal::Activity { now });
        }
    }

    /// Nhận dấu thao tác của một lượt lưu (`cfg_activity_mark`). Đích là Doc và nhánh của `revision_id`;
    /// trả `false` (bỏ lô) khi revision không được biết trong lần mở kho này hoặc thuộc Doc khác `doc_id`
    /// (B14-Q2). Lượt gửi lại cùng `op_id` được nhận mà không chuyển lần hai; lỗi đọc phạm vi, cờ hay đồng
    /// hồ chỉ bỏ dấu, không chặn luồng viết (dấu là dữ liệu tiện ích).
    pub(crate) fn marks(&self, editor: &Editor, vault: &Vault, req: CfgActivityMarkReq) -> bool {
        let Some((target, version_id)) = self
            .revisions
            .lock()
            .ok()
            .and_then(|revisions| revisions.get(&req.revision_id).copied())
            .filter(|(target, _)| target.doc_id == req.doc_id)
        else {
            return false;
        };
        // Kiểm và ghi trong cùng một lần giữ khóa: hai lượt đồng thời của cùng `op_id` chỉ chuyển một lần.
        let first = self
            .marked
            .lock()
            .map_or(true, |mut marked| marked.insert(req.op_id));
        if req.marks.is_empty() || !first {
            return true;
        }
        self.set_writing(target);
        let Ok(scope) = editor.doc_scope(target) else {
            return true;
        };
        // Phạm vi dòng đếm bản 1 (17 §6.6, bất biến 6): Doc trong Chương → Truyện; còn lại → bản độc lập.
        // Bài viết của hồ sơ Wiki đi riêng: thuộc Truyện của hồ sơ, hoặc trống với hồ sơ Dùng chung (P-C32).
        let place = if scope.is_wiki_body {
            EditPlace::Wiki(scope.story_id)
        } else {
            EditPlace::Text(
                scope
                    .story_id
                    .map_or(Scope::Standalone(target.doc_id), Scope::Story),
            )
        };
        if let Ok((recording_enabled, _)) = recording_setting(editor, vault, target)
            && let Ok(received) = self.clock.observe(recording_enabled)
        {
            let marks = req
                .marks
                .iter()
                .map(|mark| Mark {
                    age_ms: mark.age_ms,
                    edit: Edit {
                        doc: target.doc_id,
                        place,
                        version_id: Some(version_id),
                        kind: mark.kind,
                        added: mark.added,
                        removed: mark.removed,
                    },
                })
                .collect();
            self.send(Signal::Marks { received, marks });
        }
        true
    }

    fn set_writing(&self, target: DocTarget) {
        if let Ok(mut writing) = self.writing.lock() {
            *writing = Some(target);
        }
    }

    /// Báo `journal.enabled` vừa được lưu ở `target` (rỗng: cấp máy, tức Thư viện). Đọc lại giá trị đã lưu, nên
    /// gửi lại cùng `op_id` hay chọn lại «Theo Thư viện» đều cho đúng trạng thái hiện có. Lỗi đọc bị bỏ qua như
    /// mọi tín hiệu khác: thiết lập đã lưu, lần mở kho sau báo lại phạm vi đang tắt.
    pub(crate) fn setting_changed(
        &self,
        editor: &Editor,
        vault: &Vault,
        target: Option<ScopeTarget>,
    ) {
        let Ok(Some((scope, scope_enabled))) = changed_scope(editor, vault, target) else {
            return;
        };
        let writing = self.writing.lock().ok().and_then(|writing| *writing);
        // Chưa viết ở Doc nào thì chỉ cấp Thư viện quyết định cờ của các nhịp kế tiếp.
        let recording_enabled = writing
            .and_then(|target| recording_setting(editor, vault, target).ok())
            .map(|(enabled, _)| enabled)
            .or_else(|| {
                read_setting(vault, None)
                    .and_then(|value| enabled(&value))
                    .ok()
            })
            .unwrap_or(true);
        if let Ok(now) = self.clock.observe(recording_enabled) {
            self.send(Signal::SettingChanged {
                now,
                scope,
                scope_enabled,
            });
        }
    }

    /// Báo số phút ngừng tay vừa được lưu (phiếu P-G98). Lấy mốc trước rồi mới đọc kho: hai lượt đổi sát nhau thì
    /// mốc muộn hơn luôn mang số lưu sau cùng. Lỗi đọc bị bỏ qua, lần mở kho sau đọc lại.
    pub(crate) fn active_gap_changed(&self, vault: &Vault) {
        if let Ok(now) = self.clock.observe(true)
            && let Ok(active_gap_ms) = active_gap_ms(vault)
        {
            self.send(Signal::ActiveGapChanged {
                now: Observation {
                    active_gap_ms,
                    ..now
                },
            });
        }
    }

    /// Gửi một tín hiệu; luồng đã dừng thì bỏ qua.
    pub(crate) fn send(&self, signal: Signal) {
        send(&self.sender, signal);
    }

    pub(crate) fn settler(&self) -> JournalSettler {
        JournalSettler {
            clock: self.clock,
            sender: self.sender.clone(),
        }
    }

    /// Khép phiên và khoảng chưa đo tại mốc đóng, ghi lô cuối và chờ luồng dừng. Không lấy được mốc
    /// đóng thì vẫn đóng kênh để luồng dừng.
    pub(crate) fn close(&self) {
        if let Ok(now) = self.clock.observe(true) {
            self.send(Signal::Closed { now });
        }
        self.stop();
    }

    fn stop(&self) {
        if let Ok(mut sender) = self.sender.lock() {
            sender.take();
        }
        if let Ok(mut worker) = self.worker.lock()
            && let Some(worker) = worker.take()
        {
            let _ = worker.join();
        }
    }
}

impl Drop for Journal {
    /// Bỏ bộ ghi mà không đóng (đường thoát bất thường, bộ thử): đóng kênh rồi chờ luồng dừng, để
    /// bản `Vault` của luồng được trả trước khi kho được mở lại. Phần còn mở được khép ở lần mở sau.
    fn drop(&mut self) {
        self.stop();
    }
}

/// Ghi nhận `op_id` cho đích; trả `false` khi `op_id` này đã được báo. Kiểm và ghi trong cùng một lần giữ
/// khóa, để hai lượt đồng thời của cùng `op_id` chỉ báo một lần. Gửi lại chỉ đến trước mọi mutation khác lên
/// cùng đích (MHT-06), nên giữ một mã mỗi đích là đủ.
fn first_report<K: PartialEq>(reported: &Mutex<Vec<(K, OpId)>>, key: K, op_id: OpId) -> bool {
    let Ok(mut reported) = reported.lock() else {
        return true;
    };
    match reported.iter_mut().find(|(known, _)| *known == key) {
        Some((_, last)) if *last == op_id => false,
        Some((_, last)) => {
            *last = op_id;
            true
        }
        None => {
            reported.push((key, op_id));
            true
        }
    }
}

fn enabled(effective: &Effective<Value>) -> Result<bool, AppError> {
    effective.value.as_bool().ok_or_else(|| {
        AppError::new("internal.bug").with_detail("journal.enabled is not a boolean")
    })
}

/// Ngưỡng ngừng tay tác giả đang đặt, tính bằng mili giây.
fn active_gap_ms(vault: &Vault) -> Result<i64, AppError> {
    let effective = cfg_local_get(
        vault,
        CfgLocalGetReq {
            key: ACTIVE_GAP_SETTING.into(),
            target: None,
        },
    )?;
    effective
        .value
        .as_i64()
        .map(|minutes| minutes.saturating_mul(60_000))
        .ok_or_else(|| {
            AppError::new("internal.bug").with_detail("journal.active_gap_min is not an integer")
        })
}

fn read_setting(vault: &Vault, target: Option<ScopeTarget>) -> Result<Effective<Value>, AppError> {
    cfg_local_get(
        vault,
        CfgLocalGetReq {
            key: RECORDING_SETTING.into(),
            target,
        },
    )
}

/// Phạm vi vừa đổi và phạm vi đó có đang tự tắt ghi không. Truyện, Quyển theo cấp trên thì không có khoảng riêng:
/// khoảng của cấp trên đã phủ.
fn changed_scope(
    editor: &Editor,
    vault: &Vault,
    target: Option<ScopeTarget>,
) -> Result<Option<(RecordingScope, bool)>, AppError> {
    let (scope, level) = match target {
        None | Some(ScopeTarget::Library(_)) => {
            let enabled = enabled(&read_setting(vault, None)?)?;
            return Ok(editor
                .library_scope()?
                .map(|library| (RecordingScope::Library(library), enabled)));
        }
        Some(ScopeTarget::Story(id)) => (RecordingScope::Story(id), LocalSettingSource::Story),
        Some(ScopeTarget::Volume(id)) => (RecordingScope::Volume(id), LocalSettingSource::Volume),
    };
    let effective = read_setting(vault, target)?;
    let off = effective.source == ScopeSource::Local(level) && !enabled(&effective)?;
    Ok(Some((scope, !off)))
}

/// Các phạm vi đang tắt ghi theo N6: Thư viện nếu giá trị chung tắt, và mọi Truyện, Quyển có lựa
/// chọn riêng là tắt (17 §6.6, quyết định 06/12). Phạm vi chỉ kế thừa giá trị tắt đã nằm trong
/// khoảng của Thư viện.
fn disabled_scopes(editor: &Editor, vault: &Vault) -> Result<Vec<RecordingScope>, AppError> {
    let mut scopes = Vec::new();
    if !enabled(&read_setting(vault, None)?)?
        && let Some(library) = editor.library_scope()?
    {
        scopes.push(RecordingScope::Library(library));
    }
    let explicitly_off = |target, level| -> Result<bool, AppError> {
        let effective = read_setting(vault, Some(target))?;
        Ok(effective.source == ScopeSource::Local(level) && !enabled(&effective)?)
    };
    let mut offset = 0;
    loop {
        let page = lib_shelf_list(
            vault,
            LibShelfListReq {
                offset: Some(offset),
                ..LibShelfListReq::default()
            },
        )?;
        if page.stories.is_empty() {
            break;
        }
        offset += i64::try_from(page.stories.len()).unwrap_or(i64::MAX);
        for card in page.stories {
            let story_id = card.story.story_id;
            if explicitly_off(ScopeTarget::Story(story_id), LocalSettingSource::Story)? {
                scopes.push(RecordingScope::Story(story_id));
            }
            for volume in lib_story_get(vault, LibStoryGetReq { story_id })?.volumes {
                let volume_id = volume.volume_id;
                if explicitly_off(ScopeTarget::Volume(volume_id), LocalSettingSource::Volume)? {
                    scopes.push(RecordingScope::Volume(volume_id));
                }
            }
        }
        if offset >= page.total_stories {
            break;
        }
    }
    Ok(scopes)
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
    let effective = read_setting(vault, setting_target)?;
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
    Ok((enabled(&effective)?, setting_scope))
}

/// Đồng hồ của các tín hiệu trong một tiến trình: mốc UTC, độ lệch múi giờ lúc ghi và đồng hồ đơn
/// điệu chung một gốc (MHT-04).
#[derive(Clone, Copy)]
pub(crate) struct Clock {
    origin: Instant,
}

impl Clock {
    pub(crate) fn new() -> Self {
        Self {
            origin: Instant::now(),
        }
    }

    /// Mốc đơn điệu hiện tại (ms từ gốc của đồng hồ), như `monotonic_ms` của `observe`.
    pub(crate) fn monotonic_ms(&self) -> i64 {
        i64::try_from(self.origin.elapsed().as_millis()).unwrap_or(i64::MAX)
    }

    /// Quan sát đồng hồ. Ngưỡng ngừng tay ở đây là mặc định: luồng nhật ký đặt ngưỡng theo mốc của từng dấu.
    pub(crate) fn observe(&self, recording_enabled: bool) -> Result<Observation, AppError> {
        let monotonic_ms = i64::try_from(self.origin.elapsed().as_millis())
            .map_err(|error| AppError::new("internal.bug").with_detail(error.to_string()))?;
        Ok(Observation {
            utc_ms: utc_now_ms()?,
            tz_offset_min: Local::now().offset().fix().local_minus_utc() / 60,
            monotonic_ms,
            recording_enabled,
            active_gap_ms: DEFAULT_ACTIVE_GAP_MS,
        })
    }
}
