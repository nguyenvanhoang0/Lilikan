use std::{
    num::NonZeroU32,
    sync::{Arc, Mutex, atomic::AtomicBool, mpsc},
    time::{Duration, Instant},
};

use super::*;
use crate::{
    common::{
        file_ops::TempDir,
        id::{DocId, LibraryId, OpId, StoryId},
    },
    foundation::{
        n1_vault::{
            archive::ArchiveOperation,
            core_events::CoreEvent,
            jobs::JobPhase,
            opening::{VaultOpenReq, vault_open},
            storage::{DbFile, Vault},
        },
        n2_library::{LibStoryCreateReq, lib_story_create},
        n3_editor::{DocTarget, body},
        n4_versions::{ParagraphPair, VerCompareReq, VerCompareRes, ver_compare},
        n5_search::{
            SearchIndex, SearchProjection, SearchProjector, SearchProjectors, SearchQueryReq,
            SearchScope, SearchTarget, run_search_index, search_query, search_status,
            start_search_rebuild,
        },
        n6_framework::configuration::{
            CfgModuleSetReq, ModuleChange, ModuleLevel, ScopeTarget, cfg_module_set,
        },
    },
};

const BODY: &str = "Ông Bảy giấu chìa khóa dưới chậu mai.\nDòng hai.";
const NOW: UtcMs = 100;
const LIMIT: NonZeroU32 = NonZeroU32::new(50).unwrap();
const REBUILD_TIMEOUT: Duration = Duration::from_secs(10);

fn open(dir: &TempDir) -> Vault {
    vault_open(VaultOpenReq {
        op_id: OpId::new(),
        workspace_directory: dir.0.join("workspace").to_string_lossy().into_owned(),
        vault_folder: Some(dir.0.join("package").to_string_lossy().into_owned()),
    })
    .unwrap()
    .0
}

fn fixture() -> (TempDir, Vault, Uuid, StoryId) {
    let dir = TempDir::new();
    std::fs::create_dir(dir.0.join("package")).unwrap();
    let vault = open(&dir);
    let story = lib_story_create(&vault, LibStoryCreateReq { op_id: OpId::new() }, NOW)
        .unwrap()
        .story_id;
    let library = vault
        .read(DbFile::Workspace, |db| {
            db.query_row(
                "SELECT scope_id FROM scopes WHERE scope_kind = 'library'",
                [],
                |row| row.get(0).map(Uuid::from_bytes),
            )
            .map_err(Into::into)
        })
        .unwrap();
    for target in [
        ScopeTarget::Library(LibraryId(library)),
        ScopeTarget::Story(story),
    ] {
        set_quick(&vault, target, true);
    }
    (dir, vault, library, story)
}

fn set_quick(vault: &Vault, target: ScopeTarget, enabled: bool) {
    cfg_module_set(
        vault,
        CfgModuleSetReq {
            op_id: OpId::new(),
            target,
            change: ModuleChange::Feature {
                feature_key: "idea.quick".into(),
                enabled: enabled.into(),
            },
        },
        NOW,
    )
    .unwrap();
}

fn create(vault: &Vault, scope_id: Uuid, title: Option<&str>, body: &str) -> Uuid {
    create_idea(
        vault,
        CreateIdea {
            op_id: OpId::new(),
            scope_id,
            title,
            body,
        },
        NOW,
    )
    .unwrap()
}

fn page(scope_id: Uuid) -> ListIdeas {
    ListIdeas {
        scope_id,
        tag_id: None,
        archived: false,
        cursor: None,
        limit: LIMIT,
    }
}

fn bind(vault: &Vault) -> SearchIndex {
    let mut projectors = SearchProjectors::default();
    projectors.register(IdeaSearchProjector).unwrap();
    SearchIndex::bind(vault, projectors).unwrap()
}

fn catch_up(index: &SearchIndex) {
    run_search_index(index, LIMIT, NOW, &Arc::default()).unwrap();
}

// Nghiệm thu P-M16: ghi nội dung, hiện dòng đầu và giữ tiêu đề rỗng trong bảng.
#[test]
fn creates_body_and_uses_first_line_without_storing_it_as_title() {
    let (_dir, vault, library, _) = fixture();
    let id = create(&vault, library, None, BODY);
    let record = read_idea(&vault, id).unwrap();
    assert_eq!(record.body, BODY);
    assert_eq!(
        list_ideas(&vault, page(library)).unwrap()[0].display_title,
        "Ông Bảy giấu chìa khóa dưới chậu mai."
    );
    vault.read(DbFile::Workspace, |db| {
        let stored: (String, String, String) = db.query_row(
            "SELECT i.title, d.doc_kind, i.status_code FROM ideas i JOIN docs d ON d.doc_id = i.body_doc_id WHERE i.idea_id = ?1",
            [id.as_bytes()], |row| Ok((row.get(0)?, row.get(1)?, row.get(2)?)),
        )?;
        assert_eq!(stored, (String::new(), "body".into(), "unused".into()));
        Ok(())
    }).unwrap();
}

// Nghiệm thu P-M16: đóng mọi handle rồi mở lại ý, tag và liên kết.
#[test]
fn idea_and_tag_survive_reopen() {
    let (dir, vault, library, _) = fixture();
    let id = create(&vault, library, None, BODY);
    let tag = create_tag(&vault, OpId::new(), library, "Manh mối").unwrap();
    link_tag(&vault, OpId::new(), id, tag.id, true, NOW).unwrap();
    drop(vault);
    let vault = open(&dir);
    let record = read_idea(&vault, id).unwrap();
    assert_eq!(record.body, BODY);
    assert_eq!(record.tags, vec![tag]);
}

