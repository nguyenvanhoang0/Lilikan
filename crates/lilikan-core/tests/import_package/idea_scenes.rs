//! Nghiệm thu P-A87. Ý gắn vào cảnh đi qua sao lưu, phục hồi và nhập bằng codec thật.
use std::{
    collections::BTreeSet,
    sync::atomic::{AtomicBool, AtomicUsize, Ordering},
};

use lilikan_core::{
    foundation::n1_vault::{
        archive::{ArchiveOperation, purge},
        import::{
            ImportCompareContext, ImportComparison, ImportLoadContext, ImportMetadata,
            vault_import_with_cancel,
        },
        package::{ExternalObject, IncomingSupport, RestoreCodec},
    },
    modules::{
        m01_idea::{
            IdeaUseTargetState, attach_idea_use, detach_idea_use, list_idea_uses, set_idea_use_code,
        },
        m04_tl::archive_scene,
    },
};
use rusqlite::Transaction;
use serde_json::Value;
use sha2::{Digest, Sha256};

use super::*;

const LINKS: &str = "SELECT count(*) FROM op_item_results WHERE item_key='idea_uses'";

struct SceneCase {
    c: Case,
    idea: Uuid,
    scene: Uuid,
}

fn new_scene(c: &Case) -> Uuid {
    let key = create_timeline(&c.f.vault, c.context, OpId::new(), "Tuyến kể")
        .unwrap()
        .key;
    let fields = SceneFields {
        title: "Đêm trên đò",
        summary: None,
        type_code: None,
    };
    let at = ScenePosition {
        volume_id: None,
        before_scene_id: None,
    };
    create_scene(&c.f.vault, key, OpId::new(), fields, at, 3).unwrap()
}

impl SceneCase {
    // Kho đích đã có cảnh từ một gói trước, chưa có ý nào.
    fn with_known_scene() -> (Self, Fixture) {
        let c = Case::new();
        let scene = new_scene(&c);
        let target = Fixture::new();
        import(&target, &c.package(), &[]);
        let idea = c.idea("Lá thư");
        attach_idea_use(&c.f.vault, OpId::new(), idea, scene, 4).unwrap();
        (Self { c, idea, scene }, target)
    }

    // Ca ở Mục tiêu: «Lá thư» gắn vào cảnh «Đêm trên đò».
    fn new() -> Self {
        let c = Case::new();
        let scene = new_scene(&c);
        let idea = c.idea("Lá thư");
        attach_idea_use(&c.f.vault, OpId::new(), idea, scene, 4).unwrap();
        Self { c, idea, scene }
    }
}

fn targets(f: &Fixture, idea: Uuid) -> Vec<(Uuid, String, IdeaUseTargetState)> {
    list_idea_uses(&f.vault, idea)
        .unwrap()
        .into_iter()
        .map(|used| (used.target_id, used.target_kind, used.target_state))
        .collect()
}

fn at_scene(scene: Uuid, state: IdeaUseTargetState) -> Vec<(Uuid, String, IdeaUseTargetState)> {
    vec![(scene, "tl_scene".into(), state)]
}

fn restored(package: &Path) -> Fixture {
    let manifest = manifest(package);
    let id = manifest["vault_id"]
        .as_str()
        .map_or_else(Uuid::new_v4, |id| id.parse().unwrap());
    Fixture::from_package_with(package, id, &restore_codecs()).unwrap()
}

fn import(f: &Fixture, package: &Path, decisions: &[(Uuid, &str)]) -> Value {
    f.import_with_owner(package, &restore_codecs(), decisions, false)
        .unwrap()
        .status
        .receipt
        .unwrap()
}

fn manifest(package: &Path) -> Value {
    serde_json::from_slice(&fs::read(package.join("manifest.json")).unwrap()).unwrap()
}

fn idea_bytes(package: &Path) -> Vec<u8> {
    let bytes: Vec<u8> = manifest(package)["files"]
        .as_array()
        .unwrap()
        .iter()
        .filter(|file| file["codec"] == "m01_idea")
        .flat_map(|file| fs::read(package.join(file["path"].as_str().unwrap())).unwrap())
        .collect();
    assert!(!bytes.is_empty());
    bytes
}

