//! Nghiệm thu P-A84 qua IPC: một danh sách điểm nối cho mọi lệnh, và lượt xét lại sau khi nhập.
use std::{
    any::Any,
    cell::{Cell, RefCell},
};

use lilikan_core::{
    common::{
        error::AppError,
        id::{ChapterId, ContextId, OpId, StoryId},
    },
    contracts::scene_change::{SceneChange, SceneChangeHook},
    foundation::{
        n1_vault::{
            package::{CaptureRequest, HistoryPolicy, PackageScope, capture_package},
            storage::DbFile,
        },
        n2_library::{
            NarrativeChange, NarrativeChangeHook, NarrativeKind, VolumeLifecycleAction,
            VolumeLifecycleHook, VolumeLifecycleOperation, VolumePlacement,
        },
        n6_framework::configuration::{CfgModuleSetReq, ModuleChange, ScopeTarget, cfg_module_set},
    },
    modules::{
        m02_wiki::{
            WikiReadProvider,
            profile::{NewProfile, create_profile},
        },
        m04_tl::TimelineReadProvider,
        m05_cal::{MarkJson, SceneTimeInput, set_scene_time},
        m06_prop::{
            CreateProposition, NarrativePlace, Recipient, TurnContent, TurnKind, TurnSubject,
            create_proposition, create_turn,
        },
        m07_facts::{Bound, Facts},
    },
};
use rusqlite::{Transaction, types::Value as Stored};

use super::*;
use crate::{state::utc_now_ms, vault::recheck_stories};

mod calendar;
mod chapter_split;
mod draft_references;
mod later_backup;
mod places;
mod proposition;
mod recheck;
mod settled;
mod source;
mod story_archive;

thread_local! {
    static CALLS: RefCell<Vec<String>> = const { RefCell::new(vec![]) };
    static FAILS: Cell<bool> = const { Cell::new(false) };
    /// Các việc đang mở lúc điểm nối lỗi được gọi, để biết mô-đun đứng trước đã ghi.
    static OPEN_AT_FAILURE: RefCell<Option<String>> = const { RefCell::new(None) };
    /// Thứ tự kể ở lần gọi trước và lần gọi sau của mỗi lượt đổi mạch kể.
    static ORDERS: RefCell<Vec<(String, String)>> = const { RefCell::new(vec![]) };
}

/// Khóa của mọi Chương rồi mọi cảnh, theo thứ tự.
const ORDER: &str = "SELECT coalesce(group_concat(hex(id)),'') FROM (
    SELECT id FROM (SELECT 0 part,sort_key place,chapter_id id FROM chapter_placements
                    UNION ALL SELECT 1,plan_sort_key,scene_id FROM tl_scenes)
    ORDER BY part,place,id)";

/// Mọi việc đang mở trong một chuỗi. So danh sách, không so số lượng: một lượt có thể vừa mở vừa đóng việc.
const OPEN_WORK: &str = "SELECT coalesce(group_concat(source_part||dedupe_key||payload,char(10)
    ORDER BY source_part,dedupe_key),'') FROM review_queue WHERE state='open'";

/// Điểm nối cuối danh sách: ghi lại lời gọi, hoặc trả lỗi khi ca thử yêu cầu.
/// Lệnh đồng bộ chạy ngay trên luồng gọi nên mỗi ca có sổ riêng.
pub(crate) struct Probe;