// Nghiệm thu P-M16: tên khác hoa thường và khoảng trắng nhận lại tag cũ.
#[test]
fn normalizes_duplicate_tag_names_within_each_scope() {
    let (_dir, vault, library, story) = fixture();
    let tag = create_tag(&vault, OpId::new(), library, "Manh mối").unwrap();
    let same = create_tag(&vault, OpId::new(), library, " manh  MỐI ").unwrap();
    assert_eq!(same, tag);
    assert_eq!(same.name, "Manh mối");
    assert_ne!(
        create_tag(&vault, OpId::new(), library, "Manh moi")
            .unwrap()
            .id,
        tag.id
    );
    assert_ne!(
        create_tag(&vault, OpId::new(), story.0, "Manh mối")
            .unwrap()
            .id,
        tag.id
    );
}

// Nghiệm thu P-M16: đổi tên giữ ba liên kết, cập nhật tìm kiếm và sự kiện cho từng ý.
#[test]
fn renames_shared_tag_and_updates_each_search_target() {
    let (_dir, vault, library, _) = fixture();
    let index = bind(&vault);
    catch_up(&index);
    let tag = create_tag(&vault, OpId::new(), library, "Manh mối").unwrap();
    let mut expected = Vec::new();
    for _ in 0..3 {
        let id = create(&vault, library, None, BODY);
        link_tag(&vault, OpId::new(), id, tag.id, true, NOW).unwrap();
        expected.push(id);
    }
    catch_up(&index);
    assert_eq!(
        search_ideas(&vault, page(library), "manh moi")
            .unwrap()
            .len(),
        3
    );
    let op_id = OpId::new();
    for _ in 0..2 {
        rename_tag(&vault, op_id, library, tag.id, "Chứng cứ", NOW + 1).unwrap();
    }
    for &id in &expected {
        let linked = read_idea(&vault, id).unwrap().tags;
        assert_eq!(
            linked,
            vec![Tag {
                id: tag.id,
                name: "Chứng cứ".into()
            }]
        );
    }
    let event_count = vault.read(DbFile::Workspace, |db| {
        Ok(db.query_row("SELECT count(*) FROM core_events WHERE event_kind = 'idea.changed' AND committed_utc_ms = ?1",
            [NOW + 1], |row| row.get::<_, i64>(0))?)
    }).unwrap();
    assert_eq!(event_count, 3);
    catch_up(&index);
    assert!(
        search_ideas(&vault, page(library), "manh moi")
            .unwrap()
            .is_empty()
    );
    let mut hits = search_ideas(&vault, page(library), "chung cu")
        .unwrap()
        .into_iter()
        .map(|idea| idea.id)
        .collect::<Vec<_>>();
    hits.sort();
    expected.sort();
    assert_eq!(hits, expected);
    remove_tag(&vault, OpId::new(), library, tag.id, NOW + 2).unwrap();
    catch_up(&index);
    assert!(
        search_ideas(&vault, page(library), "chung cu")
            .unwrap()
            .is_empty()
    );
    for id in expected {
        assert!(read_idea(&vault, id).unwrap().tags.is_empty());
    }
}

// Nghiệm thu P-C19, P-M16: một kết quả khi FTS khớp tiêu đề lẫn Doc, kể cả khi dựng lại.
#[test]
fn deduplicates_title_and_body_hits_before_and_after_rebuild() {
    let (_dir, vault, library, _) = fixture();
    let index = bind(&vault);
    catch_up(&index);
    let id = create(&vault, library, Some("Chậu mai"), BODY);
    let body_only = create(&vault, library, None, BODY);
    let title_only = create(&vault, library, Some("Chậu mai"), "Ngoài vườn");
    catch_up(&index);
    let result = || search_ideas(&vault, page(library), "chau mai").unwrap();
    let initial = result();
    assert_eq!(initial.len(), 3);
    for expected in [id, body_only, title_only] {
        assert_eq!(initial.iter().filter(|item| item.id == expected).count(), 1);
    }
    let generation = search_status(&vault).unwrap().generation.unwrap();
    let job = start_search_rebuild(&index, LIMIT, NOW + 1).unwrap();
    wait_for_rebuild(&vault, job).unwrap();
    assert!(
        search_status(&vault)
            .unwrap()
            .generation
            .is_some_and(|next| next > generation),
        "search rebuild did not publish a new generation"
    );
    assert_eq!(result(), initial);
}

// Nghiệm thu P-G16 ca 8: chỉ mục của bản trước vẫn cho ra ý tưởng trong lúc chờ dựng lại, kể cả đường M1
// tự đọc đoạn tiêu đề khi công tắc Ghi nhanh đang tắt.
#[test]
fn ideas_are_found_in_an_index_of_the_previous_analyzer() {
    let (_dir, vault, library, _) = fixture();
    let index = bind(&vault);
    catch_up(&index);
    let old_style = create(&vault, library, Some("Hòa bán chè"), "Ngoài vườn");
    let new_style = create(&vault, library, Some("Hoà đi chợ"), "Trong nhà");
    catch_up(&index);
    vault
        .write(DbFile::Index, |tx| {
            for (idea, title) in [(old_style, "Hòa bán chè"), (new_style, "Hoà đi chợ")] {
                tx.execute(
                    "UPDATE search_postings SET body = ?2 WHERE rowid IN (
                         SELECT fts_rowid FROM search_sources
                         WHERE source_id = ?1 AND segment_key = 'title')",
                    rusqlite::params![idea.as_bytes(), title],
                )?;
            }
            tx.execute("UPDATE search_meta SET analyzer_version = 1", [])?;
            Ok(())
        })
        .unwrap();
    let found = |text: &str| {
        let mut ids: Vec<_> = search_ideas(&vault, page(library), text)
            .unwrap()
            .into_iter()
            .map(|idea| idea.id)
            .collect();
        ids.sort_unstable();
        ids
    };
    let everywhere = |text: &str| {
        let page = idea_page(&vault, serde_json::json!({ "text": text }));
        let rows = page["items"].as_array().unwrap().iter();
        let mut ids: Vec<Uuid> = rows
            .map(|row| serde_json::from_value(row["id"].clone()).unwrap())
            .collect();
        ids.sort_unstable();
        ids
    };
    let mut both = vec![old_style, new_style];
    both.sort_unstable();
    for quick in [true, false] {
        set_quick(&vault, ScopeTarget::Library(LibraryId(library)), quick);
        assert_eq!(found("Hòa"), [old_style], "quick {quick}");
        assert_eq!(found("hoa"), both, "quick {quick}");
    }
    assert_eq!(everywhere("Hòa"), [old_style]);
    assert_eq!(everywhere("hoa"), both);

    catch_up(&index);
    for quick in [true, false] {
        set_quick(&vault, ScopeTarget::Library(LibraryId(library)), quick);
        assert_eq!(found("Hòa"), both, "quick {quick}");
    }
    assert_eq!(everywhere("Hòa"), both);
}

