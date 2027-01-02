//! Nhật ký viết đi theo kho phục hồi (P-G65).

use std::{
    cell::Cell,
    collections::BTreeMap,
    fs,
    num::NonZeroUsize,
    path::{Path, PathBuf},
    time::Instant,
};

use rusqlite::{Connection, params};
use uuid::Uuid;

use super::{
    AppError, RestoreFixture, RestoreIdentity, RestoreRegistration, RestoreRegistry,
    VerifiedWorkspace, fixture_codecs, vault_backup_restore,
};
use crate::{
    common::{
        breakpoint::with_breakpoints,
        clock::TestClock,
        file_ops::{Fault, with_faults},
        id::{OpId, StoryId},
    },
    foundation::{
        n1_vault::{
            opening::vault_open,
            rebuild::{
                JournalRestore,
                restore::restore_vault,
                tests::{add_draft, publish_library, workspace_request},
            },
            storage::{DbFile, Vault},
        },
        n2_library::{LibStoryCreateReq, create_story_fixture},
        n6_framework::{
            configuration::{CfgLocalGetReq, ScopeTarget, cfg_local_get},
            session_recorder::{journal_continues, writing_stamp},
        },
    },
};

const SAMPLE: &str =
    include_str!("../../../../../../../../docs/phat-trien/sqlite/du_lieu_mau/journal.sql");
const FIRST_FORMAT: &str = include_str!(
    "../../../../../../../../docs/phat-trien/sqlite/journal/nen/0001_n6_bo_ghi_phien.sql"
);
const JOURNAL: &str = "journal.sqlite3";

struct Watch<'a> {
    inner: super::Registry<'a>,
    journal: Cell<Option<JournalRestore>>,
}

impl RestoreRegistry for Watch<'_> {
    fn lookup(&self, identity: &RestoreIdentity) -> Result<Option<RestoreRegistration>, AppError> {
        self.inner.lookup(identity)
    }

    fn reserve(&self, identity: &RestoreIdentity) -> Result<RestoreRegistration, AppError> {
        self.inner.reserve(identity)
    }

    fn publish(&self, workspace: VerifiedWorkspace<'_>) -> Result<(), AppError> {
        self.journal.set(Some(workspace.journal()));
        self.inner.publish(workspace)
    }
}

struct Backup {
    fixture: RestoreFixture,
    generation: PathBuf,
    story: Uuid,
    doc: Uuid,
}

impl Backup {
    /// Kho cũ có một Truyện, một nháp; `edit` sửa nhật ký trước lượt sao lưu.
    fn new(edit: impl FnOnce(&Path, Uuid)) -> Self {
        let mut fixture = RestoreFixture::new("goi-truyen");
        let folder = fixture.root.folder("original");
        let (source, _) = vault_open(workspace_request(
            &fixture.root.0,
            "original-workspace",
            Some(&folder),
        ))
        .unwrap();
        let story = create_story_fixture(&source, LibStoryCreateReq { op_id: OpId::new() }, 1)
            .unwrap()
            .story_id
            .0;
        let (doc, _) = add_draft(&source);
        edit(&source.directory().join(JOURNAL), story);
        let generation = publish_library(&source, &fixture.root.folder("backups")).directory;
        fixture.source = generation.join("package");
        Self {
            fixture,
            generation,
            story,
            doc,
        }
    }

    fn sample() -> Self {
        Self::new(|journal, _| execute(journal, SAMPLE))
    }

    fn journal(&self) -> PathBuf {
        self.generation.join(JOURNAL)
    }

    fn publication(&self, edit: impl FnOnce(&mut serde_json::Value)) {
        let path = self.generation.join("publication.json");
        let mut info = serde_json::from_slice(&fs::read(&path).unwrap()).unwrap();
        edit(&mut info);
        fs::write(path, serde_json::to_vec(&info).unwrap()).unwrap();
    }

    /// Bản sao lưu tự khớp băm với tệp nhật ký đang có.
    fn trust_journal(&self) {
        let hash = crate::foundation::n1_vault::backup::hash_for_test(&self.journal());
        self.publication(|info| info["journal_hash"] = hash.into());
    }

