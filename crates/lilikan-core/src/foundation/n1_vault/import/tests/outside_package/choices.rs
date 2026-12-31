//! Nghiệm thu P-A89: hai lựa chọn không đi cùng nhau bị từ chối trước khi ghi gì.
use super::*;
use crate::{
    common::breakpoint::{is_breakpoint, with_breakpoints},
    foundation::n1_vault::{import::ImportChoices, package::IncomingSupport},
};
use std::{num::NonZeroUsize, sync::atomic::AtomicBool};

const POINT: &str = "import.after_batch_commit";
const FULL: &str = "Đủ bậc";
use ImportDecision::{Copy, KeepLocal, TakeIncoming};

/// Bản ghi có `needs` chỉ dùng được khi mục đó mang tên `FULL`: do gói đem vào hoặc sẵn ở máy.
#[derive(Default)]
struct Needs(Fake);

impl Needs {
    fn missing(
        db: &Connection,
        rows: &[Value],
        choices: Option<&ImportChoices>,
    ) -> Result<Option<Uuid>, AppError> {
        for row in rows {
            let Some(id) = row["needs"].as_str().map(|id| Uuid::parse_str(id).unwrap()) else {
                continue;
            };
            if !choices.is_some_and(|choices| choices.loads(KIND, id))
                && title(db, id)?.as_deref() != Some(FULL)
            {
                return Ok(Some(id));
            }
        }
        Ok(None)
    }
}

impl RestoreCodec for Needs {
    fn name(&self) -> &str {
        "wiki"
    }
    fn supports_incoming(
        &self,
        _: &Connection,
        _: &Value,
        _: &[Value],
    ) -> Result<IncomingSupport, AppError> {
        Ok(IncomingSupport::Allowed)
    }
    fn reference_targets(&self, _: &Value) -> &'static [(&'static str, &'static str)] {
        &[("owner_scope_id", "scope"), ("needs", KIND)]
    }
    fn missing_choice(
        &self,
        db: &Connection,
        rows: &[Value],
        choices: &ImportChoices,
    ) -> Result<Option<(&'static str, Uuid)>, AppError> {
        Ok(Self::missing(db, rows, Some(choices))?.map(|id| (KIND, id)))
    }
    fn validate(&self, _: &Value) -> Result<(), AppError> {
        Ok(())
    }
    fn load(&self, tx: &Transaction<'_>, rows: &[Value]) -> Result<(), AppError> {
        self.load_import_with_replacements(tx, rows, &Default::default(), &Default::default())
    }
    fn load_import_with_replacements(
        &self,
        tx: &Transaction<'_>,
        rows: &[Value],
        replacements: &std::collections::BTreeSet<Uuid>,
        _: &ImportLoadContext,
    ) -> Result<(), AppError> {
        for row in rows {
            if replacements.contains(&record_id(row)) {
                tx.execute(
                    "UPDATE wiki_profiles SET title=?1 WHERE profile_id=?2",
                    params![row["title"].as_str(), record_id(row).as_bytes()],
                )?;
            } else {
                self.0.load(tx, std::slice::from_ref(row))?;
            }
        }
        // Như codec thật: phát hiện lúc nạp, khi lô phần nền đã chốt.
        match Self::missing(tx, rows, None)? {
            Some(id) => Err(AppError::new("conflict.state").with_detail(format!("late {id}"))),
            None => Ok(()),
        }
    }
    fn verify(&self, db: &Connection, rows: &[Value]) -> Result<(), AppError> {
        self.0.verify(db, rows)
    }
}

fn title(db: &Connection, id: Uuid) -> Result<Option<String>, AppError> {
    Ok(db
        .query_row(
            "SELECT title FROM wiki_profiles WHERE profile_id=?1",
            [id.as_bytes()],
            |row| row.get(0),
        )
        .optional()?)
}

/// Mọi hàng trong kho, trừ sổ việc của chính lượt nhập.
fn content(vault: &Vault) -> Vec<(String, Vec<String>)> {
    vault
        .read(DbFile::Workspace, |db| {
            let names: Vec<String> = db
                .prepare(
                    "SELECT name FROM sqlite_master WHERE type='table' AND name NOT LIKE 'op\\_%'
                     ESCAPE '\\' ORDER BY name",
                )?
                .query_map([], |row| row.get(0))?
                .collect::<Result<_, _>>()?;
            names
                .into_iter()
                .map(|name| {
                    let mut query = db.prepare(&format!("SELECT * FROM \"{name}\""))?;
                    let columns = query.column_count();
                    let mut rows = query
                        .query_map([], |row| {
                            (0..columns)
                                .map(|i| Ok(format!("{:?}", row.get_ref(i)?)))
                                .collect::<Result<Vec<_>, _>>()
                                .map(|cells| cells.join("|"))
                        })?
                        .collect::<Result<Vec<_>, _>>()?;
                    rows.sort();
                    Ok((name, rows))
                })
                .collect()
        })
        .unwrap()
}

