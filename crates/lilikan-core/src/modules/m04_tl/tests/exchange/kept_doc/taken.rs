//! Nghiệm thu P-A86: lấy bản gói cho một Chương thì neo của cảnh đi theo, neo của máy được dò lại.

use super::*;
use crate::foundation::{
    n1_vault::import::vault_import_with_anchors,
    n3_editor::anchor::{AnchorBinding, AnchorSaveHook, Attachment},
};
use ImportDecision::{KeepLocal, TakeIncoming};

const QUOTE: &str = "đặt kiếm";
/// Chữ viết thêm ở gói, đứng trước vùng của cảnh.
const PACKAGE: &[(&str, &str)] = &[("p0", "Mở đầu."), ("p1", INSERTED), ("p2", "Gói thêm.")];
/// Chữ viết thêm ở máy.
const MACHINE: &[(&str, &str)] = &[("p0", "Mở đầu. Máy thêm."), ("p1", BASE)];

fn capture(vault: &Vault, s: &Setup) -> PathBuf {
    let mut codecs = CodecRegistry::default();
    codecs.register(&TimelineCodec).unwrap();
    let request = CaptureRequest {
        destination: &s.c.dir.0,
        job_id: Uuid::new_v4(),
        scope: PackageScope::Story(s.c.f.story.0),
        history: HistoryPolicy::Full,
        policy_version: 1,
        config_version: 1,
    };
    let captured = capture_package(vault, &request, &codecs, || false).unwrap();
    captured.directory
}

fn run(
    vault: &Vault,
    package: &Path,
    job: Uuid,
    choices: &[(Uuid, ImportDecision)],
) -> Result<Value> {
    let r = readers();
    let staged = stage_import_package(vault, package, job, &r).unwrap();
    let request = ImportRequest {
        decisions: choices.iter().copied().collect(),
        allow_partial: false,
    };
    let hooks: [&dyn AnchorSaveHook; 1] = [&TimelineAnchorSave];
    let cancel = AtomicBool::new(false);
    let result = vault_import_with_anchors(vault, staged, &r, &request, &hooks, &cancel)?;
    Ok(result.status.receipt.unwrap())
}

fn take(vault: &Vault, package: &Path, choices: &[(Uuid, ImportDecision)]) {
    let receipt = run(vault, package, Uuid::new_v4(), choices).unwrap();
    assert_eq!(receipt["unresolved_items"], json!([]));
}

fn rename(vault: &Vault, scene: Uuid, title: &str) {
    vault
        .write(DbFile::Workspace, |tx| {
            let sql = "UPDATE tl_scenes SET title=?2 WHERE scene_id=?1";
            assert_eq!(tx.execute(sql, params![scene.as_bytes(), title])?, 1);
            Ok(())
        })
        .unwrap();
}

/// Lần gắn hiện hành của neo.
fn current(vault: &Vault, anchor_id: Uuid) -> AnchorBinding {
    vault
        .read(DbFile::Workspace, |db| anchor::read_current(db, anchor_id))
        .unwrap()
        .unwrap()
}

/// Số lần gắn mà phần cảnh đang trỏ.
fn part_number(vault: &Vault, part: Uuid) -> i64 {
    vault
        .read(DbFile::Workspace, |db| {
            let sql = "SELECT prose_binding_no FROM tl_scene_parts WHERE scene_part_id=?1";
            Ok(db.query_row(sql, [part.as_bytes()], |row| row.get(0))?)
        })
        .unwrap()
}

fn working_revision(vault: &Vault, target: DocTarget) -> Uuid {
    vault
        .read(DbFile::Workspace, |db| {
            let sql = "SELECT working_revision_id FROM doc_heads WHERE context_id=?1 AND doc_id=?2";
            let args = params![target.context_id.to_bytes(), target.doc_id.to_bytes()];
            Ok(db.query_row(sql, args, |row| row.get(0).map(Uuid::from_bytes))?)
        })
        .unwrap()
}

fn open_tasks(vault: &Vault) -> i64 {
    count(
        vault,
        "SELECT count(*) FROM review_queue WHERE item_kind='anchor_relink' AND state='open'",
    )
}

