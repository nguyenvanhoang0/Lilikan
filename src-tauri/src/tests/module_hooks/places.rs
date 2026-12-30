//! Nghiệm thu P-G37 qua IPC: mỗi việc nói rõ ở Chương nào, Quyển nào, bản ghi nào, và lọc được theo Quyển.
use std::sync::{
    Arc,
    atomic::{AtomicUsize, Ordering},
};

use super::*;
use crate::library::{REVIEW_NAMES, REVIEW_PLACES};
use lilikan_core::foundation::n2_library::read_review_page;
use rusqlite::hooks::{AuthAction, AuthContext, Authorization};

fn list(c: &Case, extra: Value) -> Value {
    let mut request = json!({"state":"open","limit":200});
    let fields = request.as_object_mut().unwrap();
    fields.extend(extra.as_object().unwrap().clone());
    c.app.call("lib_review_list", request)
}
fn items(c: &Case, kind: &str) -> Vec<Value> {
    let page = list(c, json!({"item_kinds":[kind]}));
    page["items"].as_array().unwrap().clone()
}
fn only(c: &Case, kind: &str) -> Value {
    let mut found = items(c, kind);
    assert_eq!(found.len(), 1, "{found:?}");
    found.remove(0)
}
/// Việc thiếu giờ của một cảnh.
fn time_of(c: &Case, scene: Uuid) -> Value {
    let mut found = items(c, "scene_missing_time");
    found.retain(|item| item["target_id"] == json!(scene));
    found.remove(0)
}
fn volume(id: Uuid) -> Value {
    json!({"volume":{"kind":"volume","volume_id":id}})
}
fn outside() -> Value {
    json!({"volume":{"kind":"outside"}})
}
fn ids(page: &Value) -> Vec<&Value> {
    let items = page["items"].as_array().unwrap();
    items.iter().map(|item| &item["item_id"]).collect()
}
fn name_volume(c: &Case) {
    c.sql("UPDATE volumes SET title='Quyển Đông'");
}

// Ca 5: giờ của cảnh.
#[test]
fn scene_work_names_its_chapter_volume_scene_and_reason() {
    let c = Case::new();
    name_volume(&c);
    let written = time_of(&c, c.scenes[1]);
    assert_eq!(written["chapter_id"], json!(c.chapters[2]));
    assert_eq!(written["chapter_number"], 3);
    assert_eq!(written["chapter_title"], "Chương 3");
    assert_eq!(written["volume_id"], json!(c.volume));
    assert_eq!(written["volume_title"], "Quyển Đông");
    assert_eq!(written["record_label"], "Cảnh");
    assert_eq!(written["reason_code"], "start");

    // Chương 2 ở ngoài Quyển: có Chương, không có trường Quyển.
    let loose = time_of(&c, c.scenes[0]);
    assert_eq!(loose["chapter_number"], 2);
    assert_eq!(loose.get("volume_id"), None);
    assert_eq!(loose["reason_code"], "end");

    // Chương dời thì số và Quyển theo chỗ mới, không phải chỗ lúc mở việc.
    c.app.call(
        "lib_chapter_move",
        c.move_chapter(c.chapters[2], None, None),
    );
    let moved = time_of(&c, c.scenes[1]);
    assert_eq!(moved["chapter_number"], 5);
    assert_eq!(moved.get("volume_id"), None);

    // Tên trống thì để trống, không lấy tên Truyện.
    c.sql("UPDATE tl_scenes SET title=''; UPDATE chapters SET title=''");
    let unnamed = time_of(&c, c.scenes[1]);
    assert_eq!(unnamed.get("record_label"), None);
    assert_eq!(unnamed.get("chapter_title"), None);
    assert_eq!(unnamed["chapter_id"], json!(c.chapters[2]));
}