impl Probe {
    fn record(tx: &Transaction<'_>, call: String) -> Result<(), AppError> {
        if FAILS.get() {
            OPEN_AT_FAILURE.set(Some(tx.query_row(OPEN_WORK, [], |row| row.get(0))?));
            return Err(AppError::new("db.busy").with_detail("probe"));
        }
        CALLS.with_borrow_mut(|calls| calls.push(call));
        Ok(())
    }
    fn order(tx: &Transaction<'_>) -> Result<String, AppError> {
        Ok(tx.query_row(ORDER, [], |row| row.get(0))?)
    }
    fn keep(tx: &Transaction<'_>) -> Result<Option<Box<dyn Any>>, AppError> {
        Ok(Some(Box::new(Self::order(tx)?)))
    }
    fn compare(tx: &Transaction<'_>, held: Option<Box<dyn Any>>) -> Result<(), AppError> {
        let old = held.and_then(|held| held.downcast::<String>().ok());
        let old = *old.expect("the first call kept the order");
        let new = Self::order(tx)?;
        ORDERS.with_borrow_mut(|orders| orders.push((old, new)));
        Ok(())
    }
}
impl VolumeLifecycleHook for Probe {
    fn apply(
        &self,
        tx: &Transaction<'_>,
        operation: &VolumeLifecycleOperation<'_>,
    ) -> Result<Vec<VolumePlacement>, AppError> {
        let action = match operation.action {
            VolumeLifecycleAction::Delete => "delete",
            VolumeLifecycleAction::Archive => "archive",
            VolumeLifecycleAction::UndoDelete { .. } => "undo_delete",
            VolumeLifecycleAction::Restore { .. } => "restore",
        };
        Self::record(tx, format!("volume {action} {}", operation.volume_id.0))?;
        Ok(vec![])
    }
}
impl NarrativeChangeHook for Probe {
    fn before(
        &self,
        tx: &Transaction<'_>,
        _: ContextId,
        _: &[ChapterId],
    ) -> Result<Option<Box<dyn Any>>, AppError> {
        Self::keep(tx)
    }
    fn apply_after(
        &self,
        tx: &Transaction<'_>,
        change: &NarrativeChange,
        held: Option<Box<dyn Any>>,
    ) -> Result<(), AppError> {
        Self::compare(tx, held)?;
        NarrativeChangeHook::apply(self, tx, change)
    }
    fn apply(&self, tx: &Transaction<'_>, change: &NarrativeChange) -> Result<(), AppError> {
        let (kind, ids) = match &change.kind {
            NarrativeKind::Moved(ids) => ("moved", ids),
            NarrativeKind::Archived(ids) => ("archived", ids),
            NarrativeKind::Restored(ids) => ("restored", ids),
        };
        let ids: Vec<_> = ids.iter().map(|id| id.0).collect();
        Self::record(tx, narrative(kind, &ids))
    }
}
impl SceneChangeHook for Probe {
    fn before(&self, tx: &Transaction<'_>, _: ContextId) -> Result<Option<Box<dyn Any>>, AppError> {
        Self::keep(tx)
    }
    fn apply_after(
        &self,
        tx: &Transaction<'_>,
        change: &SceneChange<'_>,
        held: Option<Box<dyn Any>>,
    ) -> Result<(), AppError> {
        Self::compare(tx, held)?;
        SceneChangeHook::apply(self, tx, change)
    }
    fn apply(&self, tx: &Transaction<'_>, change: &SceneChange<'_>) -> Result<(), AppError> {
        Self::record(tx, format!("scene {:?}", change.scenes))
    }
}

fn narrative(kind: &str, ids: &[Uuid]) -> String {
    format!("{kind} {ids:?}")
}
fn calls() -> Vec<String> {
    CALLS.take()
}
fn id(value: &Value) -> Uuid {
    serde_json::from_value(value.clone()).unwrap()
}

const FEATURES: [&str; 6] = [
    "wiki.prof",
    "wiki.time",
    "wiki.prop",
    "tl.lin",
    "tl.world",
    "tl.cal",
];

/// Chỗ của mệnh đề và lượt: cảnh nếu có, không thì cả Chương.
fn narrative_place(chapter: Uuid, scene: Option<Uuid>) -> NarrativePlace {
    let chapter = ChapterId(chapter);
    scene.map_or(NarrativePlace::Chapter(chapter), |scene_id| {
        NarrativePlace::Scene {
            chapter_id: Some(chapter),
            scene_id,
        }
    })
}

/// Năm Chương, ba Chương sau ở Quyển. Chương 2 và 3 mỗi Chương một cảnh có bản văn.
/// Mệnh đề bắt đầu ở Chương 1, có lượt ở cảnh của Chương 3 và ở Chương 2.
/// Hạnh có một dữ kiện từ Chương 2 tới Chương 4. Cảnh của Chương 2 có giờ đầu.
struct Case {
    app: Harness,
    story: StoryId,
    context: ContextId,
    volume: Uuid,
    chapters: Vec<Uuid>,
    scenes: Vec<Uuid>,
    root: tempfile::TempDir,
}

