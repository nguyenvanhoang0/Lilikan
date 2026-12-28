//! Công cụ đo tạm cho Bước 1 phiếu P-A77 (không gộp vào main hay PR #982).

use std::ffi::{CStr, CString, c_char, c_int, c_void};
use std::sync::atomic::{AtomicBool, AtomicPtr, AtomicU64, AtomicUsize, Ordering};
use std::sync::{Mutex, Once, OnceLock};
use std::thread;
use std::time::{Duration, Instant};

use rusqlite::ffi;

use super::DbFile;

pub const VFS_NAME: &str = "lilikan_probe77";

const DB_OTHER: usize = 0;
const DB_WORKSPACE: usize = 1;
const DB_JOURNAL: usize = 2;
const DB_INDEX: usize = 3;
const DB_COUNT: usize = 4;

const KIND_OTHER: usize = 0;
const KIND_MAIN: usize = 1;
const KIND_WAL: usize = 2;
const KIND_SHM: usize = 3;
const KIND_JOURNAL: usize = 4;
const KIND_COUNT: usize = 5;

const OP_CLOSE: usize = 0;
const OP_READ: usize = 1;
const OP_WRITE: usize = 2;
const OP_TRUNCATE: usize = 3;
const OP_SYNC: usize = 4;
const OP_FILE_SIZE: usize = 5;
const OP_LOCK: usize = 6;
const OP_UNLOCK: usize = 7;
const OP_CHECK_LOCK: usize = 8;
const OP_FILE_CTRL: usize = 9;
const OP_SHM_MAP: usize = 10;
const OP_SHM_LOCK: usize = 11;
const OP_SHM_BARRIER: usize = 12;
const OP_SHM_UNMAP_KEEP: usize = 13;
const OP_SHM_UNMAP_DEL: usize = 14;
const OP_DELETE: usize = 15;
const OP_FETCH: usize = 16;
const OP_UNFETCH: usize = 17;
#[allow(dead_code)]
const OP_OTHER: usize = 18;
const OP_COUNT: usize = 19;

const OP_NAMES: [&str; OP_COUNT] = [
    "close",
    "read",
    "write",
    "truncate",
    "sync",
    "file_size",
    "lock",
    "unlock",
    "check_lock",
    "file_ctrl",
    "shm_map",
    "shm_lock",
    "shm_barrier",
    "shm_unmap_keep",
    "shm_unmap_del",
    "delete",
    "fetch",
    "unfetch",
    "other",
];

const KIND_NAMES: [&str; KIND_COUNT] = ["other", "main", "wal", "shm", "journal"];
const DB_NAMES: [&str; DB_COUNT] = ["other", "workspace", "journal", "index"];

const WRAP_HEADER_SIZE: usize = 32; // Đủ chỗ cho WrapFile và căn lề 16 byte cho sqlite3_file gốc.

struct OpStat {
    count: AtomicU64,
    bytes: AtomicU64,
    wall_ns: AtomicU64,
    max_ns: AtomicU64,
    cycles: AtomicU64,
}

impl OpStat {
    const fn new() -> Self {
        Self {
            count: AtomicU64::new(0),
            bytes: AtomicU64::new(0),
            wall_ns: AtomicU64::new(0),
            max_ns: AtomicU64::new(0),
            cycles: AtomicU64::new(0),
        }
    }

    fn reset(&self) {
        self.count.store(0, Ordering::Relaxed);
        self.bytes.store(0, Ordering::Relaxed);
        self.wall_ns.store(0, Ordering::Relaxed);
        self.max_ns.store(0, Ordering::Relaxed);
        self.cycles.store(0, Ordering::Relaxed);
    }

    fn record(&self, elapsed_ns: u64, bytes: u64, cycles: u64) {
        self.count.fetch_add(1, Ordering::Relaxed);
        self.bytes.fetch_add(bytes, Ordering::Relaxed);
        self.wall_ns.fetch_add(elapsed_ns, Ordering::Relaxed);
        self.cycles.fetch_add(cycles, Ordering::Relaxed);
        let mut prev = self.max_ns.load(Ordering::Relaxed);
        while elapsed_ns > prev {
            match self.max_ns.compare_exchange_weak(
                prev,
                elapsed_ns,
                Ordering::Relaxed,
                Ordering::Relaxed,
            ) {
                Ok(_) => break,
                Err(actual) => prev = actual,
            }
        }
    }
}

type StatTable = [[[OpStat; OP_COUNT]; KIND_COUNT]; DB_COUNT];

#[allow(clippy::declare_interior_mutable_const)]
const EMPTY_OP: OpStat = OpStat::new();
#[allow(clippy::declare_interior_mutable_const)]
const EMPTY_KIND: [OpStat; OP_COUNT] = [EMPTY_OP; OP_COUNT];
#[allow(clippy::declare_interior_mutable_const)]
const EMPTY_DB: [[OpStat; OP_COUNT]; KIND_COUNT] = [EMPTY_KIND; KIND_COUNT];
static STATS: StatTable = [EMPTY_DB; DB_COUNT];

static RECORDING: AtomicBool = AtomicBool::new(false);
static BASE_VFS: AtomicPtr<ffi::sqlite3_vfs> = AtomicPtr::new(std::ptr::null_mut());
static REGISTER_ONCE: Once = Once::new();
static VFS_NAME_C: OnceLock<CString> = OnceLock::new();

