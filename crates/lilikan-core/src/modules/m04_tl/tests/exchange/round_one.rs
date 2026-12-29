//! Hồi quy P-M35, duyệt vòng 1. Gói do N1 ghi để kiểm cả biên đọc và áp dụng.
use super::*;
use crate::foundation::n1_vault::import::vault_import_preview;
use crate::modules::m04_tl::parts::{PartKey, Problem, Role, report};

pub(super) fn apply(
    v: &Vault,
    p: &Path,
    job: Uuid,
    choices: &[(Uuid, ImportDecision)],
) -> Result<()> {
    let registry = readers();
    let staged = stage_import_package(v, p, job, &registry)?;
    vault_import(
        v,
        staged,
        &registry,
        &ImportRequest {
            decisions: choices.iter().copied().collect(),
            allow_partial: false,
        },
    )?;
    Ok(())
}

// A. Mỗi lần chỉ thay một trường để quyết định của cha không che xung đột của cảnh.
fn edited_title(arc: bool) {
    let c = Case::new();
    let p = c.package();
    let v = c.restore(&p).unwrap();
    let (table, owner) = if arc {
        ("tl_arcs", c.arc)
    } else {
        ("tl_scenes", c.scene)
    };
    v.write(DbFile::Workspace, |tx| {
        tx.execute(&format!("UPDATE {table} SET title='local'"), [])?;
        Ok(())
    })
    .unwrap();
    let mut codecs = CodecRegistry::default();
    codecs.register(&TimelineCodec).unwrap();
    let preview = vault_import_preview(&v, &p, &codecs, &readers()).unwrap();
    let conflict = preview.matches.iter().any(|m| {
        m.id == owner
            && m.conflict
                .as_ref()
                .is_some_and(|e| e.code == "conflict.state")
    });
    let result = apply(&v, &p, Uuid::new_v4(), &[]);
    let code = result.as_ref().err().map(|e| e.code.as_str());
    assert_eq!(
        (conflict, code),
        (true, Some("conflict.state")),
        "{result:?}"
    );
    apply(
        &v,
        &p,
        Uuid::new_v4(),
        &[(owner, ImportDecision::KeepLocal)],
    )
    .unwrap();
    assert_eq!(
        count(
            &v,
            &format!("SELECT count(*) FROM {table} WHERE title='local'")
        ),
        1
    );
}
#[test]
fn arc_title() {
    edited_title(true)
}
#[test]
fn scene_title() {
    edited_title(false)
}
#[test]
fn identical() {
    let c = Case::new();
    let p = c.package();
    let v = c.restore(&p).unwrap();
    for _ in 0..2 {
        apply(&v, &p, Uuid::new_v4(), &[]).unwrap();
    }
    assert_eq!(count(&v, "SELECT count(*) FROM tl_scenes"), 1);
}

// B. Lấy ID từ hai phép nối, không chỉ đếm số hàng trong mỗi bảng.
pub(super) fn children(v: &Vault, scene: Uuid) -> [Uuid; 3] {
    v.write(DbFile::Workspace, |tx| {
        Ok(tx.query_row(
            "SELECT p.scene_part_id,m.mention_id,i.issue_id FROM tl_scene_parts p
 JOIN tl_mentions m USING(context_id,scene_id,scene_part_id)
 JOIN tl_anchor_issues i USING(context_id,scene_part_id) WHERE p.scene_id=?1",
            [scene.as_bytes()],
            |r| {
                Ok([
                    Uuid::from_bytes(r.get(0)?),
                    Uuid::from_bytes(r.get(1)?),
                    Uuid::from_bytes(r.get(2)?),
                ])
            },
        )?)
    })
    .unwrap()
}
#[test]
fn copy_children() {
    let c = Case::new();
    let (part, _, _, _) = c.anchors();
    let mention = c.mention(None, None);
    let issue = c.write(|tx| {
        tx.execute("UPDATE tl_mentions SET scene_part_id=?1", [part.as_bytes()])?;
        report(
            tx,
            PartKey {
                context_id: c.f.context,
                part_id: part,
            },
            Role::Prose,
            Problem::Lost,
            NOW,
        )
    });
    let root = c.dir.0.join("retry");
    let dest = c.restore_at(&c.package(), &root).unwrap();
    assert_eq!(children(&dest, c.scene), [part, mention, issue]);
    c.write(|tx| {
        tx.execute("UPDATE tl_scenes SET title='incoming'", [])?;
        Ok(())
    });
    let p = c.package();
    let job = Uuid::new_v4();
    let copy = |dest: &Vault| {
        apply(
            dest,
            &p,
            job,
            &[
                (c.scene, ImportDecision::Copy),
                (c.f.story.0, ImportDecision::KeepLocal),
            ],
        )
        .unwrap();
        let new = dest
            .write(DbFile::Workspace, |tx| {
                Ok(tx.query_row(
                    "SELECT scene_id FROM tl_scenes WHERE title='incoming'",
                    [],
                    |r| r.get(0).map(Uuid::from_bytes),
                )?)
            })
            .unwrap();
        assert_ne!(new, c.scene);
        assert_eq!(children(dest, c.scene), [part, mention, issue]);
        let ids = children(dest, new);
        assert!(ids.iter().all(|x| ![part, mention, issue].contains(x)));
        (new, ids)
    };
    let saved = copy(&dest);
    drop(dest);
    let dest = Vault::open(root.join("workspace")).unwrap();
    assert_eq!(saved, copy(&dest));
    assert_eq!(count(&dest, "SELECT count(*) FROM tl_scenes"), 2);
}

// C. Lần gắn không có trong gói, dù UUID neo và hash đều đúng.
#[test]
fn forged_binding() {
    let c = Case::new();
    c.anchors();
    let mut rows = records(&c);
    row(&mut rows, "tl_scene")["parts"][0]["prose_binding_no"] = json!(99);
    let p = c.capture(&Wire(rows));
    let d = Case::new();
    let v = &d.f.vault;
    let before = count(v, "SELECT count(*) FROM stories");
    let result = apply(v, &p, Uuid::new_v4(), &[]);
    let code = result.as_ref().err().map(|e| e.code.as_str());
    assert_eq!(
        (
            code,
            count(v, "SELECT count(*) FROM stories") - before,
            count(v, "SELECT count(*) FROM tl_anchor_issues")
        ),
        (Some("io.unreadable"), 0, 0),
        "{result:?}"
    );
}

#[test]
fn lane_kind() {
    let c = Case::new();
    let mut rows = records(&c);
    let mut lane = row(&mut rows, "tl_timeline").clone();
    lane["id"] = json!(Uuid::new_v4());
    lane["kind"] = json!("tl_lane");
    lane["sort"] = json!(0);
    lane.as_object_mut().unwrap().remove("timeline_kind");
    for kind in ["pov_2", "", "POV", "a-b", "é", "a b"] {
        lane["lane_kind"] = json!(kind);
        let mut wire = rows.clone();
        wire.push(lane.clone());
        let result = read(&c.capture(&Wire(wire)));
        if kind == "pov_2" {
            result.unwrap();
        } else {
            assert_eq!(
                result.err().map(|e| e.code),
                Some("io.unreadable".into()),
                "{kind:?}"
            );
        }
    }
}