fn open_issues(vault: &Vault) -> i64 {
    count(
        vault,
        "SELECT count(*) FROM tl_anchor_issues WHERE resolved_utc_ms IS NULL",
    )
}

fn bindings(vault: &Vault, anchor: Uuid) -> Vec<Vec<String>> {
    let rows = snapshot(vault)
        .into_iter()
        .find(|t| t.0 == "anchor_revisions");
    let id = format!(
        "{:?}",
        rusqlite::types::Value::Blob(anchor.as_bytes().to_vec())
    );
    let rows = rows.unwrap().1;
    rows.into_iter().filter(|row| row[0] == id).collect()
}

/// Neo và phần cảnh cùng ở một chỗ đúng chữ trong bản vừa nhận.
fn assert_placed(vault: &Vault, s: &Setup, number: i64) {
    let now = current(vault, s.anchor_a);
    assert_eq!(now.binding_no, number);
    assert_eq!(now.range.revision_id, working_revision(vault, s.target));
    assert_eq!(now.boundary_excerpt.as_deref(), Some(QUOTE));
    let start = INSERTED[..INSERTED.find(QUOTE).unwrap()].chars().count() as i64;
    assert_eq!(now.range.start.offset, start);
    assert_ne!(now.attachment, Attachment::Lost);
    assert_eq!(part_number(vault, s.part), number);
}

/// Thêm một cảnh chỉ có ở kho nguồn, gắn vào cả đoạn.
fn extra_scene(s: &Setup, rev: Uuid, paragraph: &str, text: &str) -> (Uuid, Uuid) {
    let scene = s.c.f.scene(s.c.key, text);
    let part = Uuid::new_v4();
    let range = para_range(rev, paragraph, 0, text.chars().count() as i64);
    let anchor = s.c.write(|tx| {
        let id = anchor::create(tx, s.target, "scene_prose", "m04_tl", &range, NOW)?;
        tx.execute(
            "INSERT INTO tl_scene_parts(context_id, scene_part_id, scene_id, part_order,
             prose_anchor_id, prose_binding_no) VALUES(?1, ?2, ?3, 1, ?4, 1)",
            params![
                s.c.f.context.to_bytes(),
                part.as_bytes(),
                scene.as_bytes(),
                id.as_bytes()
            ],
        )?;
        Ok(id)
    });
    (anchor, part)
}

// Ca 3 và vế đầu ca 4: máy ở lần gắn 3, gói ở lần gắn 2; lấy cả Chương lẫn cảnh.
#[test]
fn taking_chapter_and_scene_adds_one_binding_after_the_local_history() {
    let s = Setup::new(true, false, false);
    save_text(&make_editor(&s.c.f.vault), s.target, PACKAGE);
    rename(&s.c.f.vault, s.scene, "Cảnh ở gói");
    assert_eq!(current(&s.c.f.vault, s.anchor_a).binding_no, 2);
    let rev = s.save(MACHINE);
    for end in [9, 13] {
        let range = para_range(rev, "p1", 5, end);
        s.dest
            .write(DbFile::Workspace, |tx| {
                relink(tx, s.part_key(), Role::Prose, &range, NOW)
            })
            .unwrap();
    }
    assert_eq!(part_number(&s.dest, s.part), 3);
    let before = bindings(&s.dest, s.anchor_a);

    let package = capture(&s.c.f.vault, &s);
    take(
        &s.dest,
        &package,
        &[(s.chapter, TakeIncoming), (s.scene, TakeIncoming)],
    );

    assert_placed(&s.dest, &s, 4);
    let after = bindings(&s.dest, s.anchor_a);
    assert_eq!(after.len(), 4);
    assert!(before.iter().all(|row| after.contains(row)));
    let mention = "SELECT binding_no FROM tl_mentions";
    assert_eq!(count(&s.dest, mention), 4);
    assert_eq!((open_issues(&s.dest), open_tasks(&s.dest)), (0, 0));
}