    fn restore(&self) -> (JournalRestore, Vault) {
        let registry = Watch {
            inner: self.fixture.registry(),
            journal: Cell::new(None),
        };
        let restored =
            vault_backup_restore(&self.fixture.request(), &fixture_codecs(), &registry).unwrap();
        let vault = registry.inner.opened(restored.vault_id);
        (registry.journal.get().unwrap(), vault)
    }

    /// Truyện, nháp đủ và không còn tệp tạm của nhật ký.
    fn assert_stories(&self, vault: &Vault) {
        let found: i64 = vault
            .read(DbFile::Workspace, |db| {
                Ok(db.query_row(
                    "SELECT count(*) FROM objects WHERE object_id IN (?1, ?2)",
                    params![self.story.as_bytes(), self.doc.as_bytes()],
                    |row| row.get(0),
                )?)
            })
            .unwrap();
        assert_eq!(found, 2);
        for entry in fs::read_dir(vault.directory()).unwrap() {
            let name = entry.unwrap().file_name().into_string().unwrap();
            assert!(!name.starts_with(".tmp"), "{name}");
        }
    }
}

fn execute(path: &Path, sql: &str) {
    Connection::open(path).unwrap().execute_batch(sql).unwrap();
}

fn files(root: &Path) -> BTreeMap<PathBuf, Vec<u8>> {
    let mut found = BTreeMap::new();
    for entry in fs::read_dir(root).unwrap() {
        let path = entry.unwrap().path();
        if path.is_dir() {
            found.extend(files(&path));
        } else {
            found.insert(path.clone(), fs::read(path).unwrap());
        }
    }
    found
}

/// Mọi hàng của nhật ký, trừ danh tính và sổ nâng định dạng.
fn rows(db: &Connection) -> BTreeMap<String, Vec<String>> {
    let tables: Vec<String> = db
        .prepare("SELECT name FROM sqlite_schema WHERE type = 'table' AND (name LIKE 'act_%' OR name LIKE 'journey_%')")
        .unwrap()
        .query_map([], |row| row.get(0))
        .unwrap()
        .map(Result::unwrap)
        .collect();
    assert!(tables.len() > 8);
    tables
        .into_iter()
        .map(|table| {
            let mut query = db.prepare(&format!("SELECT * FROM {table}")).unwrap();
            let columns = query.column_count();
            let mut found: Vec<_> = query
                .query_map([], |row| {
                    (0..columns)
                        .map(|column| row.get::<_, rusqlite::types::Value>(column))
                        .collect::<Result<Vec<_>, _>>()
                })
                .unwrap()
                .map(|row| format!("{:?}", row.unwrap()))
                .collect();
            found.sort();
            (table, found)
        })
        .collect()
}

fn info(vault: &Vault) -> (Uuid, i64) {
    vault
        .read(DbFile::Journal, |db| {
            Ok(db.query_row(
                "SELECT vault_id, created_utc_ms FROM journal_info",
                [],
                |row| Ok((Uuid::from_bytes(row.get(0)?), row.get(1)?)),
            )?)
        })
        .unwrap()
}

fn sessions(vault: &Vault) -> i64 {
    vault
        .read(DbFile::Journal, |db| {
            Ok(db.query_row("SELECT count(*) FROM act_sessions", [], |row| row.get(0))?)
        })
        .unwrap()
}

// Nghiệm thu P-G65, ca 1, 2, 9: đủ phiên, mục tiêu, ghi chú như máy cũ, kể cả phiên trỏ tới bài không có
// trong gói; mã theo kho mới; mở lại được; bản sao lưu không đổi một byte (Bất biến 3).
#[test]
fn restores_every_journal_row_under_the_new_vault_id() {
    let backup = Backup::sample();
    let before = files(&backup.generation);
    let expected = rows(&Connection::open(backup.journal()).unwrap());
    assert_eq!(expected["act_sessions"].len(), 2);
    fs::write(backup.journal(), &before[&backup.journal()]).unwrap();

    let (outcome, vault) = backup.restore();
    assert_eq!(outcome, JournalRestore::Restored);
    backup.assert_stories(&vault);
    let restored = vault.read(DbFile::Journal, |db| Ok(rows(db))).unwrap();
    assert_eq!(restored, expected);
    let directory = vault.directory().to_owned();
    let id = vault
        .read(DbFile::Workspace, |db| {
            Ok(Uuid::from_bytes(db.query_row(
                "SELECT vault_id FROM vault_info",
                [],
                |row| row.get(0),
            )?))
        })
        .unwrap();
    assert_eq!(info(&vault), (id, 1));
    drop(vault);
    assert_eq!(sessions(&Vault::open(directory).unwrap()), 2);
    assert_eq!(files(&backup.generation), before);
}