static TARGET_THREAD: OnceLock<thread::ThreadId> = OnceLock::new();
static TRACE: Mutex<Vec<(&'static str, Instant)>> = Mutex::new(Vec::new());
static WORKER_TIDS: [AtomicU64; DB_COUNT] = [
    AtomicU64::new(0),
    AtomicU64::new(0),
    AtomicU64::new(0),
    AtomicU64::new(0),
];
static WORKER_DROPS: Mutex<[Option<DropSpan>; DB_COUNT]> = Mutex::new([None, None, None, None]);
static CYCLES_PER_MS: AtomicU64 = AtomicU64::new(0);
static EXT_MONITOR_STOP: AtomicBool = AtomicBool::new(false);
static EXT_MONITOR_HANDLE: Mutex<Option<thread::JoinHandle<ExternalSample>>> = Mutex::new(None);
static EXT_RESULT: Mutex<Option<ExternalSample>> = Mutex::new(None);

#[derive(Clone, Copy, Debug)]
pub struct ThreadSnap {
    pub kernel_100ns: u64,
    pub user_100ns: u64,
    pub cycles: u64,
}

#[derive(Clone, Copy, Debug)]
pub struct IoSnap {
    pub read_ops: u64,
    pub write_ops: u64,
    pub other_ops: u64,
    pub read_bytes: u64,
    pub write_bytes: u64,
    pub other_bytes: u64,
}

#[derive(Clone, Copy, Debug)]
pub struct DropSpan {
    pub begin: Instant,
    pub end: Instant,
    pub tid: u64,
    pub before: ThreadSnap,
    pub after: ThreadSnap,
    pub io_before: IoSnap,
    pub io_after: IoSnap,
}

#[derive(Clone, Copy, Debug, Default)]
pub struct ExternalSample {
    pub samples: u64,
    pub max_gap_us: u64,
    pub ws_kernel_100ns: u64,
    pub ws_user_100ns: u64,
    pub ws_cycles: u64,
    pub io_read_ops: u64,
    pub io_write_ops: u64,
    pub io_other_ops: u64,
    pub io_read_bytes: u64,
    pub io_write_bytes: u64,
    pub io_other_bytes: u64,
    pub ws_open_ok: bool,
}

pub fn vfs_enabled() -> bool {
    std::env::var("A77_VFS").as_deref() == Ok("1")
}

pub fn parallel_close_enabled() -> bool {
    std::env::var("A77_PARALLEL_CLOSE").as_deref() == Ok("1")
}

pub fn db_index(file: DbFile) -> usize {
    match file {
        DbFile::Workspace => DB_WORKSPACE,
        DbFile::Journal => DB_JOURNAL,
        DbFile::Index => DB_INDEX,
        _ => DB_OTHER,
    }
}

pub fn register_vfs() {
    REGISTER_ONCE.call_once(|| {
        let base = unsafe { ffi::sqlite3_vfs_find(std::ptr::null()) };
        assert!(!base.is_null(), "sqlite3_vfs_find(null) returned null");
        BASE_VFS.store(base, Ordering::Release);
        let name = VFS_NAME_C.get_or_init(|| CString::new(VFS_NAME).unwrap());
        let base_ref = unsafe { &*base };
        assert!(base_ref.szOsFile >= 0);
        let wrapper = Box::new(ffi::sqlite3_vfs {
            iVersion: base_ref.iVersion.min(3),
            szOsFile: WRAP_HEADER_SIZE as c_int + base_ref.szOsFile,
            mxPathname: base_ref.mxPathname,
            pNext: std::ptr::null_mut(),
            zName: name.as_ptr(),
            pAppData: std::ptr::null_mut(),
            xOpen: Some(wrap_open),
            xDelete: Some(wrap_delete),
            xAccess: Some(wrap_access),
            xFullPathname: Some(wrap_full_pathname),
            xDlOpen: base_ref.xDlOpen.map(|_| wrap_dl_open as _),
            xDlError: base_ref.xDlError.map(|_| wrap_dl_error as _),
            xDlSym: base_ref.xDlSym.map(|_| wrap_dl_sym as _),
            xDlClose: base_ref.xDlClose.map(|_| wrap_dl_close as _),
            xRandomness: Some(wrap_randomness),
            xSleep: Some(wrap_sleep),
            xCurrentTime: Some(wrap_current_time),
            xGetLastError: Some(wrap_get_last_error),
            xCurrentTimeInt64: base_ref.xCurrentTimeInt64.map(|_| wrap_current_time_int64 as _),
            xSetSystemCall: base_ref.xSetSystemCall.map(|_| wrap_set_system_call as _),
            xGetSystemCall: base_ref.xGetSystemCall.map(|_| wrap_get_system_call as _),
            xNextSystemCall: base_ref.xNextSystemCall.map(|_| wrap_next_system_call as _),
        });
        let ptr = Box::into_raw(wrapper);
        let rc = unsafe { ffi::sqlite3_vfs_register(ptr, 0) };
        assert_eq!(rc, ffi::SQLITE_OK, "sqlite3_vfs_register failed: {rc}");
    });
}

pub fn calibrate_cycles_per_ms() -> u64 {
    let cached = CYCLES_PER_MS.load(Ordering::Relaxed);
    if cached > 0 {
        return cached;
    }
    let c0 = current_thread_snap().cycles;
    let t0 = Instant::now();
    let mut x = 1u64;
    while t0.elapsed() < Duration::from_millis(20) {
        x = std::hint::black_box(x.wrapping_mul(6364136223846793005).wrapping_add(1));
    }
    let dt_us = t0.elapsed().as_micros().max(1) as u64;
    let c1 = current_thread_snap().cycles;
    let dc = c1.saturating_sub(c0);
    let per_ms = dc.saturating_mul(1000) / dt_us;
    CYCLES_PER_MS.store(per_ms, Ordering::Relaxed);
    per_ms
}

pub fn reset_stats() {
    for db in &STATS {
        for kind in db {
            for op in kind {
                op.reset();
            }
        }
    }
}

pub fn set_recording(active: bool) {
    RECORDING.store(active, Ordering::Release);
}

pub fn record_worker_tid(file: DbFile) {
    WORKER_TIDS[db_index(file)].store(current_thread_id(), Ordering::Release);
}

pub fn begin_close_trace() {
    let _ = calibrate_cycles_per_ms();
    reset_stats();
    set_recording(true);
    let _ = TARGET_THREAD.set(thread::current().id());
    TRACE.lock().unwrap().clear();
    *WORKER_DROPS.lock().unwrap() = [None, None, None, None];
    *EXT_RESULT.lock().unwrap() = None;
    EXT_MONITOR_STOP.store(false, Ordering::Release);
    let ws_tid = WORKER_TIDS[DB_WORKSPACE].load(Ordering::Acquire);
    let (ready_tx, ready_rx) = std::sync::mpsc::sync_channel(0);
    let handle = thread::Builder::new()
        .name("a77-monitor".into())
        .spawn(move || monitor_external(ws_tid, ready_tx))
        .ok();
    if handle.is_some() {
        let _ = ready_rx.recv_timeout(Duration::from_secs(2));
    }
    *EXT_MONITOR_HANDLE.lock().unwrap() = handle;
}

pub fn stop_external_monitor() {
    EXT_MONITOR_STOP.store(true, Ordering::Release);
    if let Some(handle) = EXT_MONITOR_HANDLE.lock().unwrap().take()
        && let Ok(sample) = handle.join()
    {
        *EXT_RESULT.lock().unwrap() = Some(sample);
    }
}

pub fn begin_worker_drop() -> (Instant, u64, ThreadSnap, IoSnap) {
    (
        Instant::now(),
        current_thread_id(),
        current_thread_snap(),
        current_io_snap(),
    )
}

pub fn end_worker_drop(file: DbFile, start: (Instant, u64, ThreadSnap, IoSnap)) {
    let end = Instant::now();
    let span = DropSpan {
        begin: start.0,
        end,
        tid: start.1,
        before: start.2,
        after: current_thread_snap(),
        io_before: start.3,
        io_after: current_io_snap(),
    };
    WORKER_DROPS.lock().unwrap()[db_index(file)] = Some(span);
}

pub fn trace(label: &'static str) {
    trace_at(label, Instant::now());
}

pub fn trace_at(label: &'static str, now: Instant) {
    if TARGET_THREAD.get() == Some(&thread::current().id()) {
        TRACE.lock().unwrap().push((label, now));
    }
}

pub fn worker_drop_span(file: DbFile) -> Option<DropSpan> {
    WORKER_DROPS.lock().unwrap()[db_index(file)]
}

pub fn trace_json(start: Instant) -> String {
    let items: Vec<String> = TRACE
        .lock()
        .unwrap()
        .iter()
        .filter(|(_, t)| *t >= start)
        .map(|(label, t)| format!("\"{label}\":{}", t.duration_since(start).as_micros()))
        .collect();
    format!("{{{}}}", items.join(","))
}

pub fn stats_json() -> String {
    let mut db_parts = Vec::new();
    let cpm = CYCLES_PER_MS.load(Ordering::Relaxed);
    for (db_i, db_name) in DB_NAMES.iter().enumerate() {
        let mut kind_parts = Vec::new();
        for (kind_i, kind_name) in KIND_NAMES.iter().enumerate() {
            let mut op_parts = Vec::new();
            for (op_i, op_name) in OP_NAMES.iter().enumerate() {
                let st = &STATS[db_i][kind_i][op_i];
                let count = st.count.load(Ordering::Relaxed);
                if count == 0 {
                    continue;
                }
                let bytes = st.bytes.load(Ordering::Relaxed);
                let wall_us = st.wall_ns.load(Ordering::Relaxed) / 1000;
                let max_us = st.max_ns.load(Ordering::Relaxed) / 1000;
                let cycles = st.cycles.load(Ordering::Relaxed);
                let cpu_est_us = if cpm > 0 {
                    cycles.saturating_mul(1000) / cpm
                } else {
                    0
                };
                op_parts.push(format!(
                    "\"{op_name}\":{{\"n\":{count},\"bytes\":{bytes},\"wall_us\":{wall_us},\"max_us\":{max_us},\"cycles\":{cycles},\"cpu_est_us\":{cpu_est_us}}}"
                ));
            }
            if !op_parts.is_empty() {
                kind_parts.push(format!("\"{kind_name}\":{{{}}}", op_parts.join(",")));
            }
        }
        if !kind_parts.is_empty() {
            db_parts.push(format!("\"{db_name}\":{{{}}}", kind_parts.join(",")));
        }
    }
    format!("{{{}}}", db_parts.join(","))
}

pub fn summary_for_db(file: DbFile) -> (u64, u64, u64, u64, u64) {
    let db_i = db_index(file);
    let us = |kind: usize, op: usize| STATS[db_i][kind][op].wall_ns.load(Ordering::Relaxed) / 1000;
    let copy_wal_us = us(KIND_WAL, OP_READ)
        + us(KIND_MAIN, OP_WRITE)
        + us(KIND_MAIN, OP_TRUNCATE)
        + us(KIND_MAIN, OP_READ)
        + us(KIND_WAL, OP_WRITE)
        + us(KIND_WAL, OP_TRUNCATE);
    let fsync_us = us(KIND_MAIN, OP_SYNC) + us(KIND_WAL, OP_SYNC) + us(KIND_JOURNAL, OP_SYNC);
    let delete_us = us(KIND_WAL, OP_DELETE)
        + us(KIND_SHM, OP_DELETE)
        + us(KIND_MAIN, OP_DELETE)
        + us(KIND_SHM, OP_SHM_UNMAP_DEL)
        + us(KIND_WAL, OP_CLOSE)
        + us(KIND_SHM, OP_CLOSE)
        + us(KIND_MAIN, OP_CLOSE);
    let mut total_vfs_us = 0u64;
    for kind in &STATS[db_i] {
        for op in kind {
            total_vfs_us += op.wall_ns.load(Ordering::Relaxed) / 1000;
        }
    }
    let other_vfs_us = total_vfs_us.saturating_sub(copy_wal_us + fsync_us + delete_us);
    (copy_wal_us, fsync_us, delete_us, other_vfs_us, total_vfs_us)
}

pub fn drop_span_json(file: DbFile, start: Instant) -> String {
    let Some(span) = worker_drop_span(file) else {
        return "null".into();
    };
    let cpm = CYCLES_PER_MS.load(Ordering::Relaxed);
    let wall_us = span.end.duration_since(span.begin).as_micros() as u64;
    let begin_us = span.begin.saturating_duration_since(start).as_micros() as u64;
    let end_us = span.end.saturating_duration_since(start).as_micros() as u64;
    let kernel_us = span.after.kernel_100ns.saturating_sub(span.before.kernel_100ns) / 10;
    let user_us = span.after.user_100ns.saturating_sub(span.before.user_100ns) / 10;
    let cycles = span.after.cycles.saturating_sub(span.before.cycles);
    let cpu_est_us = if cpm > 0 {
        cycles.saturating_mul(1000) / cpm
    } else {
        0
    };
    let r_ops = span.io_after.read_ops.saturating_sub(span.io_before.read_ops);
    let w_ops = span.io_after.write_ops.saturating_sub(span.io_before.write_ops);
    let o_ops = span.io_after.other_ops.saturating_sub(span.io_before.other_ops);
    let r_bytes = span.io_after.read_bytes.saturating_sub(span.io_before.read_bytes);
    let w_bytes = span.io_after.write_bytes.saturating_sub(span.io_before.write_bytes);
    let o_bytes = span.io_after.other_bytes.saturating_sub(span.io_before.other_bytes);
    let (copy_wal_us, fsync_us, delete_us, other_vfs_us, total_vfs_us) = summary_for_db(file);
    let non_vfs_us = wall_us.saturating_sub(total_vfs_us);
    format!(
        "{{\"begin_us\":{begin_us},\"end_us\":{end_us},\"wall_us\":{wall_us},\"kernel_us\":{kernel_us},\"user_us\":{user_us},\"cycles\":{cycles},\"cpu_est_us\":{cpu_est_us},\"copy_wal_us\":{copy_wal_us},\"fsync_us\":{fsync_us},\"delete_us\":{delete_us},\"other_vfs_us\":{other_vfs_us},\"non_vfs_us\":{non_vfs_us},\"io_r_ops\":{r_ops},\"io_w_ops\":{w_ops},\"io_o_ops\":{o_ops},\"io_r_bytes\":{r_bytes},\"io_w_bytes\":{w_bytes},\"io_o_bytes\":{o_bytes}}}"
    )
}

pub fn external_json() -> String {
    let ext = EXT_RESULT.lock().unwrap().unwrap_or_default();
    let cpm = CYCLES_PER_MS.load(Ordering::Relaxed);
    let cpu_est_us = if cpm > 0 {
        ext.ws_cycles.saturating_mul(1000) / cpm
    } else {
        0
    };
    format!(
        "{{\"samples\":{},\"max_gap_us\":{},\"ws_open_ok\":{},\"ws_kernel_us\":{},\"ws_user_us\":{},\"ws_cycles\":{},\"ws_cpu_est_us\":{},\"io_r_ops\":{},\"io_w_ops\":{},\"io_o_ops\":{},\"io_r_bytes\":{},\"io_w_bytes\":{},\"io_o_bytes\":{}}}",
        ext.samples,
        ext.max_gap_us,
        ext.ws_open_ok,
        ext.ws_kernel_100ns / 10,
        ext.ws_user_100ns / 10,
        ext.ws_cycles,
        cpu_est_us,
        ext.io_read_ops,
        ext.io_write_ops,
        ext.io_other_ops,
        ext.io_read_bytes,
        ext.io_write_bytes,
        ext.io_other_bytes,
    )
}

pub fn sqlite_version() -> String {
    let ptr = unsafe { ffi::sqlite3_libversion() };
    if ptr.is_null() {
        return "unknown".into();
    }
    unsafe { CStr::from_ptr(ptr) }
        .to_string_lossy()
        .into_owned()
}

pub fn cycles_per_ms() -> u64 {
    CYCLES_PER_MS.load(Ordering::Relaxed)
}

// === VFS wrapper ===

#[repr(C)]
struct WrapFile {
    base: ffi::sqlite3_file,
    orig_methods: *const ffi::sqlite3_io_methods,
    db: u8,
    kind: u8,
    _pad: [u8; 6],
}

unsafe fn inner_file(file: *mut ffi::sqlite3_file) -> *mut ffi::sqlite3_file {
    unsafe { (file as *mut u8).add(WRAP_HEADER_SIZE) as *mut ffi::sqlite3_file }
}

unsafe fn wrap_ref<'a>(file: *mut ffi::sqlite3_file) -> &'a WrapFile {
    unsafe { &*(file as *const WrapFile) }
}

fn classify_name(name: *const c_char) -> (u8, u8) {
    if name.is_null() {
        return (DB_OTHER as u8, KIND_OTHER as u8);
    }
    let s = unsafe { CStr::from_ptr(name) }.to_string_lossy();
    let lower = s.to_ascii_lowercase();
    let file_part = lower.rsplit(['/', '\\']).next().unwrap_or(&lower);
    let db = if file_part.starts_with("workspace.sqlite3") {
        DB_WORKSPACE
    } else if file_part.starts_with("journal.sqlite3") {
        DB_JOURNAL
    } else if file_part.starts_with("index.sqlite3") || file_part.contains("index-rebuild") {
        DB_INDEX
    } else {
        DB_OTHER
    };
    let kind = if file_part.ends_with("-wal") {
        KIND_WAL
    } else if file_part.ends_with("-shm") {
        KIND_SHM
    } else if file_part.ends_with("-journal") {
        KIND_JOURNAL
    } else if file_part.ends_with(".sqlite3") {
        KIND_MAIN
    } else {
        KIND_OTHER
    };
    (db as u8, kind as u8)
}

#[inline]
fn measure<T>(db: u8, kind: u8, op: usize, bytes: u64, f: impl FnOnce() -> T) -> T {
    if !RECORDING.load(Ordering::Relaxed) {
        return f();
    }
    let c0 = current_thread_snap().cycles;
    let t0 = Instant::now();
    let out = f();
    let dt = t0.elapsed().as_nanos() as u64;
    let c1 = current_thread_snap().cycles;
    let dc = c1.saturating_sub(c0);
    STATS[db as usize][kind as usize][op].record(dt, bytes, dc);
    out
}

const IO_METHODS_V1: ffi::sqlite3_io_methods = ffi::sqlite3_io_methods {
    iVersion: 1,
    xClose: Some(wrap_close),
    xRead: Some(wrap_read),
    xWrite: Some(wrap_write),
    xTruncate: Some(wrap_truncate),
    xSync: Some(wrap_sync),
    xFileSize: Some(wrap_file_size),
    xLock: Some(wrap_lock),
    xUnlock: Some(wrap_unlock),
    xCheckReservedLock: Some(wrap_check_reserved_lock),
    xFileControl: Some(wrap_file_control),
    xSectorSize: Some(wrap_sector_size),
    xDeviceCharacteristics: Some(wrap_device_characteristics),
    xShmMap: None,
    xShmLock: None,
    xShmBarrier: None,
    xShmUnmap: None,
    xFetch: None,
    xUnfetch: None,
};

const IO_METHODS_V2: ffi::sqlite3_io_methods = ffi::sqlite3_io_methods {
    iVersion: 2,
    xShmMap: Some(wrap_shm_map),
    xShmLock: Some(wrap_shm_lock),
    xShmBarrier: Some(wrap_shm_barrier),
    xShmUnmap: Some(wrap_shm_unmap),
    ..IO_METHODS_V1
};

const IO_METHODS_V3: ffi::sqlite3_io_methods = ffi::sqlite3_io_methods {
    iVersion: 3,
    xFetch: Some(wrap_fetch),
    xUnfetch: Some(wrap_unfetch),
    ..IO_METHODS_V2
};

unsafe extern "C" fn wrap_open(
    _vfs: *mut ffi::sqlite3_vfs,
    z_name: ffi::sqlite3_filename,
    p_file: *mut ffi::sqlite3_file,
    flags: c_int,
    p_out_flags: *mut c_int,
) -> c_int {
    let base = BASE_VFS.load(Ordering::Acquire);
    let inner = unsafe { inner_file(p_file) };
    let wrap = p_file as *mut WrapFile;
    unsafe {
        std::ptr::write(
            wrap,
            WrapFile {
                base: ffi::sqlite3_file {
                    pMethods: std::ptr::null(),
                },
                orig_methods: std::ptr::null(),
                db: DB_OTHER as u8,
                kind: KIND_OTHER as u8,
                _pad: [0; 6],
            },
        );
    }
    let Some(open_fn) = (unsafe { (*base).xOpen }) else {
        return ffi::SQLITE_ERROR;
    };
    let rc = unsafe { open_fn(base, z_name, inner, flags, p_out_flags) };
    let orig = unsafe { (*inner).pMethods };
    if !orig.is_null() {
        let (db, kind) = classify_name(z_name);
        let ver = unsafe { (*orig).iVersion };
        unsafe {
            (*wrap).orig_methods = orig;
            (*wrap).db = db;
            (*wrap).kind = kind;
            (*wrap).base.pMethods = if ver >= 3 {
                &IO_METHODS_V3
            } else if ver == 2 {
                &IO_METHODS_V2
            } else {
                &IO_METHODS_V1
            };
        }
    }
    rc
}

unsafe extern "C" fn wrap_delete(
    _vfs: *mut ffi::sqlite3_vfs,
    z_name: *const c_char,
    sync_dir: c_int,
) -> c_int {
    let base = BASE_VFS.load(Ordering::Acquire);
    let Some(f) = (unsafe { (*base).xDelete }) else {
        return ffi::SQLITE_ERROR;
    };
    let (db, kind) = classify_name(z_name);
    measure(db, kind, OP_DELETE, 0, || unsafe {
        f(base, z_name, sync_dir)
    })
}

unsafe extern "C" fn wrap_access(
    _vfs: *mut ffi::sqlite3_vfs,
    z_name: *const c_char,
    flags: c_int,
    p_res_out: *mut c_int,
) -> c_int {
    let base = BASE_VFS.load(Ordering::Acquire);
    let Some(f) = (unsafe { (*base).xAccess }) else {
        return ffi::SQLITE_ERROR;
    };
    unsafe { f(base, z_name, flags, p_res_out) }
}

unsafe extern "C" fn wrap_full_pathname(
    _vfs: *mut ffi::sqlite3_vfs,
    z_name: *const c_char,
    n_out: c_int,
    z_out: *mut c_char,
) -> c_int {
    let base = BASE_VFS.load(Ordering::Acquire);
    let Some(f) = (unsafe { (*base).xFullPathname }) else {
        return ffi::SQLITE_ERROR;
    };
    unsafe { f(base, z_name, n_out, z_out) }
}

unsafe extern "C" fn wrap_dl_open(_vfs: *mut ffi::sqlite3_vfs, z: *const c_char) -> *mut c_void {
    let base = BASE_VFS.load(Ordering::Acquire);
    match unsafe { (*base).xDlOpen } {
        Some(f) => unsafe { f(base, z) },
        None => std::ptr::null_mut(),
    }
}

unsafe extern "C" fn wrap_dl_error(_vfs: *mut ffi::sqlite3_vfs, n: c_int, z: *mut c_char) {
    let base = BASE_VFS.load(Ordering::Acquire);
    if let Some(f) = unsafe { (*base).xDlError } {
        unsafe { f(base, n, z) };
    }
}

unsafe extern "C" fn wrap_dl_sym(
    _vfs: *mut ffi::sqlite3_vfs,
    p: *mut c_void,
    z: *const c_char,
) -> Option<unsafe extern "C" fn(*mut ffi::sqlite3_vfs, *mut c_void, *const c_char)> {
    let base = BASE_VFS.load(Ordering::Acquire);
    match unsafe { (*base).xDlSym } {
        Some(f) => unsafe { f(base, p, z) },
        None => None,
    }
}

unsafe extern "C" fn wrap_dl_close(_vfs: *mut ffi::sqlite3_vfs, p: *mut c_void) {
    let base = BASE_VFS.load(Ordering::Acquire);
    if let Some(f) = unsafe { (*base).xDlClose } {
        unsafe { f(base, p) };
    }
}

unsafe extern "C" fn wrap_randomness(
    _vfs: *mut ffi::sqlite3_vfs,
    n: c_int,
    z: *mut c_char,
) -> c_int {
    let base = BASE_VFS.load(Ordering::Acquire);
    match unsafe { (*base).xRandomness } {
        Some(f) => unsafe { f(base, n, z) },
        None => 0,
    }
}

unsafe extern "C" fn wrap_sleep(_vfs: *mut ffi::sqlite3_vfs, us: c_int) -> c_int {
    let base = BASE_VFS.load(Ordering::Acquire);
    match unsafe { (*base).xSleep } {
        Some(f) => unsafe { f(base, us) },
        None => 0,
    }
}

unsafe extern "C" fn wrap_current_time(_vfs: *mut ffi::sqlite3_vfs, out: *mut f64) -> c_int {
    let base = BASE_VFS.load(Ordering::Acquire);
    match unsafe { (*base).xCurrentTime } {
        Some(f) => unsafe { f(base, out) },
        None => ffi::SQLITE_ERROR,
    }
}

unsafe extern "C" fn wrap_get_last_error(
    _vfs: *mut ffi::sqlite3_vfs,
    n: c_int,
    z: *mut c_char,
) -> c_int {
    let base = BASE_VFS.load(Ordering::Acquire);
    match unsafe { (*base).xGetLastError } {
        Some(f) => unsafe { f(base, n, z) },
        None => 0,
    }
}

unsafe extern "C" fn wrap_current_time_int64(_vfs: *mut ffi::sqlite3_vfs, out: *mut i64) -> c_int {
    let base = BASE_VFS.load(Ordering::Acquire);
    match unsafe { (*base).xCurrentTimeInt64 } {
        Some(f) => unsafe { f(base, out) },
        None => ffi::SQLITE_ERROR,
    }
}

unsafe extern "C" fn wrap_set_system_call(
    _vfs: *mut ffi::sqlite3_vfs,
    z: *const c_char,
    p: ffi::sqlite3_syscall_ptr,
) -> c_int {
    let base = BASE_VFS.load(Ordering::Acquire);
    match unsafe { (*base).xSetSystemCall } {
        Some(f) => unsafe { f(base, z, p) },
        None => ffi::SQLITE_NOTFOUND,
    }
}

unsafe extern "C" fn wrap_get_system_call(
    _vfs: *mut ffi::sqlite3_vfs,
    z: *const c_char,
) -> ffi::sqlite3_syscall_ptr {
    let base = BASE_VFS.load(Ordering::Acquire);
    match unsafe { (*base).xGetSystemCall } {
        Some(f) => unsafe { f(base, z) },
        None => None,
    }
}

unsafe extern "C" fn wrap_next_system_call(
    _vfs: *mut ffi::sqlite3_vfs,
    z: *const c_char,
) -> *const c_char {
    let base = BASE_VFS.load(Ordering::Acquire);
    match unsafe { (*base).xNextSystemCall } {
        Some(f) => unsafe { f(base, z) },
        None => std::ptr::null(),
    }
}

// === io_methods wrappers ===

unsafe extern "C" fn wrap_close(p_file: *mut ffi::sqlite3_file) -> c_int {
    let w = unsafe { wrap_ref(p_file) };
    let inner = unsafe { inner_file(p_file) };
    let Some(f) = (unsafe { (*w.orig_methods).xClose }) else {
        return ffi::SQLITE_OK;
    };
    measure(w.db, w.kind, OP_CLOSE, 0, || unsafe { f(inner) })
}

unsafe extern "C" fn wrap_read(
    p_file: *mut ffi::sqlite3_file,
    buf: *mut c_void,
    amt: c_int,
    ofst: i64,
) -> c_int {
    let w = unsafe { wrap_ref(p_file) };
    let inner = unsafe { inner_file(p_file) };
    let Some(f) = (unsafe { (*w.orig_methods).xRead }) else {
        return ffi::SQLITE_IOERR_READ;
    };
    measure(w.db, w.kind, OP_READ, amt.max(0) as u64, || unsafe {
        f(inner, buf, amt, ofst)
    })
}

unsafe extern "C" fn wrap_write(
    p_file: *mut ffi::sqlite3_file,
    buf: *const c_void,
    amt: c_int,
    ofst: i64,
) -> c_int {
    let w = unsafe { wrap_ref(p_file) };
    let inner = unsafe { inner_file(p_file) };
    let Some(f) = (unsafe { (*w.orig_methods).xWrite }) else {
        return ffi::SQLITE_IOERR_WRITE;
    };
    measure(w.db, w.kind, OP_WRITE, amt.max(0) as u64, || unsafe {
        f(inner, buf, amt, ofst)
    })
}

unsafe extern "C" fn wrap_truncate(p_file: *mut ffi::sqlite3_file, size: i64) -> c_int {
    let w = unsafe { wrap_ref(p_file) };
    let inner = unsafe { inner_file(p_file) };
    let Some(f) = (unsafe { (*w.orig_methods).xTruncate }) else {
        return ffi::SQLITE_IOERR_TRUNCATE;
    };
    measure(w.db, w.kind, OP_TRUNCATE, size.max(0) as u64, || unsafe {
        f(inner, size)
    })
}

unsafe extern "C" fn wrap_sync(p_file: *mut ffi::sqlite3_file, flags: c_int) -> c_int {
    let w = unsafe { wrap_ref(p_file) };
    let inner = unsafe { inner_file(p_file) };
    let Some(f) = (unsafe { (*w.orig_methods).xSync }) else {
        return ffi::SQLITE_IOERR_FSYNC;
    };
    measure(w.db, w.kind, OP_SYNC, 0, || unsafe { f(inner, flags) })
}

unsafe extern "C" fn wrap_file_size(p_file: *mut ffi::sqlite3_file, p_size: *mut i64) -> c_int {
    let w = unsafe { wrap_ref(p_file) };
    let inner = unsafe { inner_file(p_file) };
    let Some(f) = (unsafe { (*w.orig_methods).xFileSize }) else {
        return ffi::SQLITE_IOERR_FSTAT;
    };
    measure(w.db, w.kind, OP_FILE_SIZE, 0, || unsafe {
        f(inner, p_size)
    })
}

unsafe extern "C" fn wrap_lock(p_file: *mut ffi::sqlite3_file, level: c_int) -> c_int {
    let w = unsafe { wrap_ref(p_file) };
    let inner = unsafe { inner_file(p_file) };
    let Some(f) = (unsafe { (*w.orig_methods).xLock }) else {
        return ffi::SQLITE_IOERR_LOCK;
    };
    measure(w.db, w.kind, OP_LOCK, 0, || unsafe { f(inner, level) })
}

unsafe extern "C" fn wrap_unlock(p_file: *mut ffi::sqlite3_file, level: c_int) -> c_int {
    let w = unsafe { wrap_ref(p_file) };
    let inner = unsafe { inner_file(p_file) };
    let Some(f) = (unsafe { (*w.orig_methods).xUnlock }) else {
        return ffi::SQLITE_IOERR_UNLOCK;
    };
    measure(w.db, w.kind, OP_UNLOCK, 0, || unsafe { f(inner, level) })
}

unsafe extern "C" fn wrap_check_reserved_lock(
    p_file: *mut ffi::sqlite3_file,
    p_res: *mut c_int,
) -> c_int {
    let w = unsafe { wrap_ref(p_file) };
    let inner = unsafe { inner_file(p_file) };
    let Some(f) = (unsafe { (*w.orig_methods).xCheckReservedLock }) else {
        return ffi::SQLITE_IOERR_CHECKRESERVEDLOCK;
    };
    measure(w.db, w.kind, OP_CHECK_LOCK, 0, || unsafe {
        f(inner, p_res)
    })
}

unsafe extern "C" fn wrap_file_control(
    p_file: *mut ffi::sqlite3_file,
    op: c_int,
    p_arg: *mut c_void,
) -> c_int {
    let w = unsafe { wrap_ref(p_file) };
    let inner = unsafe { inner_file(p_file) };
    let Some(f) = (unsafe { (*w.orig_methods).xFileControl }) else {
        return ffi::SQLITE_NOTFOUND;
    };
    measure(w.db, w.kind, OP_FILE_CTRL, 0, || unsafe {
        f(inner, op, p_arg)
    })
}

unsafe extern "C" fn wrap_sector_size(p_file: *mut ffi::sqlite3_file) -> c_int {
    let w = unsafe { wrap_ref(p_file) };
    let inner = unsafe { inner_file(p_file) };
    match unsafe { (*w.orig_methods).xSectorSize } {
        Some(f) => unsafe { f(inner) },
        None => 4096,
    }
}

unsafe extern "C" fn wrap_device_characteristics(p_file: *mut ffi::sqlite3_file) -> c_int {
    let w = unsafe { wrap_ref(p_file) };
    let inner = unsafe { inner_file(p_file) };
    match unsafe { (*w.orig_methods).xDeviceCharacteristics } {
        Some(f) => unsafe { f(inner) },
        None => 0,
    }
}

unsafe extern "C" fn wrap_shm_map(
    p_file: *mut ffi::sqlite3_file,
    i_pg: c_int,
    pgsz: c_int,
    extend: c_int,
    pp: *mut *mut c_void,
) -> c_int {
    let w = unsafe { wrap_ref(p_file) };
    let inner = unsafe { inner_file(p_file) };
    let Some(f) = (unsafe { (*w.orig_methods).xShmMap }) else {
        return ffi::SQLITE_IOERR_SHMMAP;
    };
    measure(w.db, KIND_SHM as u8, OP_SHM_MAP, 0, || unsafe {
        f(inner, i_pg, pgsz, extend, pp)
    })
}

unsafe extern "C" fn wrap_shm_lock(
    p_file: *mut ffi::sqlite3_file,
    offset: c_int,
    n: c_int,
    flags: c_int,
) -> c_int {
    let w = unsafe { wrap_ref(p_file) };
    let inner = unsafe { inner_file(p_file) };
    let Some(f) = (unsafe { (*w.orig_methods).xShmLock }) else {
        return ffi::SQLITE_IOERR_SHMLOCK;
    };
    measure(w.db, KIND_SHM as u8, OP_SHM_LOCK, 0, || unsafe {
        f(inner, offset, n, flags)
    })
}

unsafe extern "C" fn wrap_shm_barrier(p_file: *mut ffi::sqlite3_file) {
    let w = unsafe { wrap_ref(p_file) };
    let inner = unsafe { inner_file(p_file) };
    if let Some(f) = unsafe { (*w.orig_methods).xShmBarrier } {
        measure(w.db, KIND_SHM as u8, OP_SHM_BARRIER, 0, || unsafe {
            f(inner)
        });
    }
}

unsafe extern "C" fn wrap_shm_unmap(p_file: *mut ffi::sqlite3_file, delete_flag: c_int) -> c_int {
    let w = unsafe { wrap_ref(p_file) };
    let inner = unsafe { inner_file(p_file) };
    let Some(f) = (unsafe { (*w.orig_methods).xShmUnmap }) else {
        return ffi::SQLITE_IOERR_SHMOPEN;
    };
    let op = if delete_flag != 0 {
        OP_SHM_UNMAP_DEL
    } else {
        OP_SHM_UNMAP_KEEP
    };
    measure(w.db, KIND_SHM as u8, op, 0, || unsafe {
        f(inner, delete_flag)
    })
}

unsafe extern "C" fn wrap_fetch(
    p_file: *mut ffi::sqlite3_file,
    ofst: i64,
    amt: c_int,
    pp: *mut *mut c_void,
) -> c_int {
    let w = unsafe { wrap_ref(p_file) };
    let inner = unsafe { inner_file(p_file) };
    let Some(f) = (unsafe { (*w.orig_methods).xFetch }) else {
        return ffi::SQLITE_IOERR_READ;
    };
    measure(w.db, w.kind, OP_FETCH, amt.max(0) as u64, || unsafe {
        f(inner, ofst, amt, pp)
    })
}

unsafe extern "C" fn wrap_unfetch(
    p_file: *mut ffi::sqlite3_file,
    ofst: i64,
    p: *mut c_void,
) -> c_int {
    let w = unsafe { wrap_ref(p_file) };
    let inner = unsafe { inner_file(p_file) };
    let Some(f) = (unsafe { (*w.orig_methods).xUnfetch }) else {
        return ffi::SQLITE_IOERR_READ;
    };
    measure(w.db, w.kind, OP_UNFETCH, 0, || unsafe {
        f(inner, ofst, p)
    })
}

// === Platform CPU/IO helpers ===

#[cfg(windows)]
mod platform {
    use super::*;

    const THREAD_QUERY_LIMITED_INFORMATION: u32 = 0x0800;

    #[repr(C)]
    #[derive(Clone, Copy, Default)]
    struct FileTime {
        low: u32,
        high: u32,
    }

    impl FileTime {
        fn to_u64(self) -> u64 {
            ((self.high as u64) << 32) | (self.low as u64)
        }
    }

    #[repr(C)]
    #[derive(Clone, Copy, Default)]
    struct IoCounters {
        read_operation_count: u64,
        write_operation_count: u64,
        other_operation_count: u64,
        read_transfer_count: u64,
        write_transfer_count: u64,
        other_transfer_count: u64,
    }

    #[link(name = "kernel32")]
    unsafe extern "system" {
        fn GetCurrentThread() -> *mut c_void;
        fn GetCurrentThreadId() -> u32;
        fn GetCurrentProcess() -> *mut c_void;
        fn OpenThread(desired_access: u32, inherit_handle: i32, thread_id: u32) -> *mut c_void;
        fn CloseHandle(object: *mut c_void) -> i32;
        fn GetThreadTimes(
            thread: *mut c_void,
            creation: *mut FileTime,
            exit: *mut FileTime,
            kernel: *mut FileTime,
            user: *mut FileTime,
        ) -> i32;
        fn QueryThreadCycleTime(thread: *mut c_void, cycle_time: *mut u64) -> i32;
        fn GetProcessIoCounters(process: *mut c_void, counters: *mut IoCounters) -> i32;
    }

    pub fn current_thread_id() -> u64 {
        unsafe { GetCurrentThreadId() as u64 }
    }

    fn snap_handle(handle: *mut c_void) -> ThreadSnap {
        let mut c = FileTime::default();
        let mut e = FileTime::default();
        let mut k = FileTime::default();
        let mut u = FileTime::default();
        let mut cycles = 0u64;
        unsafe {
            let _ = GetThreadTimes(handle, &mut c, &mut e, &mut k, &mut u);
            let _ = QueryThreadCycleTime(handle, &mut cycles);
        }
        ThreadSnap {
            kernel_100ns: k.to_u64(),
            user_100ns: u.to_u64(),
            cycles,
        }
    }

    pub fn current_thread_snap() -> ThreadSnap {
        snap_handle(unsafe { GetCurrentThread() })
    }

    pub fn current_io_snap() -> IoSnap {
        let mut c = IoCounters::default();
        unsafe {
            let _ = GetProcessIoCounters(GetCurrentProcess(), &mut c);
        }
        IoSnap {
            read_ops: c.read_operation_count,
            write_ops: c.write_operation_count,
            other_ops: c.other_operation_count,
            read_bytes: c.read_transfer_count,
            write_bytes: c.write_transfer_count,
            other_bytes: c.other_transfer_count,
        }
    }

    pub fn monitor_external(ws_tid: u64, ready_tx: std::sync::mpsc::SyncSender<()>) -> ExternalSample {
        let ws_handle = if ws_tid != 0 {
            unsafe { OpenThread(THREAD_QUERY_LIMITED_INFORMATION, 0, ws_tid as u32) }
        } else {
            std::ptr::null_mut()
        };
        let io0 = current_io_snap();
        let t0 = if !ws_handle.is_null() {
            snap_handle(ws_handle)
        } else {
            ThreadSnap {
                kernel_100ns: 0,
                user_100ns: 0,
                cycles: 0,
            }
        };
        let _ = ready_tx.send(());
        let mut last = Instant::now();
        let mut max_gap_us = 0u64;
        let mut samples = 0u64;
        while !EXT_MONITOR_STOP.load(Ordering::Acquire) {
            thread::sleep(Duration::from_millis(1));
            let now = Instant::now();
            let gap = now.duration_since(last).as_micros() as u64;
            max_gap_us = max_gap_us.max(gap);
            last = now;
            samples += 1;
        }
        let t1 = if !ws_handle.is_null() {
            snap_handle(ws_handle)
        } else {
            t0
        };
        let io1 = current_io_snap();
        if !ws_handle.is_null() {
            unsafe {
                let _ = CloseHandle(ws_handle);
            }
        }
        ExternalSample {
            samples,
            max_gap_us,
            ws_open_ok: !ws_handle.is_null(),
            ws_kernel_100ns: t1.kernel_100ns.saturating_sub(t0.kernel_100ns),
            ws_user_100ns: t1.user_100ns.saturating_sub(t0.user_100ns),
            ws_cycles: t1.cycles.saturating_sub(t0.cycles),
            io_read_ops: io1.read_ops.saturating_sub(io0.read_ops),
            io_write_ops: io1.write_ops.saturating_sub(io0.write_ops),
            io_other_ops: io1.other_ops.saturating_sub(io0.other_ops),
            io_read_bytes: io1.read_bytes.saturating_sub(io0.read_bytes),
            io_write_bytes: io1.write_bytes.saturating_sub(io0.write_bytes),
            io_other_bytes: io1.other_bytes.saturating_sub(io0.other_bytes),
        }
    }
}

#[cfg(not(windows))]
mod platform {
    use super::*;

    pub fn current_thread_id() -> u64 {
        0
    }

    pub fn current_thread_snap() -> ThreadSnap {
        ThreadSnap {
            kernel_100ns: 0,
            user_100ns: 0,
            cycles: 0,
        }
    }

    pub fn current_io_snap() -> IoSnap {
        IoSnap {
            read_ops: 0,
            write_ops: 0,
            other_ops: 0,
            read_bytes: 0,
            write_bytes: 0,
            other_bytes: 0,
        }
    }

    pub fn monitor_external(_ws_tid: u64, ready_tx: std::sync::mpsc::SyncSender<()>) -> ExternalSample {
        let _ = ready_tx.send(());
        let mut last = Instant::now();
        let mut max_gap_us = 0u64;
        let mut samples = 0u64;
        while !EXT_MONITOR_STOP.load(Ordering::Acquire) {
            thread::sleep(Duration::from_millis(1));
            let now = Instant::now();
            max_gap_us = max_gap_us.max(now.duration_since(last).as_micros() as u64);
            last = now;
            samples += 1;
        }
        ExternalSample {
            samples,
            max_gap_us,
            ..ExternalSample::default()
        }
    }
}

use platform::{current_io_snap, current_thread_id, current_thread_snap, monitor_external};
