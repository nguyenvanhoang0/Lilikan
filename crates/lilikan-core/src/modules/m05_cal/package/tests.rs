//! Kế hoạch truy vấn của các câu chạy theo từng sự kiện, và danh sách cột chưa mang được.
use rusqlite::{Connection, Transaction, params};
use serde_json::{Value, json};
use uuid::Uuid;

use super::{
    capture::{COLUMNS, check_columns, column_sql},
    load::{CLEAR_PLACED, CLEAR_POINT, ORDERS_OF, PLACED},
    records::Record,
};
use crate::{
    common::{
        file_ops::TempDir,
        id::{ContextId, OpId},
    },
    foundation::{
        n1_vault::storage::{DbFile, Vault},
        n2_library::{LibStoryCreateReq, LibStoryGetReq, lib_story_create, lib_story_get},
        n6_framework::configuration::{CfgModuleSetReq, ModuleChange, ScopeTarget, cfg_module_set},
    },
    modules::m05_cal::{EventTime, Mark, create_calendar, create_event, set_event_time},
};

/// Truyện có một lịch và một sự kiện đủ hai mốc. `test` chạy trong giao dịch, khóa ngoại hoãn tới
/// cuối giao dịch.
fn with_story(test: impl FnOnce(&Transaction, Uuid, ContextId, Uuid)) {
    let dir = TempDir::new();
    let vault = Vault::open(&dir.0).unwrap();
    let story_id = lib_story_create(&vault, LibStoryCreateReq { op_id: OpId::new() }, 1)
        .unwrap()
        .story_id;
    let context = lib_story_get(&vault, LibStoryGetReq { story_id })
        .unwrap()
        .context_id;
    for key in ["tl.world", "tl.cal"] {
        let request = CfgModuleSetReq {
            op_id: OpId::new(),
            target: ScopeTarget::Story(story_id),
            change: ModuleChange::Feature {
                feature_key: key.into(),
                enabled: true.into(),
            },
        };
        cfg_module_set(&vault, request, 1).unwrap();
    }
    let written: Result<(), _> = vault.write(DbFile::Workspace, |tx| {
        create_calendar(tx, OpId::new(), story_id.0, "amduong", "Lịch", 0., 3)?;
        let event = create_event(tx, OpId::new(), context, "Trận Đông", None, 4)?;
        let time = EventTime {
            start: Mark::World(1.),
            start_length_min: None,
            end: Some(Mark::World(2.)),
            end_length_min: None,
        };
        set_event_time(tx, context, event, Some(time), 6)?;
        tx.pragma_update(None, "defer_foreign_keys", true)?;
        test(tx, story_id.0, context, event);
        // Bộ thử để lại hàng trỏ vào chỗ trống, nên bỏ cả giao dịch.
        Err(crate::common::error::AppError::new("db.busy"))
    });
    assert_eq!(written.unwrap_err().code, "db.busy");
}

/// Các bước tìm hàng của kế hoạch; bỏ bước chỉ gộp hay sắp.
fn plan(db: &Connection, sql: &str) -> Vec<String> {
    let mut query = db.prepare(&format!("EXPLAIN QUERY PLAN {sql}")).unwrap();
    let count = query.parameter_count();
    let values = (0..count).map(|_| vec![0_u8; 16]);
    query
        .query_map(rusqlite::params_from_iter(values), |r| {
            r.get::<_, String>("detail")
        })
        .unwrap()
        .map(Result::unwrap)
        .filter(|step| step.starts_with("SEARCH") || step.starts_with("SCAN"))
        .collect()
}

// Nghiệm thu P-K17: ca 1, 2. Thiếu một cột của khóa thì câu quét cả ngữ cảnh cho từng sự kiện,
// và 10.000 sự kiện thành 100 triệu lượt đọc.
#[test]
fn per_event_statements_use_full_keys() {
    let orphan = COLUMNS
        .iter()
        .find(|(table, column, _)| (*table, *column) == ("cal_world_points", "point_id"))
        .map(|(table, _, filled)| column_sql(table, filled))
        .unwrap();
    let start = "ix_cal_event_placements_context_line_start_point \
                 (context_id=? AND line_id=? AND start_point_id=?)";
    let end = "ix_cal_event_placements_context_line_end_point \
               (context_id=? AND line_id=? AND end_point_id=?)";
    let placed = "ux_cal_event_one_confirmed (context_id=? AND event_id=?)";
    let point = "sqlite_autoindex_cal_world_points_1 (context_id=? AND line_id=? AND point_id=?)";
    let left = "ix_cal_event_constraints_context_left_event (context_id=? AND left_event_id=?)";
    let right = "ix_cal_event_constraints_context_right_event (context_id=? AND right_event_id=?)";
    let cases: [(&str, &str, &[&str]); 5] = [
        (&orphan, " p ", &[start, end]),
        (PLACED, "cal_event_placements", &[placed]),
        (CLEAR_PLACED, "cal_event_placements", &[placed]),
        (CLEAR_POINT, "cal_world_points", &[point]),
        (ORDERS_OF, "cal_event_constraints", &[left, right]),
    ];
    with_story(|tx, _, _, _| {
        let mut wrong = vec![];
        for (sql, table, keys) in cases {
            let steps: Vec<_> = plan(tx, sql)
                .into_iter()
                .filter(|step| step.contains(table))
                .collect();
            let full = steps.len() == keys.len()
                && steps
                    .iter()
                    .zip(keys)
                    .all(|(step, key)| step.ends_with(key));
            if !full {
                wrong.push((sql, steps));
            }
        }
        assert!(wrong.is_empty(), "{wrong:#?}");
    });
}

