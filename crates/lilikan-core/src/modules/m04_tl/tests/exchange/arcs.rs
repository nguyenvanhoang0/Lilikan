//! Nghiệm thu P-M49: Arc là đối tượng N1 trong gói sao lưu và gói nhập.
use super::*;
use round_one::apply;

fn shelve(c: &Case, arc: Uuid) {
    archive_arc(&c.f.vault, c.f.context, arc, OpId::new(), NOW).unwrap();
}
fn second_arc(c: &Case) -> Uuid {
    let id = create_arc(&c.f.vault, c.f.context, OpId::new(), "second", None, NOW).unwrap();
    let target = ArcTarget::Scene(c.scene);
    add_arc_member(&c.f.vault, c.f.context, id, OpId::new(), target).unwrap();
    id
}
fn lifecycle(v: &Vault, arc: Uuid) -> Option<String> {
    v.read_object(arc).unwrap().map(|o| o.lifecycle)
}
// Hình dạng bản ghi do bản app trước phiếu này ghi.
fn legacy_package(c: &Case) -> PathBuf {
    let mut rows = records(c);
    for row in rows.iter_mut().filter(|r| r["kind"] == "tl_arc") {
        let fields = row.as_object_mut().unwrap();
        fields.remove("owner_scope_id");
        fields.remove("created_utc_ms");
    }
    c.capture(&Wire(rows))
}

// Ca 8.
#[test]
fn backup_keeps_each_arc_state() {
    let c = Case::new();
    let live = second_arc(&c);
    let whole = c.f.view(c.key);
    shelve(&c, c.arc);
    let v = c.roundtrip();
    assert_eq!(read_timeline(&v, c.key).unwrap(), c.f.view(c.key));
    assert_eq!(lifecycle(&v, c.arc).as_deref(), Some("archived"));
    assert_eq!(lifecycle(&v, live).as_deref(), Some("active"));
    assert_eq!(
        v.read_object(live).unwrap().unwrap().created_utc_ms,
        c.f.vault.read_object(live).unwrap().unwrap().created_utc_ms
    );
    restore_arc(&v, c.f.context, c.arc, OpId::new(), NOW).unwrap();
    assert_eq!(read_timeline(&v, c.key).unwrap(), whole);
}

// Ca 9.
#[test]
fn package_without_arc_objects_loads_as_active() {
    let c = Case::new();
    let before = c.f.view(c.key);
    let v = c.restore(&legacy_package(&c)).unwrap();
    assert_eq!(read_timeline(&v, c.key).unwrap(), before);
    assert_eq!(lifecycle(&v, c.arc).as_deref(), Some("active"));
    archive_arc(&v, c.f.context, c.arc, OpId::new(), NOW).unwrap();
    assert!(read_timeline(&v, c.key).unwrap().arcs.is_empty());
}

// Hàng do bản app trước phiếu này ghi: có trong tl_arcs, chưa có trong sổ N1.
fn unregistered_arc(v: &Vault, c: &Case, id: Uuid, title: &str) {
    v.write(DbFile::Workspace, |tx| {
        tx.execute(
            "INSERT INTO tl_arcs(context_id, arc_id, title) VALUES(?1, ?2, ?3)",
            params![c.f.context.to_bytes(), id.as_bytes(), title],
        )?;
        Ok(())
    })
    .unwrap();
}

// Bất biến 6: Arc chưa có dòng objects vẫn sao lưu được, và được đăng ký ở kho dựng lại.
#[test]
fn unregistered_arc_is_backed_up_and_registered() {
    let c = Case::new();
    let old = Uuid::new_v4();
    unregistered_arc(&c.f.vault, &c, old, "old");
    let target = ArcTarget::Scene(c.scene);
    add_arc_member(&c.f.vault, c.f.context, old, OpId::new(), target).unwrap();
    let v = c.roundtrip();
    assert_eq!(read_timeline(&v, c.key).unwrap(), c.f.view(c.key));
    assert_eq!(lifecycle(&c.f.vault, old), None);
    assert_eq!(lifecycle(&v, old).as_deref(), Some("active"));
}

