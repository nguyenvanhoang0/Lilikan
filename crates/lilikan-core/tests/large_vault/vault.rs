//! Dựng kho giả bằng ca dùng của lõi, đóng mở lại và đối chiếu nội dung.

use std::{
    fs,
    num::NonZeroU32,
    path::{Path, PathBuf},
    sync::Arc,
    thread,
    time::{Duration, Instant},
};

use lilikan_core::{
    common::id::{ContextId, DocId, OpId, StoryId, VolumeId},
    foundation::{
        n1_vault::{
            jobs::JobPhase,
            opening::{VaultOpenReq, vault_open},
            storage::Vault,
        },
        n2_library::{
            ChapterListScope, LibChapterCreateReq, LibChapterListReq, LibStoryCreateReq,
            LibStoryGetReq, LibVolumeCreateReq, lib_chapter_create, lib_chapter_list,
            lib_story_create, lib_story_get, lib_volume_create,
        },
        n3_editor::{DocTarget, EdDocOpenReq, EdDocSaveReq, Editor, SaveKind},
        n5_search::{
            SearchDocKind, SearchIndex, SearchProjectors, SearchQueryReq, SearchQueryRes,
            SearchScope, run_search_index, search_query, search_status, start_search_rebuild,
        },
    },
    modules::m01_idea::IdeaSearchProjector,
};
use serde_json::Value;
use sha2::{Digest, Sha256};
use uuid::Uuid;

use super::{
    corpus::{Manuscript, Pattern, Size, Tally, count},
    setting,
    words::Vocabulary,
};

pub const NOW: i64 = 1_798_416_000_000;
const PANE: &str = "large-vault";
/// Số kết quả app xin trong một lượt tìm (`app/src/lib/features/search/results.ts`).
const APP_LIMIT: NonZeroU32 = NonZeroU32::new(100).unwrap();
/// Quá hạn này thì coi như việc nền bị treo.
const STUCK: Duration = Duration::from_secs(3_600);

/// Thư mục tạm có tên riêng, tự xóa kể cả khi ca đỏ giữa chừng.
struct Folder(PathBuf);

impl Folder {
    fn new() -> Self {
        let folder = std::env::temp_dir().join(format!("lilikan-large-{}", Uuid::new_v4()));
        fs::create_dir(&folder).unwrap();
        Self(folder)
    }
}

impl Drop for Folder {
    fn drop(&mut self) {
        if let Err(error) = fs::remove_dir_all(&self.0) {
            eprintln!("could not remove {}: {error}", self.0.display());
        }
    }
}

/// Báo số byte cần nếu ổ không đủ chỗ. Chỉ đọc, chạy trước khi tạo thư mục.
pub fn require_space(folder: &Path, needed: u64) -> Result<(), String> {
    let free = fs2::available_space(folder).map_err(|error| error.to_string())?;
    if free < needed {
        return Err(format!(
            "{} has {} MB free, this vault needs {} MB; set TMPDIR (TEMP on Windows) to another drive",
            folder.display(),
            free / 1_000_000,
            needed / 1_000_000
        ));
    }
    Ok(())
}

/// Đo ở cỡ vừa và lớn: kho, bản dựng lại của chỉ mục, WAL và một gói sao lưu cùng lúc
/// không quá 100 byte mỗi từ.
pub fn needed_space(size: &Size) -> u64 {
    size.words as u64 * 100
}

/// Một Truyện đã dựng, kèm số đếm độc lập cho từng truy vấn mẫu.
pub struct StoryPlan {
    pub story_id: StoryId,
    pub context_id: ContextId,
    pub docs: Vec<DocId>,
    pub expected: Vec<Tally>,
}

impl StoryPlan {
    pub fn target(&self, chapter: usize) -> DocTarget {
        DocTarget {
            context_id: self.context_id,
            doc_id: self.docs[chapter],
        }
    }
}

/// Số bản, số từ và tổng kiểm của một dãy bản văn theo thứ tự kể.
#[derive(Debug, PartialEq, Eq)]
pub struct Audit {
    pub docs: usize,
    pub words: usize,
    pub sha256: String,
}

impl Audit {
    pub fn of(contents: impl Iterator<Item = Value>) -> Self {
        let (mut docs, mut words) = (0, 0);
        let mut hash = Sha256::new();
        for content in contents {
            for paragraph in content["content"].as_array().unwrap() {
                let text = paragraph["content"][0]["text"].as_str().unwrap();
                words += text.split_whitespace().count();
            }
            let bytes = serde_json::to_vec(&content).unwrap();
            hash.update((bytes.len() as u64).to_le_bytes());
            hash.update(bytes);
            docs += 1;
        }
        let sha256 = hash.finalize();
        let sha256 = sha256.iter().map(|byte| format!("{byte:02x}")).collect();
        Self {
            docs,
            words,
            sha256,
        }
    }
}

pub struct LargeVault {
    // Trường nối SQLite đứng trước thư mục: Windows không xóa được tệp còn mở.
    session: Option<Session>,
    pub stories: Vec<StoryPlan>,
    folder: Folder,
}

