//! Nghiệm thu P-A84: xét lại cả ngữ cảnh và đọc trong giao dịch chỉ đọc.
use super::*;
use crate::foundation::n1_vault::storage::DbFile;

type Work = Vec<(Uuid, String, String)>;

/// Mọi việc của M7: dữ kiện, trạng thái, lý do.
fn work(tx: &Transaction) -> Work {
    tx.prepare(
        "SELECT dedupe_key,state,json_extract(payload,'$.reason') FROM review_queue
         WHERE source_part='m07_moc' ORDER BY rowid",
    )
    .unwrap()
    .query_map([], |r| {
        let key: String = r.get(0)?;
        let fact = Uuid::parse_str(key.trim_start_matches("shift:")).unwrap();
        Ok((fact, r.get(1)?, r.get(2)?))
    })
    .unwrap()
    .collect::<Result<_, _>>()
    .unwrap()
}
fn one(fact: Uuid, state: &str, reason: &str) -> Work {
    vec![(fact, state.into(), reason.into())]
}
fn recheck(tx: &Transaction, f: &Fixture) {
    FactsShift(f).recalculate(tx, f.context, 20).unwrap()
}
fn set_state(tx: &Transaction, state: &str) {
    tx.execute("UPDATE review_queue SET state=?", [state])
        .unwrap();
}
pub(super) fn chapter_state(tx: &Transaction, f: &Fixture, n: usize, lifecycle: &str) {
    let id = f.chapters[n - 1].to_bytes();
    let op = (lifecycle == "archived").then(|| OpId::new().to_bytes());
    if let Some(op) = op {
        tx.execute(
            "INSERT INTO archive_ops (op_id,op_kind,root_object_id,requested_utc_ms)
             VALUES (?,'archive',?,1)",
            params![op, id],
        )
        .unwrap();
    }
    tx.execute(
        "UPDATE objects SET lifecycle=?,archive_op_id=? WHERE object_id=?",
        params![lifecycle, op, id],
    )
    .unwrap();
}

// Ca 10: dữ kiện ở Chương đang Lưu trữ. Đo `commit_seq` nên mỗi lượt một giao dịch.
#[test]
fn an_archived_boundary_opens_one_item_and_then_rests() {
    with_story(|vault, _, f| {
        let fact = run_write(vault, |tx| {
            let fact = f.facts(tx).seed(A, f.c(3), f.c(5));
            f.facts(tx).seed(B, f.c(1), f.c(2));
            chapter_state(tx, f, 5, "archived");
            Ok(fact)
        });
        let seq = || {
            vault
                .read(DbFile::Workspace, |db| {
                    let sql = "SELECT commit_seq FROM workspace_marks";
                    Ok(db.query_row(sql, [], |r| r.get::<_, i64>(0))?)
                })
                .unwrap()
        };
        let turn = || {
            run_write(vault, |tx| {
                recheck(tx, f);
                Ok(())
            })
        };
        turn();
        let first = seq();
        turn();
        turn();
        assert_eq!(seq(), first);
        run_write(vault, |tx| {
            assert_eq!(work(tx), one(fact, "open", "boundary_missing"));
            Ok(())
        });
    });
}

// Bất biến 6: mâu thuẫn tự ghi không mở việc, việc sẵn có thì cập nhật hoặc đóng.
#[test]
fn a_conflict_never_opens_work_but_updates_what_exists() {
    check(|tx, f| {
        let fact = f.facts(tx).seed(A, f.c(3), f.c(5));
        let other = f.facts(tx).seed(B, f.c(3), f.c(5));
        recheck(tx, f);
        assert_eq!(work(tx), vec![]);

        chapter_state(tx, f, 5, "archived");
        tx.execute(
            "UPDATE moc_fact_states SET end_mode='ongoing',end_chapter_id=NULL WHERE fact_id=?",
            [other.as_bytes()],
        )
        .unwrap();
        recheck(tx, f);
        assert_eq!(work(tx), one(fact, "open", "boundary_missing"));
        chapter_state(tx, f, 5, "active");
        recheck(tx, f);
        assert_eq!(work(tx), one(fact, "open", "conflict"));
        // Đã xong thì mâu thuẫn không mở lại, dù trước đó xong vì lý do khác.
        for reason in ["conflict", "boundary_missing"] {
            tx.execute(
                "UPDATE review_queue SET state='done',payload=json_set(payload,'$.reason',?)",
                [reason],
            )
            .unwrap();
            recheck(tx, f);
            assert_eq!(work(tx), one(fact, "done", reason));
        }
        set_state(tx, "open");
        tx.execute(
            "DELETE FROM moc_fact_states WHERE fact_id=?",
            [other.as_bytes()],
        )
        .unwrap();
        recheck(tx, f);
        assert_eq!(work(tx)[0].1, "done");
    })
}

#[test]
fn settled_work_reopens_only_for_a_new_reason() {
    check(|tx, f| {
        let fact = f.facts(tx).seed(A, f.c(3), f.c(5));
        chapter_state(tx, f, 5, "archived");
        recheck(tx, f);
        for state in ["done", "dismissed"] {
            set_state(tx, state);
            recheck(tx, f);
            assert_eq!(work(tx), one(fact, state, "boundary_missing"));
        }
        chapter_state(tx, f, 5, "active");
        tx.execute(
            // Cuối cùng Chương với đầu là «chỉ trong Chương này» (P-G14), nên khoảng đảo dùng Chương 1.
            "UPDATE moc_fact_states SET end_chapter_id=?",
            [f.chapters[0].to_bytes()],
        )
        .unwrap();
        for state in ["done", "dismissed"] {
            tx.execute(
                "UPDATE review_queue SET state=?,payload=json_set(payload,'$.reason','boundary_missing')",
                [state],
            )
            .unwrap();
            recheck(tx, f);
            assert_eq!(work(tx), one(fact, "open", "empty_range"));
        }
    })
}