// Nghiệm thu P-K17: ca 5, mỗi quan hệ trả một lần, kể cả khi hai phía là cùng một sự kiện.
#[test]
fn reads_each_order_once() {
    with_story(|tx, _, context, event| {
        let others = [Uuid::new_v4(), Uuid::new_v4()];
        let pairs = [
            (event, others[0]),
            (others[1], event),
            (event, event),
            (others[0], others[1]),
        ];
        for (i, (left, right)) in pairs.iter().enumerate() {
            tx.execute(
                "INSERT INTO cal_event_constraints(constraint_id,context_id,left_event_id,
                 right_event_id,constraint_code) VALUES(?,?,?,?,'before')",
                params![
                    Uuid::from_u128(i as u128).as_bytes(),
                    context.to_bytes(),
                    left.as_bytes(),
                    right.as_bytes()
                ],
            )
            .unwrap();
        }
        let mut found: Vec<(u128, Uuid)> = tx
            .prepare(ORDERS_OF)
            .unwrap()
            .query_map([event.as_bytes()], |r| {
                Ok((
                    r.get(0).map(u128::from_be_bytes)?,
                    r.get(1).map(Uuid::from_bytes)?,
                ))
            })
            .unwrap()
            .map(Result::unwrap)
            .collect();
        found.sort();
        assert_eq!(found, [(0, others[0]), (1, others[1]), (2, event)]);
    });
}

/// Phép gán làm riêng cột đó có dữ liệu lạ.
fn assignment(table: &str, column: &str) -> &'static str {
    match (table, column) {
        ("cal_calendars", "edit_mode") => "edit_mode='adv'",
        ("cal_calendars", "owner_id") => "owner_id=calendar_id,owner_kind='cal_calendar'",
        ("cal_calendars", "borrowed_from_id") => "borrowed_from_id=calendar_id",
        ("cal_calendars", "overrides") => "overrides='{}'",
        ("cal_calendars", "unit_kind") => "unit_kind='tick'",
        ("cal_calendars", "unit_error") => "unit_error=0.5",
        ("cal_calendars", "rate_segments") => "rate_segments='[]'",
        ("cal_calendars", "tick_marks") => "tick_marks='[]'",
        ("cal_calendars", "owner_states") => "owner_states='[]'",
        ("cal_regions", "place_id") => "place_id=randomblob(16),place_kind='wiki_entry'",
        ("cal_regions", "end_mark") => "end_mark='[\"unk\"]'",
        ("cal_regions", "note") => "note='Ghi chú'",
        ("cal_world_lines", "line_kind") => "line_kind='new'",
        ("cal_world_lines", "name") => "name='Mạch'",
        ("cal_world_lines", "from_line_id") => "from_line_id=line_id",
        ("cal_world_lines", "split_world_min") => "split_world_min=1.0",
        ("cal_scene_times", "line_id") => "line_id=randomblob(16)",
        ("cal_scene_times", "place_id") => "place_id=randomblob(16),place_kind='wiki_entry'",
        ("cal_world_points", "coordinate_kind") => "coordinate_kind='order_only'",
        ("cal_world_points", "label") => "label='Mốc'",
        ("cal_world_points", "point_id") => "point_id=randomblob(16)",
        ("cal_event_placements", "placement_code") => "placement_code='trial'",
        ("cal_event_placements", "start_point_id") => "start_point_id=NULL",
        ("cal_event_constraints", "constraint_code") => "constraint_code='causes'",
        ("cal_event_constraints", "evidence") => "evidence='{}'",
        ("cal_tellings", "scene_part_id") => "scene_part_id=randomblob(16)",
        ("cal_tellings", "pov_id") => "pov_id=randomblob(16),pov_kind='wiki_entry'",
        _ => panic!("no probe for {table}.{column}"),
    }
}

/// Mỗi bảng ở `COLUMNS` có ít nhất một hàng mang được.
fn seed(tx: &Transaction, context: ContextId, event: Uuid) {
    let context = context.to_bytes();
    let rows = [
        "INSERT INTO cal_scene_times(context_id,scene_id,start_mark,updated_utc_ms)
         VALUES(?1,?2,'[\"w\",1]',5)",
        "INSERT INTO cal_event_constraints(constraint_id,context_id,left_event_id,right_event_id,
         constraint_code) VALUES(randomblob(16),?1,?2,?2,'before')",
        "INSERT INTO cal_tellings(telling_id,context_id,event_id,scene_id)
         VALUES(randomblob(16),?1,?2,?2)",
    ];
    for sql in rows {
        tx.execute(sql, params![context, event.as_bytes()]).unwrap();
    }
}

