//! Nạp, đổi ID con và hậu kiểm. Phút, mốc giữ nguyên như gói, không quy đổi lại từ mốc `at`.

use std::collections::{BTreeMap, BTreeSet};

use rusqlite::{Connection, OptionalExtension, Transaction, params};
use serde_json::Value;
use uuid::Uuid;

use super::{
    super::{CALENDAR_KIND, Result, event_order, events::EVENT_KIND},
    records::{
        Calendar, Event, LINE, ORDER, ORIGIN, Order, Origin, Placement, Record, SceneTime,
        unreadable,
    },
    storage::main_line,
};
use crate::{
    common::{error::AppError, id::ContextId},
    foundation::n1_vault::{import::ImportLoadContext, object_registry::create_object},
};

// Bốn câu dưới chạy một lần cho mỗi sự kiện lấy bản gói, nên phải nêu đủ cột của chỉ mục.
/// Chỗ đặt hiện có của một sự kiện. Chỉ mục theo sự kiện chỉ phủ `confirmed`, là mã duy nhất M5
/// ghi và chụp được.
pub(super) const PLACED: &str =
    "SELECT line_id,start_point_id,end_point_id FROM cal_event_placements
     WHERE context_id=? AND event_id=? AND placement_code='confirmed'";
pub(super) const CLEAR_PLACED: &str = "DELETE FROM cal_event_placements
     WHERE context_id=? AND event_id=? AND placement_code='confirmed'";
pub(super) const CLEAR_POINT: &str =
    "DELETE FROM cal_world_points WHERE context_id=? AND line_id=? AND point_id=?";
/// Quan hệ thứ tự của một sự kiện, kèm sự kiện ở đầu kia. Mỗi phía một chỉ mục; phía sau bỏ
/// quan hệ mà phía trước đã trả.
pub(super) const ORDERS_OF: &str = "SELECT constraint_id,right_event_id FROM cal_event_constraints
     WHERE context_id IN (SELECT context_id FROM cal_events WHERE event_id=?1)
       AND left_event_id=?1
     UNION ALL
     SELECT constraint_id,left_event_id FROM cal_event_constraints
     WHERE context_id IN (SELECT context_id FROM cal_events WHERE event_id=?1)
       AND right_event_id=?1 AND left_event_id<>?1";

type Import<'a> = Option<&'a ImportLoadContext<'a>>;

pub(super) fn load(
    tx: &Transaction<'_>,
    values: &[Value],
    replacements: &BTreeSet<Uuid>,
    import: Import<'_>,
) -> Result<()> {
    let records = decode(values, import)?;
    // Theo thứ tự phụ thuộc, không theo thứ tự trong gói.
    for record in &records {
        if let Record::Calendar(calendar) = record {
            let replace = replacements.contains(&calendar.id);
            store_calendar(tx, calendar, replace)?;
            if import.is_some() {
                refresh_links(tx, calendar.id)?;
                let context = main_context(tx, calendar.owner_scope_id)?;
                need_line(tx, context, import)?;
            }
        }
    }
    for record in &records {
        match record {
            Record::Line(line) => {
                if let Some(import) = import
                    && import.takes_incoming(line.owner_scope_id)
                    && !has_origin(import, line.owner_scope_id)
                {
                    // Gói không có mốc gốc: lấy bản gói nghĩa là bỏ mốc ở máy.
                    tx.execute(
                        "DELETE FROM cal_story_origins WHERE story_id=?",
                        [line.owner_scope_id.as_bytes()],
                    )?;
                }
                insert_line(tx, line.context_id, line.id)?;
            }
            Record::Origin(origin) => store_origin(tx, origin)?,
            _ => {}
        }
    }
    let mut loaded = BTreeSet::new();
    for record in &records {
        if let Record::Event(event) = record {
            store_event(tx, event, replacements.contains(&event.id), import)?;
            loaded.insert(event.id);
        }
    }
    for record in &records {
        if let Record::SceneTime(time) = record {
            store_scene_time(tx, time, import)?;
        }
    }
    // ID đích theo N1 đi cùng, vì biên nhận ghi theo ID đó.
    let mut orders = vec![];
    for (record, value) in records.iter().zip(values) {
        if let Record::Order(order) = record {
            let receipt = value["id"].as_str().and_then(|id| Uuid::parse_str(id).ok());
            orders.push((order, receipt.unwrap_or(order.id)));
        }
    }
    match import {
        None => {
            for (order, _) in orders {
                insert_order(tx, order)?;
            }
            Ok(())
        }
        Some(import) => merge_orders(tx, orders, &loaded, replacements, import),
    }
}

