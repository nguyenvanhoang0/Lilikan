//! Khuôn chỉ dùng trong bộ thử. Mỗi tiến trình giữ một ảnh bất biến trong bộ nhớ.
use super::*;
use std::{
    cell::Cell,
    sync::atomic::{AtomicUsize, Ordering},
};
use uuid::Uuid;

pub(super) const FILES: [DbFile; 3] = [DbFile::Workspace, DbFile::Journal, DbFile::Index];

struct Directory(PathBuf);

impl Directory {
    fn new() -> Self {
        let path = std::env::temp_dir().join(format!("lilikan-{}", Uuid::new_v4()));
        fs::create_dir(&path).unwrap();
        Self(path)
    }
}

impl Drop for Directory {
    fn drop(&mut self) {
        fs::remove_dir_all(&self.0).unwrap();
    }
}

#[derive(Default)]
struct Cache {
    image: OnceLock<[Vec<u8>; 3]>,
    builds: AtomicUsize,
    copies: AtomicUsize,
}

thread_local! {
    static FIXTURE: Cell<Option<Arc<Cache>>> = const { Cell::new(None) };
}

fn key(inputs: &[(&Path, &str)]) -> String {
    use sha2::{Digest, Sha256};
    let mut hash = Sha256::new();
    for (path, sql) in inputs {
        for bytes in [path.as_os_str().as_encoded_bytes(), sql.as_bytes()] {
            hash.update(bytes.len().to_le_bytes());
            hash.update(bytes);
        }
    }
    format!("{:x}", hash.finalize())
}

// Không giữ kết nối sống khi lấy byte. SQLite đóng kết nối cuối sẽ đưa WAL về tệp chính.
fn build(root: &Path) -> [Vec<u8>; 3] {
    let dir = root.join(key(&migration::template_inputs()));
    fs::create_dir(&dir).unwrap();
    let vault = Vault::open(&dir).unwrap();
    drop(vault);
    FILES.map(|file| fs::read(dir.join(file.name())).unwrap())
}

impl Cache {
    fn seed(&self, directory: &Path) -> Result<(), AppError> {
        let image = self.image.get_or_init(|| {
            let _real = RealOpen::enter();
            let root = Directory::new();
            let data = build(&root.0);
            self.builds.fetch_add(1, Ordering::SeqCst);
            data
        });
        use std::io::Write as _;
        for (file, data) in FILES.into_iter().zip(image) {
            File::create_new(directory.join(file.name()))?.write_all(data)?;
        }
        self.copies.fetch_add(1, Ordering::SeqCst);
        Ok(())
    }
}

thread_local! {
    static REAL: Cell<usize> = const { Cell::new(0) };
}

// Lồng nhiều thư mục thử trên cùng luồng vẫn giữ đường thật đến khi đóng hết.
pub(super) struct RealOpen(std::marker::PhantomData<std::rc::Rc<()>>);
impl RealOpen {
    pub(super) fn enter() -> Self {
        REAL.set(REAL.get() + 1);
        Self(std::marker::PhantomData)
    }
}
impl Drop for RealOpen {
    fn drop(&mut self) {
        REAL.set(REAL.get() - 1);
    }
}

static CACHE: OnceLock<Cache> = OnceLock::new();

/// Chép khuôn vào thư mục trống trước khi mở, cho ca của phần lưu trữ chỉ cần kho có đủ bảng.
pub(super) fn copy_into(directory: &Path) {
    CACHE.get_or_init(Cache::default).seed(directory).unwrap();
}

pub(super) fn seed(directory: &Path) -> Result<(), AppError> {
    if REAL.get() != 0 || migration::limited() {
        return Ok(());
    }
    if let Some(cache) = FIXTURE.take() {
        FIXTURE.set(Some(cache.clone()));
        return cache.seed(directory);
    }
    // Ca của phần lưu trữ kiểm chính lượt mở, sổ và migration nên luôn dựng thật.
    if std::thread::current()
        .name()
        .is_some_and(|n| n.starts_with("foundation::n1_vault::storage::"))
    {
        return Ok(());
    }
    CACHE.get_or_init(Cache::default).seed(directory)
}

mod tests;