// Vế sau ca 4: lấy Chương, giữ cảnh của máy.
#[test]
fn a_kept_scene_follows_its_anchor_into_the_taken_chapter() {
    let s = Setup::new(false, false, false);
    save_text(&make_editor(&s.c.f.vault), s.target, PACKAGE);
    rename(&s.c.f.vault, s.scene, "Cảnh ở gói");
    s.save(MACHINE);
    let package = capture(&s.c.f.vault, &s);
    take(
        &s.dest,
        &package,
        &[(s.chapter, TakeIncoming), (s.scene, KeepLocal)],
    );

    assert_placed(&s.dest, &s, 2);
    let title = "SELECT count(*) FROM tl_scenes WHERE title='Cảnh kiểm'";
    assert_eq!(count(&s.dest, title), 1);
    assert_eq!((open_issues(&s.dest), open_tasks(&s.dest)), (0, 0));

    // Cảnh vẫn được theo dõi: xóa đoạn chứa nó thì có đúng một việc.
    s.save(&[("p0", "Mở đầu.")]);
    assert_eq!((open_issues(&s.dest), open_tasks(&s.dest)), (1, 1));
}

// Ca 2, phần cảnh: neo chỉ có ở máy. Kho nguồn của bộ dựng làm máy, kho chép làm bên gửi gói.
#[test]
fn local_only_scenes_are_scanned_and_only_the_lost_one_is_reported() {
    let s = Setup::new(false, false, false);
    let here = &s.c.f.vault;
    let paragraphs = [
        ("p0", "Mở đầu."),
        ("p1", BASE),
        ("p2", "Trời đổ mưa."),
        ("p3", "Lửa tắt dần."),
    ];
    let rev = save_text(&make_editor(here), s.target, &paragraphs);
    let (rain, rain_part) = extra_scene(&s, rev, "p2", "Trời đổ mưa.");
    let (fire, _) = extra_scene(&s, rev, "p3", "Lửa tắt dần.");

    s.save(&[
        ("p0", "Mở đầu."),
        ("p1", INSERTED),
        ("p2", "Đêm ấy, Trời đổ mưa."),
    ]);
    let choices = [(s.chapter, TakeIncoming), (s.scene, TakeIncoming)];
    take(here, &capture(&s.dest, &s), &choices);

    let found = current(here, rain);
    assert_ne!(found.attachment, Attachment::Lost);
    // Cảnh phủ cả đoạn thì chữ thêm ở đầu đoạn thuộc cảnh, như khi gõ.
    assert_eq!(
        found.boundary_excerpt.as_deref(),
        Some("Đêm ấy, Trời đổ mưa.")
    );
    assert_eq!(found.range.revision_id, working_revision(here, s.target));
    assert_eq!(part_number(here, rain_part), found.binding_no);
    assert_eq!(current(here, fire).attachment, Attachment::Lost);
    assert_eq!((open_issues(here), open_tasks(here)), (1, 1));
    let key = format!("SELECT count(*) FROM review_queue WHERE dedupe_key='anchor:{fire}'");
    assert_eq!(count(here, &key), 1);
}

// Ca 10, phần cảnh: neo của gói đã mất từ trước.
#[test]
fn a_scene_already_lost_in_the_package_arrives_with_its_quote_and_one_task() {
    let s = Setup::new(false, false, false);
    save_text(&make_editor(&s.c.f.vault), s.target, LOST_EDIT);
    assert_eq!(
        current(&s.c.f.vault, s.anchor_a).attachment,
        Attachment::Lost
    );
    rename(&s.c.f.vault, s.scene, "Cảnh ở gói");
    s.save(MACHINE);
    let package = capture(&s.c.f.vault, &s);
    for scene in [TakeIncoming, KeepLocal] {
        let here = s.c.restore(&s.package).unwrap();
        save_text(&make_editor(&here), s.target, MACHINE);
        take(
            &here,
            &package,
            &[(s.chapter, TakeIncoming), (s.scene, scene)],
        );

        let lost = current(&here, s.anchor_a);
        assert_eq!(lost.attachment, Attachment::Lost);
        assert_eq!(lost.boundary_excerpt.as_deref(), Some(QUOTE));
        assert_eq!(lost.range.revision_id, working_revision(&here, s.target));
        assert_eq!((open_issues(&here), open_tasks(&here)), (1, 1), "{scene:?}");

        // Việc đó gắn lại được bằng tay như mọi cảnh mất chỗ.
        let range = para_range(lost.range.revision_id, "p1", 0, 4);
        here.write(DbFile::Workspace, |tx| {
            relink(tx, s.part_key(), Role::Prose, &range, NOW)
        })
        .unwrap();
        assert_eq!(open_issues(&here), 0);
        assert_eq!(
            part_number(&here, s.part),
            current(&here, s.anchor_a).binding_no
        );
    }
}