fn wait_for_rebuild(vault: &Vault, job: Uuid) -> Result<(), AppError> {
    let deadline = Instant::now() + REBUILD_TIMEOUT;
    loop {
        // Việc chỉ báo xong sau khi công bố, nên không mở Index trong lúc thay tệp.
        match vault.job_status(job)?.phase {
            JobPhase::Done => return Ok(()),
            JobPhase::Failed | JobPhase::Cancelled => {
                let code = vault.read(DbFile::Workspace, |conn| {
                    Ok(conn.query_row(
                        "SELECT error_code FROM op_attempts
                         WHERE job_id = ?1 AND error_code IS NOT NULL
                         ORDER BY ended_utc_ms DESC LIMIT 1",
                        [job.as_bytes()],
                        |row| row.get::<_, String>(0),
                    )?)
                })?;
                return Err(AppError::new(&code).with_detail(format!("Search rebuild job {job}")));
            }
            JobPhase::Queued | JobPhase::Running => {}
        }
        assert!(
            Instant::now() < deadline,
            "search rebuild job {job} did not finish"
        );
        std::thread::yield_now();
    }
}

struct FailingRebuildProjector {
    entered: mpsc::Sender<()>,
    resume: Mutex<mpsc::Receiver<()>>,
}

impl SearchProjector for FailingRebuildProjector {
    fn name(&self) -> &'static str {
        IdeaSearchProjector.name()
    }

    fn source_part(&self) -> &'static str {
        IdeaSearchProjector.source_part()
    }

    fn source_kind(&self) -> &'static str {
        IdeaSearchProjector.source_kind()
    }

    fn event_kinds(&self) -> &'static [&'static str] {
        IdeaSearchProjector.event_kinds()
    }

    fn targets(
        &self,
        source: &Connection,
        event: &CoreEvent,
    ) -> Result<Vec<SearchTarget>, AppError> {
        IdeaSearchProjector.targets(source, event)
    }

    fn snapshot_targets(&self, _: &Connection) -> Result<Vec<SearchTarget>, AppError> {
        self.entered.send(()).unwrap();
        self.resume
            .lock()
            .unwrap()
            .recv_timeout(REBUILD_TIMEOUT)
            .unwrap();
        Err(AppError::new("conflict.state").with_detail("Fixture rebuild failed"))
    }

    fn project(
        &self,
        source: &Connection,
        target: SearchTarget,
    ) -> Result<Option<SearchProjection>, AppError> {
        IdeaSearchProjector.project(source, target)
    }
}

// Nghiệm thu P-C19: nhận mã lỗi của đúng việc đã vào lượt dựng.
#[test]
fn rebuild_wait_reports_the_recorded_job_failure() {
    let (_dir, vault, _, _) = fixture();
    let (entered, reached) = mpsc::channel();
    let (resume, released) = mpsc::channel();
    let mut projectors = SearchProjectors::default();
    projectors
        .register(FailingRebuildProjector {
            entered,
            resume: Mutex::new(released),
        })
        .unwrap();
    let index = SearchIndex::bind(&vault, projectors).unwrap();
    let job = start_search_rebuild(&index, LIMIT, NOW + 1).unwrap();
    reached.recv_timeout(REBUILD_TIMEOUT).unwrap();
    resume.send(()).unwrap();

    let error = wait_for_rebuild(&vault, job).unwrap_err();
    assert_eq!(vault.job_status(job).unwrap().phase, JobPhase::Failed);
    // N5 lưu lỗi của bộ chiếu dưới mã internal.bug.
    assert_eq!(
        error,
        AppError::new("internal.bug").with_detail(format!("Search rebuild job {job}"))
    );
}

