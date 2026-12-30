//! Nghiệm thu P-A72 trên kho thật, tạo việc bằng đường gửi của N2.
use super::*;
use crate::common::{error::AppError, id::ContextId};
use crate::foundation::n6_framework::configuration::{
    CfgModuleSetReq, ModuleChange, ModuleLevel, ScopeTarget, cfg_module_set,
};

struct Queue {
    db: TestVault,
    scope: StoryId,
    ctx: ContextId,
    scene: Uuid,
    anchor: Uuid,
    id: Uuid,
}

impl Queue {
    fn new() -> Self {
        let db = TestVault::new();
        let scope = story(db.vault());
        let scene = Uuid::new_v4();
        let anchor = Uuid::new_v4();
        let (ctx, id) = db
            .vault()
            .write(DbFile::Workspace, |tx| {
                let ctx = storage::story_context(tx, scope, None)?;
                tx.execute("UPDATE stories SET title='A'", [])?;
                tx.execute(
                    "INSERT INTO objects(object_id,kind,owner_part,owner_scope_id,
                                     created_utc_ms,updated_utc_ms)
                 VALUES(?1,'tl_scene','m04_tl',?2,1,1)",
                    params![scene.as_bytes(), scope.to_bytes()],
                )?;
                tx.execute(
                    "INSERT INTO tl_scenes(context_id,scene_id,title,created_utc_ms)
                 VALUES(?1,?2,'S',1)",
                    params![ctx.to_bytes(), scene.as_bytes()],
                )?;
                review::enqueue_anchor_relink(tx, scope.0, ctx, anchor, scene, 1)?;
                let id = tx.query_row("SELECT item_id FROM review_queue", [], |r| r.get(0))?;
                Ok((ctx, Uuid::from_bytes(id)))
            })
            .unwrap();
        Self {
            db,
            scope,
            ctx,
            scene,
            anchor,
            id,
        }
    }
    fn sql(&self, s: &str) {
        self.db
            .vault()
            .write(DbFile::Workspace, |tx| {
                tx.execute_batch(s)?;
                Ok(())
            })
            .unwrap()
    }
    fn list(&self, extra: Value) -> Value {
        let mut req = json!({"state":"open","limit":24});
        req.as_object_mut()
            .unwrap()
            .extend(extra.as_object().unwrap().clone());
        read(self.db.vault(), req)
    }
    fn change(&self, expected: &str, state: &str, now: i64) -> Result<Value, AppError> {
        change(
            self.db.vault(),
            json!({"op_id":self.anchor,"item_id":self.id,"expected_state":expected,"state":state}),
            now,
        )
    }
}

fn read(vault: &Vault, req: Value) -> Value {
    let page = lib_review_list(
        vault,
        serde_json::from_value(req).unwrap(),
        &[&TestNames("tl_scene"), &TestNames("wiki_profile")],
        &[],
    )
    .unwrap();
    serde_json::to_value(page).unwrap()
}
fn change(vault: &Vault, req: Value, now: i64) -> Result<Value, AppError> {
    let result = lib_review_resolve(vault, serde_json::from_value(req).unwrap(), now, &[], &[])?;
    Ok(serde_json::to_value(result.item).unwrap())
}