// Sửa tay một lô codec rồi ghi lại dấu của lô, để chỉ còn nội dung là sai.
fn edit_batch(package: &Path, codec: &str, edit: impl Fn(Value) -> Option<Value>) {
    let mut manifest = manifest(package);
    for file in manifest["files"].as_array_mut().unwrap() {
        if file["codec"] != codec {
            continue;
        }
        let path = package.join(file["path"].as_str().unwrap());
        let mut data = Vec::new();
        for line in fs::read_to_string(&path).unwrap().lines() {
            if let Some(record) = edit(serde_json::from_str(line).unwrap()) {
                data.extend(record.to_string().bytes());
                data.push(b'\n');
            }
        }
        file["bytes"] = json!(data.len());
        file["sha256"] = json!(format!("{:x}", Sha256::digest(&data)));
        fs::write(path, data).unwrap();
    }
    fs::write(package.join("manifest.json"), manifest.to_string()).unwrap();
}

fn archive(f: &Fixture, scene: Uuid) {
    let context = ContextId(get(
        f,
        "SELECT context_id FROM tl_scenes WHERE scene_id=?1",
        scene,
    ));
    archive_scene(&f.vault, context, scene, OpId::new(), 5).unwrap();
}

fn purge_scene(f: &Fixture, scene: Uuid) {
    archive(f, scene);
    let request = ArchiveOperation {
        op_id: OpId::new(),
        root_object_id: scene,
        reason: None,
        now: 6,
    };
    f.vault
        .write(DbFile::Workspace, |tx| {
            purge(
                tx,
                &request,
                &[&|tx, items| {
                    for item in items {
                        tx.execute(
                            "DELETE FROM tl_scenes WHERE scene_id=?1",
                            [item.object_id.as_bytes()],
                        )?;
                    }
                    Ok(())
                }],
            )
        })
        .unwrap();
}

// Ca 1: phục hồi vào kho trống, chụp lại ra đúng byte của phần Ý tưởng.
#[test]
fn a87_restores_an_idea_used_at_a_scene() {
    let s = SceneCase::new();
    for scope in [PackageScope::Library, PackageScope::Story(s.c.story.0)] {
        let package = s.c.f.capture_scope(scope, &capture_codecs());
        let target = restored(&package);
        assert_eq!(dump(&target), dump(&s.c.f));
        assert_eq!(
            targets(&target, s.idea),
            at_scene(s.scene, IdeaUseTargetState::Available)
        );
        let again = target.capture_scope(scope, &capture_codecs());
        assert_eq!(idea_bytes(&again), idea_bytes(&package));
    }
}

// Ca 2: nhập vào kho trống, rồi nhập lần hai cùng gói.
#[test]
fn a87_imports_once_and_reuses_the_second_time() {
    let s = SceneCase::new();
    let package = s.c.package();
    let target = Fixture::new();
    assert_eq!(
        import(&target, &package, &[])["unresolved_items"],
        json!([])
    );
    let first = dump(&target);
    assert_eq!(first, dump(&s.c.f));
    assert_eq!(target.number(LINKS), 1);
    assert_eq!(
        import(&target, &package, &[])["unresolved_items"],
        json!([])
    );
    assert_eq!(dump(&target), first);
    // Lượt không thêm nơi dùng nào thì không có dòng biên nhận.
    assert_eq!(target.number(LINKS), 1);
}

// Ca 3: Sao chép cả Truyện, vào chính kho nguồn và vào kho trống.
#[test]
fn a87_story_copy_points_at_the_copied_scene() {
    let s = SceneCase::new();
    let source = dump(&s.c.f);
    let package = s.c.package();
    let copy = [(s.c.story.0, "copy")];
    import(&s.c.f, &package, &copy);
    added(&source, &dump(&s.c.f), &source, &[]);
    let target = Fixture::new();
    let empty = dump(&target);
    import(&target, &package, &copy);
    added(&empty, &dump(&target), &source, &[]);
    for f in [&s.c.f, &target] {
        let idea = get(f, "SELECT idea_id FROM ideas WHERE idea_id<>?1", s.idea);
        let scene = get(
            f,
            "SELECT scene_id FROM tl_scenes WHERE scene_id<>?1",
            s.scene,
        );
        assert_eq!(
            targets(f, idea),
            at_scene(scene, IdeaUseTargetState::Available)
        );
    }
}