/// «Hạnh» (A) cần «Hệ bậc» (B). Máy đã sửa cả hai; gói còn mang một hồ sơ mới để lô phần nền
/// có việc.
struct Case {
    source: Packages,
    target: Fixture,
    path: PathBuf,
    ranks: Uuid,
    fresh: Uuid,
    codec: Needs,
}

impl Case {
    fn new(ranks_here: &str) -> Self {
        let source = Packages::new(OWNER);
        let [ranks, fresh] = [2, 3].map(Uuid::from_u128);
        let add = |id| {
            let owner = Some(source.b);
            seed(
                source.source.vault(),
                id,
                KIND,
                OWNER,
                owner,
                "active",
                "present",
            );
        };
        add(ranks);
        let mut person = profile(Z, source.b);
        person["needs"] = json!(ranks);
        let mut system = profile(ranks, source.b);
        system["title"] = json!(FULL);
        let scope = PackageScope::Story(source.b);
        let first = source.capture(scope, vec![person.clone(), system.clone()]);
        let target = target();
        let codec = Needs::default();
        run(&target, &first, &codec, Uuid::new_v4(), &[]).unwrap();
        rename(&target, Z, "Hạnh ở máy");
        rename(&target, ranks, ranks_here);
        add(fresh);
        let mut path = source.capture(scope, vec![person, system, profile(fresh, source.b)]);
        path = with_object(path, fresh, source.b);
        Self {
            source,
            target,
            path,
            ranks,
            fresh,
            codec,
        }
    }

    fn import(&self, choices: &[(Uuid, ImportDecision)]) -> Result<ImportResult, AppError> {
        run(
            &self.target,
            &self.path,
            &self.codec,
            Uuid::new_v4(),
            choices,
        )
    }

    fn title(&self, id: Uuid) -> Option<String> {
        let vault = self.target.vault();
        vault.read(DbFile::Workspace, |db| title(db, id)).unwrap()
    }
}

fn with_object(package: PathBuf, id: Uuid, scope: Uuid) -> PathBuf {
    let mut core = fs::read(package.join(CORE)).unwrap();
    let row = json!({
        "kind":"object","codec_version":1,"object_id":id,"object_kind":KIND,"owner_part":OWNER,
        "owner_scope_id":scope,"lifecycle":"active","archive_op_id":null,"presence":"present",
        "created_utc_ms":100,"updated_utc_ms":120
    });
    core.extend(serde_json::to_vec(&row).unwrap());
    core.push(b'\n');
    rewrite(&package, CORE, "records", &core);
    package
}

fn rename(target: &Fixture, id: Uuid, name: &str) {
    target
        .vault()
        .write(DbFile::Workspace, |tx| {
            let sql = "UPDATE wiki_profiles SET title=?1 WHERE profile_id=?2";
            Ok(tx.execute(sql, params![name, id.as_bytes()])?)
        })
        .unwrap();
}

fn run(
    target: &Fixture,
    path: &Path,
    codec: &Needs,
    job: Uuid,
    choices: &[(Uuid, ImportDecision)],
) -> Result<ImportResult, AppError> {
    let mut readers = RestoreCodecRegistry::default();
    readers.register(codec).unwrap();
    let staged = stage_import_package(target.vault(), path, job, &readers)?;
    let request = ImportRequest {
        decisions: choices.iter().copied().collect(),
        ..Default::default()
    };
    vault_import_with_cancel(
        target.vault(),
        staged,
        &readers,
        &request,
        &AtomicBool::new(false),
    )
}

// Nghiệm thu P-A89: ca 1.
#[test]
fn refuses_a_choice_that_needs_a_kept_record_before_writing_anything() {
    let c = Case::new("Hệ cũ");
    let before = content(c.target.vault());
    let error = c
        .import(&[(Z, TakeIncoming), (c.ranks, KeepLocal)])
        .unwrap_err();
    assert_eq!(content(c.target.vault()), before);
    assert_eq!(error.code, "conflict.state");
    assert_eq!(error.detail.as_deref(), Some(c.ranks.to_string().as_str()));
    let field = &error.fields.unwrap()[0];
    assert_eq!(field.field, format!("{KIND}:{}", c.ranks));
}

// Nghiệm thu P-A89: ca 2, 3. Hồi quy, xanh trên mã cũ.
#[test]
fn accepts_choices_that_leave_nothing_missing() {
    let c = Case::new(FULL);
    c.import(&[(Z, TakeIncoming)]).unwrap();
    assert_eq!(c.title(Z).as_deref(), Some("Profile"));

    let c = Case::new("Hệ cũ");
    c.import(&[(Z, KeepLocal), (c.ranks, KeepLocal)]).unwrap();
    assert_eq!(c.title(Z).as_deref(), Some("Hạnh ở máy"));
    assert_eq!(c.title(c.ranks).as_deref(), Some("Hệ cũ"));
    c.import(&[(Z, TakeIncoming), (c.ranks, TakeIncoming)])
        .unwrap();
    assert_eq!(c.title(Z).as_deref(), Some("Profile"));
    assert_eq!(c.title(c.ranks).as_deref(), Some(FULL));
}