/// So lại mọi cột đã nạp. Lượt nhập so với bản đã đổi ID và cờ ẩn lịch theo kho đích.
pub(super) fn verify(db: &Connection, values: &[Value], import: Import<'_>) -> Result<()> {
    for mut record in decode(values, import)? {
        if let (Record::SceneTime(time), Some(_)) = (&mut record, import) {
            time.calendar_link_hidden = link_hidden(db, time)?;
        }
        let stored = record.stored(db)?;
        let same = match (&record, &stored) {
            // Khi nhập, dòng chính của máy được giữ nên chỉ cần có một dòng.
            (Record::Line(_), Some(_)) if import.is_some() => true,
            _ => {
                stored.map(|r| without_receipt_id(r, import))
                    == Some(without_receipt_id(record, import))
            }
        };
        if !same {
            return Err(unreadable("Stored calendar data differs from the package"));
        }
    }
    Ok(())
}

// Mốc gốc và giờ của cảnh không có cột ID: ID trong gói chỉ để ghép biên nhận, và N1 đổi nó khi
// Sao chép.
fn without_receipt_id(mut record: Record, import: Import<'_>) -> Record {
    if import.is_some() {
        match &mut record {
            Record::Origin(r) => r.id = Uuid::nil(),
            Record::SceneTime(r) => r.id = Uuid::nil(),
            // Giờ tạo nằm ở sổ của N1, và N1 giữ giờ của máy khi lấy bản gói.
            Record::Event(r) => {
                r.created_utc_ms = 0;
                r.tellings.sort_by_key(|t| t.telling_id);
            }
            _ => {}
        }
    }
    record
}

/// Giải mã và đổi ID con của bản sao. Nạp và hậu kiểm cùng gọi nên phải cho cùng kết quả.
fn decode(values: &[Value], import: Import<'_>) -> Result<Vec<Record>> {
    let mut records = values
        .iter()
        .map(Record::decode)
        .collect::<Result<Vec<_>>>()?;
    if let Some(import) = import {
        for record in &mut records {
            match record {
                Record::Event(event) if import.copy_origin(event.id).is_some() => {
                    copy_children(event, import.copy_origin(event.owner_scope_id).is_some());
                }
                Record::Order(order) if import.copy_origin(order.id).is_none() => {
                    // Chép riêng một sự kiện: cặp của bản sao đứng cạnh cặp gốc mang ID cũ.
                    let ends = [order.left_event_id, order.right_event_id];
                    if let Some(copy) = ends
                        .into_iter()
                        .find(|id| import.copy_origin(*id).is_some())
                    {
                        order.id = child(copy, "constraint_id", order.id);
                    }
                }
                _ => {}
            }
        }
    }
    Ok(records)
}

fn child(parent: Uuid, field: &str, id: Uuid) -> Uuid {
    Uuid::new_v5(&parent, format!("{field}:{id}").as_bytes())
}

fn copy_children(event: &mut Event, with_story: bool) {
    let parent = event.id;
    for telling in &mut event.tellings {
        telling.telling_id = child(parent, "telling_id", telling.telling_id);
    }
    if let Some(placement) = &mut event.placement {
        placement.placement_id = child(parent, "placement_id", placement.placement_id);
        // Khóa của điểm gồm cả ngữ cảnh. Chỉ khi chép riêng sự kiện thì hai bản mới chung ngữ
        // cảnh, và khi đó dùng lại ID sẽ đè lên điểm của bản gốc.
        if !with_story {
            for point in std::iter::once(&mut placement.start).chain(&mut placement.end) {
                point.point_id = child(parent, "point_id", point.point_id);
            }
        }
    }
}