// Nghiệm thu P-M16: Lưu trữ ẩn khỏi mặc định; khôi phục giữ ID và tag.
#[test]
fn archives_and_restores_idea_and_body() {
    let (_dir, vault, library, _) = fixture();
    let index = bind(&vault);
    catch_up(&index);
    let id = create(&vault, library, None, BODY);
    let tag = create_tag(&vault, OpId::new(), library, "Manh mối").unwrap();
    link_tag(&vault, OpId::new(), id, tag.id, true, NOW).unwrap();
    catch_up(&index);
    assert_eq!(
        search_ideas(&vault, page(library), "manh moi").unwrap()[0].id,
        id
    );
    let request = ArchiveOperation {
        op_id: OpId::new(),
        root_object_id: id,
        reason: None,
        now: NOW + 1,
    };
    archive_idea(&vault, &request).unwrap();
    archive_idea(&vault, &request).unwrap();
    let archived = ListIdeas {
        archived: true,
        ..page(library)
    };
    // Chưa bắt kịp sự kiện Lưu trữ, tên tag vẫn còn trong Index.
    assert!(
        search_query(
            &vault,
            SearchQueryReq {
                query: "manh moi",
                scope: SearchScope::Context(
                    vault
                        .read(DbFile::Workspace, |conn| super::root_context(conn, library))
                        .unwrap()
                        .unwrap()
                ),
                limit: LIMIT,
                doc_kinds: None,
                sources: None,
            }
        )
        .unwrap()
        .hits
        .iter()
        .any(|hit| hit.source_id == id)
    );
    assert!(
        search_ideas(&vault, archived, "manh moi")
            .unwrap()
            .is_empty()
    );
    catch_up(&index);
    assert!(list_ideas(&vault, page(library)).unwrap().is_empty());
    assert_eq!(list_ideas(&vault, archived).unwrap()[0].id, id);
    assert!(
        search_ideas(&vault, page(library), "chau mai")
            .unwrap()
            .is_empty()
    );
    assert_eq!(read_idea(&vault, id).unwrap().body, BODY);
    let restore = ArchiveOperation {
        op_id: OpId::new(),
        now: NOW + 2,
        ..request
    };
    restore_idea(&vault, &restore).unwrap();
    restore_idea(&vault, &restore).unwrap();
    catch_up(&index);
    assert_eq!(list_ideas(&vault, page(library)).unwrap()[0].id, id);
    assert_eq!(
        search_ideas(&vault, page(library), "chau mai").unwrap()[0].id,
        id
    );
    assert_eq!(read_idea(&vault, id).unwrap().tags, vec![tag]);
}

// Nghiệm thu P-M16: tắt ghi ở Truyện, giữ dữ liệu và đường đọc.
#[test]
fn disabling_quick_ideas_in_story_keeps_reads() {
    let (_dir, vault, library, story) = fixture();
    let id = create(&vault, story.0, None, BODY);
    set_quick(&vault, ScopeTarget::Story(story), false);
    let result = create_idea(
        &vault,
        CreateIdea {
            op_id: OpId::new(),
            scope_id: story.0,
            title: None,
            body: BODY,
        },
        NOW,
    );
    // Nghiệm thu P-M45: từ chối ghi đúng khóa tính năng.
    let error = result.unwrap_err();
    assert_eq!(error.code, "module.off");
    assert_eq!(error.detail.as_deref(), Some("idea.quick"));
    assert_eq!(read_idea(&vault, id).unwrap().body, BODY);
    assert_eq!(list_ideas(&vault, page(story.0)).unwrap().len(), 1);
    assert!(list_ideas(&vault, page(library)).unwrap().is_empty());
}

// Nghiệm thu P-M16: version cũ không được đổi tiêu đề hay nội dung.
#[test]
fn edits_through_doc_and_rejects_stale_edits_atomically() {
    let (_dir, vault, library, _) = fixture();
    let id = create(&vault, library, None, BODY);
    let original = read_idea(&vault, id).unwrap();
    let change = EditIdea {
        op_id: OpId::new(),
        id,
        expected_rev: original.revision_id.unwrap(),
        expected_title: &original.title,
        title: Some("Mới"),
        body: "Đã đổi\nChữ gốc ắ và 👩‍👩‍👧.",
    };
    let revision = edit_idea(&vault, change, &[], NOW + 1).unwrap();
    assert_ne!(Some(revision), original.revision_id);
    assert_eq!(edit_idea(&vault, change, &[], NOW + 1).unwrap(), revision);
    let stale = EditIdea {
        op_id: OpId::new(),
        title: Some("Cũ"),
        ..change
    };
    assert_eq!(
        edit_idea(&vault, stale, &[], NOW + 2).unwrap_err().code,
        "conflict.stale"
    );
    let stored = read_idea(&vault, id).unwrap();
    assert_eq!(stored.title, "Mới");
    assert_eq!(stored.body, change.body);

    let later = EditIdea {
        op_id: OpId::new(),
        expected_rev: revision,
        expected_title: &stored.title,
        title: Some("Lần sau"),
        body: "Nội dung hiện hành",
        ..change
    };
    edit_idea(&vault, later, &[], NOW + 3).unwrap();
    assert_eq!(
        edit_idea(&vault, change, &[], NOW + 4).unwrap_err().code,
        "conflict.stale"
    );
    let stored = read_idea(&vault, id).unwrap();
    assert_eq!(stored.title, "Lần sau");
    assert_eq!(stored.body, later.body);
}

// Nghiệm thu P-M16: lọc phạm vi/tag trước phân trang, kể cả khi các mốc giờ trùng.
#[test]
fn lists_tagged_ideas_without_skipping_equal_timestamps() {
    let (_dir, vault, library, story) = fixture();
    let tag = create_tag(&vault, OpId::new(), library, "Manh mối").unwrap();
    let mut expected = Vec::new();
    for _ in 0..3 {
        let id = create(&vault, library, None, &"e\u{302}\u{301}".repeat(81));
        link_tag(&vault, OpId::new(), id, tag.id, true, NOW).unwrap();
        expected.push(id);
    }
    create(&vault, library, None, "Không tag");
    let other = create(&vault, story.0, None, BODY);
    assert_eq!(
        link_tag(&vault, OpId::new(), other, tag.id, true, NOW)
            .unwrap_err()
            .code,
        "conflict.state"
    );
    expected.sort_by(|a, b| b.cmp(a));
    let mut request = ListIdeas {
        tag_id: Some(tag.id),
        limit: NonZeroU32::MIN,
        ..page(library)
    };
    for id in expected {
        let result = list_ideas(&vault, request).unwrap();
        assert_eq!(result.len(), 1);
        assert_eq!(result[0].id, id);
        assert_eq!(result[0].display_title, "e\u{302}\u{301}".repeat(80));
        request.cursor = Some(result[0].cursor());
    }
    assert!(list_ideas(&vault, request).unwrap().is_empty());
}