// Ca 3 (hồi quy, xanh trên mã cũ): Sao chép riêng ý, Giữ Truyện.
#[test]
fn a87_idea_copy_points_at_the_local_scene() {
    let s = SceneCase::new();
    let package = s.c.package();
    exec(&s.c.f, "UPDATE ideas SET title='Bản ở máy'", []);
    let scenes = dump(&s.c.f)["tl_scenes"].clone();
    import(
        &s.c.f,
        &package,
        &[(s.idea, "copy"), (s.c.story.0, "keep_local")],
    );
    let copy = get(
        &s.c.f,
        "SELECT idea_id FROM ideas WHERE idea_id<>?1",
        s.idea,
    );
    for idea in [s.idea, copy] {
        assert_eq!(
            targets(&s.c.f, idea),
            at_scene(s.scene, IdeaUseTargetState::Available)
        );
    }
    assert_eq!(dump(&s.c.f)["tl_scenes"], scenes);
}

// Ca 4 (hồi quy, xanh trên mã cũ): cảnh ở Lưu trữ, rồi cảnh đã xóa vĩnh viễn.
#[test]
fn a87_keeps_the_use_of_an_archived_or_purged_scene() {
    for (remove, state) in [
        (archive as fn(&Fixture, Uuid), IdeaUseTargetState::Archived),
        (purge_scene, IdeaUseTargetState::Missing),
    ] {
        let s = SceneCase::new();
        remove(&s.c.f, s.scene);
        let package = s.c.package();
        let target = Fixture::new();
        import(&target, &package, &[]);
        for f in [restored(&package), target] {
            assert_eq!(dump(&f), dump(&s.c.f));
            assert_eq!(targets(&f, s.idea), at_scene(s.scene, state));
        }
    }
}

// Ca 5: cảnh có trong gói nhưng ở máy đã xóa vĩnh viễn, với ý mới và ý đã có.
#[test]
fn a87_imports_when_the_scene_was_purged_locally() {
    let (SceneCase { c, idea, scene }, target) = SceneCase::with_known_scene();
    purge_scene(&target, scene);
    let package = c.package();
    for _ in 0..2 {
        assert_eq!(
            import(&target, &package, &[])["unresolved_items"],
            json!([])
        );
        assert_eq!(
            targets(&target, idea),
            at_scene(scene, IdeaUseTargetState::Missing)
        );
        assert_eq!(target.number("SELECT count(*) FROM tl_scenes"), 0);
    }
}

#[derive(Clone, Copy, PartialEq)]
enum Stop {
    BeforeLoad,
    AfterLinks,
    // Bước nạp nơi dùng đã chốt, lượt nhập bị hủy trước lô kế.
    LinksCommitted,
}

// Codec thật, dừng một lần ở điểm đã định rồi chạy như thường.
struct Stopping {
    inner: &'static dyn RestoreCodec,
    at: Stop,
    hits: AtomicUsize,
    cancel: AtomicBool,
}

impl Stopping {
    fn new(inner: &'static dyn RestoreCodec, at: Stop) -> Self {
        Self {
            inner,
            at,
            hits: AtomicUsize::new(0),
            cancel: AtomicBool::new(false),
        }
    }

    fn check(&self, at: Stop) -> Result<(), AppError> {
        if at == self.at && self.hits.fetch_add(1, Ordering::Relaxed) == 0 {
            return Err(AppError::new("op.cancelled").with_detail("Stopped by the test codec"));
        }
        Ok(())
    }
}