struct TestNames(&'static str);
impl ReviewTargetNames for TestNames {
    fn kind(&self) -> &str {
        self.0
    }
    fn titles(
        &self,
        conn: &rusqlite::Connection,
        targets: &[ReviewTarget],
    ) -> Result<ReviewTitles, AppError> {
        let sql = match self.0 {
            "tl_scene" => {
                "SELECT ctx,id,title FROM targets JOIN tl_scenes ON context_id=ctx AND scene_id=id"
            }
            "wiki_profile" => {
                "SELECT ctx,id,title FROM targets JOIN wiki_profiles ON profile_id=id"
            }
            _ => return Err(AppError::new("io.unreadable")),
        };
        review_titles(conn, targets, sql)
    }
}
fn add_wiki(vault: &Vault, scope: Uuid) {
    vault.write(DbFile::Workspace, |tx| {
        let owner=Uuid::new_v4();
        tx.execute(
            "INSERT INTO objects(object_id,kind,owner_part,owner_scope_id,created_utc_ms,updated_utc_ms)
             VALUES(?1,'wiki_profile','m02_wiki',?2,1,1)",
            params![owner.as_bytes(),scope.as_bytes()],
        )?;
        tx.execute(
            "INSERT INTO wiki_profiles(profile_id,title,created_utc_ms,updated_utc_ms)
             VALUES(?1,'P',1,1)",[owner.as_bytes()],
        )?;
        let item = review::WikiRefReview{
            scope_id:scope,owner_id:owner,attribute_id:Uuid::new_v4(),
            purged_profile_id:Uuid::new_v4(),referenced_profiles:&[]
        };
        review::enqueue_wiki_ref_review(tx,&item,2)
    }).unwrap();
}

#[test]
// Nghiệm thu P-A72 ca 1.
fn reopen_persists_both_sources() {
    let mut q = Queue::new();
    add_wiki(q.db.vault(), q.scope.0);
    q.db.reopen();
    let page = q.list(json!({}));
    let items = page["items"].as_array().unwrap();
    assert_eq!(items.len(), 2);
    assert_eq!(items[0]["target_title"], "P");
    assert!(items[0]["payload"]["attribute_id"].is_string());
    assert_eq!(items[1]["target_title"], "S");
    assert!(items.iter().all(|i| i["story_title"] == "A"));
    assert_eq!(
        q.list(json!({"item_kinds":["anchor_relink"]}))["items"]
            .as_array()
            .unwrap()
            .len(),
        1
    );
    q.change("open", "dismissed", 3).unwrap();
    q.db.reopen();
    assert_eq!(q.list(json!({}))["items"].as_array().unwrap().len(), 1);
    assert_eq!(
        q.list(json!({"state":"dismissed"}))["items"][0]["item_id"],
        json!(q.id)
    );
    q.change("dismissed", "open", 4).unwrap();
    q.db.reopen();
    assert_eq!(q.list(json!({}))["items"].as_array().unwrap().len(), 2);
}

#[test]
// Nghiệm thu P-A72 ca 2.
fn counts_ignore_kind_filter() {
    let q = Queue::new();
    let other = story(q.db.vault());
    q.sql("INSERT INTO review_queue(item_id,scope_id,source_part,item_kind,dedupe_key,created_utc_ms)
 SELECT randomblob(16),scope_id,'n3','note_open',hex(scope_id),3 FROM scopes WHERE scope_kind='story'");
    let p = q.list(json!({"scope_id":q.scope,"item_kinds":["note_open"]}));
    assert_eq!(p["items"].as_array().unwrap().len(), 1);
    assert_eq!(
        p["counts"],
        json!([{"item_kind":"anchor_relink","count":1},{"item_kind":"note_open","count":1}])
    );
    assert_eq!(
        q.list(json!({"scope_id":other,"item_kinds":[]}))["items"]
            .as_array()
            .unwrap()
            .len(),
        1
    );
    assert_eq!(
        q.list(json!({"scope_id":Uuid::new_v4()}))["items"],
        json!([])
    );
    assert_eq!(
        q.list(json!({"state":"done","scope_id":q.scope}))["counts"],
        json!([])
    );
}

#[test]
// Nghiệm thu P-A72 ca 3.
fn cursor_handles_ties() {
    let q = Queue::new();
    q.sql(
        "WITH RECURSIVE n(x) AS (VALUES(1) UNION ALL SELECT x+1 FROM n WHERE x<59)
 INSERT INTO review_queue(item_id,scope_id,source_part,item_kind,dedupe_key,created_utc_ms)
 SELECT randomblob(16),scope_id,'n3','note_open',x,2 FROM scopes,n WHERE scope_kind='story'",
    );
    let mut after = Value::Null;
    let mut ids = std::collections::HashSet::new();
    for size in [24, 24, 12] {
        let p = q.list(json!({"after":after}));
        let rows = p["items"].as_array().unwrap();
        assert_eq!(rows.len(), size);
        if !after.is_null() {
            assert_eq!(p["counts"], json!([]));
        }
        for row in rows {
            assert!(ids.insert(row["item_id"].clone()));
        }
        after = p["next"].clone();
        assert_eq!(after.is_null(), size == 12);
        if size == 12 {
            assert_eq!(rows[11]["item_id"], json!(q.id));
        }
    }
}

#[test]
// Nghiệm thu P-A72 ca 4.
fn source_wins_race() {
    let q = Queue::new();
    q.sql("UPDATE review_queue SET state='done',resolved_utc_ms=4");
    assert_eq!(
        q.change("open", "dismissed", 5).unwrap_err().code,
        "conflict.stale"
    );
}

#[test]
// Nghiệm thu P-A72 ca 5.
fn retry_keeps_first_time() {
    let q = Queue::new();
    q.change("open", "dismissed", 7).unwrap();
    q.sql("CREATE TRIGGER reject_update BEFORE UPDATE ON review_queue BEGIN SELECT RAISE(ABORT,'unexpected write'); END;");
    assert_eq!(
        q.change("open", "dismissed", 9).unwrap()["resolved_utc_ms"],
        7
    );
}

#[test]
// Nghiệm thu P-A72 ca 6.
fn reopen_and_undo() {
    let q = Queue::new();
    q.sql("UPDATE review_queue SET state='done',resolved_utc_ms=1");
    assert!(q.change("done", "open", 2).unwrap()["resolved_utc_ms"].is_null());
    q.sql("UPDATE review_queue SET state='stale'");
    assert_eq!(
        q.change("stale", "dismissed", 3).unwrap_err().code,
        "input.invalid"
    );
    assert_eq!(q.change("stale", "done", 4).unwrap()["resolved_utc_ms"], 4);
    let item = q.change("done", "stale", 5).unwrap();
    assert_eq!(item["state"], "stale");
    assert!(item["resolved_utc_ms"].is_null());
}

fn archive(q: &Queue, kind: &str) {
    q.sql(&format!("INSERT INTO archive_ops(op_id,op_kind,root_object_id,requested_utc_ms) SELECT randomblob(16),'archive',object_id,2 FROM objects WHERE kind='{kind}';
 UPDATE objects SET lifecycle='archived',archive_op_id=(SELECT op_id FROM archive_ops) WHERE kind='{kind}'"));
}

#[test]
// Nghiệm thu P-A72 ca 7 và P-A73 ca 5, hồi quy, xanh trên mã cũ.
fn restored_story_visible() {
    let q = Queue::new();
    archive(&q, "story");
    assert_eq!(q.list(json!({"scope_id":q.scope}))["items"], json!([]));
    assert_eq!(q.list(json!({}))["counts"], json!([]));
    q.sql("UPDATE objects SET lifecycle='active',archive_op_id=NULL WHERE kind='story'");
    assert_eq!(q.list(json!({}))["items"][0]["item_id"], json!(q.id));
}

#[test]
// Nghiệm thu P-A72 ca 8.
fn library_has_no_story() {
    let q = Queue::new();
    let scope: [u8; 16] =
        q.db.vault()
            .read(DbFile::Workspace, |db| {
                Ok(db.query_row(
                    "SELECT scope_id FROM scopes WHERE scope_kind='library'",
                    [],
                    |r| r.get(0),
                )?)
            })
            .unwrap();
    add_wiki(q.db.vault(), Uuid::from_bytes(scope));
    let p = q.list(json!({}));
    assert_eq!(p["items"][0]["story_title"], "");
    assert_eq!(p["items"][0]["target_title"], "P");
}

#[test]
// Nghiệm thu P-A72 ca 9.
fn unknown_kind_survives_purge() {
    let q = Queue::new();
    archive(&q, "tl_scene");
    q.sql("UPDATE review_queue SET item_kind='future'");
    assert_eq!(q.list(json!({}))["items"][0]["target_presence"], "archived");
    q.sql("UPDATE objects SET lifecycle='purged_stub',archive_op_id=NULL WHERE kind='tl_scene'");
    let p = q.list(json!({}));
    assert_eq!(p["items"][0]["target_presence"], "missing");
    assert_eq!(p["items"][0]["target_title"], "");
}

#[test]
// Nghiệm thu P-A72 ca 10 và P-A73 ca 6, hồi quy, xanh trên mã cũ.
fn disabled_modules_keep_queue() {
    let q = Queue::new();
    add_wiki(q.db.vault(), q.scope.0);
    for code in ["m04_tl", "m02_wiki"] {
        cfg_module_set(
            q.db.vault(),
            CfgModuleSetReq {
                op_id: OpId::new(),
                target: ScopeTarget::Story(q.scope),
                change: ModuleChange::Module {
                    module_code: code.into(),
                    level: ModuleLevel::Off.into(),
                },
            },
            4,
        )
        .unwrap();
    }
    let page = q.list(json!({}));
    let items = page["items"].as_array().unwrap();
    assert_eq!(items.len(), 2);
    assert!(items.iter().any(|i| i["item_id"] == json!(q.id)));
    let wiki = items
        .iter()
        .find(|i| i["source_part"] == "m02_wiki")
        .unwrap();
    let req = json!({"op_id":Uuid::new_v4(),"item_id":wiki["item_id"],"expected_state":"open","state":"done"});
    assert_eq!(change(q.db.vault(), req, 5).unwrap()["state"], "done");
    assert_eq!(q.change("open", "done", 5).unwrap()["state"], "done");
}

#[test]
// Nghiệm thu P-A72 ca 11, hồi quy xanh trên mã cũ.
fn source_reopens_same_row() {
    let q = Queue::new();
    q.sql("UPDATE review_queue SET state='done',resolved_utc_ms=2");
    q.db.vault()
        .write(DbFile::Workspace, |tx| {
            review::enqueue_anchor_relink(tx, q.scope.0, q.ctx, q.anchor, q.scene, 3)?;
            let id: [u8; 16] = tx.query_row(
                "SELECT item_id FROM review_queue WHERE state='open' AND resolved_utc_ms IS NULL",
                [],
                |r| r.get(0),
            )?;
            assert_eq!(id, q.id.into_bytes());
            // Nghiệm thu P-G37 ca 2: việc gắn lại mở lại với ngày của lần mất mới.
            let created: i64 =
                tx.query_row("SELECT created_utc_ms FROM review_queue", [], |r| r.get(0))?;
            assert_eq!(created, 3);
            Ok(())
        })
        .unwrap();
}

#[test]
// Nghiệm thu P-A72 ca 12.
fn read_only_queue() {
    let mut q = Queue::new();
    q.sql("INSERT INTO vault_capabilities VALUES ('future.testing','future',1,0,1,'future',1)");
    assert!(q.db.reopen().is_read_only());
    assert_eq!(q.list(json!({}))["items"][0]["item_id"], json!(q.id));
    assert_eq!(
        q.change("open", "done", 3).unwrap_err().code,
        "vault.read_only"
    );
}

#[test]
// Nghiệm thu P-A72 ca 13.
fn scene_names_follow_context() {
    let q = Queue::new();
    q.db.vault().write(DbFile::Workspace, |tx| {
        let branch = ContextId::new();
        tx.execute(
            "INSERT INTO objects(object_id,kind,owner_part,owner_scope_id,created_utc_ms,updated_utc_ms)
             VALUES(?1,'context','n4',?2,1,1)",
            params![branch.to_bytes(),q.scope.to_bytes()],
        )?;
        tx.execute(
            "INSERT INTO contexts(context_id,scope_id,parent_context_id,context_kind,created_utc_ms)
             VALUES(?1,?2,?3,'branch',2)",
            params![branch.to_bytes(),q.scope.to_bytes(),q.ctx.to_bytes()],
        )?;
        tx.execute(
            "INSERT INTO tl_scenes(context_id,scene_id,title,created_utc_ms)
             VALUES(?1,?2,'B',2)",
            params![branch.to_bytes(),q.scene.as_bytes()],
        )?;
        review::enqueue_anchor_relink(tx, q.scope.0, branch, Uuid::new_v4(), q.scene, 2)
    }).unwrap();
    let p = q.list(json!({}));
    assert_eq!(p["items"][0]["target_title"], "B");
    assert_eq!(p["items"][1]["target_title"], "S");
}

#[test]
// Nghiệm thu P-A72: nguồn cảnh lỗi không làm mất việc hay tên Wiki.
fn failed_provider_is_local_to_its_kind() {
    struct Broken;
    impl ReviewTargetNames for Broken {
        fn kind(&self) -> &str {
            "tl_scene"
        }
        fn titles(
            &self,
            _: &rusqlite::Connection,
            targets: &[ReviewTarget],
        ) -> Result<ReviewTitles, AppError> {
            assert_eq!(targets.len(), 199);
            Err(AppError::new("io.unreadable"))
        }
    }
    let q = Queue::new();
    add_wiki(q.db.vault(), q.scope.0);
    q.sql("WITH RECURSIVE n(x) AS (VALUES(1) UNION ALL SELECT x+1 FROM n WHERE x<4998)
           INSERT INTO review_queue(item_id,scope_id,context_id,source_part,item_kind,dedupe_key,target_id,target_kind,created_utc_ms)
           SELECT randomblob(16),scope_id,context_id,source_part,item_kind,x,target_id,target_kind,1
           FROM review_queue,n WHERE item_kind='anchor_relink'");
    let page = lib_review_list(
        q.db.vault(),
        serde_json::from_value(json!({"limit":200,"state":"open"})).unwrap(),
        &[&Broken, &TestNames("wiki_profile")],
        &[],
    )
    .unwrap();
    assert_eq!(page.counts.iter().map(|c| c.count).sum::<i64>(), 5000);
    assert_eq!(page.items.len(), 200);
    assert_eq!(page.items[0].target_title, "P");
    assert!(page.items[1..].iter().all(|i| i.target_title.is_empty()));
}

#[test]
// Nghiệm thu P-A73 ca 1: danh sách cũ, đóng mở kho giữa các bước.
fn archived_story_preserves_pending_item_until_restore() {
    let mut q = Queue::new();
    let before = q.list(json!({}))["items"][0].clone();
    assert_eq!(before["item_id"], json!(q.id));
    archive(&q, "story");
    q.db.reopen();
    let error = q.change("open", "dismissed", 3).unwrap_err();
    q.db.reopen();
    q.sql("UPDATE objects SET lifecycle='active',archive_op_id=NULL WHERE kind='story'");
    q.db.reopen();
    assert_eq!(q.list(json!({}))["items"][0], before);
    assert_eq!(
        q.change("open", "dismissed", 4).unwrap()["state"],
        "dismissed"
    );
    assert_eq!(error.code, "notfound.archived");
}

#[test]
// Nghiệm thu P-A73 ca 2: kiểm phạm vi trước cả khi đã trúng đích.
fn archived_story_rejects_matching_state() {
    let q = Queue::new();
    q.change("open", "done", 2).unwrap();
    archive(&q, "story");
    assert_eq!(
        q.change("open", "done", 3).unwrap_err().code,
        "notfound.archived"
    );
}

#[test]
// Nghiệm thu P-A73 ca 3, hồi quy, xanh trên mã cũ.
fn missing_item_is_not_found() {
    let mut q = Queue::new();
    q.id = Uuid::new_v4();
    assert_eq!(
        q.change("open", "done", 3).unwrap_err().code,
        "notfound.object"
    );
}

#[test]
// Nghiệm thu P-A73 ca 4, hồi quy, xanh trên mã cũ.
fn archived_target_allows_resolution() {
    let q = Queue::new();
    archive(&q, "tl_scene");
    let item = q.change("open", "done", 3).unwrap();
    assert_eq!(item["target_presence"], "archived");
    assert_eq!(item["state"], "done");
}

/// Nguồn tên từ chối đọc đích của việc loại lạ.
struct KnownKindsOnly(&'static str);
impl ReviewTargetNames for KnownKindsOnly {
    fn kind(&self) -> &str {
        self.0
    }
    fn titles(
        &self,
        _: &rusqlite::Connection,
        targets: &[ReviewTarget],
    ) -> Result<ReviewTitles, AppError> {
        panic!("{} read {} hidden targets", self.0, targets.len())
    }
}

#[test]
// Nghiệm thu P-A85 ca 4, 5: loại lạ để trống tên đích khi đọc lẫn khi đánh dấu, loại đã biết giữ tên.
fn unknown_kind_hides_target_names_everywhere() {
    let q = Queue::new();
    add_wiki(q.db.vault(), q.scope.0);
    volume(q.db.vault(), q.scope);
    chapter(q.db.vault(), q.scope, None);
    q.sql(
        "UPDATE volumes SET title='V'; UPDATE chapters SET title='C'; UPDATE docs SET title='D';",
    );
    let kinds = [
        "story",
        "volume",
        "chapter",
        "doc",
        "tl_scene",
        "wiki_profile",
    ];
    let names = ["A", "V", "C", "D", "S", "P"];
    let add = |item_kind: &str| {
        q.sql(&format!(
            "INSERT INTO review_queue(item_id,scope_id,context_id,source_part,item_kind,dedupe_key,target_id,target_kind,created_utc_ms)
             SELECT randomblob(16),c.scope_id,c.context_id,'test','{item_kind}','{item_kind}:'||o.kind,o.object_id,o.kind,3
             FROM contexts c, objects o
             WHERE c.context_id=(SELECT context_id FROM review_queue WHERE item_kind='anchor_relink')
               AND o.kind IN ('story','volume','chapter','doc','tl_scene','wiki_profile')"
        ))
    };
    add("future_kind");
    add("note_open");

    let page = q.list(json!({"item_kinds":["future_kind","note_open"]}));
    let items = page["items"].as_array().unwrap();
    assert_eq!(items.len(), 2 * kinds.len());
    for item in items {
        let index = kinds
            .iter()
            .position(|k| item["target_kind"] == *k)
            .unwrap();
        let hidden = item["item_kind"] == "future_kind";
        let expected = if hidden { "" } else { names[index] };
        assert_eq!(item["target_title"], expected, "listed {item}");
        // Chỉ tên đích bị ẩn: việc, đích và Truyện vẫn đọc được.
        assert_eq!(item["target_presence"], "active");
        assert_eq!(item["story_title"], "A");

        let req = json!({"op_id":OpId::new(),"item_id":item["item_id"],"expected_state":"open","state":"done"});
        let resolve = |sources: &[&dyn ReviewTargetNames]| {
            let req = serde_json::from_value(req.clone()).unwrap();
            lib_review_resolve(q.db.vault(), req, 5, sources, &[])
                .unwrap()
                .item
        };
        let known: [&dyn ReviewTargetNames; 2] =
            [&TestNames("tl_scene"), &TestNames("wiki_profile")];
        // Lượt gửi lại đi cùng đường đọc tên với lượt đầu.
        for _ in 0..2 {
            let resolved = resolve(&known);
            assert_eq!(resolved.state, "done");
            assert_eq!(resolved.target_title, expected, "resolved {item}");
        }
        if hidden {
            resolve(&[&KnownKindsOnly("tl_scene"), &KnownKindsOnly("wiki_profile")]);
        }
    }
}
