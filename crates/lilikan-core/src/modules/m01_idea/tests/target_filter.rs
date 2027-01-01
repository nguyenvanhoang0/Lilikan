//! Nghiệm thu P-A88: lọc danh sách ý theo Chương, bản thảo hoặc cảnh.
use std::sync::{
    Arc,
    atomic::{AtomicUsize, Ordering},
};

use rusqlite::hooks::{AuthAction, AuthContext, Authorization};
use serde_json::{Value, json};

use super::{
    m17::draft,
    m26::enable,
    use_list::{Scenes, chapter, scene},
    *,
};
use crate::foundation::n1_vault::archive;

fn attach(vault: &Vault, idea: Uuid, target: Uuid, code: &str) -> Uuid {
    let id = attach_idea_use(vault, OpId::new(), idea, target, NOW).unwrap();
    set_idea_use_code(vault, OpId::new(), id, code, NOW).unwrap();
    id
}

// Chèn thẳng để dựng được cặp mà lệnh gắn không cho tạo, và để gắn ý không có Doc.
fn insert_use(tx: &Transaction<'_>, idea: Uuid, target: Uuid, code: &str) -> Result<(), AppError> {
    tx.execute(
        "INSERT INTO idea_uses (use_id, idea_id, context_id, target_id, target_kind, use_code,
                                operation_id, created_utc_ms)
         SELECT ?1, ?2, c.context_id, o.object_id, o.kind, ?4, ?1, ?5
         FROM objects o JOIN contexts c
           ON c.scope_id = o.owner_scope_id AND c.context_kind IN ('main', 'library')
         WHERE o.object_id = ?3",
        params![
            Uuid::new_v4().as_bytes(),
            idea.as_bytes(),
            target.as_bytes(),
            code,
            NOW
        ],
    )?;
    Ok(())
}

fn archive_object(vault: &Vault, id: Uuid) {
    vault
        .write(DbFile::Workspace, |tx| {
            archive::archive(
                tx,
                &ArchiveOperation {
                    op_id: OpId::new(),
                    root_object_id: id,
                    reason: None,
                    now: NOW,
                },
                &[],
            )?;
            Ok(())
        })
        .unwrap();
}

fn ids(page: &Value) -> Vec<Uuid> {
    page["items"]
        .as_array()
        .unwrap()
        .iter()
        .map(|row| serde_json::from_value(row["id"].clone()).unwrap())
        .collect()
}

// Ca 1: mỗi loại đích chỉ trả ý của nó, giữ thứ tự của danh sách không lọc.
#[test]
fn lists_only_ideas_linked_to_the_open_target() {
    let (_dir, vault, library, story) = fixture();
    let ideas: Vec<_> = (0..12)
        .map(|_| create(&vault, story.0, None, BODY))
        .collect();
    let opened = chapter(&vault, story, None);
    let other = chapter(&vault, story, None);
    let page = scene(&vault, story);
    let text = vault
        .write(DbFile::Workspace, |tx| draft(tx, story.0))
        .unwrap();
    for (target, linked) in [
        (opened, &ideas[2..5]),
        (other, &ideas[4..8]),
        (page, &ideas[7..9]),
        (text, &ideas[9..10]),
    ] {
        for idea in linked {
            attach(&vault, *idea, target, "reference");
        }
    }
    let all = ids(&idea_page(&vault, json!({})));
    assert_eq!(all.len(), 12);
    for (target, linked) in [
        (opened, &ideas[2..5]),
        (other, &ideas[4..8]),
        (page, &ideas[7..9]),
        (text, &ideas[9..10]),
    ] {
        let expected: Vec<_> = all
            .iter()
            .copied()
            .filter(|id| linked.contains(id))
            .collect();
        for filters in [
            json!({"target_id":target}),
            json!({"target_id":target,"scope_id":story.0}),
        ] {
            let result = idea_page(&vault, filters);
            assert_eq!(ids(&result), expected);
            assert_eq!(result["total"], expected.len());
        }
        // Phạm vi vẫn áp dụng: các ý đều thuộc Truyện.
        let outside = idea_page(&vault, json!({"target_id":target,"scope_id":library}));
        assert_eq!(outside["total"], 0);
    }
}