// Ca 5, 7: lượt và dữ kiện khi Quyển ở Lưu trữ. Dữ kiện từ Chương 2 tới Chương 4, chỉ biên cuối mất.
#[test]
fn archived_chapters_still_say_where_the_work_is() {
    let c = Case::new();
    c.app.call("lib_volume_delete", c.delete_volume("archive"));
    let turn = only(&c, "turn_orphaned");
    let question = c.rows("SELECT question FROM prop_propositions").remove(0);
    assert_eq!(
        Stored::Text(turn["target_title"].as_str().unwrap().into()),
        question[0]
    );
    assert_eq!(turn["chapter_id"], json!(c.chapters[2]));
    assert_eq!(turn["chapter_title"], "Chương 3");
    assert_eq!(turn.get("chapter_number"), None);
    assert_eq!(turn["volume_id"], json!(c.volume));
    assert_eq!(turn["record_label"], "Cảnh");
    assert_eq!(turn["reason_code"], "chapter_archived");

    let fact = only(&c, "moc_shift_impact");
    assert_eq!(fact["chapter_id"], json!(c.chapters[3]));
    assert_eq!(fact["record_label"], "home");
    assert_eq!(fact["reason_code"], "boundary_missing");
    // Danh sách Lưu trữ không vì thế mà hiện thêm loại mới.
    let archive = c.app.call(
        "vault_archive_list",
        json!({"limit":200,"scope_id":null,"item_kinds":null,"after":null}),
    );
    assert!(!archive.to_string().contains("prop_proposition"));
}

// Ca 7: cả hai biên cùng gây ra thì lấy biên đầu.
#[test]
fn a_range_that_ends_before_it_starts_points_to_its_start() {
    let c = Case::new();
    c.app.call(
        "lib_chapter_move",
        c.move_chapter(c.chapters[1], None, None),
    );
    let fact = only(&c, "moc_shift_impact");
    assert_eq!(fact["reason_code"], "empty_range");
    assert_eq!(fact["chapter_id"], json!(c.chapters[1]));
    assert_eq!(fact["chapter_number"], 5);
}

// Ca 7: biên trỏ cảnh thì lấy Chương của cảnh.
#[test]
fn a_boundary_on_a_scene_points_to_the_chapter_of_the_scene() {
    let c = Case::new();
    c.sql("DELETE FROM moc_fact_states");
    let profile = c.fact("Bến", 0, 1);
    c.sql("DELETE FROM moc_fact_states");
    c.write(|tx| {
        let facts = Facts {
            tx,
            timeline: &TimelineReadProvider,
            wiki: &WikiReadProvider,
            context_id: c.context,
            profile_id: profile,
            attribute_code: "home",
        };
        let start = Bound::Chapter(ChapterId(c.chapters[0]));
        facts
            .record_span(OpId::new(), "\"Bến\"", start, Bound::Scene(c.scenes[1]), 5)
            .map(|_| ())
    });
    c.app.call("tl_scene_archive", c.on_scene(c.scenes[1]));
    let fact = only(&c, "moc_shift_impact");
    assert_eq!(fact["reason_code"], "boundary_missing");
    assert_eq!(fact["chapter_id"], json!(c.chapters[2]));
}

// Ca 7b: cảnh có phần ở Chương 2 và Chương 3, chữ của phần ở Chương 3 bị xóa.
#[test]
fn relink_work_points_to_the_chapter_that_lost_its_place() {
    let c = Case::new();
    let hex = |id: Uuid| id.simple().to_string();
    c.sql(&format!(
        "UPDATE tl_scene_parts SET scene_id=unhex('{}'),part_order=9 WHERE scene_id=unhex('{}')",
        hex(c.scenes[0]),
        hex(c.scenes[1])
    ));
    let doc = c.doc(c.chapters[2]);
    c.app.call(
        "ed_doc_save",
        json!({"op_id":op(),"context_id":c.context,"doc_id":doc,"pane_id":PANE_ID,
            "expected_rev":c.revision(&doc),"save_kind":"manual","content":{"type":"doc","content":[
                {"type":"paragraph","attrs":{"id":"p-khac"},
                 "content":[{"type":"text","text":"Một đoạn hoàn toàn khác."}]}]}}),
    );
    let lost = only(&c, "anchor_relink");
    assert_eq!(lost["target_id"], json!(c.scenes[0]));
    assert_eq!(lost["chapter_id"], json!(c.chapters[2]));
    assert_eq!(lost["reason_code"], "lost");
    // Việc thiếu giờ của chính cảnh đó vẫn theo phần bản văn đầu.
    assert_eq!(time_of(&c, c.scenes[0])["chapter_id"], json!(c.chapters[1]));
}