impl Case {
    fn new() -> Self {
        let root = tempfile::tempdir().unwrap();
        let folder = root.path().join("vault");
        std::fs::create_dir(&folder).unwrap();
        let app = Harness::with_picker(&root.path().join("data"), Some(folder));
        app.open_vault();
        let mut case = Self::story_in(app, root);
        case.modules();
        calls();
        case
    }

    /// Truyện với Chương, Quyển và cảnh, chưa có dữ liệu của M5, M6, M7.
    fn story_in(app: Harness, root: tempfile::TempDir) -> Self {
        let story = app.call("lib_story_create", json!({"op_id":op()}))["story_id"].clone();
        let context = app.call("lib_story_get", json!({"story_id":story}))["context_id"].clone();
        let volume =
            app.call("lib_volume_create", json!({"op_id":op(),"story_id":story}))["volume_id"]
                .clone();
        let mut case = Self {
            story: StoryId(id(&story)),
            context: ContextId(id(&context)),
            volume: id(&volume),
            chapters: vec![],
            scenes: vec![],
            app,
            root,
        };
        for feature in FEATURES {
            case.switch(feature, true);
        }
        for number in 1..=5 {
            let chapter = case.app.call(
                "lib_chapter_create",
                json!({"op_id":op(),"story_id":story,"context_id":null,
                       "volume_id":(number > 2).then_some(&volume)}),
            );
            case.chapters.push(id(&chapter["chapter_id"]));
            // Chương trống chưa có tên được dùng lại ở lần tạo kế.
            case.app.call(
                "lib_chapter_update",
                json!({"op_id":op(),"story_id":story,"chapter_id":chapter["chapter_id"],
                       "title":format!("Chương {number}")}),
            );
            if matches!(number, 2 | 3) {
                let scene = case.scene(&chapter["doc_id"]);
                case.scenes.push(scene);
            }
        }
        case
    }

    /// Lưu một đoạn cho Doc rồi tạo cảnh từ đoạn đó.
    fn scene(&self, doc: &Value) -> Uuid {
        let place = json!({"context_id":self.context,"doc_id":doc,"pane_id":PANE_ID,
            "is_main_pane":true,"workspace_key":WORKSPACE_KEY});
        let revision = self.app.call("ed_doc_open", place)["revision_id"].clone();
        let saved = self.app.call(
            "ed_doc_save",
            json!({"op_id":op(),"context_id":self.context,"doc_id":doc,"pane_id":PANE_ID,
                "expected_rev":revision,"save_kind":"manual","content":text_content("Bến đò.")}),
        );
        self.scene_at(doc, &saved["revision_id"])
    }

    fn scene_at(&self, doc: &Value, revision: &Value) -> Uuid {
        let made = self.app.call(
            "tl_scene_create_from_text",
            self.scene_request(doc, revision),
        );
        id(&made["scene_id"])
    }

    fn scene_request(&self, doc: &Value, revision: &Value) -> Value {
        json!({"op_id":op(),"context_id":self.context,"doc_id":doc,"revision_id":revision,
            "start":{"paragraph_id":"p-mo-dau","offset":0},
            "end":{"paragraph_id":"p-viet","offset":3},
            "timeline_name":"Mạch","fields":{"title":"Cảnh"}})
    }

    /// Doc chính của Chương.
    fn doc(&self, chapter: Uuid) -> Value {
        json!(Uuid::from_bytes(self.write(|tx| {
            Ok(tx.query_row(
                "SELECT doc_id FROM chapter_docs WHERE chapter_id=?1 AND role_code='main'",
                [chapter.as_bytes()],
                |row| row.get(0),
            )?)
        })))
    }

    fn revision(&self, doc: &Value) -> Value {
        let place = json!({"context_id":self.context,"doc_id":doc,"pane_id":PANE_ID,
            "is_main_pane":true,"workspace_key":WORKSPACE_KEY});
        self.app.call("ed_doc_open", place)["revision_id"].clone()
    }