/// Tên trường bị từ chối sau khi chạy `sql`, rồi trả dữ liệu về như trước.
fn refused(tx: &Transaction, story: Uuid, sql: &str) -> Option<String> {
    tx.execute_batch(&format!("SAVEPOINT probe; {sql}"))
        .unwrap();
    let error = check_columns(tx, story).err();
    tx.execute_batch("ROLLBACK TO probe; RELEASE probe")
        .unwrap();
    error.map(|error| {
        assert_eq!(error.code, "io.unreadable");
        error.fields.unwrap()[0].field.clone()
    })
}

// Nghiệm thu P-K17: từng cột ở `COLUMNS` có dữ liệu lạ thì chụp dừng và nêu đúng cột đó.
#[test]
fn refuses_every_listed_column() {
    with_story(|tx, story, context, event| {
        seed(tx, context, event);
        assert_eq!(refused(tx, story, ""), None);
        for (table, column, _) in COLUMNS {
            let mut sql = format!("UPDATE {table} SET {};", assignment(table, column));
            if *column == "start_point_id" {
                // Bỏ luôn mốc đầu, không thì mốc đó mồ côi và bị nêu trước.
                sql = format!(
                    "CREATE TEMP TABLE start AS SELECT start_point_id AS id FROM {table};
                     {sql} DELETE FROM cal_world_points WHERE point_id IN (SELECT id FROM start);"
                );
            }
            let field = format!("{table}.{column}");
            assert_eq!(refused(tx, story, &sql), Some(field));
        }
        // Điều kiện của `coordinate_kind` còn xét cả phút trống.
        let empty = "UPDATE cal_world_points SET world_min=NULL";
        let field = Some("cal_world_points.coordinate_kind".into());
        assert_eq!(refused(tx, story, empty), field);
    });
}

// Nghiệm thu P-K17: ca 5, mốc mồ côi. Mốc chỉ là đầu hoặc chỉ là cuối của một chỗ đặt thì không
// mồ côi; cùng ID ở dòng khác, hay không còn phía nào trỏ tới, thì mồ côi.
#[test]
fn finds_points_without_placement() {
    with_story(|tx, story, _, _| {
        let orphan = Some("cal_world_points.point_id".to_owned());
        assert_eq!(refused(tx, story, ""), None);
        let cases = [
            "UPDATE cal_event_placements SET end_point_id=NULL",
            "UPDATE cal_event_placements SET start_point_id=end_point_id",
            "UPDATE cal_event_placements SET end_point_id=start_point_id",
            "UPDATE cal_event_placements SET line_id=randomblob(16)",
            "DELETE FROM cal_event_placements",
        ];
        for sql in cases {
            assert_eq!(refused(tx, story, sql), orphan, "{sql}");
        }
    });
}

// Nghiệm thu P-G84: ca 13, gói hỏng. Độ dài không dương, cách nhập lạ, hay độ dài không có mốc thì
// từ chối cả gói trước lô ghi đầu.
#[test]
fn refuses_broken_mark_precision() {
    let id = Uuid::from_u128(1);
    let event = |start: Value| {
        json!({"kind": "cal_event", "codec_version": 1, "id": id, "owner_scope_id": id,
            "context_id": id, "created_utc_ms": 1, "title": "Vỡ đê", "summary": null,
            "placement": {"placement_id": id, "start": start, "end": null, "confirmed_utc_ms": 1},
            "tellings": []})
    };
    let point = |more: Value| {
        let mut point = json!({"point_id": id, "world_min": 5.});
        point
            .as_object_mut()
            .unwrap()
            .extend(more.as_object().unwrap().clone());
        event(point)
    };
    let origin = |more: Value| {
        let mut origin = json!({"kind": "cal_story_origin", "codec_version": 1, "id": id,
            "owner_scope_id": id, "world_start_mark": null, "narrator_mark": "[\"w\",5]",
            "gap_threshold_min": null});
        origin
            .as_object_mut()
            .unwrap()
            .extend(more.as_object().unwrap().clone());
        origin
    };
    for good in [
        point(json!({})),
        point(json!({"length_min": 1440., "coordinate_kind": "calendar"})),
        origin(json!({})),
        origin(json!({"narrator_length_min": 1440., "narrator_coordinate_kind": "calendar"})),
    ] {
        assert!(Record::decode(&good).is_ok(), "{good}");
    }
    for bad in [
        point(json!({"length_min": 0.})),
        point(json!({"length_min": -1440.})),
        point(json!({"coordinate_kind": "relative"})),
        origin(json!({"narrator_length_min": 0.})),
        origin(json!({"narrator_coordinate_kind": "relative"})),
        origin(json!({"world_start_length_min": 1440.})),
        origin(json!({"world_start_coordinate_kind": "calendar"})),
    ] {
        assert_eq!(
            Record::decode(&bad).unwrap_err().code,
            "io.unreadable",
            "{bad}"
        );
    }
}