#[test]
fn recheck_without_timeline_only_trusts_chapters() {
    check(|tx, f| {
        f.facts(tx).seed(B, f.s(1), f.c(4));
        let fact = f.facts(tx).seed(A, f.c(3), f.c(5));
        chapter_state(tx, f, 5, "archived");
        f.off = true;
        recheck(tx, f);
        assert_eq!(work(tx), one(fact, "open", "boundary_missing"));
        set_state(tx, "done");
        recheck(tx, f);
        assert_eq!(work(tx), one(fact, "done", "boundary_missing"));
    })
}

// Ca 7: kho chỉ đọc vẫn đọc được bằng `&Transaction`, cố ghi trong đó thì lỗi.
#[test]
fn a_read_only_vault_still_answers() {
    let (dir, vault, _, f) = story_fixture();
    run_write(&vault, |tx| {
        f.facts(tx).seed(A, f.c(3), f.c(5));
        tx.execute_batch(
            "INSERT INTO vault_capabilities (capability_key,owner_part,format_version,
                need_to_write,first_app_version,added_utc_ms)
             VALUES ('test.unknown','test',1,1,'9.0.0',1)",
        )?;
        Ok(())
    });
    drop(vault);
    let vault = dir.open();
    assert!(vault.is_read_only());
    let read = || {
        vault
            .read_transaction(DbFile::Workspace, |tx| Ok(f.facts(tx).at(f.c(3))))
            .unwrap()
    };
    assert_eq!(read(), val(A));
    let refused = vault.read_transaction(DbFile::Workspace, |tx| {
        tx.execute("DELETE FROM moc_fact_states", [])?;
        Ok(())
    });
    assert_eq!(refused.unwrap_err().code, "internal.bug");
    assert_eq!(read(), val(A));
}

fn recorded_bounds(tx: &Transaction) -> serde_json::Value {
    let payload: String = tx
        .query_row("SELECT payload FROM review_queue", [], |r| r.get(0))
        .unwrap();
    serde_json::from_str::<serde_json::Value>(&payload).unwrap()["missing"].clone()
}

// Nghiệm thu P-F77 ca 3: việc chỉ do Chương thì Chương trở lại là đóng, kể cả khi Timeline tắt và biên
// kia là cảnh.
#[test]
fn a_returning_chapter_closes_its_work_without_the_timeline() {
    for state in ["open", "done", "dismissed"] {
        check(|tx, f| {
            let fact = f.facts(tx).seed(A, f.s(1), f.c(5));
            f.off = true;
            chapter_state(tx, f, 5, "archived");
            recheck(tx, f);
            assert_eq!(work(tx), one(fact, "open", "boundary_missing"));
            set_state(tx, state);
            chapter_state(tx, f, 5, "active");
            recheck(tx, f);
            let closed = "SELECT state='done' AND closed_by='app' FROM review_queue";
            assert!(tx.query_row(closed, [], |r| r.get::<_, bool>(0)).unwrap());
        })
    }
}

// Ca kề bên: cảnh cũng mất, hoặc việc ghi trước khi có danh sách mốc, thì chờ Timeline bật.
#[test]
fn work_that_may_need_a_scene_waits_for_the_timeline() {
    for old_row in [false, true] {
        check(|tx, f| {
            let fact = f.facts(tx).seed(A, f.s(2), f.c(5));
            f.deleted = !old_row;
            chapter_state(tx, f, 5, "archived");
            recheck(tx, f);
            if old_row {
                tx.execute(
                    "UPDATE review_queue SET payload=json_remove(payload,'$.missing')",
                    [],
                )
                .unwrap();
            } else {
                let (Scene(scene), Chapter(chapter)) = (f.s(2), f.c(5)) else {
                    unreachable!()
                };
                assert_eq!(
                    recorded_bounds(tx),
                    serde_json::json!([
                        {"kind":"scene","id":scene},
                        {"kind":"chapter","id":chapter.0}
                    ])
                );
            }
            f.off = true;
            // Lượt xét khi Timeline tắt không được quên cảnh đã báo mất.
            recheck(tx, f);
            chapter_state(tx, f, 5, "active");
            recheck(tx, f);
            assert_eq!(work(tx), one(fact, "open", "boundary_missing"));
            f.off = false;
            f.deleted = false;
            recheck(tx, f);
            assert_eq!(work(tx)[0].1, "done");
        })
    }
}

// Ca kề bên: việc đã bỏ qua mà mốc mất chuyển từ Chương sang cảnh thì không bị coi là đã hết.
#[test]
fn dismissed_work_follows_the_bound_that_is_missing() {
    check(|tx, f| {
        let fact = f.facts(tx).seed(A, f.s(2), f.c(5));
        chapter_state(tx, f, 5, "archived");
        recheck(tx, f);
        set_state(tx, "dismissed");
        f.deleted = true;
        recheck(tx, f);
        chapter_state(tx, f, 5, "active");
        f.off = true;
        recheck(tx, f);
        assert_eq!(work(tx), one(fact, "dismissed", "boundary_missing"));
    })
}