fn has_origin(import: &ImportLoadContext<'_>, story: Uuid) -> bool {
    let story = story.to_string();
    import
        .module_records()
        .iter()
        .any(|r| r["kind"] == ORIGIN && r["owner_scope_id"] == story.as_str())
}

fn main_context(tx: &Connection, scope: Uuid) -> Result<Uuid> {
    Ok(tx.query_row(
        "SELECT context_id FROM contexts WHERE scope_id=? AND context_kind='main'",
        [scope.as_bytes()],
        |r| r.get(0).map(Uuid::from_bytes),
    )?)
}

fn insert_line(tx: &Transaction<'_>, context: Uuid, id: Uuid) -> Result<()> {
    if main_line(tx, context)?.is_none() {
        tx.execute(
            "INSERT INTO cal_world_lines(context_id,line_id,line_kind) VALUES(?,?,'main')",
            params![context.as_bytes(), id.as_bytes()],
        )?;
    }
    Ok(())
}

/// Dòng chính cho mục đang nạp. Máy chưa có thì lấy ID của gói, kể cả khi Truyện giữ bản máy nên
/// bản ghi dòng không được nạp.
fn need_line(tx: &Transaction<'_>, context: Uuid, import: Import<'_>) -> Result<Uuid> {
    if let Some(id) = main_line(tx, context)? {
        return Ok(id);
    }
    let Some(import) = import else {
        return Err(unreadable("Calendar data without a main line"));
    };
    let key = context.to_string();
    let id = import
        .module_records()
        .iter()
        .filter(|r| r["kind"] == LINE && r["context_id"] == key.as_str())
        .find_map(|r| Uuid::parse_str(r["id"].as_str()?).ok())
        // Kho nguồn có thể có giờ của cảnh mà chưa từng tạo dòng.
        .unwrap_or_else(|| child(context, "line_id", context));
    insert_line(tx, context, id)?;
    Ok(id)
}

fn register(tx: &Transaction<'_>, id: Uuid, kind: &str, scope: Uuid, created: i64) -> Result<()> {
    let matches: Option<bool> = tx
        .prepare_cached("SELECT kind=? AND owner_scope_id IS ? FROM objects WHERE object_id=?")?
        .query_row(params![kind, scope.as_bytes(), id.as_bytes()], |r| r.get(0))
        .optional()?;
    match matches {
        Some(true) => Ok(()),
        Some(false) => {
            Err(AppError::new("db.integrity").with_detail("Calendar object ledger mismatch"))
        }
        None => create_object(tx, id, kind, Some(scope), created),
    }
}