    fn modules(&mut self) {
        let turn = |chapter: usize, scene| TurnContent {
            kind: TurnKind::Witness,
            place: narrative_place(self.chapters[chapter], scene),
            sort: None,
            from: vec![],
            to: vec![Recipient {
                subject: TurnSubject::Reader,
                reaction: None,
            }],
            answer: None,
            implication: None,
            quote: String::new(),
        };
        let proposition = self.proposition(self.chapters[0], None);
        self.turn(proposition, &turn(2, Some(self.scenes[1])));
        self.turn(proposition, &turn(1, None));
        self.fact("Nhà ven sông", 1, 3);
        self.write(|tx| {
            let time = SceneTimeInput {
                start: Some(MarkJson(json!(["w", 0]))),
                ..Default::default()
            };
            let scene = self.scenes[0];
            set_scene_time(
                tx,
                &TimelineReadProvider,
                self.context,
                scene,
                Some(time),
                5,
            )
            .map(|_| ())
        });
    }

    fn proposition(&self, chapter: Uuid, scene: Option<Uuid>) -> Uuid {
        let request = CreateProposition {
            op_id: OpId::new(),
            context_id: self.context,
            question: format!("Ai đốt nhà {}?", op()),
            note: String::new(),
            start: narrative_place(chapter, scene),
            answers: vec!["Lão Lục".into()],
            participants: vec![],
        };
        create_proposition(
            &self.vault(),
            &WikiReadProvider,
            &TimelineReadProvider,
            &request,
            5,
        )
        .unwrap()
    }

    fn turn(&self, proposition: Uuid, content: &TurnContent) {
        let (vault, op) = (self.vault(), OpId::new());
        create_turn(
            &vault,
            &WikiReadProvider,
            &TimelineReadProvider,
            self.context,
            proposition,
            op,
            content,
        )
        .unwrap();
    }

    /// Dữ kiện của một hồ sơ mới, từ Chương `start` tới Chương `end` (đếm từ 0).
    fn fact(&self, value: &str, start: usize, end: usize) -> Uuid {
        let profile = NewProfile {
            op_id: OpId::new(),
            scope_id: self.story.0,
            title: "Hạnh",
            type_codes: &[],
        };
        let profile = create_profile(&self.vault(), &profile, 5).unwrap();
        self.record(profile, value, start, end);
        profile
    }

    fn record(&self, profile_id: Uuid, value: &str, start: usize, end: usize) {
        let bound = |i: usize| Bound::Chapter(ChapterId(self.chapters[i]));
        self.write(|tx| {
            let facts = Facts {
                tx,
                timeline: &TimelineReadProvider,
                wiki: &WikiReadProvider,
                context_id: self.context,
                profile_id,
                attribute_code: "home",
            };
            let value = json!(value).to_string();
            facts
                .record_span(OpId::new(), &value, bound(start), bound(end), 5)
                .map(|_| ())
        });
    }