// Nghiệm thu P-M16: lỗi ở sát commit hoàn tác cả ba đối tượng quan sát được;
// mất phản hồi sau commit và gửi lại giữ đúng một ý, một Doc và một sự kiện M1.
#[test]
fn creates_idea_atomically_across_commit_and_retry() {
    use std::num::NonZeroUsize;

    use crate::common::breakpoint::{is_breakpoint, with_breakpoints};

    let (_dir, vault, library, _) = fixture();
    let request = CreateIdea {
        op_id: OpId::new(),
        scope_id: library,
        title: None,
        body: BODY,
    };
    let counts = || {
        vault
            .read(DbFile::Workspace, |conn| {
                Ok(conn.query_row(
                    "SELECT (SELECT count(*) FROM objects WHERE kind = 'idea'),
                        (SELECT count(*) FROM docs WHERE doc_kind = 'body'),
                        (SELECT count(*) FROM core_events WHERE event_kind = 'idea.changed')",
                    [],
                    |row| {
                        Ok((
                            row.get::<_, i64>(0)?,
                            row.get::<_, i64>(1)?,
                            row.get::<_, i64>(2)?,
                        ))
                    },
                )?)
            })
            .unwrap()
    };

    let before = "vault.before_workspace_commit";
    let (result, visits) = with_breakpoints(&[(before, NonZeroUsize::MIN)], || {
        create_idea(&vault, request, NOW)
    })
    .unwrap();
    assert!(is_breakpoint(&result.unwrap_err(), before));
    assert_eq!(visits[before], 1);
    assert_eq!(counts(), (0, 0, 0));
    let after = "vault.after_workspace_commit";
    let (result, visits) = with_breakpoints(&[(after, NonZeroUsize::MIN)], || {
        create_idea(&vault, request, NOW)
    })
    .unwrap();
    assert!(is_breakpoint(&result.unwrap_err(), after));
    assert_eq!(visits[after], 1);
    assert_eq!(counts(), (1, 1, 1));
    assert_eq!(
        create_idea(&vault, request, NOW + 1).unwrap(),
        request.op_id.0
    );
    assert_eq!(counts(), (1, 1, 1));
}

// Nghiệm thu P-M16: gỡ tag khỏi một ý giữ nguyên danh mục và mọi liên kết khác.
#[test]
fn unlink_removes_only_the_requested_tag_link() {
    let (_dir, vault, library, _) = fixture();
    let first = create(&vault, library, None, BODY);
    let second = create(&vault, library, None, BODY);
    let clue = create_tag(&vault, OpId::new(), library, "Manh mối").unwrap();
    let scene = create_tag(&vault, OpId::new(), library, "Cảnh").unwrap();
    for (idea, tag) in [(first, clue.id), (first, scene.id), (second, clue.id)] {
        let op_id = OpId::new();
        for _ in 0..2 {
            link_tag(&vault, op_id, idea, tag, true, NOW).unwrap();
        }
    }
    let op_id = OpId::new();
    for _ in 0..2 {
        link_tag(&vault, op_id, first, clue.id, false, NOW + 1).unwrap();
    }
    assert_eq!(tags_for_idea(&vault, first).unwrap(), vec![scene.clone()]);
    assert_eq!(tags_for_idea(&vault, second).unwrap(), vec![clue.clone()]);
    assert_eq!(list_tags(&vault, library).unwrap(), vec![scene, clue]);
}

// B1: Tắt ghi nhanh giữ mọi đường tìm trong M1; tìm chung vẫn ẩn nguồn tắt.
#[test]
fn disabled_quick_ideas_preserve_title_body_and_tag_search() {
    let (_dir, vault, library, story) = fixture();
    let index = bind(&vault);
    let id = create(&vault, story.0, Some("Tiêu đề"), "Chậu mai");
    create(&vault, library, Some("Tiêu đề"), "Chậu mai");
    let tag = create_tag(&vault, OpId::new(), story.0, "Manh mối").unwrap();
    link_tag(&vault, OpId::new(), id, tag.id, true, NOW).unwrap();
    let context_id = vault
        .read(DbFile::Workspace, |conn| super::root_context(conn, story.0))
        .unwrap()
        .unwrap();
    for enabled in [true, false, true] {
        // Cách viết mặc định có sẵn `idea.review` (P-F62 hàng 17), nên tắt cả công cụ chứ không riêng ghi nhanh.
        let level = if enabled {
            ModuleLevel::Basic
        } else {
            ModuleLevel::Off
        };
        cfg_module_set(
            &vault,
            CfgModuleSetReq {
                op_id: OpId::new(),
                target: ScopeTarget::Story(story),
                change: ModuleChange::Module {
                    module_code: "m01_idea".into(),
                    level: level.into(),
                },
            },
            NOW,
        )
        .unwrap();
        catch_up(&index);
        for term in ["tieu de", "chau mai", "manh moi"] {
            let matches = search_ideas(&vault, page(story.0), term).unwrap();
            assert_eq!(
                matches.iter().map(|idea| idea.id).collect::<Vec<_>>(),
                [id],
                "{term}, enabled={enabled}"
            );
        }
        for term in ["tieu de", "manh moi"] {
            let matches = search_query(
                &vault,
                SearchQueryReq {
                    query: term,
                    scope: SearchScope::Context(context_id),
                    limit: LIMIT,
                    doc_kinds: None,
                    sources: None,
                },
            )
            .unwrap()
            .hits;
            assert_eq!(matches.iter().any(|hit| hit.source_id == id), enabled);
        }
    }
}