// Ca 11: máy gửi gói lưu Chương mà không dò neo, nên vị trí trong gói lệch chữ.
#[test]
fn a_stale_position_in_the_package_is_scanned_from_the_package_text() {
    let s = Setup::new(false, false, false);
    let unhooked = Editor::new(s.c.f.vault.clone());
    save_text(&unhooked, s.target, PACKAGE);
    assert_eq!(current(&s.c.f.vault, s.anchor_a).binding_no, 1);
    s.save(MACHINE);
    let choices = [(s.chapter, TakeIncoming), (s.scene, TakeIncoming)];
    take(&s.dest, &capture(&s.c.f.vault, &s), &choices);
    assert_placed(&s.dest, &s, 2);

    // Chữ của cảnh không còn: dò không thấy thì mất chỗ và có một việc, dù gói không ghi dấu mất.
    save_text(&unhooked, s.target, LOST_EDIT);
    rename(&s.c.f.vault, s.scene, "Cảnh ở gói");
    let package = capture(&s.c.f.vault, &s);
    take(
        &s.dest,
        &package,
        &[(s.chapter, TakeIncoming), (s.scene, TakeIncoming)],
    );
    assert_eq!(current(&s.dest, s.anchor_a).attachment, Attachment::Lost);
    assert_eq!((open_issues(&s.dest), open_tasks(&s.dest)), (1, 1));
}

// Ca 9: bản ghi trong gói trỏ lần gắn cũ, không phải lần hiện hành của gói.
#[test]
fn a_record_bound_to_an_older_package_binding_gets_the_new_one() {
    let s = Setup::new(false, false, false);
    save_text(&make_editor(&s.c.f.vault), s.target, PACKAGE);
    s.c.write(|tx| {
        tx.execute(
            "UPDATE tl_scene_parts SET prose_binding_no=1, description='ở gói'",
            [],
        )?;
        Ok(())
    });
    s.save(MACHINE);
    let package = capture(&s.c.f.vault, &s);
    take(
        &s.dest,
        &package,
        &[(s.chapter, TakeIncoming), (s.scene, TakeIncoming)],
    );
    assert_placed(&s.dest, &s, 2);
}

// Kề bên ca 9: việc đã xử lý giữ khóa của lần gắn cũ, cảnh trỏ lần mới. Hai số phải còn khác nhau.
#[test]
fn a_resolved_issue_and_its_part_keep_distinct_bindings() {
    let s = Setup::new(false, true, false);
    let there = &s.c.f.vault;
    let rev = working_revision(there, s.target);
    for end in [9, 13] {
        let range = para_range(rev, "p1", 5, end);
        s.c.write(|tx| relink(tx, s.part_key(), Role::Prose, &range, NOW));
        if end == 9 {
            s.c.write(|tx| report(tx, s.part_key(), Role::Prose, Problem::Lost, NOW));
        }
    }
    save_text(&make_editor(there), s.target, PACKAGE);
    let issues = "SELECT count(DISTINCT original_binding_no) FROM tl_anchor_issues";
    assert_eq!(count(there, issues), 2);
    rename(there, s.scene, "Cảnh ở gói");
    s.save(MACHINE);
    take(
        &s.dest,
        &capture(there, &s),
        &[(s.chapter, TakeIncoming), (s.scene, TakeIncoming)],
    );
    assert_eq!(count(&s.dest, issues), 2);
    let now = current(&s.dest, s.anchor_a).binding_no;
    assert_placed(&s.dest, &s, now);
    assert_eq!(open_issues(&s.dest), 0);
}