    fn vault(&self) -> Vault {
        self.app.state().session().unwrap().vault.clone()
    }
    fn write<T>(&self, action: impl FnOnce(&Transaction<'_>) -> Result<T, AppError>) -> T {
        self.vault().write(DbFile::Workspace, action).unwrap()
    }
    fn sql(&self, batch: &str) {
        self.write(|tx| Ok(tx.execute_batch(batch)?));
    }
    fn switch(&self, feature: &str, on: bool) {
        let request = CfgModuleSetReq {
            op_id: OpId::new(),
            target: ScopeTarget::Story(self.story),
            change: ModuleChange::Feature {
                feature_key: feature.into(),
                enabled: on.into(),
            },
        };
        cfg_module_set(&self.vault(), request, 1).unwrap();
    }

    fn rows(&self, sql: &str) -> Vec<Vec<Stored>> {
        self.vault()
            .read(DbFile::Workspace, |conn| {
                let mut query = conn.prepare(sql)?;
                let count = query.column_count();
                let rows = query.query_map([], |row| (0..count).map(|i| row.get(i)).collect())?;
                Ok(rows.collect::<Result<_, _>>()?)
            })
            .unwrap()
    }
    fn number(&self, sql: &str) -> i64 {
        match self.rows(sql)[0][0] {
            Stored::Integer(number) => number,
            ref other => panic!("{other:?}"),
        }
    }
    /// Mọi bảng mà một lượt dời, Lưu trữ có thể chạm.
    fn dump(&self) -> Vec<Vec<Stored>> {
        [
            "objects",
            "chapter_placements",
            "tl_scenes",
            "prop_turns",
            "prop_propositions",
            "review_queue",
            "structure_ops",
            "archive_ops",
            "volumes",
        ]
        .iter()
        .flat_map(|table| self.rows(&format!("SELECT * FROM {table} ORDER BY 1,2")))
        .collect()
    }
    /// Việc đang mở: mô-đun, lý do.
    fn open(&self) -> Vec<Vec<Stored>> {
        self.rows(
            "SELECT source_part,dedupe_key,coalesce(json_extract(payload,'$.reason'),
                json_extract(payload,'$.orphan_code'),json_extract(payload,'$.missing'))
             FROM review_queue WHERE state='open' ORDER BY 1,2",
        )
    }
    fn open_in(&self, part: &str) -> i64 {
        self.number(&format!(
            "SELECT count(*) FROM review_queue WHERE state='open' AND source_part='{part}'"
        ))
    }

    /// Gọi lệnh hai lần cùng `op_id`. Lần hai không báo thêm. Trả các lời báo của lần đầu.
    fn twice(&self, command: &str, request: Value) -> Vec<String> {
        self.app.call(command, request.clone());
        let first = calls();
        self.app.call(command, request);
        assert_eq!(calls(), Vec::<String>::new(), "{command}");
        first
    }
    fn on_scene(&self, scene: Uuid) -> Value {
        json!({"op_id":op(),"context_id":self.context,"scene_id":scene})
    }
    fn archive(&self, object: Uuid) -> Value {
        json!({"op_id":op(),"object_id":object,"undo_of_op_id":null})
    }
    fn restore(&self, object: Uuid) -> Value {
        json!({"op_id":op(),"object_id":object,"outside_volume":false})
    }
    fn delete_volume(&self, mode: &str) -> Value {
        json!({"op_id":op(),"story_id":self.story,"volume_id":self.volume,"mode":mode})
    }
    fn move_chapter(&self, chapter: Uuid, volume: Option<Uuid>, before: Option<Uuid>) -> Value {
        json!({"op_id":op(),"story_id":self.story,"context_id":null,"chapter_id":chapter,
            "volume_id":volume,"before_chapter_id":before})
    }
}

// Nghiệm thu P-A84: ca 1, 3, 5.
#[test]
fn every_archive_and_restore_is_reported_once() {
    let c = Case::new();
    let (scene, chapter) = (c.scenes[1], c.chapters[1]);
    let scene_call = [format!("scene {:?}", [scene])];
    assert_eq!(c.twice("tl_scene_archive", c.on_scene(scene)), scene_call);
    assert_eq!(c.twice("tl_scene_restore", c.on_scene(scene)), scene_call);
    assert_eq!(
        c.twice("vault_archive", c.archive(chapter)),
        [narrative("archived", &[chapter])]
    );
    let restored = c.restore(chapter);
    assert_eq!(
        c.twice("vault_restore", restored.clone()),
        [narrative("restored", &[chapter])]
    );
    let mut undo = c.archive(chapter);
    undo["undo_of_op_id"] = restored["op_id"].clone();
    assert_eq!(
        c.twice("vault_archive", undo),
        [narrative("archived", &[chapter])]
    );
    c.app.call("vault_restore", c.restore(chapter));
    calls();

    let inside = &c.chapters[2..];
    let archived = [
        format!("volume archive {}", c.volume),
        narrative("archived", inside),
    ];
    assert_eq!(
        c.twice("lib_volume_delete", c.delete_volume("archive")),
        archived
    );
    let restored = c.restore(c.volume);
    assert_eq!(
        c.twice("vault_restore", restored.clone()),
        [
            format!("volume restore {}", c.volume),
            narrative("restored", inside),
        ]
    );
    let mut undo = c.archive(c.volume);
    undo["undo_of_op_id"] = restored["op_id"].clone();
    assert_eq!(c.twice("vault_archive", undo), archived);
    c.app.call("vault_restore", c.restore(c.volume));
    calls();
    assert_eq!(
        c.twice("lib_volume_delete", c.delete_volume("move_to_story")),
        [format!("volume delete {}", c.volume)]
    );
}