// Ca 2: hai lượt còn gắn vào cùng Chương, dữ liệu nhập từ gói có thể mang.
#[test]
fn returns_one_row_for_two_uses_of_the_same_target() {
    let (_dir, vault, library, story) = fixture();
    let idea = create(&vault, library, None, BODY);
    create(&vault, library, None, BODY);
    let target = chapter(&vault, story, None);
    attach(&vault, idea, target, "reference");
    vault
        .write(DbFile::Workspace, |tx| insert_use(tx, idea, target, "used"))
        .unwrap();
    for filters in [
        json!({"target_id":target}),
        json!({"target_id":target,"use_code":"reference"}),
        json!({"target_id":target,"use_code":"used"}),
    ] {
        let result = idea_page(&vault, filters);
        assert_eq!(ids(&result), [idea]);
        assert_eq!(result["total"], 1);
    }
}

// Ca 3: loại dùng xét trên đúng đích; các bộ lọc khác lấy phần giao, có và không có chữ tìm.
#[test]
fn intersects_the_target_with_every_other_filter() {
    let (_dir, vault, _, story) = fixture();
    let index = bind(&vault);
    let [fifth, twelfth] = [chapter(&vault, story, None), chapter(&vault, story, None)];
    // `moved`: Đã dùng ở Chương khác, chỉ Tham khảo ở Chương đang mở.
    let moved = create(&vault, story.0, Some("Mái chèo"), BODY);
    attach(&vault, moved, fifth, "used");
    attach(&vault, moved, twelfth, "reference");
    let used = create(&vault, story.0, Some("Mái chèo"), BODY);
    attach(&vault, used, twelfth, "used");
    let plain = create(&vault, story.0, Some("Bến"), BODY);
    attach(&vault, plain, twelfth, "used");
    let elsewhere = create(&vault, story.0, Some("Mái chèo"), BODY);
    attach(&vault, elsewhere, fifth, "used");
    create(&vault, story.0, Some("Mái chèo"), BODY);
    for (idea, name) in [(used, "Lá thư"), (elsewhere, "Con đò")] {
        let tag = create_tag(&vault, OpId::new(), story.0, name).unwrap();
        link_tag(&vault, OpId::new(), idea, tag.id, true, NOW).unwrap();
    }
    enable(&vault, story.0, true);
    set_idea_lifecycle(&vault, OpId::new(), plain, "keep", NOW).unwrap();
    catch_up(&index);

    let sorted = |mut list: Vec<Uuid>| {
        list.sort();
        list
    };
    for (filters, expected) in [
        (json!({}), vec![moved, used, plain]),
        (json!({"use_code":"used"}), vec![used, plain]),
        (json!({"use_code":"reference"}), vec![moved]),
        (json!({"use_code":"planned"}), vec![]),
        (json!({"use_code":"none"}), vec![]),
        (json!({"tag_name":"Lá thư"}), vec![used]),
        (json!({"tag_name":"Con đò"}), vec![]),
        (json!({"lifecycle_code":"keep"}), vec![plain]),
        (json!({"text":"mai cheo"}), vec![moved, used]),
        (json!({"text":"mai cheo","use_code":"used"}), vec![used]),
        (
            json!({"text":"mai cheo","use_code":"used","tag_name":"Lá thư","lifecycle_code":"new"}),
            vec![used],
        ),
    ] {
        for scope in [None, Some(story.0)] {
            let mut request = filters.clone();
            request["target_id"] = json!(twelfth);
            if let Some(scope) = scope {
                request["scope_id"] = json!(scope);
            }
            let result = idea_page(&vault, request.clone());
            assert_eq!(sorted(ids(&result)), sorted(expected.clone()), "{request}");
            assert_eq!(result["total"], expected.len(), "{request}");
        }
    }

    // Thẻ của ý không gắn đích thì không đưa ra để chọn; số lượt dùng vẫn là tổng mọi đích.
    let result = idea_page(&vault, json!({"target_id":twelfth}));
    assert_eq!(result["tag_names"], json!(["Lá thư"]));
    let row = result["items"]
        .as_array()
        .unwrap()
        .iter()
        .find(|row| row["id"] == json!(moved))
        .unwrap();
    assert_eq!(
        row["use_summary"],
        json!({"reference":1,"planned":0,"used":1})
    );
}