impl RestoreCodec for Stopping {
    fn name(&self) -> &str {
        self.inner.name()
    }
    fn preview_metadata(&self, db: &Connection, row: &Value) -> Result<ImportMetadata, AppError> {
        self.inner.preview_metadata(db, row)
    }
    fn supports_incoming(
        &self,
        db: &Connection,
        row: &Value,
        group: &[Value],
    ) -> Result<IncomingSupport, AppError> {
        self.inner.supports_incoming(db, row, group)
    }
    fn anchor_bindings(
        &self,
        row: &Value,
    ) -> &'static [(&'static str, &'static str, &'static str, &'static str)] {
        self.inner.anchor_bindings(row)
    }
    fn reference_targets(&self, row: &Value) -> &'static [(&'static str, &'static str)] {
        self.inner.reference_targets(row)
    }
    fn optional_reference_targets(&self, row: &Value) -> &'static [(&'static str, &'static str)] {
        self.inner.optional_reference_targets(row)
    }
    fn owned_documents(&self, row: &Value) -> &'static [&'static str] {
        self.inner.owned_documents(row)
    }
    fn import_parent(&self, row: &Value) -> Option<(&'static str, &'static str)> {
        self.inner.import_parent(row)
    }
    fn import_child_present(&self, db: &Connection, row: &Value) -> Result<Option<bool>, AppError> {
        self.inner.import_child_present(db, row)
    }
    fn import_working_version(&self, row: &Value) -> Option<(&'static str, &'static str)> {
        self.inner.import_working_version(row)
    }
    fn validate(&self, row: &Value) -> Result<(), AppError> {
        self.inner.validate(row)
    }
    fn external_objects(&self, row: &Value) -> Result<Vec<ExternalObject>, AppError> {
        self.inner.external_objects(row)
    }
    fn required_targets(&self, row: &Value) -> Result<Vec<(String, Uuid)>, AppError> {
        self.inner.required_targets(row)
    }
    fn links_receipt_key(&self) -> Option<&'static str> {
        self.inner.links_receipt_key()
    }
    fn load_links(
        &self,
        tx: &Transaction<'_>,
        rows: &[Value],
        context: Option<&ImportLoadContext>,
    ) -> Result<usize, AppError> {
        let added = self.inner.load_links(tx, rows, context)?;
        self.check(Stop::AfterLinks)?;
        if self.check(Stop::LinksCommitted).is_err() {
            self.cancel.store(true, Ordering::Relaxed);
        }
        Ok(added)
    }
    fn load(&self, tx: &Transaction<'_>, rows: &[Value]) -> Result<(), AppError> {
        self.inner.load(tx, rows)
    }
    fn load_import(
        &self,
        tx: &Transaction<'_>,
        rows: &[Value],
        context: &ImportLoadContext,
    ) -> Result<(), AppError> {
        self.check(Stop::BeforeLoad)?;
        self.inner.load_import(tx, rows, context)
    }
    fn load_import_with_replacements(
        &self,
        tx: &Transaction<'_>,
        rows: &[Value],
        replace: &BTreeSet<Uuid>,
        context: &ImportLoadContext,
    ) -> Result<(), AppError> {
        self.inner
            .load_import_with_replacements(tx, rows, replace, context)
    }
    fn matches_existing_import(
        &self,
        db: &Connection,
        row: &Value,
        context: &ImportCompareContext,
    ) -> Result<ImportComparison, AppError> {
        self.inner.matches_existing_import(db, row, context)
    }
    fn verify(&self, db: &Connection, rows: &[Value]) -> Result<(), AppError> {
        self.inner.verify(db, rows)
    }
    fn verify_import(
        &self,
        db: &Connection,
        rows: &[Value],
        context: &ImportLoadContext,
    ) -> Result<(), AppError> {
        self.inner.verify_import(db, rows, context)
    }
}

// Dừng một lần rồi chạy tiếp cùng mã việc. `stopped` đọc kho ở chỗ ngắt.
fn resume(
    f: &Fixture,
    package: &Path,
    decisions: &[(Uuid, ImportDecision)],
    at: Stop,
    stopped: impl FnOnce(),
) {
    let (idea, timeline): (Stopping, Stopping) = match at {
        // M4 đứng sau M1 theo tên, nên lô M1 đã chốt khi M4 dừng.
        Stop::BeforeLoad => (
            Stopping::new(&IdeaPackageCodec, Stop::AfterLinks),
            Stopping::new(&TimelineCodec, at),
        ),
        Stop::AfterLinks | Stop::LinksCommitted => (
            Stopping::new(&IdeaPackageCodec, at),
            Stopping::new(&TimelineCodec, at),
        ),
    };
    if at == Stop::BeforeLoad {
        idea.hits.store(1, Ordering::Relaxed);
    }
    let mut codecs = RestoreCodecRegistry::default();
    codecs.register(&idea).unwrap();
    codecs.register(&WikiPackageCodec).unwrap();
    codecs.register(&timeline).unwrap();
    let job = Uuid::new_v4();
    let run = || {
        let staged = stage_import_package(&f.vault, package, job, &codecs)?;
        let request = ImportRequest {
            decisions: decisions.iter().copied().collect(),
            allow_partial: false,
        };
        vault_import_with_cancel(&f.vault, staged, &codecs, &request, &idea.cancel)
    };
    assert_eq!(run().unwrap_err().code, "op.cancelled");
    idea.cancel.store(false, Ordering::Relaxed);
    stopped();
    let result = run().unwrap();
    assert_eq!(result.status.phase, JobPhase::Done);
    assert_eq!(
        result.status.receipt.unwrap()["unresolved_items"],
        json!([])
    );
    assert_eq!(f.number(LINKS), 1);
}