// Nghiệm thu P-E65: cảnh tạo từ vùng chọn cũng báo mô-đun, nên có ngay việc «thiếu giờ».
#[test]
fn a_scene_from_text_is_reported_once_and_misses_its_time() {
    let c = Case::new();
    let doc = c.doc(c.chapters[2]);
    let revision = c.revision(&doc);
    let before = c.open_in("m05_cal");
    let request = c.scene_request(&doc, &revision);
    let scene = id(&request["op_id"]);
    assert_eq!(
        c.twice("tl_scene_create_from_text", request),
        [format!("scene {:?}", [scene])]
    );
    assert_eq!(c.open_in("m05_cal"), before + 1);
}

// Nghiệm thu P-A84: ca 2.
#[test]
fn moves_are_reported_only_when_the_order_changes() {
    let c = Case::new();
    let [one, two, three, four, five] = c.chapters[..] else {
        unreachable!()
    };
    let volume = Some(c.volume);
    // Trong Quyển, rồi từ ngoài vào Quyển.
    for (chapter, before) in [(five, three), (one, four)] {
        assert_eq!(
            c.twice(
                "lib_chapter_move",
                c.move_chapter(chapter, volume, Some(before))
            ),
            [narrative("moved", &[chapter])]
        );
    }
    // Đang là Hai, Năm, Ba, Một, Bốn. Đổi Quyển mà thứ tự giữ nguyên.
    let same = c.move_chapter(two, volume, Some(five));
    assert_eq!(c.twice("lib_chapter_move", same), Vec::<String>::new());

    let list = c.app.call(
        "lib_chapter_list",
        json!({"story_id":c.story,"context_id":null,"scope":"story","volume_id":null}),
    );
    let gathered = [two, three, four];
    let gather = json!({"op_id":op(),"story_id":c.story,"context_id":c.context,
        "stamp":list["stamp"],"volume":{"kind":"new"},
        "moves":gathered.map(|id| json!({"chapter_id":id,"before_chapter_id":null}))});
    let report = c.twice("lib_chapters_move", gather.clone());
    assert_eq!(report.len(), 1, "{report:?}");
    assert!(report[0].starts_with("moved "), "{report:?}");
    let undo = json!({"op_id":op(),"move_op_id":gather["op_id"]});
    let report = c.twice("lib_chapters_move_undo", undo);
    assert_eq!(report.len(), 1, "{report:?}");
    assert!(report[0].starts_with("moved "), "{report:?}");
}

fn witness(chapter: Uuid, scene: Uuid) -> TurnContent {
    TurnContent {
        kind: TurnKind::Witness,
        place: narrative_place(chapter, Some(scene)),
        sort: None,
        from: vec![],
        to: vec![Recipient {
            subject: TurnSubject::Reader,
            reaction: None,
        }],
        answer: None,
        implication: None,
        quote: String::new(),
    }
}

/// Hai cảnh cùng đoạn ở Chương 2: cảnh có sẵn và cảnh mới. Lượt ở cảnh mới, mệnh đề bắt đầu ở cảnh có sẵn.
fn twin_scenes(c: &Case) -> (Uuid, Uuid) {
    let doc = c.doc(c.chapters[1]);
    let second = c.scene_at(&doc, &c.revision(&doc));
    let proposition = c.proposition(c.chapters[1], Some(c.scenes[0]));
    let content = witness(c.chapters[1], second);
    c.turn(proposition, &content);
    calls();
    (c.scenes[0], second)
}

