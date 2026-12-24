use super::*;
// Nghiệm thu P-M35 ca 5d.
fn endpoint(purged: bool) {
    let c = Case::new();
    let other = create_story(&c.f.vault).0;
    let id = Uuid::new_v4();
    c.write(|tx| {
        create_object(tx, id, "wiki_profile", Some(other.0), NOW)?;
        if purged {
            tx.execute(
                "UPDATE objects SET lifecycle='purged_stub' WHERE object_id=?1",
                [id.as_bytes()],
            )?;
        }
        tx.execute(
            "INSERT INTO tl_lanes(context_id, lane_id, lane_kind, name, subject_id,
      subject_kind) VALUES(?1, ?2, 'pov', 'lane', ?3, 'wiki_profile')",
            params![
                c.f.context.to_bytes(),
                Uuid::new_v4().as_bytes(),
                id.as_bytes()
            ],
        )?;
        Ok(())
    });
    let v = c.roundtrip();
    assert_eq!(
        count(
            &v,
            "SELECT count(*) FROM tl_lanes JOIN objects ON subject_id=object_id WHERE
                 presence='outside_package'"
        ),
        1
    );
    assert_eq!(
        count(
            &v,
            "SELECT count(*) FROM objects WHERE lifecycle='purged_stub'"
        ),
        i64::from(purged)
    );
    assert_eq!(
        count(
            &v,
            "SELECT count(*) FROM review_queue WHERE item_kind IN
                 ('wiki_ref_outside_package', 'wiki_ref_purged')"
        ),
        1
    );
}
#[test]
fn outside() {
    endpoint(false)
}
#[test]
fn purged() {
    endpoint(true)
}
// Nghiệm thu P-M35 ca kề 5. Copy một Doc có neo mà phần cảnh mới trỏ tới.
#[test]
fn copy_nested() {
    let c = Case::new();
    let (t, _, rev) = parts::doc(&c.f, c.f.context);
    let a = c.write(|tx| anchor::create(tx, t, "prose", "m04_tl", &parts::region(rev, 0, 4), NOW));
    let dest = c.roundtrip();
    let scene = c.f.scene(c.key, "copy");
    c.write(|tx| {
        tx.execute(
            "INSERT INTO tl_scene_parts(context_id, scene_part_id, scene_id, part_order,
         prose_anchor_id, prose_binding_no) VALUES(?1, ?2, ?3, 1, ?4, 1)",
            params![
                c.f.context.to_bytes(),
                Uuid::new_v4().as_bytes(),
                scene.as_bytes(),
                a.as_bytes()
            ],
        )?;
        Ok(())
    });
    dest.write(DbFile::Workspace, |tx| {
        tx.execute(
            "UPDATE docs SET title='local' WHERE doc_id=?1",
            [t.doc_id.to_bytes()],
        )?;
        Ok(())
    })
    .unwrap();
    import(
        &dest,
        &c.package(),
        &[
            (t.doc_id.0, ImportDecision::Copy),
            (c.f.story.0, ImportDecision::KeepLocal),
        ],
    );
    dest.write(DbFile::Workspace, |tx| {
        assert_eq!(
            tx.query_row(
                "SELECT count(*) FROM tl_scene_parts p JOIN text_anchors a ON
         a.anchor_id=p.prose_anchor_id WHERE a.anchor_id<>?1 AND a.doc_id<>?2 AND
         scene_id=?3",
                params![a.as_bytes(), t.doc_id.to_bytes(), scene.as_bytes()],
                |r| r.get::<_, i64>(0)
            )?,
            1
        );
        Ok(())
    })
    .unwrap();
}
// Nghiệm thu P-M35 ca 5d. Đóng vai codec Wiki ở biên đăng ký.
struct Shared(Uuid);
impl PackageCodec for Shared {
    fn name(&self) -> &str {
        "m02_wiki"
    }
    fn capture(&self, _: &Connection, s: &PackageSelection) -> Result<ModuleRecords> {
        assert!(s.contains_object(self.0));
        Ok(ModuleRecords {
            records: vec![json!({"kind":"wiki_profile","codec_version":1,"id":self.0})],
            ..Default::default()
        })
    }
}
#[test]
fn library_subject() {
    let c = Case::new();
    let id = Uuid::new_v4();
    c.write(|tx| {
        let scope = tx.query_row(
            "SELECT scope_id FROM scopes WHERE scope_kind='library'",
            [],
            |r| r.get(0).map(Uuid::from_bytes),
        )?;
        create_object(tx, id, "wiki_profile", Some(scope), NOW)?;
        crate::foundation::n2_library::shared_refs::add_shared_ref(
            tx,
            c.f.story.0,
            id,
            "wiki_profile",
            NOW,
        )?;
        tx.execute(
            "INSERT INTO tl_lanes(context_id, lane_id, lane_kind, name, subject_id,
      subject_kind) VALUES(?1, ?2, 'pov', 'lane', ?3, 'wiki_profile')",
            params![
                c.f.context.to_bytes(),
                Uuid::new_v4().as_bytes(),
                id.as_bytes()
            ],
        )?;
        Ok(())
    });
    let mut codecs = CodecRegistry::default();
    let wiki = Shared(id);
    codecs.register(&wiki).unwrap();
    codecs.register(&TimelineCodec).unwrap();
    let p = capture_package(
        &c.f.vault,
        &CaptureRequest {
            destination: &c.dir.0,
            job_id: Uuid::new_v4(),
            scope: PackageScope::Story(c.f.story.0),
            history: HistoryPolicy::Full,
            policy_version: 1,
            config_version: 1,
        },
        &codecs,
        || false,
    )
    .unwrap();
    let rows = open_package(&p.directory, &codecs).unwrap().records;
    assert!(
        rows.iter()
            .any(|v| v["kind"] == "scope_shared_ref" && v["object_id"] == json!(id))
    );
    assert!(
        rows.iter()
            .any(|v| v["kind"] == "wiki_profile" && v["id"] == json!(id))
    );
    let lane = rows.iter().find(|v| v["kind"] == "tl_lane").unwrap();
    assert_eq!(lane["subject_id"], json!(id));
    assert!(
        PackageCodec::reference_targets(&TimelineCodec, lane)
            .contains(&("subject_id", "wiki_profile"))
    );
}
