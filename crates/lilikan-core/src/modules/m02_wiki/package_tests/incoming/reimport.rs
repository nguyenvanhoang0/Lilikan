//! Nghiệm thu P-G46, phần Wiki: nhập lại gói có lượt gộp hồ sơ, và lựa chọn đã đổi tên ở máy.
use super::super::super::lifecycle::undo_merge;
use super::*;

const FORGE: Uuid = Uuid::from_u128(81);
const OTHER_FORGE: Uuid = Uuid::from_u128(82);

/// Kết quả từng mục của lượt nhập, chỉ các mục nói là đã lấy.
fn taken(f: &Fixture, job: Uuid) -> Vec<String> {
    f.read(|db| {
        db.prepare(
            "SELECT item_key FROM op_item_results WHERE job_id=?1
             AND result IN ('copy','take_incoming') ORDER BY 1",
        )?
        .query_map([job.as_bytes()], |row| row.get(0))?
        .collect()
    })
}

fn result_of(f: &Fixture, job: Uuid, merge: Uuid) -> String {
    f.read(|db| {
        db.query_row(
            "SELECT result FROM op_item_results WHERE job_id=?1 AND item_key=?2",
            params![job.as_bytes(), format!("m02_wiki:{merge}")],
            |row| row.get(0),
        )
    })
}

/// Số lượt gộp còn hiệu lực mà không có chuyển hướng đúng chiều (Bất biến 3).
fn dangling(f: &Fixture) -> i64 {
    f.count(
        "SELECT count(*) FROM wiki_merges m WHERE undone_utc_ms IS NULL AND NOT EXISTS
         (SELECT 1 FROM wiki_redirects r WHERE r.merge_id=m.merge_id
            AND r.from_profile_id=m.merged_profile_id AND r.to_profile_id=m.kept_profile_id)",
    )
}

fn keep_all(m: &Machines, path: &Path) -> Vec<(Uuid, ImportDecision)> {
    m.pending(path)
        .into_iter()
        .map(|(id, _)| (id, KeepLocal))
        .collect()
}

// Ca 1, 2: máy đã có đúng lượt gộp đó, kể cả khi hồ sơ ở máy đã sửa và tác giả chọn Giữ.
#[test]
fn a_known_merge_is_reused() {
    for edited in [false, true] {
        let mut m = machines(rich);
        let merge = merge_profiles(&m.there.vault, OpId::new(), Y, H, 9).unwrap();
        let path = m.package();
        m.here = Fixture::new();
        m.import(&path, &[]).unwrap();
        assert_eq!(merges(&m.here), [(merge, Y, H, Some(H))]);
        if edited {
            summary(&m.here, H, "Sửa ở máy", 12);
        }
        let before = wiki(&m.here);
        let choices = keep_all(&m, &path);
        assert_eq!(choices.len(), usize::from(edited));
        let job = Uuid::new_v4();
        m.import_job(&path, &choices, job).unwrap();
        assert_eq!(wiki(&m.here), before);
        assert_eq!(result_of(&m.here, job, merge), "reuse");
        assert_eq!(taken(&m.here, job), [""; 0]);
    }
}

// Ca 2b, 2c: cùng lượt gộp mà chỉ một bên đã hoàn tác thì theo máy.
#[test]
fn an_undone_merge_follows_this_machine() {
    for undone_here in [true, false] {
        let mut m = machines(|_, _| Ok(()));
        let merge = merge_profiles(&m.there.vault, OpId::new(), Y, H, 9).unwrap();
        m.here = Fixture::restore(&m.package(), &WikiCodec).unwrap();
        for scope in [
            ScopeTarget::Library(LibraryId(m.here.library())),
            ScopeTarget::Story(StoryId(m.story)),
        ] {
            set_wiki_level(&m.here.vault, scope, ModuleLevel::Basic);
        }
        let side = if undone_here { &m.here } else { &m.there };
        undo_merge(&side.vault, merge, 10).unwrap();
        let path = m.package();
        let before = wiki(&m.here);
        let choices = keep_all(&m, &path);
        assert!(!choices.is_empty());
        let job = Uuid::new_v4();
        m.import_job(&path, &choices, job).unwrap();
        assert_eq!(wiki(&m.here), before);
        // Gói chụp sau khi hoàn tác không còn mang lượt gộp.
        if undone_here {
            assert_eq!(result_of(&m.here, job, merge), "reuse");
        }
        assert_eq!(taken(&m.here, job), [""; 0]);
        assert_eq!(dangling(&m.here), 0);
        // Lấy bản gói của hồ sơ đó vẫn bị chặn như ca 8 của P-M88.
        m.refuses(H, "merge_state", "merged differently");
    }
}