// Nghiệm thu P-A84: ca 2 (cảnh), 11. Trước đây lượt dời truyền giờ 0.
#[test]
fn a_moved_scene_opens_work_with_the_time_of_the_move() {
    let c = Case::new();
    let (first, second) = twin_scenes(&c);
    let before = utc_now_ms().unwrap();
    let mut request = c.on_scene(second);
    request["position"] = json!({"volume_id":null,"before_scene_id":first});
    c.app.call("tl_scene_move", request.clone());
    assert_eq!(calls(), [format!("scene {:?}", [second])]);
    let created = c.number(
        "SELECT created_utc_ms FROM review_queue WHERE source_part='m06_prop' AND state='open'
         AND json_extract(payload,'$.orphan_code')='scene_moved'",
    );
    assert!(
        (before..=utc_now_ms().unwrap()).contains(&created),
        "{created}"
    );
    // Dời tới đúng chỗ đang đứng: thứ tự kể không đổi.
    request["op_id"] = json!(op());
    c.app.call("tl_scene_move", request);
    assert_eq!(calls(), Vec::<String>::new());
}

// Nghiệm thu P-F82: ca 14b. Lượt của hai mệnh đề mất chỗ vì mười cảnh cùng đi; gửi từng cảnh thì các mô-đun được gọi
// mười lần, mỗi lần với một thứ tự dở dang.
#[test]
fn ten_scenes_moved_at_once_are_judged_by_the_last_order() {
    let c = Case::new();
    let doc = c.doc(c.chapters[1]);
    let first = c.scenes[0];
    let later: Vec<_> = (0..10)
        .map(|_| c.scene_at(&doc, &c.revision(&doc)))
        .collect();
    for &scene in &later[..2] {
        let proposition = c.proposition(c.chapters[1], Some(first));
        c.turn(proposition, &witness(c.chapters[1], scene));
    }
    calls();
    let before = c.open_in("m06_prop");
    let moves = |before: Option<Uuid>| {
        later
            .iter()
            .map(|scene| {
                json!({"scene_id":scene,"position":{"volume_id":null,"before_scene_id":before}})
            })
            .collect::<Vec<_>>()
    };
    let request = |moves: Value| json!({"op_id":op(),"context_id":c.context,"moves":moves});
    assert_eq!(
        c.twice("tl_scenes_move", request(json!(moves(Some(first))))),
        [format!("scene {later:?}")]
    );
    assert_eq!(c.open_in("m06_prop"), before + 2);
    assert_eq!(
        c.twice("tl_scenes_move", request(json!(moves(None)))),
        [format!("scene {later:?}")]
    );
    assert_eq!(c.open_in("m06_prop"), before);
}

// Nghiệm thu P-G62 qua IPC: ca 1, 3 đọc được thứ tự cũ rồi thứ tự mới; ca 1b đổi chỗ Quyển không
// gọi mô-đun nào.
#[test]
fn modules_see_the_order_before_and_after_a_command() {
    let c = Case::new();
    let (first, second) = twin_scenes(&c);
    let order = || c.write(Probe::order);
    let mut scene_move = c.on_scene(second);
    scene_move["position"] = json!({"volume_id":null,"before_scene_id":first});
    let chapter_move = c.move_chapter(c.chapters[3], Some(c.volume), Some(c.chapters[1]));
    for (command, request) in [
        ("lib_chapter_move", chapter_move),
        ("tl_scene_move", scene_move),
        ("vault_archive", c.archive(c.chapters[0])),
    ] {
        ORDERS.take();
        let old = order();
        c.twice(command, request);
        assert_eq!(ORDERS.take(), [(old.clone(), order())], "{command}");
        assert_eq!(old == order(), command == "vault_archive", "{command}");
    }

    let other = c.app.call(
        "lib_volume_create",
        json!({"op_id":op(),"story_id":c.story}),
    );
    calls();
    let request = json!({"op_id":op(),"story_id":c.story,"volume_id":other["volume_id"],
        "before_volume_id":c.volume});
    assert_eq!(c.twice("lib_volume_move", request), Vec::<String>::new());
    assert_eq!(ORDERS.take(), []);
}