#[test]
fn importing_story_registers_arcs_for_both_package_shapes() {
    let dest = Case::new();
    let v = &dest.f.vault;
    for legacy in [false, true] {
        let c = Case::new();
        let package = || {
            if legacy {
                legacy_package(&c)
            } else {
                c.package()
            }
        };
        // Lượt hai nhập lại gói không đổi, không sinh Arc thứ hai.
        for _ in 0..2 {
            apply(v, &package(), Uuid::new_v4(), &[]).unwrap();
            assert_eq!(read_timeline(v, c.key).unwrap(), c.f.view(c.key));
            assert_eq!(lifecycle(v, c.arc).as_deref(), Some("active"));
        }
    }
    assert_eq!(count(v, "SELECT count(*) FROM tl_arcs"), 3);
}

// Sao chép cả Truyện phải cấp ID mới cho Arc, kể cả từ gói cũ.
#[test]
fn copying_story_copies_arcs_with_their_members() {
    for legacy in [false, true] {
        let c = Case::new();
        second_arc(&c);
        let p = if legacy {
            legacy_package(&c)
        } else {
            c.package()
        };
        let choice = [(c.f.story.0, ImportDecision::Copy)];
        apply(&c.f.vault, &p, Uuid::new_v4(), &choice).unwrap();
        for sql in [
            "SELECT count(*) FROM tl_arcs",
            "SELECT count(*) FROM objects WHERE kind='tl_arc'",
            "SELECT count(*) FROM tl_arc_members m JOIN tl_arcs a USING(context_id,arc_id)
             JOIN contexts c USING(context_id) JOIN objects o ON o.object_id=a.arc_id
             AND o.owner_scope_id=c.scope_id",
        ] {
            assert_eq!(count(&c.f.vault, sql), 4, "{legacy}: {sql}");
        }
    }
}

// Sao chép riêng một Arc: bản sao có ID mới, Arc của kho và thành viên giữ nguyên.
#[test]
fn copying_one_arc_leaves_local_arc_untouched() {
    let c = Case::new();
    let p = c.package();
    let v = c.restore(&p).unwrap();
    update_arc(&v, c.f.context, c.arc, "local", None).unwrap();
    let before = read_timeline(&v, c.key).unwrap();
    let choices = [
        (c.arc, ImportDecision::Copy),
        (c.f.story.0, ImportDecision::KeepLocal),
    ];
    apply(&v, &p, Uuid::new_v4(), &choices).unwrap();
    let after = read_timeline(&v, c.key).unwrap();
    assert_eq!(after.unallocated, before.unallocated);
    assert!(after.arcs.contains(&before.arcs[0]));
    let copy = after.arcs.iter().find(|a| a.arc_id != c.arc).unwrap();
    assert_eq!((after.arcs.len(), copy.title.as_str()), (2, "arc"));
    assert_eq!(lifecycle(&v, copy.arc_id).as_deref(), Some("active"));
    assert_eq!(member_count(&v, copy.arc_id), 0);
}

// Kho giữ Arc chưa có dòng objects, gói đã có: không chèn trùng, không ghi đè.
#[test]
fn import_over_unregistered_arc_registers_or_reports_conflict() {
    let c = Case::new();
    let before = c.package();
    let arc = second_arc(&c);
    let p = c.package();
    for (title, expected) in [("local", Some("conflict.state")), ("second", None)] {
        let v = c.restore(&before).unwrap();
        unregistered_arc(&v, &c, arc, title);
        let keep = [(c.f.story.0, ImportDecision::KeepLocal)];
        let result = apply(&v, &p, Uuid::new_v4(), &keep);
        assert_eq!(result.err().map(|e| e.code).as_deref(), expected, "{title}");
        assert_eq!(
            read_timeline(&v, c.key).unwrap().arcs.len(),
            2,
            "{title}: one row per arc"
        );
        assert_eq!(
            count(
                &v,
                &format!("SELECT count(*) FROM tl_arcs WHERE title='{title}'")
            ),
            1
        );
        let state = expected.is_none().then_some("active");
        assert_eq!(lifecycle(&v, arc).as_deref(), state);
    }
}

#[test]
fn damaged_arc_record_is_unreadable() {
    let c = Case::new();
    for (field, value) in [
        ("owner_scope_id", json!(Uuid::new_v4())),
        ("created_utc_ms", json!("yesterday")),
    ] {
        let mut rows = records(&c);
        row(&mut rows, "tl_arc")[field] = value;
        let result = read(&c.capture(&Wire(rows)));
        assert_eq!(
            result.err().map(|e| e.code).as_deref(),
            Some("io.unreadable"),
            "{field}"
        );
    }
}