// Ca 7c: không có Chương thì theo Quyển đã đặt, không đặt thì ngoài Quyển.
#[test]
fn work_without_a_chapter_follows_its_volume() {
    let c = Case::new();
    let hex = |id: Uuid| id.simple().to_string();
    let profile = c.fact("Gò", 0, 1);
    c.sql(&format!(
        "UPDATE tl_scene_parts SET prose_anchor_id=NULL,prose_binding_no=NULL;
         UPDATE tl_scenes SET volume_id=unhex('{volume}') WHERE scene_id=unhex('{scene}');
         INSERT INTO review_queue(item_id,scope_id,source_part,item_kind,dedupe_key,target_id,target_kind,created_utc_ms)
         VALUES(randomblob(16),unhex('{story}'),'m02_wiki','wiki_ref_purged','ref:x',unhex('{profile}'),'wiki_profile',1);",
        volume = hex(c.volume),
        scene = hex(c.scenes[1]),
        story = hex(c.story.0),
        profile = hex(profile),
    ));
    let planned = time_of(&c, c.scenes[1]);
    assert_eq!(planned.get("chapter_id"), None);
    assert_eq!(planned["volume_id"], json!(c.volume));
    assert_eq!(time_of(&c, c.scenes[0]).get("volume_id"), None);

    assert_eq!(only(&c, "wiki_ref_purged").get("volume_id"), None);
    c.sql(&format!(
        "INSERT INTO wiki_placements VALUES(unhex('{}'),unhex('{}'),unhex('{}'))",
        hex(c.context.0),
        hex(profile),
        hex(c.volume)
    ));
    let placed = only(&c, "wiki_ref_purged");
    assert_eq!(placed["volume_id"], json!(c.volume));
    assert_eq!(placed.get("chapter_id"), None);
    let kinds = list(&c, volume(c.volume))["counts"].clone();
    assert_eq!(
        kinds,
        json!([{"item_kind":"scene_missing_time","count":1},{"item_kind":"wiki_ref_purged","count":1}])
    );
}

// Ca 6: lọc theo Quyển và ngoài Quyển, số đếm và phân trang theo bộ lọc.
#[test]
fn the_volume_filter_narrows_rows_and_counts() {
    let c = Case::new();
    c.app.call(
        "lib_chapter_move",
        c.move_chapter(c.chapters[1], None, None),
    );
    // Dữ kiện và cảnh 1 ở Chương 2 ngoài Quyển, cảnh 2 ở Chương 3 trong Quyển.
    c.sql("UPDATE review_queue SET state='open',closed_by=NULL,resolved_utc_ms=NULL");
    let all = list(&c, json!({}));
    let inside = list(&c, volume(c.volume));
    let out = list(&c, outside());
    assert_eq!(
        inside["counts"],
        json!([{"item_kind":"scene_missing_time","count":1}])
    );
    assert_eq!(inside["items"][0]["target_id"], json!(c.scenes[1]));
    assert_eq!(ids(&out).len() + 1, ids(&all).len());
    assert!(ids(&out).len() > 1, "{out}");
    for item in out["items"].as_array().unwrap() {
        assert_eq!(item.get("volume_id"), None, "{item}");
    }

    // Từng trang một hàng ghép lại đúng danh sách đã lọc.
    let (mut after, mut paged) = (Value::Null, vec![]);
    loop {
        let mut request = outside();
        request["limit"] = json!(1);
        request["after"] = after;
        let page = list(&c, request);
        paged.extend(page["items"].as_array().unwrap().clone());
        after = page["next"].clone();
        if after.is_null() {
            break;
        }
    }
    let paged = json!({"items":paged});
    assert_eq!(ids(&paged), ids(&out));
    // Quyển lạ thì rỗng.
    let none = list(&c, volume(Uuid::new_v4()));
    assert_eq!((&none["items"], &none["counts"]), (&json!([]), &json!([])));
}