// Ca 5: máy chỉ có Hạnh và Giữ Hạnh. Lão Lục vào kho là đã gộp vào Hạnh của máy.
#[test]
fn keeping_the_destination_still_redirects_the_new_source() {
    let there = Fixture::new();
    let story = there.story();
    there.write(|tx| profile(tx, story, H, "Hạnh"));
    let first = there.capture(story, &WikiCodec);
    for scope in [
        ScopeTarget::Library(LibraryId(there.library())),
        ScopeTarget::Story(StoryId(story)),
    ] {
        set_wiki_level(&there.vault, scope, ModuleLevel::Basic);
    }
    there.write(|tx| profile(tx, story, Y, "Lão Lục"));
    let merge = merge_profiles(&there.vault, OpId::new(), Y, H, 9).unwrap();
    let path = there.capture(story, &WikiCodec);
    for stopped in [false, true] {
        let here = Fixture::restore(&first, &WikiCodec).unwrap();
        summary(&here, H, "Sửa ở máy", 12);
        let job = Uuid::new_v4();
        let run = || choose(&here, &path, &[(H, KeepLocal)], job);
        if stopped {
            let stops = [(BATCH, NonZeroUsize::new(1).unwrap())];
            let (result, _) = with_breakpoints(&stops, run).unwrap();
            assert!(is_breakpoint(&result.unwrap_err(), BATCH));
        }
        run().unwrap();
        assert_eq!(merges(&here), [(merge, Y, H, Some(H))]);
        assert_eq!(
            here.count("SELECT count(*) FROM wiki_profiles WHERE summary='Sửa ở máy'"),
            1
        );
        let again = Uuid::new_v4();
        choose(&here, &path, &[(H, KeepLocal)], again).unwrap();
        assert_eq!(taken(&here, again), [""; 0]);
    }
}

// Ca kề 5: Lão Lục đang riêng ở máy thì vẫn riêng (P-M88 Bất biến 6), và không có nhật ký treo.
#[test]
fn a_source_kept_apart_here_gets_no_merge() {
    let m = machines(|_, _| Ok(()));
    merge_profiles(&m.there.vault, OpId::new(), Y, H, 9).unwrap();
    let path = m.package();
    let before = wiki(&m.here);
    m.import(&path, &keep_all(&m, &path)).unwrap();
    assert_eq!(wiki(&m.here), before);
    assert_eq!(merges(&m.here), []);
    assert_eq!(dangling(&m.here), 0);
}

fn forge(tx: &Transaction<'_>, story: Uuid) -> Result<(), AppError> {
    tx.execute(
        "INSERT INTO wiki_attribute_defs (scope_id,attribute_code,name,value_kind,created_utc_ms)
         VALUES (?1,'nghe','Nghề','option',1)",
        [story.as_bytes()],
    )?;
    option(tx, story, FORGE, "Thợ rèn")?;
    tx.execute(
        "INSERT INTO wiki_sections (profile_id,section_code,position) VALUES (?1,'appearance',0)",
        [H.as_bytes()],
    )?;
    text(tx, JOB, "nghe", &FORGE.to_string(), 0)
}

fn option(tx: &Transaction<'_>, story: Uuid, id: Uuid, name: &str) -> Result<(), AppError> {
    tx.execute(
        "INSERT INTO wiki_attribute_options (option_id,scope_id,attribute_code,name)
         VALUES (?1,?2,'nghe',?3)",
        params![id.as_bytes(), story.as_bytes(), name],
    )?;
    Ok(())
}

fn options(f: &Fixture) -> Vec<(Uuid, String)> {
    f.read(|db| {
        db.prepare("SELECT option_id,name FROM wiki_attribute_options ORDER BY option_id")?
            .query_map([], |row| Ok((Uuid::from_bytes(row.get(0)?), row.get(1)?)))?
            .collect()
    })
}

fn job_of_hanh(f: &Fixture) -> Uuid {
    f.read(|db| {
        let value: String = db.query_row(
            "SELECT value FROM wiki_attributes WHERE attribute_id=?1",
            [JOB.as_bytes()],
            |row| row.get(0),
        )?;
        Ok(serde_json::from_str(&value).unwrap())
    })
}