fn store_calendar(tx: &Transaction<'_>, r: &Calendar, replace: bool) -> Result<()> {
    let id = r.id.as_bytes();
    if replace {
        // Giữ hàng lịch vì giờ của cảnh đang trỏ tới nó, chỉ thay các phần.
        for table in ["cal_namings", "cal_regions", "cal_levels"] {
            tx.execute(&format!("DELETE FROM {table} WHERE calendar_id=?"), [id])?;
        }
        tx.execute(
            "UPDATE cal_calendars SET name=?,template_code=?,world_min_per_unit=?,anchor=?,
             display=?,created_utc_ms=? WHERE calendar_id=?",
            params![
                r.name,
                r.template_code,
                r.world_min_per_unit,
                r.anchor,
                r.display,
                r.created_utc_ms,
                id
            ],
        )?;
    } else {
        register(tx, r.id, CALENDAR_KIND, r.owner_scope_id, r.created_utc_ms)?;
        tx.execute(
            "INSERT INTO cal_calendars(calendar_id,scope_id,name,template_code,world_min_per_unit,
             anchor,display,created_utc_ms) VALUES(?,?,?,?,?,?,?,?)",
            params![
                id,
                r.owner_scope_id.as_bytes(),
                r.name,
                r.template_code,
                r.world_min_per_unit,
                r.anchor,
                r.display,
                r.created_utc_ms
            ],
        )?;
    }
    // Bậc cha có `sort` lớn hơn, ghi trước vì khóa ngoại tự tham chiếu.
    let mut levels: Vec<_> = r.levels.iter().collect();
    levels.sort_by_key(|level| std::cmp::Reverse(level.sort));
    for l in levels {
        tx.execute(
            "INSERT INTO cal_levels(calendar_id,level_id,name,level_kind,spec,parent_level_id,
             count_from,astro_length,sort) VALUES(?,?,?,?,?,?,?,?,?)",
            params![
                id,
                l.level_id,
                l.name,
                l.level_kind,
                l.spec,
                l.parent_level_id,
                l.count_from,
                l.astro_length,
                l.sort
            ],
        )?;
    }
    for n in &r.namings {
        tx.execute(
            "INSERT INTO cal_namings(calendar_id,naming_id,name,level_id,naming_kind,list1,list2,
             offset1,offset2,count_scope,leap_after) VALUES(?,?,?,?,?,?,?,?,?,?,?)",
            params![
                id,
                n.naming_id,
                n.name,
                n.level_id,
                n.naming_kind,
                n.list1,
                n.list2,
                n.offset1,
                n.offset2,
                n.count_scope,
                n.leap_after
            ],
        )?;
    }
    for region in &r.regions {
        tx.execute(
            "INSERT INTO cal_regions(calendar_id,region_no,region_label,start_mark)
             VALUES(?,?,?,?)",
            params![id, region.region_no, region.region_label, region.start_mark],
        )?;
    }
    Ok(())
}

/// Lịch ở Lưu trữ tại kho đích thì ẩn, không theo trạng thái ở kho nguồn.
fn refresh_links(tx: &Transaction<'_>, calendar: Uuid) -> Result<()> {
    tx.execute(
        "UPDATE cal_scene_times SET calendar_link_hidden=
           (SELECT lifecycle='archived' FROM objects WHERE object_id=?1)
         WHERE shown_calendar_id=?1",
        [calendar.as_bytes()],
    )?;
    Ok(())
}

fn link_hidden(db: &Connection, time: &SceneTime) -> Result<bool> {
    let Some(calendar) = time.shown_calendar_id else {
        return Ok(time.calendar_link_hidden);
    };
    Ok(db
        .prepare_cached("SELECT lifecycle='archived' FROM objects WHERE object_id=?")?
        .query_row([calendar.as_bytes()], |r| r.get(0))?)
}

fn store_origin(tx: &Transaction<'_>, r: &Origin) -> Result<()> {
    tx.execute(
        "INSERT INTO cal_story_origins(story_id,world_start_mark,narrator_mark,gap_threshold_min,
         world_start_length_min,narrator_length_min,world_start_coordinate_kind,
         narrator_coordinate_kind) VALUES(?,?,?,?,?,?,?,?) ON CONFLICT(story_id) DO UPDATE SET
         world_start_mark=excluded.world_start_mark,narrator_mark=excluded.narrator_mark,
         gap_threshold_min=excluded.gap_threshold_min,
         world_start_length_min=excluded.world_start_length_min,
         narrator_length_min=excluded.narrator_length_min,
         world_start_coordinate_kind=excluded.world_start_coordinate_kind,
         narrator_coordinate_kind=excluded.narrator_coordinate_kind",
        params![
            r.owner_scope_id.as_bytes(),
            r.world_start_mark,
            r.narrator_mark,
            r.gap_threshold_min,
            r.world_start_length_min,
            r.narrator_length_min,
            r.world_start_coordinate_kind,
            r.narrator_coordinate_kind
        ],
    )?;
    Ok(())
}