// Ca 5: thuộc tính tác giả tự đặt có tên, Wiki tắt thì còn mã, danh sách không hỏng.
#[test]
fn a_custom_attribute_is_named_through_the_wiki_contract() {
    let c = Case::new();
    let made = c.app.call(
        "wiki_definition_create",
        json!({"op_id":op(),"scope_id":c.story,"name":"Bến đỗ","kind":"text","unit":null,
            "options":[],"suggestion":null}),
    );
    let code = made["attribute_code"].as_str().unwrap();
    c.sql(&format!(
        "UPDATE moc_fact_states SET attribute_code='{code}'"
    ));
    c.app.call("lib_volume_delete", c.delete_volume("archive"));
    assert_eq!(only(&c, "moc_shift_impact")["record_label"], "Bến đỗ");
    c.switch("wiki.prof", false);
    let fact = only(&c, "moc_shift_impact");
    assert_eq!(fact["record_label"], code);
    assert_eq!(fact["chapter_id"], json!(c.chapters[3]));
}

// Ca 10: Timeline tắt vẫn biết chỗ; gửi lại lượt đánh dấu trả cùng hàng.
#[test]
fn places_survive_a_switched_off_timeline_and_a_resent_mark() {
    let c = Case::new();
    c.switch("tl.lin", false);
    let item = time_of(&c, c.scenes[1]);
    assert_eq!(item["chapter_id"], json!(c.chapters[2]));
    let request =
        json!({"op_id":op(),"item_id":item["item_id"],"expected_state":"open","state":"done"});
    let first = c.app.call("lib_review_resolve", request.clone());
    assert_eq!(first["item"]["chapter_number"], 3);
    assert_eq!(c.app.call("lib_review_resolve", request), first);
    let by = "SELECT closed_by FROM review_queue WHERE state='done'";
    assert_eq!(c.rows(by), [[Stored::Text("author".into())]]);
}

// Ca 9: 2.000 việc của cả ba mô-đun, số câu SQL bằng lúc có vài việc.
#[test]
fn the_number_of_statements_does_not_follow_the_number_of_items() {
    let c = Case::new();
    c.app.call("lib_volume_delete", c.delete_volume("archive"));
    c.sql(
        "UPDATE review_queue SET state='open',created_utc_ms=1,closed_by=NULL,resolved_utc_ms=NULL",
    );
    let statements = |filter: Value| {
        let count = Arc::new(AtomicUsize::new(0));
        let seen = count.clone();
        let mut request = json!({"state":"open","limit":200});
        let fields = request.as_object_mut().unwrap();
        fields.extend(filter.as_object().unwrap().clone());
        let page = c
            .vault()
            .read(DbFile::Workspace, |conn| {
                conn.authorizer(Some(move |context: AuthContext<'_>| {
                    if matches!(context.action, AuthAction::Select) {
                        seen.fetch_add(1, Ordering::Relaxed);
                    }
                    Authorization::Allow
                }))?;
                let request = serde_json::from_value(request).unwrap();
                read_review_page(conn, request, REVIEW_NAMES, REVIEW_PLACES)
            })
            .unwrap();
        let page = serde_json::to_value(page).unwrap();
        let rows: i64 = page["counts"]
            .as_array()
            .unwrap()
            .iter()
            .map(|kind| kind["count"].as_i64().unwrap())
            .sum();
        (rows, count.load(Ordering::Relaxed))
    };
    let filters = [json!({}), volume(c.volume), outside()];
    let few = filters.clone().map(statements);
    c.sql(
        "WITH RECURSIVE n(x) AS (VALUES(1) UNION ALL SELECT x+1 FROM n WHERE x<500)
         INSERT INTO review_queue(item_id,scope_id,context_id,source_part,item_kind,dedupe_key,
             target_id,target_kind,payload,created_utc_ms)
         SELECT randomblob(16),scope_id,context_id,source_part,item_kind,dedupe_key||':'||x,
             target_id,target_kind,payload,created_utc_ms+x FROM review_queue,n",
    );
    let many = filters.map(statements);
    assert!(many[0].0 >= 2000, "{many:?}");
    for (few, many) in few.into_iter().zip(many) {
        assert!(few.1 > 0);
        assert_eq!(many.0, few.0 * 501);
        assert_eq!(many.1, few.1);
    }
}