// B2: Chèn hoặc xóa phía trên không biến đoạn không đổi thành đoạn đã sửa.
#[test]
fn preserves_paragraph_ids_when_inserting_and_deleting_lines() {
    let (_dir, vault, library, _) = fixture();
    let original = "Dòng A\nDòng B";
    let id = create(&vault, library, None, original);
    let doc_id = vault
        .read(DbFile::Workspace, |conn| {
            Ok(conn.query_row(
                "SELECT body_doc_id FROM ideas WHERE idea_id = ?1",
                [id.as_bytes()],
                |row| row.get(0).map(DocId::from_bytes),
            )?)
        })
        .unwrap();
    let context_id = vault
        .read(DbFile::Workspace, |conn| super::root_context(conn, library))
        .unwrap()
        .unwrap();
    let initial = read_idea(&vault, id).unwrap().revision_id.unwrap();
    let insert = EditIdea {
        op_id: OpId::new(),
        id,
        expected_rev: initial,
        expected_title: "",
        title: None,
        body: "Dòng mới\nDòng A\nDòng B",
    };
    let inserted = edit_idea(&vault, insert, &[], NOW + 1).unwrap();
    assert_eq!(edit_idea(&vault, insert, &[], NOW + 1).unwrap(), inserted);
    let compare = |before_revision_id, after_revision_id| {
        ver_compare(
            &vault,
            VerCompareReq {
                context_id,
                doc_id,
                before_revision_id,
                after_revision_id,
            },
        )
        .unwrap()
    };
    let addition = compare(initial, inserted);
    assert_eq!(addition.added.len(), 1);
    assert_eq!(addition.added[0].after_position, Some(0));
    assert!(addition.changed.is_empty());
    assert!(addition.removed.is_empty());
    let delete = EditIdea {
        op_id: OpId::new(),
        expected_rev: inserted,
        body: original,
        ..insert
    };
    let deleted = edit_idea(&vault, delete, &[], NOW + 2).unwrap();
    let deletion = compare(inserted, deleted);
    assert_eq!(deletion.removed.len(), 1);
    assert_eq!(deletion.removed[0].before_position, Some(0));
    assert_eq!(
        deletion.removed[0].paragraph_id,
        addition.added[0].paragraph_id
    );
    assert!(deletion.added.is_empty());
    assert!(deletion.changed.is_empty());
    assert_eq!(
        compare(initial, deleted),
        VerCompareRes {
            unchanged: vec![
                ParagraphPair {
                    before_position: 0,
                    after_position: 0,
                },
                ParagraphPair {
                    before_position: 1,
                    after_position: 1,
                },
            ],
            ..VerCompareRes::default()
        }
    );
    let substitute = EditIdea {
        op_id: OpId::new(),
        expected_rev: deleted,
        body: "Dòng đã sửa\nDòng B",
        ..insert
    };
    let substituted = edit_idea(&vault, substitute, &[], NOW + 3).unwrap();
    let difference = compare(deleted, substituted);
    assert_eq!(difference.changed.len(), 1);
    assert!(difference.added.is_empty());
    assert!(difference.removed.is_empty());
}

// B2 vòng 2: ưu tiên ghép các đoạn không đổi theo thứ tự trước khi xét đoạn dời.
#[test]
fn preserves_ordered_paragraph_ids_when_text_repeats() {
    let (_dir, vault, library, _) = fixture();
    let context_id = vault
        .read(DbFile::Workspace, |conn| super::root_context(conn, library))
        .unwrap()
        .unwrap();

    for (original, edited, kept, removed, moved) in [
        (
            "Mở\nLặp\nGiữa\nLặp\nCuối",
            "Mở\nGiữa\nLặp",
            &[0, 2, 3][..],
            &[1, 4][..],
            0,
        ),
        (
            "Mở\nLặp\nGiữa\nLặp\nCuối",
            "Mở\nLặp\nGiữa",
            &[0, 1, 2][..],
            &[3, 4][..],
            0,
        ),
        (
            "Mở\nLặp\nLặp\nCuối",
            "Mở\nLặp\nCuối",
            &[0, 1, 3][..],
            &[2][..],
            0,
        ),
        (
            "Mở\nLặp\nGiữa\nLặp\nCuối",
            "Mở\nGiữa\nLặp\nCuối\nLặp",
            &[0, 2, 3, 4, 1][..],
            &[][..],
            1,
        ),
    ] {
        let id = create(&vault, library, None, original);
        let doc_id = vault
            .read(DbFile::Workspace, |conn| {
                Ok(conn.query_row(
                    "SELECT body_doc_id FROM ideas WHERE idea_id = ?1",
                    [id.as_bytes()],
                    |row| row.get(0).map(DocId::from_bytes),
                )?)
            })
            .unwrap();
        let snapshot = || {
            vault
                .read(DbFile::Workspace, |conn| {
                    body::read(conn, DocTarget { context_id, doc_id })
                })
                .unwrap()
        };
        let ids = |content: &serde_json::Value| {
            content["content"]
                .as_array()
                .unwrap()
                .iter()
                .map(|node| node["attrs"]["id"].as_str().unwrap().to_owned())
                .collect::<Vec<_>>()
        };
        let before = snapshot();
        let before_ids = ids(&before.content);
        let edit = EditIdea {
            op_id: OpId::new(),
            id,
            expected_rev: before.revision_id,
            expected_title: "",
            title: None,
            body: edited,
        };
        let after_revision_id = edit_idea(&vault, edit, &[], NOW + 1).unwrap();
        assert_eq!(
            edit_idea(&vault, edit, &[], NOW + 1).unwrap(),
            after_revision_id
        );
        let difference = ver_compare(
            &vault,
            VerCompareReq {
                context_id,
                doc_id,
                before_revision_id: before.revision_id,
                after_revision_id,
            },
        )
        .unwrap();
        assert_eq!(
            difference
                .removed
                .iter()
                .map(|line| line.before_position.unwrap())
                .collect::<Vec<_>>(),
            removed,
            "{original:?} → {edited:?}",
        );
        assert_eq!(difference.moved.len(), moved);
        assert!(difference.added.is_empty());
        assert!(difference.changed.is_empty());
        assert_eq!(
            ids(&snapshot().content),
            kept.iter()
                .map(|&index| before_ids[index].clone())
                .collect::<Vec<_>>(),
        );
    }
}