/// Mọi đối tượng giữ kho đang mở. Bỏ thiếu một cái thì lượt mở sau nhận lại kho cũ.
struct Session {
    vault: Vault,
    search: SearchIndex,
    editor: Editor,
}

impl Session {
    fn new(vault: Vault) -> Self {
        let mut sources = SearchProjectors::default();
        sources.register(IdeaSearchProjector).unwrap();
        Self {
            search: SearchIndex::bind(&vault, sources).unwrap(),
            editor: Editor::new(vault.clone()),
            vault,
        }
    }
}

impl LargeVault {
    /// Mỗi Chương một lượt tạo và một lượt lưu qua lệnh thật, chưa dựng chỉ mục.
    pub fn build(size: &Size, queries: &[&str]) -> Self {
        if let Err(message) = require_space(&std::env::temp_dir(), needed_space(size)) {
            panic!("{message}");
        }
        let folder = Folder::new();
        fs::create_dir(folder.0.join("files")).unwrap();
        let vault = open(&folder.0, true);
        let mut large = Self {
            session: Some(Session::new(vault)),
            stories: Vec::new(),
            folder,
        };
        let vocabulary = Vocabulary::new();
        let patterns: Vec<_> = queries.iter().map(|query| Pattern::new(query)).collect();
        let mut doc = 0;
        for chapters in size.chapters_per_story() {
            let mut story = large.create_story(queries.len());
            for _ in 0..chapters {
                let manuscript = Manuscript::write(size, &vocabulary, doc);
                count(&manuscript, &patterns, &mut story.expected);
                story.docs.push(large.create_chapter(story.story_id, None));
                let target = story.target(story.docs.len() - 1);
                large.edit(target, |_| manuscript.content());
                doc += 1;
                if doc.is_multiple_of(2_000) {
                    eprintln!("built {doc}/{} chapters", size.docs);
                }
            }
            large.stories.push(story);
        }
        large
    }

    fn create_story(&self, queries: usize) -> StoryPlan {
        let story = lib_story_create(self.vault(), LibStoryCreateReq { op_id: OpId::new() }, NOW);
        let story_id = story.unwrap().story_id;
        let page = lib_story_get(self.vault(), LibStoryGetReq { story_id }).unwrap();
        StoryPlan {
            story_id,
            context_id: page.context_id,
            docs: Vec::new(),
            expected: vec![Tally::default(); queries],
        }
    }

    pub fn create_volume(&self, story_id: StoryId) -> VolumeId {
        let request = LibVolumeCreateReq {
            op_id: OpId::new(),
            story_id,
        };
        lib_volume_create(self.vault(), request, NOW)
            .unwrap()
            .volume_id
    }

    pub fn create_chapter(&self, story_id: StoryId, volume_id: Option<VolumeId>) -> DocId {
        let request = LibChapterCreateReq {
            op_id: OpId::new(),
            story_id,
            context_id: None,
            volume_id,
        };
        let created = lib_chapter_create(self.vault(), request, NOW).unwrap();
        assert!(!created.reused, "chapter creation reused an empty chapter");
        created.doc_id
    }

    pub fn vault(&self) -> &Vault {
        &self.session().vault
    }

    pub fn search(&self) -> &SearchIndex {
        &self.session().search
    }

    pub fn editor(&self) -> &Editor {
        &self.session().editor
    }

    fn session(&self) -> &Session {
        self.session.as_ref().expect("vault is closed")
    }

    pub fn folder(&self) -> &Path {
        &self.folder.0
    }

    pub fn read(&self, target: DocTarget, is_main_pane: bool) -> (Uuid, Value) {
        let opened = self
            .editor()
            .ed_doc_open(EdDocOpenReq {
                target,
                pane_id: PANE.into(),
                is_main_pane,
                workspace_key: None,
                continue_writing: false,
            })
            .unwrap();
        (opened.revision_id, opened.content)
    }

    /// Mở, đổi rồi lưu một bản văn. Chỉ trả thời gian của lệnh lưu.
    pub fn edit(&self, target: DocTarget, change: impl FnOnce(Value) -> Value) -> Duration {
        let (expected_rev, content) = self.read(target, false);
        let edit_token = self.editor().acquire_edit_rights(target, PANE).unwrap();
        let request = EdDocSaveReq {
            op_id: OpId::new(),
            target,
            pane_id: PANE.into(),
            edit_token,
            expected_rev,
            save_kind: SaveKind::Auto,
            content: change(content),
        };
        let started = Instant::now();
        let saved = self.editor().ed_doc_save(request).unwrap();
        let elapsed = started.elapsed();
        assert_ne!(saved.revision_id, expected_rev, "save changed nothing");
        self.editor().release_edit_rights(edit_token).unwrap();
        elapsed
    }

