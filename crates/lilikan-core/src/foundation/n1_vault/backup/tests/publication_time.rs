use super::*;

fn reported_time(generation: &BackupGeneration) -> Option<i64> {
    serde_json::to_value(generation).unwrap()["published_utc_ms"].as_i64()
}

fn publication_times(
    vault: &Vault,
    clock: &TestClock,
    req: &BackupRequest<'_>,
) -> Vec<Option<i64>> {
    Backup::new(vault, clock)
        .status(req, &CodecRegistry::default())
        .unwrap()
        .generations
        .iter()
        .map(reported_time)
        .collect()
}

fn publish_two(fixture: &Fixture, req: &BackupRequest<'_>) {
    fixture.clock.set_utc_ms(1_000);
    publish(fixture, req);
    fixture.clock.set_utc_ms(2_000);
    publish(fixture, req);
    fixture.clock.set_utc_ms(3_000);
}

// Nghiệm thu P-A35: đọc đúng giờ theo thứ tự công bố hai thế hệ.
#[test]
fn status_reports_publication_times_in_generation_order() {
    let fixture = Fixture::new();
    let req = manual(&fixture.destination, PackageScope::Library);
    publish_two(&fixture, &req);

    assert_eq!(
        publication_times(&fixture.vault, &fixture.clock, &req),
        [Some(1_000), Some(2_000)]
    );
}

// Nghiệm thu P-A35: mở lại kho vẫn đọc cùng giờ cho từng thế hệ.
#[test]
fn reopening_preserves_publication_times() {
    let fixture = Fixture::new();
    let req = manual(&fixture.destination, PackageScope::Library);
    publish_two(&fixture, &req);
    let Fixture {
        vault,
        workspace,
        clock,
        _directory,
        ..
    } = fixture;
    drop(vault);
    let reopened = Vault::open_with_clock(&workspace, clock.clone()).unwrap();

    assert_eq!(
        publication_times(&reopened, &clock, &req),
        [Some(1_000), Some(2_000)]
    );
}

// Nghiệm thu P-A35: lượt mới và lượt gửi lại cùng việc trả cùng giờ.
#[test]
fn run_and_retry_report_original_publication_time() {
    let fixture = Fixture::new();
    let req = manual(&fixture.destination, PackageScope::Library);
    let backup = Backup::new(&fixture.vault, &*fixture.clock);
    let job_id = Uuid::new_v4();
    let run = || {
        backup
            .run(
                job_id,
                &req,
                &CodecRegistry::default(),
                &AtomicBool::new(false),
            )
            .unwrap()
    };

    fixture.clock.set_utc_ms(1_000);
    let published = run();
    fixture.clock.set_utc_ms(2_000);
    let retried = run();

    assert_eq!(retried, published);
    assert_eq!(
        [&published, &retried].map(reported_time),
        [Some(1_000), Some(1_000)]
    );
}

// Nghiệm thu P-A35: biên nhận cũ vẫn trả giờ đã ghi của thế hệ được dùng lại.
#[test]
fn retry_with_legacy_receipt_uses_the_recorded_generation_time() {
    let fixture = Fixture::new();
    fixture.clock.set_utc_ms(1_000);
    let req = manual(&fixture.destination, PackageScope::Library);
    let published = publish(&fixture, &req);
    fixture.clock.set_utc_ms(2_000);
    let req = BackupRequest {
        policy: BackupPolicy::CatchUp,
        ..req
    };
    let backup = Backup::new(&fixture.vault, &*fixture.clock);
    let job_id = Uuid::new_v4();
    let run = || {
        backup
            .run(
                job_id,
                &req,
                &CodecRegistry::default(),
                &AtomicBool::new(false),
            )
            .unwrap()
    };
    assert_eq!(run().id, published.id);
    fixture
        .vault
        .write(DbFile::Workspace, |tx| {
            tx.execute(
                "UPDATE op_jobs SET receipt = json_remove(receipt, '$.published_utc_ms')
                 WHERE job_id = ?1",
                [job_id.as_bytes()],
            )?;
            Ok(())
        })
        .unwrap();
    fixture.clock.set_utc_ms(3_000);

    let retried = run();
    assert_eq!(retried, published);
    assert_eq!(reported_time(&retried), Some(1_000));
}