// Ca 6: ngắt sau lô của M1, và ngắt giữa bước nạp nơi dùng.
#[test]
fn a87_resumes_with_every_use() {
    let s = SceneCase::new();
    let package = s.c.package();
    for (at, scenes) in [(Stop::BeforeLoad, 0), (Stop::AfterLinks, 1)] {
        let target = Fixture::new();
        resume(&target, &package, &[], at, || {
            assert_eq!(target.number("SELECT count(*) FROM ideas"), 1);
            assert_eq!(target.number("SELECT count(*) FROM idea_uses"), 0);
            assert_eq!(target.number("SELECT count(*) FROM tl_scenes"), scenes);
        });
        assert_eq!(dump(&target), dump(&s.c.f));
    }
}

// Ca 11: chạy tiếp phải dựng lại ánh xạ cho ý đã có biên nhận.
#[test]
fn a87_resumed_story_copy_keeps_no_source_id() {
    let s = SceneCase::new();
    let source = dump(&s.c.f);
    let package = s.c.package();
    let decisions = [(s.c.story.0, ImportDecision::Copy)];
    for at in [Stop::BeforeLoad, Stop::AfterLinks] {
        let target = Fixture::new();
        let empty = dump(&target);
        resume(&target, &package, &decisions, at, || {
            assert_eq!(target.number("SELECT count(*) FROM idea_uses"), 0);
        });
        let copied = dump(&target);
        added(&empty, &copied, &source, &[]);
        assert!((&ids(&copied) & &ids(&source)).is_empty());
        let scene = get(
            &target,
            "SELECT scene_id FROM tl_scenes WHERE scene_id<>?1",
            s.scene,
        );
        let idea = get(
            &target,
            "SELECT idea_id FROM ideas WHERE idea_id<>?1",
            s.idea,
        );
        assert_eq!(
            targets(&target, idea),
            at_scene(scene, IdeaUseTargetState::Available)
        );
    }
}

// Ca 7: gói thiếu cảnh bị từ chối trước khi ghi, kể cả khi cảnh có sẵn ở kho đích.
#[test]
fn a87_rejects_a_package_without_the_scene_before_writing() {
    let (s, has_scene) = SceneCase::with_known_scene();
    let package = s.c.package();
    edit_batch(&package, "m04_tl", |record| {
        (record["kind"] != "tl_scene").then_some(record)
    });
    let missing = |error: AppError| {
        assert_eq!(error.code, "io.unreadable");
        let detail = error.detail.unwrap();
        assert!(detail.contains("Missing required target"), "{detail}");
    };
    for f in [&Fixture::new(), &has_scene] {
        let state = |sql: &str| f.number(sql);
        let marks = || {
            (
                dump(f),
                state("SELECT commit_seq FROM workspace_marks"),
                state("SELECT count(*) FROM op_jobs"),
                state("SELECT count(*) FROM op_item_results"),
                state("SELECT count(*) FROM objects"),
            )
        };
        let before = marks();
        missing(
            f.import_with_owner(&package, &restore_codecs(), &[], false)
                .unwrap_err(),
        );
        assert_eq!(marks(), before);
    }
    missing(
        Fixture::from_package_with(&package, Uuid::new_v4(), &restore_codecs())
            .err()
            .unwrap(),
    );
}

// Ca 8: ý Thư viện dùng ở Truyện, Truyện được Sao chép vào kho chưa có Truyện đó.
#[test]
fn a87_drops_a_shared_use_whose_story_is_not_here() {
    let c = Case::new();
    let scene = new_scene(&c);
    let idea = c.shared_idea();
    c.use_in(idea, scene, "tl_scene", None);
    let package = c.package();
    let target = Fixture::new();
    let copy = [(c.story.0, "copy")];
    for copies in 1..=2 {
        assert_eq!(
            import(&target, &package, &copy)["unresolved_items"],
            json!([])
        );
        assert_eq!(target.number("SELECT count(*) FROM stories"), copies);
        assert_eq!(target.number("SELECT count(*) FROM ideas"), 1);
        assert_eq!(targets(&target, idea), []);
    }
    assert_eq!(target.number(LINKS), 0);
    // Phục hồi vẫn kiểm chặt: ngữ cảnh không có trong gói là gói hỏng.
    edit_batch(&package, "m01_idea", |mut record| {
        for used in record["usages"].as_array_mut().unwrap() {
            used["context_id"] = json!(Uuid::new_v4());
        }
        Some(record)
    });
    let error = Fixture::from_package_with(&package, Uuid::new_v4(), &restore_codecs())
        .err()
        .unwrap();
    assert_eq!(error.code, "io.unreadable");
}