fn store_event(tx: &Transaction<'_>, r: &Event, replace: bool, import: Import<'_>) -> Result<()> {
    let keys = [r.context_id.as_bytes(), r.id.as_bytes()];
    if replace {
        tx.execute(
            "UPDATE cal_events SET title=?3,summary=?4 WHERE context_id=?1 AND event_id=?2",
            params![keys[0], keys[1], r.title, r.summary],
        )?;
        let placed: Vec<[Option<[u8; 16]>; 3]> = tx
            .prepare_cached(PLACED)?
            .query_map(keys, |row| Ok([row.get(0)?, row.get(1)?, row.get(2)?]))?
            .collect::<rusqlite::Result<_>>()?;
        tx.execute(CLEAR_PLACED, keys)?;
        tx.execute(
            "DELETE FROM cal_tellings WHERE context_id=? AND event_id=?",
            keys,
        )?;
        for [line, start, end] in placed {
            for point in [start, end].into_iter().flatten() {
                tx.execute(CLEAR_POINT, params![keys[0], line, point])?;
            }
        }
    } else {
        register(tx, r.id, EVENT_KIND, r.owner_scope_id, r.created_utc_ms)?;
        tx.execute(
            "INSERT INTO cal_events(context_id,event_id,title,summary) VALUES(?,?,?,?)",
            params![keys[0], keys[1], r.title, r.summary],
        )?;
    }
    if let Some(placement) = &r.placement {
        store_placement(tx, r, placement, import)?;
    }
    for telling in &r.tellings {
        tx.execute(
            "INSERT INTO cal_tellings(telling_id,context_id,event_id,scene_id) VALUES(?,?,?,?)",
            params![
                telling.telling_id.as_bytes(),
                keys[0],
                keys[1],
                telling.scene_id.as_bytes()
            ],
        )?;
    }
    Ok(())
}

fn store_placement(
    tx: &Transaction<'_>,
    event: &Event,
    r: &Placement,
    import: Import<'_>,
) -> Result<()> {
    let line = need_line(tx, event.context_id, import)?;
    for point in std::iter::once(&r.start).chain(&r.end) {
        tx.execute(
            "INSERT INTO cal_world_points(context_id,line_id,point_id,coordinate_kind,world_min,
             length_min) VALUES(?,?,?,coalesce(?,'world_min'),?,?)",
            params![
                event.context_id.as_bytes(),
                line.as_bytes(),
                point.point_id.as_bytes(),
                point.coordinate_kind,
                point.world_min,
                point.length_min
            ],
        )?;
    }
    tx.execute(
        "INSERT INTO cal_event_placements(placement_id,context_id,event_id,line_id,start_point_id,
         end_point_id,placement_code,confirmed_utc_ms) VALUES(?,?,?,?,?,?,'confirmed',?)",
        params![
            r.placement_id.as_bytes(),
            event.context_id.as_bytes(),
            event.id.as_bytes(),
            line.as_bytes(),
            r.start.point_id.as_bytes(),
            r.end.as_ref().map(|end| end.point_id.into_bytes()),
            r.confirmed_utc_ms
        ],
    )?;
    Ok(())
}

fn store_scene_time(tx: &Transaction<'_>, r: &SceneTime, import: Import<'_>) -> Result<()> {
    let hidden = if import.is_some() {
        need_line(tx, r.context_id, import)?;
        link_hidden(tx, r)?
    } else {
        r.calendar_link_hidden
    };
    tx.execute(
        "INSERT INTO cal_scene_times(context_id,scene_id,start_mark,end_mark,start_world_min,
         end_world_min,shown_calendar_id,calendar_link_hidden,updated_utc_ms,start_length_min,
         end_length_min)
         VALUES(?,?,?,?,?,?,?,?,?,?,?) ON CONFLICT(context_id,scene_id) DO UPDATE SET
         start_mark=excluded.start_mark,end_mark=excluded.end_mark,
         start_world_min=excluded.start_world_min,end_world_min=excluded.end_world_min,
         start_length_min=excluded.start_length_min,end_length_min=excluded.end_length_min,
         shown_calendar_id=excluded.shown_calendar_id,
         calendar_link_hidden=excluded.calendar_link_hidden,updated_utc_ms=excluded.updated_utc_ms",
        params![
            r.context_id.as_bytes(),
            r.scene_id.as_bytes(),
            r.start_mark.0.to_string(),
            r.end_mark.as_ref().map(|mark| mark.0.to_string()),
            r.start_world_min,
            r.end_world_min,
            r.shown_calendar_id.map(Uuid::into_bytes),
            hidden,
            r.updated_utc_ms,
            r.start_length_min,
            r.end_length_min
        ],
    )?;
    Ok(())
}