// B3: Unicode full case folding giữ ID và chính tả đầu tiên trong một phạm vi.
#[test]
fn full_unicode_case_folding_reuses_the_first_tag_spelling() {
    let (_dir, vault, library, story) = fixture();
    for (name, variant) in [
        ("Straße", " STRASSE "),
        ("Manh mối", " manh   MỐI "),
        ("Oﬃce", "OFFICE"),
    ] {
        let tag = create_tag(&vault, OpId::new(), library, name).unwrap();
        assert_eq!(
            create_tag(&vault, OpId::new(), library, variant).unwrap(),
            tag
        );
        assert_eq!(tag.name, name);
        assert_ne!(
            create_tag(&vault, OpId::new(), story.0, variant)
                .unwrap()
                .id,
            tag.id
        );
    }
}

// Quyết định TL: Hai lượt đọc cùng revision, lượt sau không được ghi đè tiêu đề mới.
#[test]
fn rejects_old_title_at_the_same_revision_and_keeps_the_committed_edit() {
    let (_dir, vault, library, _) = fixture();
    let id = create(&vault, library, Some("A"), BODY);
    let initial = read_idea(&vault, id).unwrap().revision_id.unwrap();
    let first = EditIdea {
        op_id: OpId::new(),
        id,
        expected_rev: initial,
        expected_title: "A",
        title: Some("B"),
        body: BODY,
    };
    assert_eq!(edit_idea(&vault, first, &[], NOW + 1).unwrap(), initial);
    assert_eq!(edit_idea(&vault, first, &[], NOW + 1).unwrap(), initial);
    let stale = EditIdea {
        op_id: OpId::new(),
        title: Some("C"),
        body: "Nội dung khác",
        ..first
    };
    assert_eq!(
        edit_idea(&vault, stale, &[], NOW + 2).unwrap_err().code,
        "conflict.state"
    );
    let agreeing_title = EditIdea {
        op_id: OpId::new(),
        title: Some("B"),
        ..first
    };
    assert_eq!(
        edit_idea(&vault, agreeing_title, &[], NOW + 2)
            .unwrap_err()
            .code,
        "conflict.state",
    );
    let record = read_idea(&vault, id).unwrap();
    assert_eq!(record.title, "B");
    assert_eq!(record.body, BODY);
    assert_eq!(record.revision_id, Some(initial));
    let current = EditIdea {
        expected_title: &record.title,
        ..stale
    };
    assert_ne!(edit_idea(&vault, current, &[], NOW + 3).unwrap(), initial);
    let updated = read_idea(&vault, id).unwrap();
    assert_eq!(updated.title, "C");
    assert_eq!(updated.body, stale.body);
}

mod anchor_save;
mod common_word;
mod draft_moves;
mod m17;
pub(super) mod m26;
mod new_draft;
mod package;
mod sharing;
mod target_filter;
mod use_list;
mod volume_restore;
mod word_search;

// Nghiệm thu P-B46: đi qua cùng hợp đồng JSON với adapter.
fn idea_page(vault: &Vault, mut filters: serde_json::Value) -> serde_json::Value {
    filters["archived"] = false.into();
    if filters.get("limit").is_none() {
        filters["limit"] = 24.into();
    }
    let request = serde_json::from_value(filters).unwrap();
    serde_json::to_value(commands::idea_list(vault, &use_list::Scenes::default(), request).unwrap())
        .unwrap()
}

// Nghiệm thu P-B46: lọc riêng và kết hợp, phân trang trùng giờ, giữ dấu thẻ.
#[test]
fn idea_page_filters() {
    use serde_json::json;
    let (_dir, vault, library, story) = fixture();
    let index = bind(&vault);
    let id = create(
        &vault,
        story.0,
        None,
        &format!("Mái chèo {}", "a\u{301}".repeat(200)),
    );
    create(&vault, library, None, "Khác");
    let tag = create_tag(&vault, OpId::new(), story.0, "Lá thư").unwrap();
    link_tag(&vault, OpId::new(), id, tag.id, true, NOW).unwrap();
    set_quick(&vault, ScopeTarget::Story(story), false);
    catch_up(&index);
    let first = idea_page(&vault, json!({"limit":1}));
    assert_eq!(first["total"], 2);
    assert_eq!(first["library_id"], json!(library));
    assert_eq!(first["tag_names"], json!(["Lá thư"]));
    let second = idea_page(&vault, json!({"cursor":first["next"]}));
    assert_ne!(first["items"][0]["id"], second["items"][0]["id"]);
    assert!(second["total"].is_null() && second["next"].is_null());
    for (filters, count) in [
        (json!({"lifecycle_code":"keep"}), 0),
        (json!({"use_code":"used"}), 0),
        (json!({"use_code":"none"}), 2),
        (json!({"tag_name":"la thu"}), 0),
        (json!({"tag_name":" LÁ  THƯ "}), 1),
        (json!({"text":"la thu"}), 1),
        (
            json!({"tag_name":"Lá thư","lifecycle_code":"new","use_code":"none","text":"mai cheo"}),
            1,
        ),
    ] {
        let result = idea_page(&vault, filters.clone());
        assert_eq!(result["total"], count, "{filters}");
        if count == 1 {
            let row = &result["items"][0];
            assert_eq!(row["id"], json!(id));
            assert_eq!(row["scope_id"], json!(story.0));
            assert_eq!(row["tags"][0]["name"], "Lá thư");
            assert_eq!(row["use_summary"]["used"], 0);
            assert_eq!(
                row["excerpt"],
                format!("Mái chèo {}", "a\u{301}".repeat(191))
            );
        }
    }
}