// Kề ca 8: kho có Truyện gốc nhưng chưa có cảnh mới; cảnh chỉ vào theo bản sao.
#[test]
fn a87_drops_a_shared_use_whose_scene_only_came_as_a_copy() {
    let c = Case::new();
    let target = Fixture::new();
    import(&target, &c.package(), &[]);
    let scene = new_scene(&c);
    let idea = c.shared_idea();
    c.use_in(idea, scene, "tl_scene", None);
    import(&target, &c.package(), &[(c.story.0, "copy")]);
    assert_eq!(target.number("SELECT count(*) FROM tl_scenes"), 1);
    // Nơi dùng ở chính Truyện gốc vẫn vào, vì Truyện gốc có ở kho này.
    assert_eq!(
        targets(&target, idea),
        [(c.story.0, "story".into(), IdeaUseTargetState::Available)]
    );
}

// Ca 9 (hồi quy, xanh trên mã cũ): nơi dùng ở Chương và ở Truyện.
#[test]
fn a87_chapter_uses_are_unchanged() {
    let c = Case::new();
    let idea = c.idea("Lá thư");
    c.use_in(idea, c.chapter, "chapter", Some(c.anchor("m01_idea")));
    c.use_in(idea, c.story.0, "story", None);
    let package = c.package();
    let target = Fixture::new();
    import(&target, &package, &[]);
    assert_eq!(dump(&target), dump(&c.f));
    assert_eq!(dump(&restored(&package)), dump(&c.f));
}

// Ca 10 (hồi quy, xanh trên mã cũ): Giữ bản máy thì nơi dùng đã gỡ hoặc đã mất ở máy không quay lại.
#[test]
fn a87_keep_local_does_not_reattach() {
    let (s, target) = SceneCase::with_known_scene();
    let package = s.c.package();
    import(&target, &package, &[]);
    let used = list_idea_uses(&target.vault, s.idea).unwrap()[0].id;
    detach_idea_use(&target.vault, OpId::new(), used, 9).unwrap();
    let detached = dump(&target);
    import(&target, &package, &[(s.idea, "keep_local")]);
    assert_eq!(dump(&target), detached);
    exec(&target, "DELETE FROM idea_uses", []);
    let removed = dump(&target);
    import(&target, &package, &[(s.idea, "keep_local")]);
    assert_eq!(dump(&target), removed);
}

const USES: &str = "SELECT count(*) FROM idea_uses";

fn use_id(f: &Fixture, idea: Uuid) -> Uuid {
    list_idea_uses(&f.vault, idea).unwrap()[0].id
}

// (ID, trạng thái dùng, đã gỡ) của từng nơi dùng.
fn use_states(f: &Fixture, idea: Uuid) -> Vec<(Uuid, String, bool)> {
    f.read(|db| {
        db.prepare(
            "SELECT use_id, use_code, detached_utc_ms IS NOT NULL FROM idea_uses
             WHERE idea_id=?1 ORDER BY use_id",
        )?
        .query_map([idea.as_bytes()], |row| {
            Ok((Uuid::from_bytes(row.get(0)?), row.get(1)?, row.get(2)?))
        })?
        .collect()
    })
}

// Ghép P-M88: Lấy bản gói một ý vừa được gắn vào cảnh chỉ có trong gói.
#[test]
fn a87_take_incoming_adds_the_use_of_a_new_scene() {
    let c = Case::new();
    let idea = c.idea("Lá thư");
    let target = Fixture::new();
    import(&target, &c.package(), &[]);
    let scene = new_scene(&c);
    attach_idea_use(&c.f.vault, OpId::new(), idea, scene, 4).unwrap();
    let package = c.package();
    // Tuyến và cảnh mới là con của Truyện nên theo lựa chọn của Truyện.
    import(
        &target,
        &package,
        &[(idea, "take_incoming"), (c.story.0, "take_incoming")],
    );
    assert_eq!(
        targets(&target, idea),
        at_scene(scene, IdeaUseTargetState::Available)
    );
    assert_eq!(dump(&target), dump(&c.f));
    // Nhập lại thì không còn gì phải chọn.
    import(&target, &package, &[]);
    assert_eq!(dump(&target), dump(&c.f));
    assert_eq!(target.number(LINKS), 1);
}