// Ca 6b: giữ Chương, lấy cảnh. Cảnh theo lần gắn hiện hành của máy nên vẫn được báo khi mất chỗ.
#[test]
fn a_taken_scene_follows_the_kept_chapters_current_binding() {
    let s = Setup::new(true, false, false);
    rename(&s.c.f.vault, s.scene, "Cảnh ở gói");
    s.save(&[("p0", "Mở đầu."), ("p1", INSERTED)]);
    assert_eq!(current(&s.dest, s.anchor_a).binding_no, 2);
    let package = capture(&s.c.f.vault, &s);
    take(
        &s.dest,
        &package,
        &[(s.chapter, KeepLocal), (s.scene, TakeIncoming)],
    );
    assert_eq!(part_number(&s.dest, s.part), 2);
    assert_eq!(count(&s.dest, "SELECT binding_no FROM tl_mentions"), 2);
    assert_eq!((open_issues(&s.dest), open_tasks(&s.dest)), (0, 0));

    s.save(&[("p0", "Mở đầu.")]);
    assert_eq!((open_issues(&s.dest), open_tasks(&s.dest)), (1, 1));
}

// Ca 8: ngắt sau lô của Chương rồi chạy tiếp; nhập lại cùng gói.
#[test]
fn resuming_and_importing_again_add_no_binding_or_task() {
    for (scene, saves_between) in [
        (TakeIncoming, false),
        (KeepLocal, false),
        (TakeIncoming, true),
    ] {
        let s = Setup::new(false, false, false);
        save_text(&make_editor(&s.c.f.vault), s.target, PACKAGE);
        rename(&s.c.f.vault, s.scene, "Cảnh ở gói");
        s.save(MACHINE);
        let package = capture(&s.c.f.vault, &s);
        let choices = [(s.chapter, TakeIncoming), (s.scene, scene)];
        let job = Uuid::new_v4();
        let point = "import.after_batch_commit";
        let hit = NonZeroUsize::new(1).unwrap();
        let (res, _) =
            with_breakpoints(&[(point, hit)], || run(&s.dest, &package, job, &choices)).unwrap();
        assert!(is_breakpoint(&res.unwrap_err(), point));
        let placed = current(&s.dest, s.anchor_a);
        assert_eq!(placed.binding_no, 2);
        if saves_between {
            // Tác giả viết tiếp giữa hai lô: neo dời sang lần gắn mới hơn.
            let text = [("p0", "Mở đầu."), ("p1", "Rồi Hạnh đặt kiếm xuống bàn.")];
            s.save(&text);
        }

        let receipt = run(&s.dest, &package, job, &choices).unwrap();
        assert_eq!(receipt["unresolved_items"], json!([]));
        let now = current(&s.dest, s.anchor_a).binding_no;
        assert_eq!(
            part_number(&s.dest, s.part),
            now,
            "{scene:?} {saves_between}"
        );
        assert_eq!((open_issues(&s.dest), open_tasks(&s.dest)), (0, 0));
        if saves_between {
            s.save(&[("p0", "Mở đầu.")]);
            assert_eq!((open_issues(&s.dest), open_tasks(&s.dest)), (1, 1));
            continue;
        }

        assert_eq!(now, 2);
        let before = snapshot(&s.dest);
        let mut codecs = CodecRegistry::default();
        codecs.register(&TimelineCodec).unwrap();
        let preview = vault_import_preview(&s.dest, &package, &codecs, &readers()).unwrap();
        let waiting: Vec<_> = preview.items.iter().map(|item| item.id).collect();
        let kept = (scene == KeepLocal).then_some(s.scene);
        assert_eq!(waiting, kept.into_iter().collect::<Vec<_>>());
        let again: &[_] = if kept.is_some() {
            &[(s.scene, KeepLocal)]
        } else {
            &[]
        };
        take(&s.dest, &package, again);
        assert_eq!(snapshot(&s.dest), before, "{scene:?}");
    }
}