// Ca 8, 8b: lựa chọn đổi tên ở máy vẫn là nó, kể cả khi máy có một lựa chọn mới mang tên cũ.
#[test]
fn a_renamed_option_is_still_the_same_option() {
    for with_new in [false, true] {
        let m = machines(forge);
        let path = m.package();
        sql(
            &m.here,
            "UPDATE wiki_attribute_options SET name='Thợ lò rèn' WHERE option_id=?1",
            [FORGE.as_bytes()],
        );
        let mut expected = vec![(FORGE, "Thợ lò rèn".to_owned())];
        if with_new {
            m.here
                .write(|tx| option(tx, m.story, OTHER_FORGE, "Thợ rèn"));
            expected.push((OTHER_FORGE, "Thợ rèn".to_owned()));
        }
        // Không báo khác chỉ vì tên lựa chọn.
        assert_eq!(m.pending(&path), []);
        for choice in [KeepLocal, TakeIncoming] {
            summary(&m.here, H, "Sửa ở máy", 12);
            m.import(&path, &[(H, choice)]).unwrap();
            assert_eq!(options(&m.here), expected);
            assert_eq!(job_of_hanh(&m.here), FORGE);
        }
        assert_eq!(m.pending(&path), []);
    }
}

// Ca kề 8b: hồ sơ ở máy đã chuyển sang lựa chọn mới cùng tên cũ thì là khác, Lấy đưa về đúng lựa chọn.
#[test]
fn another_option_with_the_old_name_is_a_difference() {
    let m = machines(forge);
    let path = m.package();
    m.here.write(|tx| {
        tx.execute(
            "UPDATE wiki_attribute_options SET name='Thợ lò rèn' WHERE option_id=?1",
            [FORGE.as_bytes()],
        )?;
        option(tx, m.story, OTHER_FORGE, "Thợ rèn")?;
        tx.execute(
            "UPDATE wiki_attributes SET value=?2 WHERE attribute_id=?1",
            params![JOB.as_bytes(), json!(OTHER_FORGE).to_string()],
        )?;
        Ok(())
    });
    assert_eq!(m.pending(&path), [(H, true)]);
    m.import(&path, &[(H, TakeIncoming)]).unwrap();
    assert_eq!(job_of_hanh(&m.here), FORGE);
}

// Ca kề 8: hai lựa chọn cùng tên ở máy chỉ chặn khi không nhận ra được theo mã hay ID.
#[test]
fn a_known_id_settles_repeated_names() {
    let m = machines(forge);
    let path = m.package();
    m.here
        .write(|tx| option(tx, m.story, OTHER_FORGE, "Thợ rèn"));
    summary(&m.here, H, "Sửa ở máy", 12);
    m.import(&path, &[(H, TakeIncoming)]).unwrap();
    assert_eq!(job_of_hanh(&m.here), FORGE);
    assert_eq!(options(&m.here).len(), 2);
}

// Ca 7, mục của mô-đun: kể một lần, kèm tên ở máy. Mục chọn Giữ thì không kể.
#[test]
fn an_undecided_profile_is_reported_by_its_local_name() {
    let m = machines(|_, _| Ok(()));
    for (id, title) in [(H, "Hạnh ở máy"), (Y, "Lão Lục ở máy")] {
        sql(
            &m.here,
            "UPDATE wiki_profiles SET title=?2 WHERE profile_id=?1",
            params![id.as_bytes(), title],
        );
    }
    let mut codecs = RestoreCodecRegistry::default();
    codecs.register(&WikiCodec).unwrap();
    let staged =
        stage_import_package(&m.here.vault, &m.package(), Uuid::new_v4(), &codecs).unwrap();
    let request = ImportRequest {
        decisions: [(Y, KeepLocal)].into(),
        allow_partial: true,
    };
    let result = vault_import(&m.here.vault, staged, &codecs, &request).unwrap();
    let left = &result.status.receipt.unwrap()["leftover_items"];
    assert_eq!(left.as_array().unwrap().len(), 1);
    assert_eq!(left[0]["id"], json!(H));
    assert_eq!(left[0]["kind"], "wiki_profile");
    assert_eq!(left[0]["title"], "Hạnh ở máy");
}