// Ghép P-M88: gói chỉ gỡ hoặc chỉ đổi trạng thái một nơi dùng, không thêm nơi nào.
#[test]
fn a87_take_incoming_counts_a_use_only_removed_or_changed() {
    for detached in [true, false] {
        let s = SceneCase::new();
        let target = Fixture::new();
        import(&target, &s.c.package(), &[]);
        let used = use_id(&s.c.f, s.idea);
        if detached {
            detach_idea_use(&s.c.f.vault, OpId::new(), used, 9).unwrap();
        } else {
            set_idea_use_code(&s.c.f.vault, OpId::new(), used, "used", 9).unwrap();
        }
        let package = s.c.package();
        import(&target, &package, &[(s.idea, "take_incoming")]);
        assert_eq!(dump(&target), dump(&s.c.f));
        assert_eq!(target.number(LINKS), 2);
        import(&target, &package, &[]);
        assert_eq!(dump(&target), dump(&s.c.f));
        assert_eq!(target.number(LINKS), 2);
    }
}

// Kề ca trên: Lấy bản gói khi nơi dùng giống hệt thì bước liên kết không ghi biên nhận.
#[test]
fn a87_take_incoming_without_use_changes_writes_no_receipt() {
    let s = SceneCase::new();
    let target = Fixture::new();
    import(&target, &s.c.package(), &[]);
    exec(&s.c.f, "UPDATE ideas SET title='Lá thư của mẹ'", []);
    import(&target, &s.c.package(), &[(s.idea, "take_incoming")]);
    assert_eq!(dump(&target), dump(&s.c.f));
    assert_eq!(target.number(LINKS), 1);
}

// Chạy tiếp sau khi bước liên kết đã chốt: việc tác giả làm giữa hai lượt không bị ghi đè.
#[test]
fn a87_resume_after_committed_links_keeps_later_edits() {
    for (decisions, first_links) in [(vec![], 0), (vec![ImportDecision::TakeIncoming], 1)] {
        let s = SceneCase::new();
        let target = Fixture::new();
        if first_links == 1 {
            import(&target, &s.c.package(), &[]);
            exec(
                &target,
                "DELETE FROM op_item_results WHERE item_key='idea_uses'",
                [],
            );
        }
        let used = use_id(&s.c.f, s.idea);
        set_idea_use_code(&s.c.f.vault, OpId::new(), used, "used", 9).unwrap();
        let decisions: Vec<_> = decisions
            .into_iter()
            .map(|choice| (s.idea, choice))
            .collect();
        resume(
            &target,
            &s.c.package(),
            &decisions,
            Stop::LinksCommitted,
            || {
                assert_eq!(target.number(LINKS), 1);
                assert_eq!(use_states(&target, s.idea), [(used, "used".into(), false)]);
                detach_idea_use(&target.vault, OpId::new(), used, 10).unwrap();
            },
        );
        assert_eq!(use_states(&target, s.idea), [(used, "used".into(), true)]);
    }
}

// Ngắt trước khi bước liên kết chốt, tác giả tự gắn ý vào đúng cảnh đó rồi chạy tiếp.
#[test]
fn a87_resume_keeps_the_use_attached_by_hand() {
    let s = SceneCase::new();
    s.c.use_in(s.idea, s.c.story.0, "story", None);
    let target = Fixture::new();
    let mut own = Uuid::nil();
    resume(&target, &s.c.package(), &[], Stop::AfterLinks, || {
        assert_eq!(target.number(USES), 0);
        attach_idea_use(&target.vault, OpId::new(), s.idea, s.scene, 8).unwrap();
        own = use_id(&target, s.idea);
        set_idea_use_code(&target.vault, OpId::new(), own, "used", 9).unwrap();
    });
    assert_eq!(target.number(USES), 2);
    let kept = use_states(&target, s.idea)
        .into_iter()
        .find(|used| used.0 == own);
    assert_eq!(kept, Some((own, "used".into(), false)));
}
