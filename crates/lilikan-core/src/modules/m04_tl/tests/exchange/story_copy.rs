//! Nghiệm thu P-A75: cảnh đi theo Truyện được chép, và phép kiểm sau khi nạp.
use std::num::NonZeroUsize;

use super::*;
use crate::{
    common::breakpoint::{is_breakpoint, with_breakpoints},
    modules::m04_tl::parts::{PartKey, Problem, Role, report},
};
use round_one::{apply, children};

fn case() -> (Case, Uuid) {
    let c = Case::new();
    let (part, _, _, _) = c.anchors();
    c.mention(None, None);
    c.write(|tx| {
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
    (c, part)
}

fn copied_scene(v: &Vault, source: Uuid) -> Uuid {
    v.read(DbFile::Workspace, |db| {
        Ok(db.query_row(
            "SELECT scene_id FROM tl_scenes WHERE scene_id<>?1",
            [source.as_bytes()],
            |r| r.get(0).map(Uuid::from_bytes),
        )?)
    })
    .unwrap()
}

// Ca 9. Lô mô-đun đã bền rồi mới ngắt; kho đối chứng chạy một mạch với cùng mã việc.
#[test]
fn a75_resume_keeps_child_ids() {
    let (c, _) = case();
    let p = c.package();
    let root = c.dir.0.join("resumed");
    let resumed = c.restore_at(&p, &root).unwrap();
    let control = c.restore(&p).unwrap();
    // N1 tính ID bản sao từ cả ID kho đích.
    let vault_id = resumed
        .read(DbFile::Workspace, |db| {
            Ok(db.query_row("SELECT vault_id FROM vault_info", [], |r| {
                r.get::<_, [u8; 16]>(0)
            })?)
        })
        .unwrap();
    control
        .write(DbFile::Workspace, |tx| {
            Ok(tx.execute("UPDATE vault_info SET vault_id=?1", [vault_id])?)
        })
        .unwrap();
    let job = Uuid::new_v4();
    let copy = |v: &Vault| apply(v, &p, job, &[(c.f.story.0, ImportDecision::Copy)]);
    let source = children(&resumed, c.scene);
    let point = "import.after_batch_commit";
    let (stopped, _) =
        with_breakpoints(&[(point, NonZeroUsize::new(2).unwrap())], || copy(&resumed)).unwrap();
    let error = stopped.unwrap_err();
    assert!(is_breakpoint(&error, point), "{error:?}");
    let committed = children(&resumed, copied_scene(&resumed, c.scene));
    assert!(committed.iter().all(|id| !source.contains(id)));
    drop(resumed);
    let resumed = Vault::open(root.join("workspace")).unwrap();
    copy(&resumed).unwrap();
    copy(&control).unwrap();
    for v in [&resumed, &control] {
        assert_eq!(children(v, copied_scene(v, c.scene)), committed);
        assert_eq!(children(v, c.scene), source);
        assert_eq!(count(v, "SELECT count(*) FROM tl_scenes"), 2);
    }
}

// Ca 12, Bất biến 4: phục hồi không được nhận ID mà chỉ bản sao mới có.
#[test]
fn a75_restore_check_rejects_a_copied_child_id() {
    let (c, part) = case();
    let rows = records(&c);
    c.write(|tx| TimelineCodec.verify(tx, &rows));
    let copied = Uuid::new_v5(&c.scene, format!("scene_part_id:{part}").as_bytes());
    c.write(|tx| {
        tx.pragma_update(None, "defer_foreign_keys", true)?;
        for table in ["tl_scene_parts", "tl_mentions", "tl_anchor_issues"] {
            tx.execute(
                &format!("UPDATE {table} SET scene_part_id=?1 WHERE scene_part_id=?2"),
                params![copied.as_bytes(), part.as_bytes()],
            )?;
        }
        Ok(())
    });
    let result =
        c.f.vault
            .write(DbFile::Workspace, |tx| TimelineCodec.verify(tx, &rows));
    assert_eq!(result.unwrap_err().code, "io.unreadable");
}