// Nghiệm thu P-G65, ca 2: nhật ký chưa từng có hàng danh tính thì nhận giờ dựng của chính tệp.
#[test]
fn a_journal_without_identity_gets_its_own_creation_time() {
    // Kho cũ và kho phục hồi chép từ một khuôn nên giờ dựng trùng nhau. Đặt giờ riêng cho nhật ký cũ.
    let created = 4_242;
    let backup = Backup::new(|journal, _| {
        execute(
            journal,
            &format!("UPDATE schema_migrations SET applied_utc_ms = {created}"),
        );
    });
    let (outcome, vault) = backup.restore();
    assert_eq!(outcome, JournalRestore::Restored);
    assert_eq!(info(&vault).1, created);
}

// Nghiệm thu P-G65, ca 3, 4, 4c, 6: nhật ký không về được thì truyện vẫn về đủ, kèm đúng lý do.
#[test]
fn a_bad_journal_never_blocks_the_stories() {
    type Break = fn(&Backup);
    let cases: [(&str, JournalRestore, Break); 8] = [
        ("not included", JournalRestore::NotIncluded, |backup| {
            fs::remove_file(backup.journal()).unwrap();
            backup.publication(|info| info["journal_hash"] = serde_json::Value::Null);
        }),
        ("missing", JournalRestore::Missing, |backup| {
            fs::remove_file(backup.journal()).unwrap();
        }),
        ("changed byte", JournalRestore::Damaged, |backup| {
            let mut bytes = fs::read(backup.journal()).unwrap();
            let last = bytes.len() - 1;
            bytes[last] ^= 1;
            fs::write(backup.journal(), bytes).unwrap();
        }),
        ("cut short", JournalRestore::Damaged, |backup| {
            let bytes = fs::read(backup.journal()).unwrap();
            fs::write(backup.journal(), &bytes[..bytes.len() / 2]).unwrap();
        }),
        ("not a database", JournalRestore::Damaged, |backup| {
            fs::write(backup.journal(), b"not a database").unwrap();
            backup.trust_journal();
        }),
        ("cut short, same hash", JournalRestore::Damaged, |backup| {
            let bytes = fs::read(backup.journal()).unwrap();
            fs::write(backup.journal(), &bytes[..bytes.len() / 2]).unwrap();
            backup.trust_journal();
        }),
        ("other package", JournalRestore::Damaged, |backup| {
            backup.publication(|info| info["manifest_hash"] = "0".repeat(64).into());
        }),
        ("newer app", JournalRestore::FormatNewer, |backup| {
            execute(&backup.journal(), "PRAGMA user_version = 2");
            backup.trust_journal();
        }),
    ];
    for (name, expected, damage) in cases {
        let backup = Backup::sample();
        damage(&backup);
        let (outcome, vault) = backup.restore();
        assert_eq!(outcome, expected, "{name}");
        backup.assert_stories(&vault);
        assert_eq!(sessions(&vault), 0, "{name}");
    }
}

// Nghiệm thu P-G65, ca 4: nhật ký còn tốt mà chưa đọc được (ổ bị rút, tệp đang bị khóa) thì truyện vẫn về đủ,
// và lý do không nói tệp đó hỏng.
#[test]
fn a_journal_that_cannot_be_read_is_not_called_damaged() {
    let backup = Backup::sample();
    let denied = [(
        "rebuild.open_journal",
        NonZeroUsize::MIN,
        Fault::PermissionDenied,
    )];
    let ((outcome, vault), _) = with_faults(&denied, || backup.restore()).unwrap();
    assert_eq!(outcome, JournalRestore::Unreadable);
    backup.assert_stories(&vault);
    assert_eq!(sessions(&vault), 0);
    assert_eq!(
        serde_json::to_value(outcome).unwrap(),
        "unreadable",
        "the registry and the window read this code"
    );
}