// Nghiệm thu P-B46: không được bỏ qua bộ lọc tên khi đã gửi ID.
#[test]
fn idea_page_rejects_both_tags() {
    let (_dir, vault, library, _) = fixture();
    let req = serde_json::from_value(serde_json::json!({
        "scope_id":library,"limit":24,"archived":false,"tag_id":Uuid::new_v4(),"tag_name":"An"
    }))
    .unwrap();
    assert_eq!(
        commands::idea_list(&vault, &use_list::Scenes::default(), req)
            .err()
            .unwrap()
            .code,
        "input.invalid"
    );
}

// Nghiệm thu P-B46: cùng một ý Dùng chung chỉ có một dòng ở Mọi nơi.
#[test]
fn idea_page_shared() {
    use serde_json::json;
    let (_dir, vault, library, story) = fixture();
    let id = create(&vault, library, Some("Chung"), BODY);
    vault
        .write(DbFile::Workspace, |tx| {
            tx.execute(
                "INSERT INTO scope_shared_refs VALUES (?1,?2,'idea',1)",
                rusqlite::params![story.0.as_bytes(), id.as_bytes()],
            )?;
            Ok(())
        })
        .unwrap();
    let scoped = idea_page(&vault, json!({"scope_id":story.0}));
    assert_eq!(scoped["items"][0]["source"], "shared");
    assert_eq!(scoped["items"][0]["scope_id"], json!(library));
    assert_eq!(idea_page(&vault, json!({}))["total"], 1);

    // TL 28/12: thẻ cùng tên nhưng thuộc hai danh mục có hai ID khác nhau.
    let owned = create(&vault, story.0, Some("Riêng"), BODY);
    create(&vault, story.0, Some("Không thẻ"), BODY);
    for (scope, idea) in [(library, id), (story.0, owned)] {
        let tag = create_tag(&vault, OpId::new(), scope, "Lá thư").unwrap();
        link_tag(&vault, OpId::new(), idea, tag.id, true, NOW).unwrap();
    }
    let result = idea_page(&vault, json!({"scope_id":story.0,"tag_name":"Lá thư"}));
    assert_eq!(result["tag_names"], json!(["Lá thư"]));
    assert_eq!(result["total"], 2);
    let rows = result["items"].as_array().unwrap();
    for expected in [id, owned] {
        assert!(rows.iter().any(|row| row["id"] == json!(expected)));
    }
}

// Nghiệm thu P-B46: đếm SELECT khi chuẩn bị câu lệnh, không tính số hàng đọc.
// Không gắn Doc để tách chi phí đọc nội dung khỏi chi phí của danh sách.
#[test]
fn idea_page_query_count() {
    use rusqlite::hooks::{AuthAction, AuthContext, Authorization};
    use std::sync::{
        Arc,
        atomic::{AtomicUsize, Ordering},
    };
    let (_dir, vault, library, _) = fixture();
    let mut counts = Vec::new();
    for (added, total) in [(50, 50), (4950, 5000)] {
        vault
            .write(DbFile::Workspace, |tx| {
                for _ in 0..added {
                    ideas::insert_idea(tx, Uuid::new_v4(), library, "An", None, NOW)?;
                }
                Ok(())
            })
            .unwrap();
        let count = Arc::new(AtomicUsize::new(0));
        let counter = count.clone();
        let result = vault
            .read(DbFile::Workspace, |conn| {
                conn.authorizer(Some(move |ctx: AuthContext<'_>| {
                    if matches!(ctx.action, AuthAction::Select) {
                        counter.fetch_add(1, Ordering::Relaxed);
                    }
                    Authorization::Allow
                }))?;
                let req = serde_json::from_value(serde_json::json!({"archived":false,"limit":24}))
                    .unwrap();
                let rows = ideas::read_page(&vault, conn, &req, None)?;
                Ok(serde_json::to_value(rows).unwrap())
            })
            .unwrap();
        counts.push(count.load(Ordering::Relaxed));
        assert_eq!(result["total"], total);
    }
    assert!(counts[0] > 0);
    assert_eq!(counts[0], counts[1]);
}

// Nghiệm thu P-B46: ý còn trong chỉ mục không được làm Truyện Lưu trữ hiện lại.
#[test]
fn idea_page_excludes_archived_story() {
    use crate::foundation::n1_vault::archive;
    use serde_json::json;
    let (_dir, vault, library, story) = fixture();
    let index = bind(&vault);
    assert_eq!(idea_page(&vault, json!({}))["total"], 0);
    let free = create(&vault, library, Some("Thuyền"), BODY);
    create(&vault, story.0, Some("Thuyền"), BODY);
    catch_up(&index);
    assert_eq!(idea_page(&vault, json!({"text":"thuyen"}))["total"], 2);
    vault
        .write(DbFile::Workspace, |tx| {
            archive::archive(
                tx,
                &ArchiveOperation {
                    op_id: OpId::new(),
                    root_object_id: story.0,
                    reason: None,
                    now: NOW,
                },
                &[],
            )?;
            Ok(())
        })
        .unwrap();
    for filters in [json!({}), json!({"text":"thuyen"})] {
        let result = idea_page(&vault, filters);
        assert_eq!(result["total"], 1);
        assert_eq!(result["items"][0]["id"], json!(free));
    }
}