// Nghiệm thu P-A84: ca 6.
#[test]
fn archiving_a_scene_updates_turns_and_scene_times() {
    let c = Case::new();
    let before = c.open();
    // Cảnh 1 thiếu giờ cuối vì cảnh 2 chưa có giờ, cảnh 2 thiếu giờ đầu.
    assert_eq!(c.open_in("m05_cal"), 2);
    let lost = "SELECT count(*) FROM prop_turns WHERE orphan_code='scene_deleted'";
    c.app.call("tl_scene_archive", c.on_scene(c.scenes[1]));
    assert_eq!((c.number(lost), c.open_in("m06_prop")), (1, 1));
    assert_eq!(c.open_in("m05_cal"), 0);
    c.app.call("tl_scene_restore", c.on_scene(c.scenes[1]));
    assert_eq!(c.number(lost), 0);
    assert_eq!(c.open(), before);

    // Lưu trữ cả Quyển: M6 mất Chương của lượt, M7 mất biên cuối của dữ kiện.
    c.app.call("lib_volume_delete", c.delete_volume("archive"));
    assert_eq!((c.open_in("m06_prop"), c.open_in("m07_moc")), (1, 1));
    c.app.call("vault_restore", c.restore(c.volume));
    assert_eq!(c.open(), before);
}

// Nghiệm thu P-A84: ca 4. Điểm nối cuối lỗi sau khi M5, M6, M7 đã ghi.
#[test]
fn a_failing_hook_undoes_the_whole_command() {
    let c = Case::new();
    let open_work = || c.write(|tx| Ok(tx.query_row(OPEN_WORK, [], |r| r.get::<_, String>(0))?));
    let (first, second) = twin_scenes(&c);
    let mut scene_move = c.on_scene(second);
    scene_move["position"] = json!({"volume_id":null,"before_scene_id":first});
    let work = open_work();
    let check = |command: &str, request: Value, wrote: bool| {
        let before = c.dump();
        FAILS.set(true);
        let error = c.app.invoke(command, request).unwrap_err();
        FAILS.set(false);
        assert_eq!(error["code"], "db.busy", "{command}");
        let at_failure = OPEN_AT_FAILURE.take().expect(command);
        assert_eq!(at_failure != work, wrote, "{command}");
        assert_eq!(c.dump(), before, "{command}");
    };
    check("tl_scene_move", scene_move, true);
    check("tl_scene_archive", c.on_scene(c.scenes[1]), true);
    check("vault_archive", c.archive(c.chapters[1]), true);
    // Dữ kiện từ Chương 2 tới Chương 4 thành rỗng khi Chương 2 ra cuối.
    let last = c.move_chapter(c.chapters[1], None, None);
    check("lib_chapter_move", last, true);
    // Nhóm Quyển chạy trước mạch kể nên chưa mô-đun nào mở việc.
    check("lib_volume_delete", c.delete_volume("archive"), false);
    calls();

    c.app.call("tl_scene_archive", c.on_scene(c.scenes[1]));
    c.app.call("vault_archive", c.archive(c.chapters[1]));
    let work = open_work();
    for (command, request) in [
        ("tl_scene_restore", c.on_scene(c.scenes[1])),
        ("vault_restore", c.restore(c.chapters[1])),
    ] {
        let before = c.dump();
        FAILS.set(true);
        let error = c.app.invoke(command, request).unwrap_err();
        FAILS.set(false);
        assert_eq!(error["code"], "db.busy", "{command}");
        assert_ne!(OPEN_AT_FAILURE.take().expect(command), work, "{command}");
        assert_eq!(c.dump(), before, "{command}");
    }
}

// Nghiệm thu P-A84: ca 9. Mệnh đề tắt vẫn giữ đúng mã, không mở việc.
#[test]
fn a_module_that_is_off_follows_its_own_rule() {
    let c = Case::new();
    c.switch("wiki.prop", false);
    c.app.call("tl_scene_archive", c.on_scene(c.scenes[1]));
    assert_eq!(
        c.number("SELECT count(*) FROM prop_turns WHERE orphan_code='scene_deleted'"),
        1
    );
    assert_eq!(c.open_in("m06_prop"), 0);
}