// Nghiệm thu P-G65, ca 5: nhật ký do bản app đầu tiên tạo được nâng định dạng, phiên còn nguyên.
#[test]
fn upgrades_a_journal_from_an_older_app() {
    let backup = Backup::new(|_, _| {});
    let ledger: (String, String) = Connection::open(backup.journal())
        .unwrap()
        .query_row(
            "SELECT name, checksum FROM schema_migrations WHERE owner = 'nen' AND seq = 1",
            [],
            |row| Ok((row.get(0)?, row.get(1)?)),
        )
        .unwrap();
    fs::remove_file(backup.journal()).unwrap();
    let old = Connection::open(backup.journal()).unwrap();
    old.execute_batch(FIRST_FORMAT).unwrap();
    old.execute(
        "INSERT INTO schema_migrations VALUES ('nen', 1, ?1, ?2, '0.0.1', 77)",
        params![ledger.0, ledger.1],
    )
    .unwrap();
    old.execute(
        "INSERT INTO act_sessions (session_id, session_kind, source_code, started_utc_ms, ended_utc_ms, local_day, tz_offset_min, rule_version)
         VALUES (?1, 'writing', 'editor', 1000, 2000, '2026-12-02', 420, 1)",
        [Uuid::new_v4().as_bytes()],
    )
    .unwrap();
    drop(old);
    backup.trust_journal();

    let (outcome, vault) = backup.restore();
    assert_eq!(outcome, JournalRestore::Restored);
    assert_eq!((sessions(&vault), info(&vault).1), (1, 77));
}

// Nghiệm thu P-G65, ca 7: ngắt trước và sau khi đổi tên, hết đĩa lúc chép hay đổi tên. Gửi lại cùng việc
// ra một kho đủ nhật ký, không để lại tệp dở.
#[test]
fn an_interrupted_journal_copy_resumes_with_the_same_job() {
    for point in [
        "rebuild.before_journal_rename",
        "rebuild.after_journal_rename",
    ] {
        let backup = Backup::sample();
        let (result, visits) = with_breakpoints(&[(point, NonZeroUsize::MIN)], || {
            vault_backup_restore(
                &backup.fixture.request(),
                &fixture_codecs(),
                &backup.fixture.registry(),
            )
        })
        .unwrap();
        assert!(result.is_err());
        assert_eq!(visits[point], 1);
        assert_resumes(&backup);
    }
    for point in ["rebuild.copy_journal", "rebuild.rename_journal"] {
        let backup = Backup::sample();
        let (result, visits) = with_faults(
            &[(
                point,
                NonZeroUsize::MIN,
                Fault::DiskFull { bytes_written: 0 },
            )],
            || {
                restore_vault(
                    &backup.fixture.request(),
                    &[],
                    &fixture_codecs(),
                    &backup.fixture.registry(),
                    &TestClock::new(1),
                )
            },
        )
        .unwrap();
        assert_eq!(result.unwrap_err().code, "io.disk_full", "{point}");
        assert_eq!(visits[point], 1);
        assert_resumes(&backup);
    }
}

fn assert_resumes(backup: &Backup) {
    assert_eq!(backup.fixture.registry().registered(), 0);
    let (outcome, vault) = backup.restore();
    assert_eq!(outcome, JournalRestore::Restored);
    assert_eq!(sessions(&vault), 2);
    backup.assert_stories(&vault);
    assert_eq!(backup.fixture.registry().registered(), 1);
}