    /// Dựng lại chỉ mục bằng đường thật của N5 và chờ xong hẳn.
    pub fn rebuild_index(&self) -> Duration {
        let started = Instant::now();
        let job = start_search_rebuild(self.search(), index_batch(), NOW).unwrap();
        loop {
            match self.vault().job_status(job).unwrap().phase {
                JobPhase::Done => break,
                JobPhase::Queued | JobPhase::Running => {}
                phase => panic!("index rebuild ended as {phase:?}"),
            }
            assert!(started.elapsed() < STUCK, "index rebuild is stuck");
            thread::sleep(Duration::from_millis(2));
        }
        self.wait_until_idle();
        started.elapsed()
    }

    /// Chạy chỉ mục cho tới khi hết việc, thay cho luồng nền của app.
    pub fn catch_up(&self) {
        run_search_index(self.search(), index_batch(), NOW, &Arc::default()).unwrap();
    }

    pub fn is_updating(&self) -> bool {
        search_status(self.vault()).unwrap().updating
    }

    fn wait_until_idle(&self) {
        let started = Instant::now();
        while self.is_updating() {
            assert!(started.elapsed() < STUCK, "search index is stuck");
            thread::sleep(Duration::from_millis(2));
        }
    }

    /// Đóng hẳn kho rồi mở lại. Trả thời gian của riêng lệnh mở; phép kiểm đủ tệp chỉ mục chạy sau
    /// khi đo, như luồng nền của app.
    pub fn reopen(&mut self) -> Duration {
        self.wait_until_idle();
        drop(self.session.take());
        let waiting = Instant::now();
        loop {
            let started = Instant::now();
            let vault = open(&self.folder.0, false);
            let elapsed = started.elapsed();
            // Sổ chiếu của N5 sống theo lượt mở. Còn sổ nghĩa là luồng dựng lại chưa thả kho,
            // nên lệnh mở vừa rồi trả lại đối tượng cũ và số đo gần bằng 0.
            if SearchIndex::for_vault(&vault).is_err() {
                self.session = Some(Session::new(vault));
                self.catch_up();
                return elapsed;
            }
            drop(vault);
            assert!(waiting.elapsed() < STUCK, "previous vault never closed");
            thread::sleep(Duration::from_millis(2));
        }
    }

    /// Tìm như app gửi, trên một Truyện.
    pub fn query(&self, query: &str, story: &StoryPlan) -> (Duration, SearchQueryRes) {
        let (elapsed, result) =
            self.timed_query(query, SearchScope::Context(story.context_id), None);
        let shown = result.counts.segments.min(u64::from(APP_LIMIT.get()));
        assert_eq!(result.hits.len() as u64, shown, "hits for {query:?}");
        (elapsed, result)
    }

    pub fn timed_query(
        &self,
        query: &str,
        scope: SearchScope,
        doc_kinds: Option<Vec<SearchDocKind>>,
    ) -> (Duration, SearchQueryRes) {
        let request = SearchQueryReq {
            query,
            scope,
            limit: APP_LIMIT,
            doc_kinds,
            sources: None,
        };
        let started = Instant::now();
        let result = search_query(self.vault(), request).unwrap();
        (started.elapsed(), result)
    }

    /// Đọc lại từng Chương theo thứ tự kể; đếm từ và tính tổng kiểm từ dữ liệu trong kho.
    pub fn audit(&self) -> Audit {
        Audit::of(self.stories.iter().flat_map(|story| {
            self.chapters(story).into_iter().map(|chapter| {
                let target = DocTarget {
                    context_id: story.context_id,
                    doc_id: chapter.expect("chapter without a doc"),
                };
                self.read(target, false).1
            })
        }))
    }

    pub fn chapters(&self, story: &StoryPlan) -> Vec<Option<DocId>> {
        let request = LibChapterListReq {
            story_id: story.story_id,
            context_id: None,
            scope: ChapterListScope::Story,
            volume_id: None,
        };
        let list = lib_chapter_list(self.vault(), request).unwrap();
        list.chapters.into_iter().map(|row| row.doc_id).collect()
    }
}

fn index_batch() -> NonZeroU32 {
    let batch = u32::try_from(setting("tim", "lo_cap_nhat_chi_muc")).unwrap();
    NonZeroU32::new(batch).unwrap()
}

fn open(folder: &Path, first: bool) -> Vault {
    let text = |path: PathBuf| path.to_str().expect("temp folder is not UTF-8").to_owned();
    let request = VaultOpenReq {
        op_id: OpId::new(),
        workspace_directory: text(folder.join("workspace")),
        vault_folder: first.then(|| text(folder.join("files"))),
    };
    vault_open(request).unwrap().0
}

/// Tổng byte của các tệp trong một thư mục.
pub fn folder_bytes(folder: &Path) -> u64 {
    fs::read_dir(folder)
        .unwrap()
        .map(|entry| {
            let entry = entry.unwrap();
            let data = entry.metadata().unwrap();
            if data.is_dir() {
                folder_bytes(&entry.path())
            } else {
                data.len()
            }
        })
        .sum()
}