// Nghiệm thu P-A89: ca 4. Hồi quy, xanh trên mã cũ. Hệ ở máy vẫn thiếu, nhưng bản sao có hệ riêng.
#[test]
fn copying_the_whole_story_needs_nothing_from_the_vault() {
    let c = Case::new("Hệ cũ");
    c.import(&[(c.source.b, Copy)]).unwrap();
    assert_eq!(c.title(c.ranks).as_deref(), Some("Hệ cũ"));
    let copies: i64 = c
        .target
        .vault()
        .read(DbFile::Workspace, |db| {
            let sql = "SELECT count(*) FROM wiki_profiles WHERE title=?1";
            Ok(db.query_row(sql, [FULL], |row| row.get(0))?)
        })
        .unwrap();
    assert_eq!(copies, 1);
}

// Nghiệm thu P-A89: ca 5. Lúc đầu máy đủ bậc, tác giả đổi hệ trong khi lượt nhập đang dừng.
#[test]
fn checks_again_when_the_vault_changed_while_the_import_was_stopped() {
    let c = Case::new(FULL);
    let (job, choices) = (Uuid::new_v4(), [(Z, TakeIncoming)]);
    let hit = NonZeroUsize::new(1).unwrap();
    let (stopped, _) = with_breakpoints(&[(POINT, hit)], || {
        run(&c.target, &c.path, &c.codec, job, &choices)
    })
    .unwrap();
    assert!(is_breakpoint(&stopped.unwrap_err(), POINT));
    rename(&c.target, c.ranks, "Hệ mới sửa");
    let before = content(c.target.vault());
    let ledger = |id: Uuid| {
        let vault = c.target.vault();
        vault.read(DbFile::Workspace, |db| Ok(ledger(db, id)?.is_some()))
    };
    assert!(ledger(c.fresh).unwrap(), "lô phần nền đã bền");

    let error = run(&c.target, &c.path, &c.codec, job, &choices).unwrap_err();
    assert_eq!(error.code, "conflict.state");
    assert_eq!(error.detail.as_deref(), Some(c.ranks.to_string().as_str()));
    assert_eq!(content(c.target.vault()), before);
}

// Nghiệm thu P-A89: ca 6. Số đo in ra khi chạy với `--nocapture`; ngưỡng chỉ chặn lỗi bậc hai.
#[test]
#[expect(clippy::print_stdout, reason = "kết quả đo là đầu ra")]
fn checking_five_thousand_records_stays_cheap() {
    let c = Case::new(FULL);
    let mut rows = vec![
        profile(Z, c.source.b),
        profile(c.fresh, c.source.b),
        profile(c.ranks, c.source.b),
    ];
    rows[2]["title"] = json!(FULL);
    let ids: Vec<_> = (0..5_000).map(|n| Uuid::from_u128(1_000 + n)).collect();
    c.source
        .source
        .vault()
        .write(DbFile::Workspace, |tx| {
            let mut add = tx.prepare(
                "INSERT INTO objects(object_id,kind,owner_part,owner_scope_id,lifecycle,presence,
                                     created_utc_ms,updated_utc_ms)
                 VALUES (?1,?2,?3,?4,'active','present',100,120)",
            )?;
            for id in &ids {
                add.execute(params![id.as_bytes(), KIND, OWNER, c.source.b.as_bytes()])?;
            }
            Ok(())
        })
        .unwrap();
    for id in ids {
        let mut row = profile(id, c.source.b);
        row["needs"] = json!(c.ranks);
        rows.push(row);
    }
    let path = c.source.capture(PackageScope::Story(c.source.b), rows);
    let started = std::time::Instant::now();
    run(
        &c.target,
        &path,
        &c.codec,
        Uuid::new_v4(),
        &[(Z, KeepLocal)],
    )
    .unwrap();
    let total = started.elapsed();
    println!("import of 5000 records: {total:?}");
    let loaded: i64 = c
        .target
        .vault()
        .read(DbFile::Workspace, |db| {
            let sql = "SELECT count(*) FROM wiki_profiles WHERE title='Profile'";
            Ok(db.query_row(sql, [], |row| row.get(0))?)
        })
        .unwrap();
    // 5.000 hồ sơ của ca đo và một hồ sơ mới của gói.
    assert_eq!(loaded, 5_001);
    assert!(total.as_secs() < 60, "{total:?}");
}