// Nghiệm thu P-G65, ca 11: đang tắt ghi ở mức nào thì kho mới vẫn tắt đúng mức đó. Khoảng đã khép và
// Truyện không có trong gói không tạo lựa chọn nào.
#[test]
fn recording_stays_off_at_the_same_scope() {
    fn gap(journal: &Path, kind: &str, id: Uuid, end: Option<i64>) {
        Connection::open(journal)
            .unwrap()
            .execute(
                "INSERT INTO act_unmeasured (gap_id, start_utc_ms, end_utc_ms, tz_offset_min, reason_code, scope_kind, scope_id)
                 VALUES (?1, 10, ?2, 420, 'recording_off', ?3, ?4)",
                params![Uuid::new_v4().as_bytes(), end, kind, id.as_bytes()],
            )
            .unwrap();
    }
    let enabled = |vault: &Vault, target| {
        cfg_local_get(
            vault,
            CfgLocalGetReq {
                key: "journal.enabled".into(),
                target,
            },
        )
        .unwrap()
        .value
    };
    let cases: [(&str, Option<i64>, bool, bool); 3] = [
        ("library", None, false, false),
        ("story", None, true, false),
        ("story", Some(20), true, true),
    ];
    for (kind, end, library, story) in cases {
        let backup = Backup::new(|journal, story| {
            gap(journal, kind, story, end);
            gap(journal, "story", Uuid::new_v4(), None);
        });
        let (outcome, vault) = backup.restore();
        assert_eq!(outcome, JournalRestore::Restored);
        assert_eq!(enabled(&vault, None), library, "{kind} {end:?}");
        let target = ScopeTarget::Story(StoryId(backup.story));
        assert_eq!(enabled(&vault, Some(target)), story, "{kind} {end:?}");
        let choices: i64 = vault
            .read(DbFile::Workspace, |db| {
                Ok(
                    db.query_row("SELECT count(*) FROM local_scope_settings", [], |row| {
                        row.get(0)
                    })?,
                )
            })
            .unwrap();
        assert_eq!(choices, i64::from(kind == "story" && end.is_none()));
    }
}

// Ca 10: 100.000 phiên, mỗi phiên ba quãng viết và ba lô số đếm.
#[test]
#[ignore = "100000 sessions, timing only"]
fn measures_a_hundred_thousand_sessions() {
    const SESSIONS: i64 = 100_000;
    for sessions in [0, SESSIONS] {
        let backup = Backup::new(|journal, _| {
            execute(
                journal,
                &format!(
                    "WITH RECURSIVE n(i) AS (SELECT 1 WHERE {sessions} > 0
                       UNION ALL SELECT i + 1 FROM n WHERE i < {sessions})
                     INSERT INTO act_sessions (session_id, session_kind, source_code, started_utc_ms,
                       ended_utc_ms, local_day, tz_offset_min, rule_version)
                     SELECT randomblob(16), 'writing', 'test', i, i + 1, '2026-12-31', 420, 1 FROM n;
                     INSERT INTO act_spans (session_id, span_no, start_utc_ms, end_utc_ms, measured_ms,
                       tz_offset_min, area_code, activity_code)
                     SELECT session_id, value, 1, 2, 1, 420, 'studio', 'writing'
                     FROM act_sessions, json_each('[1,2,3]');
                     INSERT INTO act_counts (session_id, batch_seq, item_no, day, txn_kind, added, rule_version)
                     SELECT session_id, value, 1, '2026-12-31', 'typing', 40, 1
                     FROM act_sessions, json_each('[1,2,3]');"
                ),
            );
        });
        let journal = Connection::open(backup.journal()).unwrap();
        let started = Instant::now();
        writing_stamp(&journal).unwrap();
        let stamp = started.elapsed();
        let started = Instant::now();
        assert!(journal_continues(&journal, &journal).unwrap());
        let continues = started.elapsed();
        drop(journal);
        let bytes = fs::metadata(backup.journal()).unwrap().len();
        let started = Instant::now();
        let (result, vault) = backup.restore();
        let restore = started.elapsed();
        assert_eq!(result, JournalRestore::Restored);
        let restored: i64 = vault
            .read(DbFile::Journal, |db| {
                Ok(db.query_row("SELECT count(*) FROM act_sessions", [], |row| row.get(0))?)
            })
            .unwrap();
        assert_eq!(restored, sessions);
        eprintln!(
            "{sessions} sessions, {bytes} bytes: restore {restore:?}, stamp {stamp:?}, continues {continues:?}"
        );
    }
}