// Ca 4: lượt đã gỡ không tính; ý ở Lưu trữ theo đúng lựa chọn Lưu trữ như nay.
#[test]
fn skips_detached_uses_and_follows_the_archive_choice() {
    let (_dir, vault, library, story) = fixture();
    let target = chapter(&vault, story, None);
    let [kept, detached, archived] = [(); 3].map(|()| create(&vault, library, None, BODY));
    for idea in [kept, archived] {
        attach(&vault, idea, target, "used");
    }
    let gone = attach(&vault, detached, target, "used");
    detach_idea_use(&vault, OpId::new(), gone, NOW).unwrap();
    archive_idea(
        &vault,
        &ArchiveOperation {
            op_id: OpId::new(),
            root_object_id: archived,
            reason: None,
            now: NOW,
        },
    )
    .unwrap();
    for (archive, expected) in [(false, kept), (true, archived)] {
        for filters in [
            json!({"target_id":target,"archived":archive,"limit":24}),
            json!({"target_id":target,"archived":archive,"limit":24,"use_code":"used"}),
        ] {
            let request = serde_json::from_value(filters).unwrap();
            let result = serde_json::to_value(
                commands::idea_list(&vault, &Scenes::default(), request).unwrap(),
            )
            .unwrap();
            assert_eq!(ids(&result), [expected]);
        }
    }
}

// Ca 5: đích ở Lưu trữ vẫn trả ý; ID không có hoặc không phải đích chỉ ra trống.
#[test]
fn reads_archived_targets_and_ignores_unknown_ones() {
    let (_dir, vault, _, story) = fixture();
    let idea = create(&vault, story.0, None, BODY);
    let tag = create_tag(&vault, OpId::new(), story.0, "Lá thư").unwrap();
    link_tag(&vault, OpId::new(), idea, tag.id, true, NOW).unwrap();
    let text = vault
        .write(DbFile::Workspace, |tx| draft(tx, story.0))
        .unwrap();
    for target in [chapter(&vault, story, None), text] {
        attach(&vault, idea, target, "planned");
        archive_object(&vault, target);
        assert_eq!(ids(&idea_page(&vault, json!({"target_id":target}))), [idea]);
    }
    for target in [Uuid::new_v4(), idea, story.0] {
        let result = idea_page(&vault, json!({"target_id":target}));
        assert_eq!(result["items"], json!([]));
        assert_eq!(result["total"], 0);
        assert_eq!(result["tag_names"], json!([]));
        assert!(result["next"].is_null());
    }
}

// Ca 7: ba ý gắn nằm cuối 5.000 ý; đếm SELECT lúc chuẩn bị câu lệnh như ca của P-B46.
#[test]
fn finds_linked_ideas_at_the_end_with_a_fixed_statement_count() {
    let (_dir, vault, library, story) = fixture();
    let target = chapter(&vault, story, None);
    let linked: Vec<_> = (0..3).map(|_| Uuid::new_v4()).collect();
    vault
        .write(DbFile::Workspace, |tx| {
            for (step, id) in linked.iter().enumerate() {
                let now = UtcMs::try_from(step).unwrap();
                ideas::insert_idea(tx, *id, library, "An", None, now)?;
                insert_use(tx, *id, target, "reference")?;
            }
            Ok(())
        })
        .unwrap();
    let expected: Vec<_> = linked.into_iter().rev().collect();
    let mut counts = Vec::new();
    for added in [47, 4950] {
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
        let first = vault
            .read(DbFile::Workspace, |conn| {
                conn.authorizer(Some(move |ctx: AuthContext<'_>| {
                    if matches!(ctx.action, AuthAction::Select) {
                        counter.fetch_add(1, Ordering::Relaxed);
                    }
                    Authorization::Allow
                }))?;
                let request =
                    serde_json::from_value(json!({"target_id":target,"archived":false,"limit":24}))
                        .unwrap();
                let page = ideas::read_page(&vault, conn, &request, Some(&[target]))?;
                conn.authorizer(None::<fn(AuthContext<'_>) -> Authorization>)?;
                Ok(serde_json::to_value(page).unwrap())
            })
            .unwrap();
        counts.push(count.load(Ordering::Relaxed));
        assert_eq!(ids(&first), expected);
        assert_eq!(first["total"], 3);
        assert!(first["next"].is_null());
    }
    assert!(counts[0] > 0);
    assert_eq!(counts[0], counts[1]);

    let mut seen = Vec::new();
    let mut cursor = Value::Null;
    for _ in 0..3 {
        let mut request = json!({"target_id":target,"limit":1});
        if !cursor.is_null() {
            request["cursor"] = cursor;
        }
        let page = idea_page(&vault, request);
        seen.extend(ids(&page));
        cursor = page["next"].clone();
    }
    assert_eq!(seen, expected);
    assert!(cursor.is_null());
    // Ca 6, hồi quy: không gửi đích thì vẫn đủ mọi ý.
    assert_eq!(idea_page(&vault, json!({}))["total"], 5000);
}