fn insert_order(tx: &Transaction<'_>, r: &Order) -> Result<()> {
    tx.execute(
        "INSERT INTO cal_event_constraints(constraint_id,context_id,left_event_id,right_event_id,
         constraint_code) VALUES(?,?,?,?,?)",
        params![
            r.id.as_bytes(),
            r.context_id.as_bytes(),
            r.left_event_id.as_bytes(),
            r.right_event_id.as_bytes(),
            r.constraint_code
        ],
    )?;
    Ok(())
}

fn pair(left: Uuid, right: Uuid) -> (Uuid, Uuid) {
    (left.min(right), left.max(right))
}

/// Ghép quan hệ thứ tự của gói vào máy theo cặp sự kiện. `constraint_id` không dùng để so vì mỗi
/// lần đặt lại là một ID mới. Cặp không nạp được đánh dấu để N1 ghi `keep_local`.
fn merge_orders(
    tx: &Transaction<'_>,
    orders: Vec<(&Order, Uuid)>,
    loaded: &BTreeSet<Uuid>,
    replacements: &BTreeSet<Uuid>,
    import: &ImportLoadContext<'_>,
) -> Result<()> {
    // Hai đầu cùng lấy bản gói thì theo gói, kể cả khi gói không có cặp.
    for event in loaded.intersection(replacements) {
        let others: Vec<([u8; 16], Uuid)> = tx
            .prepare_cached(ORDERS_OF)?
            .query_map([event.as_bytes()], |r| {
                Ok((r.get(0)?, r.get(1).map(Uuid::from_bytes)?))
            })?
            .collect::<rusqlite::Result<_>>()?;
        for (constraint, other) in others {
            if loaded.contains(&other) {
                tx.execute(
                    "DELETE FROM cal_event_constraints WHERE constraint_id=?",
                    [constraint],
                )?;
            }
        }
    }
    let mut by_context = BTreeMap::<Uuid, Vec<(&Order, Uuid)>>::new();
    for (order, receipt) in orders {
        let group = by_context.entry(order.context_id).or_default();
        group.push((order, receipt));
    }
    for (context, orders) in by_context {
        let local: BTreeSet<(Uuid, Uuid)> = tx
            .prepare_cached(
                "SELECT left_event_id,right_event_id FROM cal_event_constraints
                 WHERE context_id=? AND constraint_code IN ('before','same_time')",
            )?
            .query_map([context.as_bytes()], |r| {
                Ok(pair(
                    r.get(0).map(Uuid::from_bytes)?,
                    r.get(1).map(Uuid::from_bytes)?,
                ))
            })?
            .collect::<rusqlite::Result<_>>()?;
        let (wanted, unwanted): (Vec<_>, Vec<_>) = orders.into_iter().partition(|(o, _)| {
            // Cặp máy đã gỡ không sống lại khi cả hai sự kiện giữ hay giống máy.
            (loaded.contains(&o.left_event_id) || loaded.contains(&o.right_event_id))
                && !local.contains(&pair(o.left_event_id, o.right_event_id))
        });
        for (_, receipt) in unwanted {
            import.skip_record(ORDER, receipt);
        }
        let edges: Vec<_> = wanted
            .iter()
            .map(|(o, _)| {
                let before = o.constraint_code == "before";
                (o.left_event_id, o.right_event_id, before)
            })
            .collect();
        let context = ContextId::from_bytes(context.into_bytes());
        let fits = event_order::without_cycles(tx, context, &edges)?;
        for ((order, receipt), fits) in wanted.into_iter().zip(fits) {
            if fits {
                insert_order(tx, order)?;
            } else {
                import.skip_record(ORDER, receipt);
            }
        }
    }
    Ok(())
}
